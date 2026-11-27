//! Experiment 3: Hogan Holometer & Bekenstein-Hawking Holographic Noise Interferometer (Real Radix-2 FFT).
//!
//! Reference: A. S. Chou et al. (Holometer Collaboration), "MHz Gravitational Wave Constraints with
//! Decameter Michelson Interferometers" & "Interferometric Constraints on Quantum Geometrical Shear
//! Noise Correlations", Class. Quantum Grav. 34 (2017) 165005.
//!
//! Two co-located Michelson interferometers of arm length `L` (default 40m = Fermilab Holometer)
//! share the same causal diamond below the light-crossing frequency `f_c = c / (2L) ≈ 3.75 MHz`.
//! Independent quantum shot noise averages to 0 in the cross-spectrum Re[X_A*(f) X_B(f)], whereas
//! shared Planck-scale holographic pixel jitter produces a broadband low-pass cross-PSD plateau
//! with rolloff at `f_c`.

use crate::math::{fft_radix2, json_f64, json_f64_sci, normal_upper_p, Complex, Rng};

pub const SPEED_OF_LIGHT: f64 = 299_792_458.0;
pub const PLANCK_LENGTH: f64 = 1.616_255e-35;

#[derive(Debug, Clone)]
pub struct HolometerResult {
    pub arm_length_m: f64,
    pub light_crossing_mhz: f64,
    pub fft_size: usize,
    pub welch_segments: usize,
    pub holo_amplitude: f64,
    pub mean_inband_cross_psd: f64,
    pub cross_psd_stderr: f64,
    pub peak_coherence: f64,
    pub snr_sigma: f64,
    pub p_value: f64,
    pub log_bayes_factor: f64,
    pub spectrum_bins: Vec<(f64, f64, f64)>, // (freq_mhz, cross_psd_norm, hogan_template)
}

/// Runs a dual-interferometer Welch cross-spectral FFT simulation.
///
/// - `arm_length_m`: interferometer arm length (40.0m for Fermilab Holometer).
/// - `holo_amplitude`: dimensionless holographic shear coupling (`0.0` = continuous spacetime / Holometer null;
///   `1.0` = canonical Hogan 1-Planck-tile transverse jitter).
/// - `welch_segments`: number of independent FFT frames averaged (higher = lower shot-noise floor).
pub fn run_holometer_test(
    arm_length_m: f64,
    holo_amplitude: f64,
    welch_segments: usize,
    seed: u64,
) -> HolometerResult {
    let l = arm_length_m.clamp(1.0, 4000.0);
    let f_c_hz = SPEED_OF_LIGHT / (2.0 * l);
    let f_c_mhz = f_c_hz * 1e-6;
    let fs_hz = 8.0 * f_c_hz; // Nyquist = 4 * f_c
    let n = 512usize;
    let segs = welch_segments.clamp(8, 256);
    let alpha = holo_amplitude.clamp(0.0, 2.0);

    let mut rng = Rng::from_seed(seed ^ 0x484f_4c4f_4d45_5445);

    // Causal-diamond low-pass time constant tau = 2L / c = 1 / f_c (in samples: fs / f_c = 8 samples)
    let decay = (-1.0 / 8.0_f64).exp();
    let drive_scale = (1.0 - decay * decay).sqrt();
    // Normalized units where shot-noise PSD per bin = 1.0, and canonical Hogan signal (alpha=1)
    // has an in-band cross-PSD amplitude of ~0.42 (comparable to Holometer's 4.6-sigma regime over ~64-128 frames).
    let sig_gain = 0.65 * alpha;

    let half = n / 2;
    let mut sum_cross = vec![0.0_f64; half];
    let mut sum_cross_sq = vec![0.0_f64; half];
    let mut sum_auto_a = vec![0.0_f64; half];
    let mut sum_auto_b = vec![0.0_f64; half];

    let mut buf_a = vec![Complex::default(); n];
    let mut buf_b = vec![Complex::default(); n];
    let mut shared_state = 0.0_f64;

    // Hann window to suppress spectral leakage
    let window: Vec<f64> = (0..n)
        .map(|k| 0.5 * (1.0 - (2.0 * std::f64::consts::PI * k as f64 / (n - 1) as f64).cos()))
        .collect();
    let win_norm: f64 = window.iter().map(|w| w * w).sum();

    for _ in 0..segs {
        for k in 0..n {
            shared_state = decay * shared_state + drive_scale * rng.next_normal();
            let common = sig_gain * shared_state;
            let xa = (rng.next_normal() + common) * window[k];
            let xb = (rng.next_normal() + common) * window[k];
            buf_a[k] = Complex::new(xa, 0.0);
            buf_b[k] = Complex::new(xb, 0.0);
        }

        fft_radix2(&mut buf_a, false);
        fft_radix2(&mut buf_b, false);

        for bin in 1..half {
            let pa = buf_a[bin].norm_sq() / win_norm;
            let pb = buf_b[bin].norm_sq() / win_norm;
            let cross = (buf_a[bin].conj() * buf_b[bin]).re / win_norm;
            sum_auto_a[bin] += pa;
            sum_auto_b[bin] += pb;
            sum_cross[bin] += cross;
            sum_cross_sq[bin] += cross * cross;
        }
    }

    // In-band frequency window: 0 < f <= f_c (bins 1..=n/8)
    let inband_end = (n / 8).max(4);
    let mut inband_vals = Vec::with_capacity(inband_end);
    let mut peak_coherence = 0.0_f64;
    let mut spectrum_bins = Vec::with_capacity(64);

    let bin_stride = ((half - 1) / 64).max(1);
    for bin in 1..half {
        let freq_hz = (bin as f64) * fs_hz / (n as f64);
        let freq_mhz = freq_hz * 1e-6;
        let mean_c = sum_cross[bin] / (segs as f64);
        let mean_aa = (sum_auto_a[bin] / (segs as f64)).max(1e-12);
        let mean_bb = (sum_auto_b[bin] / (segs as f64)).max(1e-12);
        let coh = ((mean_c * mean_c) / (mean_aa * mean_bb)).clamp(0.0, 1.0);
        if bin <= inband_end {
            inband_vals.push(mean_c);
            if coh > peak_coherence {
                peak_coherence = coh;
            }
        }
        if (bin - 1) % bin_stride == 0 && spectrum_bins.len() < 64 {
            // Theoretical Hogan causal-diamond triangular/Lorentzian rolloff template
            let ratio = freq_hz / f_c_hz;
            let template = 0.42 / (1.0 + ratio * ratio);
            spectrum_bins.push((freq_mhz, mean_c, template));
        }
    }

    let k_bins = inband_vals.len() as f64;
    let mean_inband_cross_psd = inband_vals.iter().sum::<f64>() / k_bins;
    // Under H_0 (independent unit-variance Gaussian channels), Re[X_A* X_B]/win_norm per bin per frame
    // has mean 0 and variance 0.5 -> over `segs` frames and `k_bins` bins, Var = 0.5 / (segs * k_bins).
    let cross_psd_stderr = (0.5 / ((segs as f64) * k_bins)).sqrt();
    let snr_sigma = mean_inband_cross_psd / cross_psd_stderr;
    let p_value = normal_upper_p(snr_sigma);

    // Marginal Gaussian Bayes factor comparing H_1 (positive holographic shear plateau mu ~ N(0, tau^2))
    // vs H_0 (mu = 0, continuous spacetime), with prior width tau = 0.25 (canonical Hogan plateau scale).
    let tau_sq = 0.25_f64.powi(2);
    let var_est = cross_psd_stderr * cross_psd_stderr;
    let pos_signal = mean_inband_cross_psd.max(0.0);
    let log_bayes_factor = (0.5 * (var_est / (var_est + tau_sq)).ln()
        + 0.5 * (pos_signal * pos_signal) * (1.0 / var_est - 1.0 / (var_est + tau_sq)))
        .clamp(-12.0, 60.0);

    HolometerResult {
        arm_length_m: l,
        light_crossing_mhz: f_c_mhz,
        fft_size: n,
        welch_segments: segs,
        holo_amplitude: alpha,
        mean_inband_cross_psd,
        cross_psd_stderr,
        peak_coherence,
        snr_sigma,
        p_value,
        log_bayes_factor,
        spectrum_bins,
    }
}

impl HolometerResult {
    pub fn to_json(&self) -> String {
        let bins: Vec<String> = self
            .spectrum_bins
            .iter()
            .map(|(f, c, t)| format!("[{},{},{}]", json_f64(*f), json_f64(*c), json_f64(*t)))
            .collect();
        format!(
            "{{\"arm_length_m\":{},\"light_crossing_mhz\":{},\"fft_size\":{},\"welch_segments\":{},\"holo_amplitude\":{},\"mean_inband_cross_psd\":{},\"cross_psd_stderr\":{},\"peak_coherence\":{},\"snr_sigma\":{},\"p_value\":{},\"log_bayes_factor\":{},\"spectrum_bins\":[{}]}}",
            json_f64(self.arm_length_m),
            json_f64(self.light_crossing_mhz),
            self.fft_size,
            self.welch_segments,
            json_f64(self.holo_amplitude),
            json_f64(self.mean_inband_cross_psd),
            json_f64(self.cross_psd_stderr),
            json_f64(self.peak_coherence),
            json_f64(self.snr_sigma),
            json_f64_sci(self.p_value),
            json_f64(self.log_bayes_factor),
            bins.join(","),
        )
    }
}
