//! Real Open-Data Ingestion: Pierre Auger Observatory Phase One UHECR Catalog (2004–2020).
//!
//! Data provenance:
//!   Pierre Auger Collaboration (2022), "Arrival Directions of Cosmic Rays above 32 EeV from
//!   Phase One of the Pierre Auger Observatory", ApJ 935, 170.
//!   Official Open Data Release: Zenodo DOI 10.5281/zenodo.6504276 (2,635 real events > 32 EeV).
//!
//! Scientific methodology:
//!   Because Pierre Auger (Malargüe, Argentina, lat -35.2°) has non-uniform declination exposure
//!   omega(dec) cutting off above dec ≈ +45°, raw K_4 = n_x^4 + n_y^4 + n_z^4 cannot be compared
//!   to 0.600 directly. Instead, we perform **exposure-matched Right-Ascension scrambling**:
//!   each Monte Carlo null sky preserves every real event's exact declination `dec_i` while
//!   randomizing `ra_i` uniformly on [0, 360°), preserving the exact detector exposure omega(dec).
//!   We also scan 64 3D SO(3) cubic-lattice orientations and compute the exact post-trial
//!   (look-elsewhere-corrected) p-value by applying the identical 64-orientation max-|Z| scan
//!   to every scrambled null sky.

use std::f64::consts::PI;

use crate::math::{json_f64, json_f64_sci, json_str, normal_two_sided_p, Rng};

/// Official Pierre Auger 2022 catalog embedded directly (zero external runtime fetch needed for CLI or WASM).
pub const EMBEDDED_AUGER_2022_CSV: &str = include_str!("../../data/auger_2022_uhecr.csv");

#[derive(Debug, Clone, Copy)]
pub struct RealUhecrEvent {
    pub year: u16,
    pub ra_deg: f64,
    pub dec_deg: f64,
    pub energy_eev: f64,
    pub unit: [f64; 3],
}

impl RealUhecrEvent {
    pub fn new(year: u16, ra_deg: f64, dec_deg: f64, energy_eev: f64) -> Self {
        let ra = ra_deg.to_radians();
        let dec = dec_deg.to_radians();
        let cd = dec.cos();
        let unit = [cd * ra.cos(), cd * ra.sin(), dec.sin()];
        Self {
            year,
            ra_deg: ra_deg.rem_euclid(360.0),
            dec_deg: dec_deg.clamp(-90.0, 90.0),
            energy_eev,
            unit,
        }
    }
}

/// Parses CSV rows of either `year,ra_deg,dec_deg,energy_eev` or `ra_deg,dec_deg,energy_eev`
/// (ignoring comment lines starting with `#` and header rows).
pub fn parse_uhecr_csv(csv: &str) -> Vec<RealUhecrEvent> {
    let mut events = Vec::with_capacity(2700);
    for raw in csv.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line
            .split([',', '\t', ' '])
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        if cols.len() >= 4 {
            if let (Ok(yr), Ok(ra), Ok(dec), Ok(e)) = (
                cols[0].parse::<f64>(),
                cols[1].parse::<f64>(),
                cols[2].parse::<f64>(),
                cols[3].parse::<f64>(),
            ) {
                if dec.abs() <= 90.0 && e > 0.0 && e.is_finite() {
                    events.push(RealUhecrEvent::new(yr as u16, ra, dec, e));
                }
            }
        } else if cols.len() == 3 {
            if let (Ok(ra), Ok(dec), Ok(e)) = (
                cols[0].parse::<f64>(),
                cols[1].parse::<f64>(),
                cols[2].parse::<f64>(),
            ) {
                if dec.abs() <= 90.0 && e > 0.0 && e.is_finite() {
                    events.push(RealUhecrEvent::new(2022, ra, dec, e));
                }
            }
        }
    }
    events
}

#[inline]
fn k4_of_vec(v: [f64; 3]) -> f64 {
    let x2 = v[0] * v[0];
    let y2 = v[1] * v[1];
    let z2 = v[2] * v[2];
    x2 * x2 + y2 * y2 + z2 * z2
}

/// 3x3 orthogonal rotation matrix on SO(3) built from Z-Y-Z Euler angles.
type Mat3 = [[f64; 3]; 3];

fn rot_zyz(alpha: f64, beta: f64, gamma: f64) -> Mat3 {
    let (ca, sa) = (alpha.cos(), alpha.sin());
    let (cb, sb) = (beta.cos(), beta.sin());
    let (cg, sg) = (gamma.cos(), gamma.sin());
    [
        [ca * cb * cg - sa * sg, -ca * cb * sg - sa * cg, ca * sb],
        [sa * cb * cg + ca * sg, -sa * cb * sg + ca * cg, sa * sb],
        [-sb * cg, sb * sg, cb],
    ]
}

#[inline]
fn apply_rot(r: &Mat3, v: [f64; 3]) -> [f64; 3] {
    [
        r[0][0] * v[0] + r[0][1] * v[1] + r[0][2] * v[2],
        r[1][0] * v[0] + r[1][1] * v[1] + r[1][2] * v[2],
        r[2][0] * v[0] + r[2][1] * v[1] + r[2][2] * v[2],
    ]
}

/// Generates a deterministic quasi-uniform grid of `n_orient` 3D SO(3) cubic-lattice orientations
/// (exploiting octahedral O_h symmetry by covering the fundamental Euler octant [0, pi/2]).
fn build_orientations() -> Vec<Mat3> {
    let mut mats = Vec::with_capacity(64);
    // Index 0: Equatorial identity frame
    mats.push([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
    // Index 1: J2000 Equatorial -> Galactic rotation matrix (standard IAU 1958 / Hipparcos)
    mats.push([
        [-0.0548755604, -0.8734370902, -0.4838350155],
        [0.4941094279, -0.4448296300, 0.7469822445],
        [-0.8676661490, -0.1980763734, 0.4559837762],
    ]);
    // 62 quasi-uniform orientations in the O_h fundamental domain
    for ia in 0..4 {
        let a = (ia as f64 + 0.5) * (PI / 8.0);
        for ib in 0..4 {
            let cos_b = 1.0 - (ib as f64 + 0.5) / 4.0;
            let b = cos_b.acos();
            for ig in 0..4 {
                if mats.len() >= 64 {
                    break;
                }
                let g = (ig as f64 + 0.5) * (PI / 8.0);
                mats.push(rot_zyz(a, b, g));
            }
        }
    }
    mats
}

#[derive(Debug, Clone)]
pub struct RealAugerAnalysis {
    pub dataset_name: String,
    pub doi: String,
    pub total_catalog_events: usize,
    pub events_used: usize,
    pub e_min_eev: f64,
    pub e_max_eev: f64,
    pub dec_min_deg: f64,
    pub dec_max_deg: f64,
    pub scrambles: usize,
    pub orientations_scanned: usize,
    pub observed_k4_equatorial: f64,
    pub null_k4_equatorial_mean: f64,
    pub null_k4_equatorial_std: f64,
    pub z_equatorial: f64,
    pub observed_k4_galactic: f64,
    pub z_galactic: f64,
    pub best_orientation_idx: usize,
    pub best_orientation_z_pre_trial: f64,
    pub post_trial_p_value: f64,
    pub log_bayes_factor: f64,
    pub lattice_upper_bound_m: f64,
    pub verdict: String,
    pub sky_points: Vec<(f64, f64, f64, f64)>, // (ra_deg, dec_deg, energy_eev, k4_best)
    pub null_max_z_hist: Vec<(f64, usize)>,    // histogram of null max |Z| across scrambles
}

/// Runs the full exposure-corrected O_h cubic-lattice anisotropy analysis on real UHECR events.
///
/// - `csv_opt`: `None` uses the embedded official 2,635-event Pierre Auger 2022 catalog;
///   `Some(csv)` parses user-uploaded real or custom UHECR CSV data!
/// - `e_min_eev`: minimum cosmic ray energy threshold in EeV (e.g., `32.0`, `50.0`, `60.0`).
/// - `scrambles`: number of exposure-matched RA-scrambled isotropic null skies (e.g., `250`..`1000`).
pub fn analyze_real_auger(
    csv_opt: Option<&str>,
    e_min_eev: f64,
    scrambles: usize,
    seed: u64,
) -> RealAugerAnalysis {
    let (dataset_name, doi, raw_csv) = match csv_opt {
        Some(custom) => (
            "Custom Uploaded UHECR Catalog (CSV)".to_string(),
            "user-upload".to_string(),
            custom,
        ),
        None => (
            "Pierre Auger Observatory Phase One (2004–2020, ApJ 935 170)".to_string(),
            "10.5281/zenodo.6504276".to_string(),
            EMBEDDED_AUGER_2022_CSV,
        ),
    };

    let all_events = parse_uhecr_csv(raw_csv);
    let total_catalog_events = all_events.len();
    let e_cut = e_min_eev.clamp(1.0, 120.0);
    let filtered: Vec<RealUhecrEvent> = all_events
        .into_iter()
        .filter(|e| e.energy_eev >= e_cut)
        .collect();

    let n = filtered.len();
    if n < 16 {
        return RealAugerAnalysis {
            dataset_name,
            doi,
            total_catalog_events,
            events_used: n,
            e_min_eev: e_cut,
            e_max_eev: 0.0,
            dec_min_deg: 0.0,
            dec_max_deg: 0.0,
            scrambles: 0,
            orientations_scanned: 0,
            observed_k4_equatorial: 0.0,
            null_k4_equatorial_mean: 0.0,
            null_k4_equatorial_std: 0.0,
            z_equatorial: 0.0,
            observed_k4_galactic: 0.0,
            z_galactic: 0.0,
            best_orientation_idx: 0,
            best_orientation_z_pre_trial: 0.0,
            post_trial_p_value: 1.0,
            log_bayes_factor: 0.0,
            lattice_upper_bound_m: 1e-26,
            verdict: "INSUFFICIENT EVENTS (<16) ABOVE ENERGY CUT".to_string(),
            sky_points: Vec::new(),
            null_max_z_hist: Vec::new(),
        };
    }

    let e_max_eev = filtered
        .iter()
        .map(|e| e.energy_eev)
        .fold(0.0_f64, f64::max);
    let dec_min_deg = filtered
        .iter()
        .map(|e| e.dec_deg)
        .fold(90.0_f64, f64::min);
    let dec_max_deg = filtered
        .iter()
        .map(|e| e.dec_deg)
        .fold(-90.0_f64, f64::max);

    let orients = build_orientations();
    let n_orients = orients.len();
    let n_scrambles = scrambles.clamp(80, 1000);
    let mut rng = Rng::from_seed(seed ^ 0x4155_4745_5232_3032);

    // Precompute cos(dec) and sin(dec) for fast exposure-matched RA scrambling
    let dec_cs: Vec<(f64, f64)> = filtered
        .iter()
        .map(|e| {
            let d = e.dec_deg.to_radians();
            (d.cos(), d.sin())
        })
        .collect();

    // 1. Observed mean K_4 across all 64 orientations
    let mut obs_k4 = vec![0.0_f64; n_orients];
    let inv_n = 1.0 / (n as f64);
    for ev in &filtered {
        for (oi, rot) in orients.iter().enumerate() {
            obs_k4[oi] += k4_of_vec(apply_rot(rot, ev.unit));
        }
    }
    for v in &mut obs_k4 {
        *v *= inv_n;
    }

    // 2. Exposure-matched RA-scrambled null ensemble:
    //    Store per-scramble K_4 across all 64 orientations so we get BOTH exact orientation-wise
    //    (mean, std) AND the exact post-trial distribution of max_o |Z_o|!
    let mut null_matrix = vec![vec![0.0_f64; n_orients]; n_scrambles];
    let mut sum_o = vec![0.0_f64; n_orients];
    let mut sum_sq_o = vec![0.0_f64; n_orients];

    for row in null_matrix.iter_mut().take(n_scrambles) {
        for &(cd, sd) in &dec_cs {
            let ra = 2.0 * PI * rng.next_f64();
            let v = [cd * ra.cos(), cd * ra.sin(), sd];
            for (oi, rot) in orients.iter().enumerate() {
                row[oi] += k4_of_vec(apply_rot(rot, v));
            }
        }
        for oi in 0..n_orients {
            row[oi] *= inv_n;
            sum_o[oi] += row[oi];
            sum_sq_o[oi] += row[oi] * row[oi];
        }
    }

    let inv_m = 1.0 / (n_scrambles as f64);
    let mut mean_o = vec![0.0_f64; n_orients];
    let mut std_o = vec![0.0_f64; n_orients];
    for oi in 0..n_orients {
        let m = sum_o[oi] * inv_m;
        let var = (sum_sq_o[oi] * inv_m - m * m).max(1e-12);
        mean_o[oi] = m;
        std_o[oi] = var.sqrt();
    }

    // Observed Z-scores across all 64 orientations
    let mut obs_z = vec![0.0_f64; n_orients];
    let mut best_oi = 0usize;
    let mut best_abs_z = -1.0_f64;
    for oi in 0..n_orients {
        let z = (obs_k4[oi] - mean_o[oi]) / std_o[oi];
        obs_z[oi] = z;
        if z.abs() > best_abs_z {
            best_abs_z = z.abs();
            best_oi = oi;
        }
    }

    // Exact post-trial (look-elsewhere-corrected) null distribution of max_o |Z_o|
    let mut exceed_count = 0usize;
    let hist_bins = 20usize;
    let mut hist_counts = vec![0usize; hist_bins];
    let z_hist_max = 5.0_f64;

    for row in &null_matrix {
        let mut max_z = 0.0_f64;
        for oi in 0..n_orients {
            let z = ((row[oi] - mean_o[oi]) / std_o[oi]).abs();
            if z > max_z {
                max_z = z;
            }
        }
        if max_z >= best_abs_z {
            exceed_count += 1;
        }
        let b = ((max_z / z_hist_max) * (hist_bins as f64)).floor() as usize;
        hist_counts[b.min(hist_bins - 1)] += 1;
    }

    let post_trial_p_value = ((exceed_count + 1) as f64) / ((n_scrambles + 1) as f64);
    let null_max_z_hist: Vec<(f64, usize)> = hist_counts
        .into_iter()
        .enumerate()
        .map(|(i, c)| ((i as f64 + 0.5) * (z_hist_max / hist_bins as f64), c))
        .collect();

    // Empirical Log Bayes Factor averaged uniformly over all 64 SO(3) lattice orientations:
    // B_10 = (1 / M) * sum_o B_10(o), where each orientation tests delta_k4 ~ N(0, tau^2), tau = 0.04.
    let tau_sq = 0.04_f64.powi(2);
    let mut log_bfs = Vec::with_capacity(n_orients);
    for oi in 0..n_orients {
        let var_o = std_o[oi] * std_o[oi];
        let diff = obs_k4[oi] - mean_o[oi];
        let lbf = 0.5 * (var_o / (var_o + tau_sq)).ln()
            + 0.5 * (diff * diff) * (1.0 / var_o - 1.0 / (var_o + tau_sq));
        log_bfs.push(lbf);
    }
    // Log-sum-exp for exact orientation-averaged marginal likelihood
    let max_lbf = log_bfs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let sum_exp: f64 = log_bfs.iter().map(|&v| (v - max_lbf).exp()).sum();
    let log_bayes_factor = (max_lbf + (sum_exp / n_orients as f64).ln()).clamp(-15.0, 50.0);

    // 95% CL upper bound on cubic spacetime lattice spacing a from Beane-Davoudi-Savage scaling:
    // Delta K_4 <= 1.96 * sigma_eff => eta_95 <= (1.96 * std) / (1.65 * 0.030476), a <= (hbar c / E_med) * sqrt(eta_95).
    let mean_std = std_o.iter().sum::<f64>() / n_orients as f64;
    let delta_95 = (obs_k4[best_oi] - mean_o[best_oi]).abs() + 1.96 * mean_std;
    let eta_95 = (delta_95 / (1.65 * (16.0 / 525.0))).max(1e-4);
    let e_char_eev = (e_cut * 1.35).min(e_max_eev);
    // hbar*c ≈ 1.973e-16 GeV*m = 1.973e-25 EeV*m
    let lattice_upper_bound_m = (1.97327e-25 / e_char_eev) * eta_95.sqrt();

    let verdict = if post_trial_p_value < 3e-7 {
        "ANOMALY (>5σ post-trial O_h cubic-lattice signal in real cosmic rays!)"
    } else if post_trial_p_value < 0.01 {
        "MARGINAL HINT (p_post < 0.01 — warrants independent Telescope Array check)"
    } else {
        "NO CUBIC LATTICE DETECTED (Real Auger sky is consistent with SO(3) isotropy after exposure correction)"
    };

    // Return up to 900 real events (prioritizing highest energies first so all ultra-high-energy hits render!)
    let mut ranked = filtered;
    ranked.sort_by(|a, b| b.energy_eev.total_cmp(&a.energy_eev));
    let best_rot = &orients[best_oi];
    let sky_points: Vec<(f64, f64, f64, f64)> = ranked
        .into_iter()
        .take(900)
        .map(|ev| {
            let k4 = k4_of_vec(apply_rot(best_rot, ev.unit));
            (ev.ra_deg, ev.dec_deg, ev.energy_eev, k4)
        })
        .collect();

    let _ = normal_two_sided_p(obs_z[0]); // keep import clean

    RealAugerAnalysis {
        dataset_name,
        doi,
        total_catalog_events,
        events_used: n,
        e_min_eev: e_cut,
        e_max_eev,
        dec_min_deg,
        dec_max_deg,
        scrambles: n_scrambles,
        orientations_scanned: n_orients,
        observed_k4_equatorial: obs_k4[0],
        null_k4_equatorial_mean: mean_o[0],
        null_k4_equatorial_std: std_o[0],
        z_equatorial: obs_z[0],
        observed_k4_galactic: obs_k4[1],
        z_galactic: obs_z[1],
        best_orientation_idx: best_oi,
        best_orientation_z_pre_trial: obs_z[best_oi],
        post_trial_p_value,
        log_bayes_factor,
        lattice_upper_bound_m,
        verdict: verdict.to_string(),
        sky_points,
        null_max_z_hist,
    }
}

impl RealAugerAnalysis {
    pub fn to_json(&self) -> String {
        let pts: Vec<String> = self
            .sky_points
            .iter()
            .map(|(ra, dec, e, k4)| {
                format!(
                    "[{},{},{},{}]",
                    json_f64(*ra),
                    json_f64(*dec),
                    json_f64(*e),
                    json_f64(*k4)
                )
            })
            .collect();
        let hist: Vec<String> = self
            .null_max_z_hist
            .iter()
            .map(|(z, c)| format!("[{},{}]", json_f64(*z), c))
            .collect();
        format!(
            "{{\"dataset_name\":{},\"doi\":{},\"total_catalog_events\":{},\"events_used\":{},\"e_min_eev\":{},\"e_max_eev\":{},\"dec_min_deg\":{},\"dec_max_deg\":{},\"scrambles\":{},\"orientations_scanned\":{},\"observed_k4_equatorial\":{},\"null_k4_equatorial_mean\":{},\"null_k4_equatorial_std\":{},\"z_equatorial\":{},\"observed_k4_galactic\":{},\"z_galactic\":{},\"best_orientation_idx\":{},\"best_orientation_z_pre_trial\":{},\"post_trial_p_value\":{},\"log_bayes_factor\":{},\"lattice_upper_bound_m\":{},\"verdict\":{},\"sky_points\":[{}],\"null_max_z_hist\":[{}]}}",
            json_str(&self.dataset_name),
            json_str(&self.doi),
            self.total_catalog_events,
            self.events_used,
            json_f64(self.e_min_eev),
            json_f64(self.e_max_eev),
            json_f64(self.dec_min_deg),
            json_f64(self.dec_max_deg),
            self.scrambles,
            self.orientations_scanned,
            json_f64(self.observed_k4_equatorial),
            json_f64(self.null_k4_equatorial_mean),
            json_f64(self.null_k4_equatorial_std),
            json_f64(self.z_equatorial),
            json_f64(self.observed_k4_galactic),
            json_f64(self.z_galactic),
            self.best_orientation_idx,
            json_f64(self.best_orientation_z_pre_trial),
            json_f64_sci(self.post_trial_p_value),
            json_f64(self.log_bayes_factor),
            json_f64_sci(self.lattice_upper_bound_m),
            json_str(&self.verdict),
            pts.join(","),
            hist.join(","),
        )
    }
}
