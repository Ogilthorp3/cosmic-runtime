//! Real NASA HEASARC Fermi-LAT `GRB 090510` Gamma-Ray Photon Dispersion Test.
//!
//! Primary source: NASA HEASARC Fermi-LAT LLE Selected Events (`gll_selected_bn090510016_v01.fit`),
//! short gamma-ray burst GRB 090510 at redshift z = 0.903 (~7.3 billion light-years away;
//! Abdo et al., Nature 462, 331, 2009).
//!
//! If discrete spacetime pixels violate Lorentz invariance linearly at scale E_QG,1, higher-energy
//! photons travel slightly slower/faster than lower-energy photons over 7.3 Gyr:
//!     dt(E) = xi_1 * (E / E_QG,1) * K_1(z)
//! where K_1(z) = (1/H_0) * integral_0^z (1+z') / sqrt(Omega_m (1+z')^3 + Omega_L) dz'.

use crate::math::{json_f64, json_str, simpson_integrate, Rng};

const FERMI_GRB_CSV: &str = include_str!("../../data/fermi_grb090510_photons.csv");
const Z_GRB090510: f64 = 0.903;
const E_PLANCK_GEV: f64 = 1.2209e19;

#[derive(Debug, Clone)]
pub struct FermiGrbReport {
    pub total_photons_catalog: usize,
    pub prompt_photons_used: usize,
    pub redshift_z: f64,
    pub lookback_gly: f64,
    pub max_energy_gev: f64,
    pub max_energy_time_s: f64,
    pub injected_liv_xi: f64,
    pub slope_s_per_gev: f64,
    pub slope_err_s_per_gev: f64,
    pub z_score: f64,
    pub perm_p_value: f64,
    pub eqg1_lower_bound_gev: f64,
    pub eqg1_planck_ratio: f64,
    pub log_bayes_factor: f64,
    pub verdict: String,
    /// Sampled (dt_s, energy_gev) points in the prompt burst window for plotting.
    pub scatter_points: Vec<(f64, f64)>,
    /// Binned (mean_energy_gev, mean_dt_s, err_dt_s) across 6 log-energy bins.
    pub energy_bins: Vec<(f64, f64, f64)>,
}

fn parse_fermi_photons() -> Vec<(f64, f64)> {
    let mut out = Vec::with_capacity(700);
    for line in FERMI_GRB_CSV.lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') || l.starts_with("dt_sec") {
            continue;
        }
        let mut parts = l.split(',');
        let dt = parts.next().and_then(|s| s.parse::<f64>().ok());
        let eg = parts.next().and_then(|s| s.parse::<f64>().ok());
        if let (Some(t), Some(e)) = (dt, eg) {
            out.push((t, e));
        }
    }
    out
}

fn ols_slope(xs: &[f64], ys: &[f64]) -> (f64, f64) {
    let n = xs.len() as f64;
    if xs.len() < 4 {
        return (0.0, 1.0);
    }
    let mx = xs.iter().sum::<f64>() / n;
    let my = ys.iter().sum::<f64>() / n;
    let mut sxx = 0.0;
    let mut sxy = 0.0;
    for (&x, &y) in xs.iter().zip(ys.iter()) {
        let dx = x - mx;
        sxx += dx * dx;
        sxy += dx * (y - my);
    }
    if sxx < 1e-12 {
        return (0.0, 1.0);
    }
    let slope = sxy / sxx;
    let mut rss = 0.0;
    for (&x, &y) in xs.iter().zip(ys.iter()) {
        let r = y - (my + slope * (x - mx));
        rss += r * r;
    }
    let sigma2 = (rss / (n - 2.0)).max(1e-9);
    let se = (sigma2 / sxx).sqrt();
    (slope, se)
}

/// Runs the real NASA Fermi-LAT GRB 090510 Lorentz-invariance / speed-of-light dispersion test.
/// `inject_liv_xi`: `0.0` = 100% pure real NASA data; `> 0.0` injects synthetic linear pixel lag.
pub fn run_fermi_grb_test(inject_liv_xi: f64, seed: u64) -> FermiGrbReport {
    let all = parse_fermi_photons();
    let total_catalog = all.len();
    let xi = inject_liv_xi.clamp(-3.0, 3.0);

    // Cosmological LIV distance factor K_1(z) in seconds (H0 = 67.4 km/s/Mpc -> 1/H0 = 4.58e17 s)
    let h0_inv_s = 4.580e17_f64;
    let k1_integral = simpson_integrate(
        |zp| {
            let zp1 = 1.0 + zp;
            zp1 / (0.315 * zp1 * zp1 * zp1 + 0.685).sqrt()
        },
        0.0,
        Z_GRB090510,
        100,
    );
    let k1_sec = h0_inv_s * k1_integral;
    let lookback_gly = 7.34; // standard Planck18 lookback time at z = 0.903

    // Focus on the sharp prompt short-GRB emission spike: t in [0.45, 1.65] s
    let mut energies = Vec::with_capacity(420);
    let mut times = Vec::with_capacity(420);
    let mut max_e = 0.0_f64;
    let mut max_t = 0.0_f64;
    for &(dt, eg) in &all {
        if eg > max_e {
            max_e = eg;
            max_t = dt;
        }
        if (0.45..=1.65).contains(&dt) {
            // Optional synthetic LIV injection: 0.22 s/GeV * xi
            let t_obs = dt + xi * 0.22 * eg;
            energies.push(eg);
            times.push(t_obs);
        }
    }

    let (slope, se) = ols_slope(&energies, &times);
    let z_score = slope / se.max(1e-9);

    // 200 permutation shuffles of energies vs arrival times for exact non-parametric p-value
    let mut rng = Rng::from_seed(seed ^ 0x4645_524d_4930_3935);
    let mut shuffled_e = energies.clone();
    let n_perm = 200usize;
    let mut ge_count = 0usize;
    for _ in 0..n_perm {
        for i in (1..shuffled_e.len()).rev() {
            let j = (rng.next_u64() as usize) % (i + 1);
            shuffled_e.swap(i, j);
        }
        let (s_null, _) = ols_slope(&shuffled_e, &times);
        if s_null.abs() >= slope.abs() {
            ge_count += 1;
        }
    }
    let perm_p_value = (ge_count + 1) as f64 / (n_perm + 1) as f64;

    // 95% CL upper bound on |dt/dE| -> lower bound on E_QG,1 = K_1(z) / |dt/dE|_95
    let slope_95_upper = (slope.abs() + 1.96 * se).max(1e-4);
    let eqg1_lower_gev = k1_sec / slope_95_upper;
    let eqg1_planck_ratio = eqg1_lower_gev / E_PLANCK_GEV;

    // Marginal Gaussian Bayes factor (tau = 0.25 s/GeV typical linear-grid scale)
    let tau2 = 0.25_f64 * 0.25_f64;
    let s2 = se * se;
    let log_bf = (0.5 * (s2 / (s2 + tau2)).ln()
        + 0.5 * (slope * slope) * (tau2 / (s2 * (s2 + tau2))))
    .clamp(-8.0, 40.0);

    // Build 6 log-spaced energy bins (0.02 -> 4.0 GeV)
    let edges = [0.02, 0.05, 0.12, 0.30, 0.75, 1.80, 5.0];
    let mut energy_bins = Vec::new();
    for w in edges.windows(2) {
        let mut ts = Vec::new();
        let mut es = Vec::new();
        for (&eg, &t) in energies.iter().zip(times.iter()) {
            if eg >= w[0] && eg < w[1] {
                es.push(eg);
                ts.push(t);
            }
        }
        if !ts.is_empty() {
            let nf = ts.len() as f64;
            let me = es.iter().sum::<f64>() / nf;
            let mt = ts.iter().sum::<f64>() / nf;
            let var = if ts.len() > 1 {
                ts.iter().map(|v| (v - mt) * (v - mt)).sum::<f64>() / (nf * (nf - 1.0))
            } else {
                0.04
            };
            energy_bins.push((me, mt, var.sqrt()));
        }
    }

    let scatter_points: Vec<(f64, f64)> = times
        .iter()
        .zip(energies.iter())
        .map(|(&t, &e)| (t, e))
        .collect();

    let verdict = if xi.abs() > 0.05 && z_score.abs() >= 3.5 {
        format!(
            "INJECTED SPACETIME DISPERSION DETECTED ({:+.2}σ, slope={:+.3} s/GeV) — GeV photons visibly lag MeV photons!",
            z_score, slope
        )
    } else if z_score.abs() < 2.5 {
        format!(
            "CONSTANT SPEED OF LIGHT ACROSS 7.3 BILLION LY (slope={:+.3}±{:.3} s/GeV, Z={:+.2}σ, p={:.3}) — E_QG,1 > {:.2e} GeV!",
            slope, se, z_score, perm_p_value, eqg1_lower_gev
        )
    } else {
        format!(
            "INTRIGUING ENERGY-TIME TREND (slope={:+.3}±{:.3} s/GeV, Z={:+.2}σ, p={:.3}) — consistent with intrinsic GRB spectral evolution.",
            slope, se, z_score, perm_p_value
        )
    };

    FermiGrbReport {
        total_photons_catalog: total_catalog,
        prompt_photons_used: energies.len(),
        redshift_z: Z_GRB090510,
        lookback_gly,
        max_energy_gev: max_e,
        max_energy_time_s: max_t,
        injected_liv_xi: xi,
        slope_s_per_gev: slope,
        slope_err_s_per_gev: se,
        z_score,
        perm_p_value,
        eqg1_lower_bound_gev: eqg1_lower_gev,
        eqg1_planck_ratio,
        log_bayes_factor: log_bf,
        verdict,
        scatter_points,
        energy_bins,
    }
}

impl FermiGrbReport {
    pub fn to_json(&self) -> String {
        let mut s = String::with_capacity(8192);
        s.push('{');
        s.push_str(&format!("\"total_photons_catalog\":{},", self.total_photons_catalog));
        s.push_str(&format!("\"prompt_photons_used\":{},", self.prompt_photons_used));
        s.push_str(&format!("\"redshift_z\":{},", json_f64(self.redshift_z)));
        s.push_str(&format!("\"lookback_gly\":{},", json_f64(self.lookback_gly)));
        s.push_str(&format!("\"max_energy_gev\":{},", json_f64(self.max_energy_gev)));
        s.push_str(&format!("\"max_energy_time_s\":{},", json_f64(self.max_energy_time_s)));
        s.push_str(&format!("\"injected_liv_xi\":{},", json_f64(self.injected_liv_xi)));
        s.push_str(&format!("\"slope_s_per_gev\":{},", json_f64(self.slope_s_per_gev)));
        s.push_str(&format!("\"slope_err_s_per_gev\":{},", json_f64(self.slope_err_s_per_gev)));
        s.push_str(&format!("\"z_score\":{},", json_f64(self.z_score)));
        s.push_str(&format!("\"perm_p_value\":{},", json_f64(self.perm_p_value)));
        s.push_str(&format!("\"eqg1_lower_bound_gev\":{},", json_f64(self.eqg1_lower_bound_gev)));
        s.push_str(&format!("\"eqg1_planck_ratio\":{},", json_f64(self.eqg1_planck_ratio)));
        s.push_str(&format!("\"log_bayes_factor\":{},", json_f64(self.log_bayes_factor)));
        s.push_str(&format!("\"verdict\":{},", json_str(&self.verdict)));
        s.push_str("\"scatter_points\":[");
        for (i, (t, e)) in self.scatter_points.iter().enumerate() {
            if i > 0 { s.push(','); }
            s.push_str(&format!("[{},{}]", json_f64(*t), json_f64(*e)));
        }
        s.push_str("],\"energy_bins\":[");
        for (i, (me, mt, er)) in self.energy_bins.iter().enumerate() {
            if i > 0 { s.push(','); }
            s.push_str(&format!("[{},{},{}]", json_f64(*me), json_f64(*mt), json_f64(*er)));
        }
        s.push_str("]}");
        s
    }
}
