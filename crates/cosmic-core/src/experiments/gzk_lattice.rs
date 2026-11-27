//! Experiment 1: Beane–Davoudi–Savage UHECR Cubic Lattice Anisotropy Test.
//!
//! Reference: S. R. Beane, Z. Davoudi, M. J. Savage, "Constraints on the Universe as a Numerical
//! Simulation", Eur. Phys. J. A 50 (2014) 148 [arXiv:1210.1847].
//!
//! On a 3D cubic spacetime grid of spacing `a`, rotational symmetry SO(3) breaks to the cubic
//! octahedral group O_h. The leading anisotropy invariant on the celestial sphere is:
//!   K_4(n) = n_x^4 + n_y^4 + n_z^4  in [1/3, 1]
//! Under continuous isotropic spacetime (H_0):
//!   E[K_4] = 3/5 = 0.6,   Var(K_4) = 16/525 = 0.030476190476...
//! Under a cubic spacetime lattice (H_1) with GZK dispersion shift `lattice_coupling` eta = (a*E/(hbar*c))^2:
//!   Cosmic rays propagating above the GZK threshold (~50 EeV) experience direction-dependent
//!   photopion attenuation along lattice axes ([1,0,0], K_4=1) vs. body diagonals ([1,1,1]/sqrt(3), K_4=1/3).

use crate::math::{json_f64, json_f64_sci, normal_two_sided_p, Rng};

pub const K4_ISOTROPIC_MEAN: f64 = 0.6;
pub const K4_ISOTROPIC_VAR: f64 = 16.0 / 525.0;

/// Single simulated Ultra-High-Energy Cosmic Ray arrival event.
#[derive(Debug, Clone, Copy)]
pub struct CosmicRayEvent {
    pub ra_deg: f64,
    pub dec_deg: f64,
    pub energy_eev: f64,
    pub k4: f64,
}

#[derive(Debug, Clone)]
pub struct GzkLatticeResult {
    pub events_simulated: usize,
    pub lattice_coupling_eta: f64,
    pub implied_lattice_scale_m: f64,
    pub mean_k4: f64,
    pub expected_isotropic_k4: f64,
    pub z_score_c4: f64,
    pub p_value: f64,
    pub log_bayes_factor: f64,
    pub axis_fraction: f64,
    pub diagonal_fraction: f64,
    pub five_sigma_min_events: u64,
    pub sky_sample: Vec<CosmicRayEvent>,
}

/// Runs a full Monte Carlo GZK cosmic-ray sky simulation.
///
/// - `n_events`: number of detected UHECRs above 50 EeV (Pierre Auger Observatory ~ 2,600 events > 32 EeV).
/// - `lattice_coupling_eta`: dimensionless cubic-dispersion strength `eta >= 0.0`.
///   Use `0.0` for continuous SO(3) spacetime (H_0); e.g. `0.15..0.5` for observable lattice anisotropy.
pub fn run_gzk_lattice_test(
    n_events: usize,
    lattice_coupling_eta: f64,
    seed: u64,
) -> GzkLatticeResult {
    let n = n_events.max(64);
    let eta = lattice_coupling_eta.clamp(0.0, 2.5);
    let mut rng = Rng::from_seed(seed ^ 0x475a_4b5f_4c41_5454);

    // Reference GZK scale: hbar*c / (5e19 eV) ≈ 3.94e-27 m.
    let gzk_wavelength_m = 3.946e-27;
    let implied_lattice_scale_m = if eta > 0.0 {
        gzk_wavelength_m * eta.sqrt()
    } else {
        1.616255e-35 // Planck length lower floor when no cubic dispersion is active
    };

    // Rejection sampling for arrival directions weighted by cubic-lattice GZK survival factor:
    //   w(n) = exp(beta * (K_4(n) - 3/5)),  beta = 1.65 * eta
    // Axes (K_4 -> 1) have larger discrete dispersion shift -> modified photopion threshold.
    let beta = 1.65 * eta;
    let max_w = (beta * 0.4).exp();

    let mut sum_k4 = 0.0;
    let mut axis_hits = 0usize;
    let mut diag_hits = 0usize;
    let sample_cap = n.min(360);
    let sample_stride = (n / sample_cap).max(1);
    let mut sky_sample = Vec::with_capacity(sample_cap);

    let mut accepted = 0usize;
    while accepted < n {
        let v = rng.next_unit_vec3();
        let k4 = v[0].powi(4) + v[1].powi(4) + v[2].powi(4);
        if beta > 0.0 {
            let w = (beta * (k4 - K4_ISOTROPIC_MEAN)).exp();
            if rng.next_f64() * max_w > w {
                continue;
            }
        }
        sum_k4 += k4;
        if k4 > 0.72 {
            axis_hits += 1;
        } else if k4 < 0.48 {
            diag_hits += 1;
        }
        if accepted.is_multiple_of(sample_stride) && sky_sample.len() < sample_cap {
            // Power-law UHECR spectrum above 50 EeV: dN/dE ~ E^-4.2
            let u = rng.next_f64().max(1e-6);
            let energy_eev = (50.0 * u.powf(-1.0 / 3.2)).min(320.0);
            let ra_deg = v[1].atan2(v[0]).to_degrees().rem_euclid(360.0);
            let dec_deg = v[2].clamp(-1.0, 1.0).asin().to_degrees();
            sky_sample.push(CosmicRayEvent {
                ra_deg,
                dec_deg,
                energy_eev,
                k4,
            });
        }
        accepted += 1;
    }

    let mean_k4 = sum_k4 / (n as f64);
    let se = (K4_ISOTROPIC_VAR / (n as f64)).sqrt();
    let z_score_c4 = (mean_k4 - K4_ISOTROPIC_MEAN) / se;
    let p_value = normal_two_sided_p(z_score_c4);

    // Exact Gaussian Bayes factor comparing H_1 (cubic-lattice shift delta ~ N(0, tau^2))
    // vs H_0 (delta = 0, exact SO(3) isotropy), using Jeffreys-Zellner-Siow-style prior width tau = 0.05.
    let tau_sq = 0.05_f64.powi(2);
    let var_n = K4_ISOTROPIC_VAR / (n as f64);
    let diff = mean_k4 - K4_ISOTROPIC_MEAN;
    let log_bf = 0.5 * (var_n / (var_n + tau_sq)).ln()
        + 0.5 * (diff * diff) * (1.0 / var_n - 1.0 / (var_n + tau_sq));

    // Predicted shift under small-beta cumulant expansion: Delta(K_4) ≈ beta * Var(K_4).
    let expected_shift = (beta * K4_ISOTROPIC_VAR).max(1e-6);
    let five_sigma_min_events = ((25.0 * K4_ISOTROPIC_VAR) / (expected_shift * expected_shift))
        .min(1e15)
        .ceil() as u64;

    GzkLatticeResult {
        events_simulated: n,
        lattice_coupling_eta: eta,
        implied_lattice_scale_m,
        mean_k4,
        expected_isotropic_k4: K4_ISOTROPIC_MEAN,
        z_score_c4,
        p_value,
        log_bayes_factor: log_bf,
        axis_fraction: axis_hits as f64 / n as f64,
        diagonal_fraction: diag_hits as f64 / n as f64,
        five_sigma_min_events,
        sky_sample,
    }
}

impl GzkLatticeResult {
    pub fn to_json(&self) -> String {
        let sky: Vec<String> = self
            .sky_sample
            .iter()
            .map(|e| {
                format!(
                    "[{},{},{},{}]",
                    json_f64(e.ra_deg),
                    json_f64(e.dec_deg),
                    json_f64(e.energy_eev),
                    json_f64(e.k4)
                )
            })
            .collect();
        format!(
            "{{\"events_simulated\":{},\"lattice_coupling_eta\":{},\"implied_lattice_scale_m\":{},\"mean_k4\":{},\"expected_isotropic_k4\":{},\"z_score_c4\":{},\"p_value\":{},\"log_bayes_factor\":{},\"axis_fraction\":{},\"diagonal_fraction\":{},\"five_sigma_min_events\":{},\"sky_sample\":[{}]}}",
            self.events_simulated,
            json_f64(self.lattice_coupling_eta),
            json_f64_sci(self.implied_lattice_scale_m),
            json_f64(self.mean_k4),
            json_f64(self.expected_isotropic_k4),
            json_f64(self.z_score_c4),
            json_f64_sci(self.p_value),
            json_f64(self.log_bayes_factor),
            json_f64(self.axis_fraction),
            json_f64(self.diagonal_fraction),
            self.five_sigma_min_events,
            sky.join(",")
        )
    }
}
