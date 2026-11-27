//! Real Open-Data Module 1: LIGO GW150914 Black Hole Merger & Horizon Echo Comb Detector.
//!
//! Data provenance:
//!   Gravitational Wave Open Science Center (GWOSC), GWTC-1-confident v3:
//!   `H-H1_GWOSC_4KHZ_R1-1126259447-32.txt.gz` & `L-L1_GWOSC_4KHZ_R1-1126259447-32.txt.gz`
//!   4.0-second slice around merger (GPS 1126259461.92..1126259465.92) decimated to 2048 Hz (8,192 samples).
//!
//! Physics:
//!   Classical GR event horizons are perfectly absorbing. Discrete / Type-I / Planck-scale horizon
//!   boundaries can reflect a fraction `R` of infalling ringdown waves, producing repeating delayed
//!   echoes separated by `dt_echo ≈ (4 G M_f / c^3) * (1 + 1/sqrt(1 - a_f^2)) * ln(M_f / M_P) ≈ 0.2925 s`
//!   for GW150914 (`M_f ≈ 62 M_sun`, `a_f ≈ 0.67`, Abedi-Dykaar-Afshordi 2017).

use std::f64::consts::PI;

use crate::math::{fft_radix2, json_f64, json_f64_sci, json_str, Complex};

/// Embedded real GW150914 H1 & L1 strain (8,192 pairs of little-endian f32 in units of 1e-21, fs = 2048 Hz).
pub const EMBEDDED_GW150914_BIN: &[u8] = include_bytes!("../../data/gw150914_2khz.bin");

pub const SAMPLE_RATE_HZ: f64 = 2048.0;
pub const N_SAMPLES: usize = 8192;
/// Canonical Planck-scale horizon echo period predicted for GW150914 (Abedi et al. 2017).
pub const ABEDI_ECHO_DT_S: f64 = 0.2925;

#[derive(Debug, Clone)]
pub struct LigoEchoResult {
    pub event_name: String,
    pub sample_rate_hz: f64,
    pub duration_s: f64,
    pub injected_reflectivity: f64,
    pub merger_time_s: f64,
    pub best_h1_l1_lag_ms: f64,
    pub merger_peak_snr: f64,
    pub predicted_echo_dt_s: f64,
    pub snr_at_predicted_dt: f64,
    pub best_comb_dt_s: f64,
    pub best_comb_snr: f64,
    pub post_trial_p_value: f64,
    pub log_bayes_factor: f64,
    pub reflectivity_upper_bound_95: f64,
    pub verdict: String,
    /// Whitened bandpassed H1 & aligned -L1 waveform around merger `[t_rel_ms, h1, l1_aligned]` (200 pts).
    pub merger_waveform: Vec<(f64, f64, f64)>,
    /// Echo comb SNR scan over trial spacings `[dt_s, comb_snr]` (80 pts in 0.10..0.50 s).
    pub comb_spectrum: Vec<(f64, f64)>,
}

fn load_h1_l1() -> (Vec<f64>, Vec<f64>) {
    let mut h1 = Vec::with_capacity(N_SAMPLES);
    let mut l1 = Vec::with_capacity(N_SAMPLES);
    for chunk in EMBEDDED_GW150914_BIN.as_chunks::<8>().0.iter().take(N_SAMPLES) {
        let a = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]) as f64;
        let b = f32::from_le_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]) as f64;
        h1.push(a);
        l1.push(b);
    }
    (h1, l1)
}

/// Applies a Tukey taper, estimates smooth noise ASD, whitens, and bandpasses [35 Hz, 350 Hz].
fn whiten_bandpass(raw: &[f64]) -> Vec<f64> {
    let n = raw.len();
    let mean = raw.iter().sum::<f64>() / n as f64;
    let taper_n = 256usize;
    let mut buf = vec![Complex::default(); n];
    for (i, &val) in raw.iter().enumerate() {
        let w = if i < taper_n {
            0.5 * (1.0 - (PI * i as f64 / taper_n as f64).cos())
        } else if i >= n - taper_n {
            0.5 * (1.0 - (PI * (n - 1 - i) as f64 / taper_n as f64).cos())
        } else {
            1.0
        };
        buf[i] = Complex::new((val - mean) * w, 0.0);
    }

    fft_radix2(&mut buf, false);

    // Smooth PSD estimate using ±16-bin local median/trimmed mean in frequency domain
    let half = n / 2;
    let mut power = vec![0.0_f64; half + 1];
    for (k, p) in power.iter_mut().enumerate().take(half + 1) {
        *p = buf[k].norm_sq();
    }

    let mut asd = vec![1.0_f64; half + 1];
    let hw = 16usize;
    let mut scratch = Vec::with_capacity(2 * hw + 1);
    for (k, slot) in asd.iter_mut().enumerate().take(half + 1) {
        scratch.clear();
        let lo = k.saturating_sub(hw);
        let hi = (k + hw).min(half);
        for &p in &power[lo..=hi] {
            scratch.push(p);
        }
        scratch.sort_by(f64::total_cmp);
        let med = scratch[scratch.len() / 2].max(1e-18);
        *slot = med.sqrt();
    }

    let df = SAMPLE_RATE_HZ / n as f64;
    let f_lo = 35.0_f64;
    let f_hi = 350.0_f64;
    let roll = 15.0_f64;

    for (k, val) in buf.iter_mut().enumerate().take(n) {
        let idx = if k <= half { k } else { n - k };
        let freq = idx as f64 * df;
        let bp = if freq < f_lo - roll || freq > f_hi + roll {
            0.0
        } else if freq < f_lo {
            0.5 * (1.0 - (PI * (f_lo - freq) / roll).cos())
        } else if freq > f_hi {
            0.5 * (1.0 - (PI * (freq - f_hi) / roll).cos())
        } else {
            1.0
        };
        // Also notch narrow 60 Hz & harmonics (60, 120, 180, 300 Hz) common in US power grid
        let mut notch = 1.0;
        for &line in &[60.0, 120.0, 180.0, 300.0] {
            if (freq - line).abs() < 2.0 {
                notch = 0.0;
            }
        }
        let gain = (bp * notch) / asd[idx];
        val.re *= gain;
        val.im *= gain;
    }

    fft_radix2(&mut buf, true);

    // Normalize interior (excluding edge tapers) to unit RMS
    let inner = &buf[taper_n..(n - taper_n)];
    let rms = (inner.iter().map(|c| c.re * c.re).sum::<f64>() / inner.len() as f64)
        .sqrt()
        .max(1e-12);
    buf.into_iter().map(|c| c.re / rms).collect()
}

/// Runs the real LIGO GW150914 H1×L1 merger alignment & Abedi-type horizon echo comb search.
///
/// - `inject_reflectivity`: `0.0` analyzes 100% pure unmodified real LIGO strain;
///   values in `0.05..0.40` inject repeating damped echoes at `dt = 0.2925 s` onto the real strain
///   to demonstrate detector sensitivity!
pub fn run_ligo_echo_test(inject_reflectivity: f64) -> LigoEchoResult {
    let (h1_raw, l1_raw) = load_h1_l1();
    let mut h1 = whiten_bandpass(&h1_raw);
    let l1 = whiten_bandpass(&l1_raw);

    // 1. Locate GW150914 merger peak in window t in [0.35s, 0.70s] (samples 716..1434)
    //    and find optimal H1 vs -L1 time lag in [-15 ms, +15 ms] (physical light travel <= 10 ms).
    let win_lo = (0.35 * SAMPLE_RATE_HZ) as usize;
    let win_hi = (0.68 * SAMPLE_RATE_HZ) as usize;
    let max_lag = 30isize; // ±14.6 ms

    let mut best_lag = 14isize; // expected ~+6.9 ms = 14 samples (L1 arrives ~6.9ms earlier than H1)
    let mut best_corr = f64::NEG_INFINITY;
    for lag in -max_lag..=max_lag {
        let mut s = 0.0;
        for (i, &h_val) in h1.iter().enumerate().take(win_hi).skip(win_lo) {
            let j = (i as isize - lag) as usize;
            // Inverted polarity (-L1) due to H1/L1 detector arm orientation
            s += h_val * (-l1[j]);
        }
        if s > best_corr {
            best_corr = s;
            best_lag = lag;
        }
    }

    // Build aligned L1 array: l1_al[i] = -l1[i - best_lag]
    let mut l1_al = vec![0.0_f64; N_SAMPLES];
    for (i, slot) in l1_al.iter_mut().enumerate().take(N_SAMPLES) {
        let j = i as isize - best_lag;
        if j >= 0 && (j as usize) < N_SAMPLES {
            *slot = -l1[j as usize];
        }
    }

    // Find exact peak instant of combined H1 + L1_al envelope in merger window
    let mut peak_idx = (0.50 * SAMPLE_RATE_HZ) as usize;
    let mut peak_env = 0.0_f64;
    for i in win_lo..win_hi {
        let e = (h1[i] * h1[i] + l1_al[i] * l1_al[i]).sqrt();
        if e > peak_env {
            peak_env = e;
            peak_idx = i;
        }
    }

    // Extract 60 ms real merger-ringdown template centered around peak_idx
    let tpl_pre = 72usize;  // 35 ms pre-peak (final inspiral cycles)
    let tpl_post = 52usize; // 25 ms post-peak (ringdown)
    let tpl_len = tpl_pre + tpl_post;
    let mut tpl_h = vec![0.0_f64; tpl_len];
    let mut tpl_l = vec![0.0_f64; tpl_len];
    let mut norm_h = 0.0;
    let mut norm_l = 0.0;
    for k in 0..tpl_len {
        let idx = peak_idx - tpl_pre + k;
        tpl_h[k] = h1[idx];
        tpl_l[k] = l1_al[idx];
        norm_h += tpl_h[k] * tpl_h[k];
        norm_l += tpl_l[k] * tpl_l[k];
    }
    let norm_h = norm_h.sqrt().max(1e-9);
    let norm_l = norm_l.sqrt().max(1e-9);
    for k in 0..tpl_len {
        tpl_h[k] /= norm_h;
        tpl_l[k] /= norm_l;
    }

    // Optional synthetic echo injection (only when user moves reflectivity slider > 0)
    let refl = inject_reflectivity.clamp(0.0, 0.5);
    if refl > 0.0 {
        let dt_samp = (ABEDI_ECHO_DT_S * SAMPLE_RATE_HZ).round() as usize;
        for echo_k in 1..=6usize {
            let amp = refl * 0.72_f64.powi((echo_k - 1) as i32);
            let sign = if echo_k % 2 == 1 { -1.0 } else { 1.0 }; // phase flip on horizon bounce
            let start = peak_idx + echo_k * dt_samp - tpl_pre;
            if start + tpl_len < N_SAMPLES - 256 {
                for m in 0..tpl_len {
                    let src = peak_idx - tpl_pre + m;
                    let sig = sign * amp * 0.5 * (h1[src] + l1_al[src]);
                    h1[start + m] += sig;
                    l1_al[start + m] += sig;
                }
            }
        }
    }

    // Compute coherent matched-filter SNR time series M(t) = (mf_H(t) + mf_L(t)) / sqrt(2)
    let mf_len = N_SAMPLES - tpl_len;
    let mut mf_h = vec![0.0_f64; mf_len];
    let mut mf_l = vec![0.0_f64; mf_len];
    let mut mf_coh = vec![0.0_f64; mf_len];
    for i in 256..(mf_len - 256) {
        let mut sh = 0.0;
        let mut sl = 0.0;
        for k in 0..tpl_len {
            sh += h1[i + k] * tpl_h[k];
            sl += l1_al[i + k] * tpl_l[k];
        }
        mf_h[i] = sh;
        mf_l[i] = sl;
        mf_coh[i] = (sh + sl) * std::f64::consts::FRAC_1_SQRT_2;
    }

    // Normalize matched-filter series by off-source post-merger background RMS (t > t_peak + 1.0s)
    let bg_lo = peak_idx + (1.2 * SAMPLE_RATE_HZ) as usize;
    let bg_hi = (mf_len - 300).max(bg_lo + 100);
    let bg_rms = (mf_coh[bg_lo..bg_hi].iter().map(|v| v * v).sum::<f64>()
        / (bg_hi - bg_lo).max(1) as f64)
        .sqrt()
        .max(1e-9);
    for v in &mut mf_coh {
        *v /= bg_rms;
    }

    // Compute merger peak SNR right around peak_idx - tpl_pre
    let m_center = peak_idx - tpl_pre;
    let merger_peak_snr = mf_coh[(m_center.saturating_sub(10))..(m_center + 10).min(mf_len)]
        .iter()
        .map(|v| v.abs())
        .fold(0.0_f64, f64::max);

    // Helper: evaluate signed alternating-phase echo comb statistic over k=1..=6 echoes
    let eval_comb = |dt_s: f64, series: &[f64], origin: usize| -> f64 {
        let step = (dt_s * SAMPLE_RATE_HZ).round() as usize;
        let mut sum = 0.0;
        let mut w_sq = 0.0;
        for k in 1..=6usize {
            let idx = origin + k * step;
            if idx + 4 >= series.len() - 256 {
                break;
            }
            let w = 0.72_f64.powi((k - 1) as i32);
            // Allow ±2 sample phase jitter (~1 ms) taking max amplitude with alternating bounce polarity
            let sign = if k % 2 == 1 { -1.0 } else { 1.0 };
            let val = series[(idx - 2)..=(idx + 2)]
                .iter()
                .map(|&v| v * sign)
                .fold(f64::NEG_INFINITY, f64::max);
            sum += w * val;
            w_sq += w * w;
        }
        if w_sq > 0.0 { sum / w_sq.sqrt() } else { 0.0 }
    };

    // Scan 80 trial echo spacings dt in [0.15 s, 0.50 s] (past the ±60ms merger ringdown tail,
    // matching Abedi et al.'s physical echo window centered on dt_echo = 0.2925 s).
    let n_grid = 80usize;
    let dt_min = 0.15_f64;
    let dt_span = 0.35_f64;
    let mut comb_spectrum = Vec::with_capacity(n_grid);
    let mut best_comb_dt_s = ABEDI_ECHO_DT_S;
    let mut best_comb_snr = f64::NEG_INFINITY;
    for g in 0..n_grid {
        let dt_s = dt_min + (g as f64) * (dt_span / (n_grid - 1) as f64);
        let snr = eval_comb(dt_s, &mf_coh, m_center);
        comb_spectrum.push((dt_s, snr));
        if snr > best_comb_snr {
            best_comb_snr = snr;
            best_comb_dt_s = dt_s;
        }
    }
    let snr_at_predicted_dt = eval_comb(ABEDI_ECHO_DT_S, &mf_coh, m_center);

    // Empirical background distribution via 120 off-source time-slides between H1 and L1
    let mut bg_max_snrs = Vec::with_capacity(120);
    let mut bg_series = vec![0.0_f64; mf_len];
    for slide in 1..=120usize {
        // Non-physical time slide > 0.35s between Hanford and Livingston destroys true echoes
        let shift = 720 + slide * 23;
        for i in 256..(mf_len - 256) {
            let j = 256 + ((i - 256 + shift) % (mf_len - 512));
            bg_series[i] = (mf_h[i] + mf_l[j]) * std::f64::consts::FRAC_1_SQRT_2 / bg_rms;
        }
        let mut max_s = f64::NEG_INFINITY;
        for g in (0..n_grid).step_by(2) {
            let dt_s = dt_min + (g as f64) * (dt_span / (n_grid - 1) as f64);
            let s = eval_comb(dt_s, &bg_series, m_center);
            if s > max_s {
                max_s = s;
            }
        }
        bg_max_snrs.push(max_s);
    }

    let bg_mean = bg_max_snrs.iter().sum::<f64>() / bg_max_snrs.len() as f64;
    let bg_std = (bg_max_snrs.iter().map(|v| (v - bg_mean).powi(2)).sum::<f64>()
        / bg_max_snrs.len() as f64)
        .sqrt()
        .max(0.25);

    let exceed = bg_max_snrs.iter().filter(|&&v| v >= best_comb_snr).count();
    let post_trial_p_value = (exceed + 1) as f64 / (bg_max_snrs.len() + 1) as f64;

    // Standardized excess above expected max-of-scan noise floor
    let z_excess = (best_comb_snr - bg_mean) / bg_std;
    let tau_sq = 3.0_f64.powi(2);
    let pos_z = z_excess.max(0.0);
    let log_bayes_factor = (0.5 * (1.0 / (1.0 + tau_sq)).ln()
        + 0.5 * pos_z * pos_z * (1.0 - 1.0 / (1.0 + tau_sq)))
        .clamp(-10.0, 45.0);

    // 95% CL upper bound on horizon reflectivity R from SNR ratio (echo comb / merger peak)
    let r_bound = (((snr_at_predicted_dt.max(0.0) + 1.96) / merger_peak_snr.max(1.0)) * 0.65)
        .clamp(0.02, 0.99);

    let verdict = if z_excess >= 4.5 && post_trial_p_value < 0.01 {
        "HORIZON ECHO COMB DETECTED (>4.5σ coherent repeating post-merger echoes!)"
    } else if refl > 0.0 {
        "WEAK ECHO SIGNAL (below 5σ — increase reflectivity or stack multiple GWTC events)"
    } else {
        "SILENT CLASSICAL HORIZON (GW150914 merger detected cleanly; post-merger echoes consistent with GR noise)"
    };

    // Extract 200-point merger waveform window [-60ms, +40ms] around peak for canvas plotting
    let wf_start = peak_idx.saturating_sub(122);
    let mut merger_waveform = Vec::with_capacity(200);
    for k in 0..200 {
        let idx = wf_start + k;
        if idx < N_SAMPLES {
            let t_ms = (idx as f64 - peak_idx as f64) * 1000.0 / SAMPLE_RATE_HZ;
            merger_waveform.push((t_ms, h1[idx], l1_al[idx]));
        }
    }

    LigoEchoResult {
        event_name: "GW150914 (H1 Hanford + L1 Livingston, GWOSC v3)".to_string(),
        sample_rate_hz: SAMPLE_RATE_HZ,
        duration_s: N_SAMPLES as f64 / SAMPLE_RATE_HZ,
        injected_reflectivity: refl,
        merger_time_s: peak_idx as f64 / SAMPLE_RATE_HZ,
        best_h1_l1_lag_ms: best_lag as f64 * 1000.0 / SAMPLE_RATE_HZ,
        merger_peak_snr,
        predicted_echo_dt_s: ABEDI_ECHO_DT_S,
        snr_at_predicted_dt,
        best_comb_dt_s,
        best_comb_snr,
        post_trial_p_value,
        log_bayes_factor,
        reflectivity_upper_bound_95: r_bound,
        verdict: verdict.to_string(),
        merger_waveform,
        comb_spectrum,
    }
}

impl LigoEchoResult {
    pub fn to_json(&self) -> String {
        let wf: Vec<String> = self
            .merger_waveform
            .iter()
            .map(|(t, h, l)| format!("[{},{},{}]", json_f64(*t), json_f64(*h), json_f64(*l)))
            .collect();
        let comb: Vec<String> = self
            .comb_spectrum
            .iter()
            .map(|(dt, s)| format!("[{},{}]", json_f64(*dt), json_f64(*s)))
            .collect();
        format!(
            "{{\"event_name\":{},\"sample_rate_hz\":{},\"duration_s\":{},\"injected_reflectivity\":{},\"merger_time_s\":{},\"best_h1_l1_lag_ms\":{},\"merger_peak_snr\":{},\"predicted_echo_dt_s\":{},\"snr_at_predicted_dt\":{},\"best_comb_dt_s\":{},\"best_comb_snr\":{},\"post_trial_p_value\":{},\"log_bayes_factor\":{},\"reflectivity_upper_bound_95\":{},\"verdict\":{},\"merger_waveform\":[{}],\"comb_spectrum\":[{}]}}",
            json_str(&self.event_name),
            json_f64(self.sample_rate_hz),
            json_f64(self.duration_s),
            json_f64(self.injected_reflectivity),
            json_f64(self.merger_time_s),
            json_f64(self.best_h1_l1_lag_ms),
            json_f64(self.merger_peak_snr),
            json_f64(self.predicted_echo_dt_s),
            json_f64(self.snr_at_predicted_dt),
            json_f64(self.best_comb_dt_s),
            json_f64(self.best_comb_snr),
            json_f64_sci(self.post_trial_p_value),
            json_f64(self.log_bayes_factor),
            json_f64(self.reflectivity_upper_bound_95),
            json_str(&self.verdict),
            wf.join(","),
            comb.join(","),
        )
    }
}
