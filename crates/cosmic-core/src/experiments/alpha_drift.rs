//! Real Open-Data Module 5: Fine-Structure Constant (Delta_alpha / alpha) Cosmic Drift & Dipole Test.
//!
//! Data provenance:
//!   J. A. King, J. K. Webb, M. T. Murphy, V. V. Flambaum, R. F. Carswell, M. B. Bainbridge,
//!   M. R. Wilczynska, F. E. Koch (2012), "Spatial variation in the fine-structure constant —
//!   new results from VLT/UVES", MNRAS 422, 3370–3414 [VizieR DOI: 10.26093/cds/vizier.74223370].
//!   295 real Keck (Hawaii, North) + VLT (Chile, South) quasar absorption systems spanning z = 0.22..4.18.
//!
//! Physics tested:
//!   Tests whether the electromagnetic coupling constant alpha ≈ 1/137.035999 drifted across 12 Gyr
//!   of cosmic time (a "runtime parameter patch" or floating-point drift) or exhibits a spatial
//!   dipole across the sky via exact Weighted Least Squares (WLS) normal equations.

use crate::math::{
    chi2_dof3_equiv_sigma, chi2_dof3_upper_p, json_f64, json_f64_sci, json_str, normal_two_sided_p,
};

pub const EMBEDDED_ALPHA_2012_CSV: &str = include_str!("../../data/king_webb_2012_alpha.csv");

#[derive(Debug, Clone)]
pub struct AlphaAbsorber {
    pub is_keck: bool,
    pub z_abs: f64,
    pub da_1e5: f64,
    pub err_1e5: f64,
    pub outlier: bool,
    pub ra_deg: f64,
    pub dec_deg: f64,
    pub unit: [f64; 3],
}

#[derive(Debug, Clone)]
pub struct AlphaDriftResult {
    pub dataset_name: String,
    pub doi: String,
    pub total_absorbers: usize,
    pub keck_count: usize,
    pub vlt_count: usize,
    pub weighted_mean_1e5: f64,
    pub weighted_mean_err_1e5: f64,
    pub keck_mean_1e5: f64,
    pub vlt_mean_1e5: f64,
    pub drift_slope_per_z_1e5: f64,
    pub drift_slope_err_1e5: f64,
    pub drift_z_score: f64,
    pub drift_p_value: f64,
    pub dipole_amp_1e5: f64,
    pub dipole_pole_ra_deg: f64,
    pub dipole_pole_dec_deg: f64,
    pub dipole_delta_chi2: f64,
    pub dipole_p_value: f64,
    pub dipole_sigma: f64,
    pub log_bayes_factor_drift: f64,
    pub verdict: String,
    /// `[z_abs, da_1e5, err_1e5, is_keck (1=Keck, 0=VLT), cos_theta_dipole]`
    pub points: Vec<(f64, f64, f64, u8, f64)>,
}

fn parse_alpha_csv(exclude_outliers: bool) -> Vec<AlphaAbsorber> {
    let mut out = Vec::with_capacity(300);
    for line in EMBEDDED_ALPHA_2012_CSV.lines() {
        let s = line.trim();
        if s.is_empty() || s.starts_with('#') || s.starts_with("qso") {
            continue;
        }
        let p: Vec<&str> = s.split(',').collect();
        if p.len() >= 8 {
            if let (Ok(z), Ok(da), Ok(err), Ok(o), Ok(ra), Ok(dec)) = (
                p[2].parse::<f64>(),
                p[3].parse::<f64>(),
                p[4].parse::<f64>(),
                p[5].parse::<u8>(),
                p[6].parse::<f64>(),
                p[7].parse::<f64>(),
            ) {
                let outlier = o != 0;
                if exclude_outliers && outlier {
                    continue;
                }
                let rar = ra.to_radians();
                let decr = dec.to_radians();
                let cd = decr.cos();
                out.push(AlphaAbsorber {
                    is_keck: p[1].to_ascii_lowercase().starts_with("keck"),
                    z_abs: z,
                    da_1e5: da,
                    err_1e5: err.max(0.05),
                    outlier,
                    ra_deg: ra,
                    dec_deg: dec,
                    unit: [cd * rar.cos(), cd * rar.sin(), decr.sin()],
                });
            }
        }
    }
    out
}

/// Solves a 4x4 linear system `A x = b` via Gaussian elimination with partial pivoting.
fn solve_4x4(mut a: [[f64; 4]; 4], mut b: [f64; 4]) -> [f64; 4] {
    for col in 0..4 {
        let mut piv = col;
        for r in (col + 1)..4 {
            if a[r][col].abs() > a[piv][col].abs() {
                piv = r;
            }
        }
        a.swap(col, piv);
        b.swap(col, piv);
        let diag = a[col][col];
        if diag.abs() < 1e-15 {
            continue;
        }
        for r in (col + 1)..4 {
            let f = a[r][col] / diag;
            let pivot_row = a[col];
            for (dst, &src) in a[r].iter_mut().zip(pivot_row.iter()).skip(col) {
                *dst -= f * src;
            }
            b[r] -= f * b[col];
        }
    }
    let mut x = [0.0_f64; 4];
    for i in (0..4).rev() {
        let mut s = b[i];
        for j in (i + 1)..4 {
            s -= a[i][j] * x[j];
        }
        x[i] = if a[i][i].abs() > 1e-15 { s / a[i][i] } else { 0.0 };
    }
    x
}

/// Runs the real Keck + VLT fine-structure constant drift & 3D dipole test.
///
/// - `include_intrinsic_scatter`: when `true`, adds King et al. (2012) systematic/random scatter
///   `sigma_rand = 0.905e-5` (VLT) and `1.743e-5` (Keck) in quadrature so `chi^2/dof ≈ 1.0`.
/// - `exclude_outliers`: excludes the 2 paper-flagged outliers (canonical 293-absorber sample).
pub fn run_alpha_drift_test(
    include_intrinsic_scatter: bool,
    exclude_outliers: bool,
) -> AlphaDriftResult {
    let rows = parse_alpha_csv(exclude_outliers);
    let n = rows.len();

    let weight_of = |r: &AlphaAbsorber| -> f64 {
        let s_rand = if include_intrinsic_scatter {
            if r.is_keck { 1.743 } else { 0.905 }
        } else {
            0.0
        };
        let var = r.err_1e5 * r.err_1e5 + s_rand * s_rand;
        1.0 / var.max(1e-6)
    };

    let mut sw = 0.0;
    let mut swy = 0.0;
    let mut swz = 0.0;
    let mut swz2 = 0.0;
    let mut swzy = 0.0;
    let mut sw_k = 0.0;
    let mut swy_k = 0.0;
    let mut sw_v = 0.0;
    let mut swy_v = 0.0;
    let mut keck_count = 0usize;
    let mut vlt_count = 0usize;

    let mut normal_a = [[0.0_f64; 4]; 4];
    let mut normal_b = [0.0_f64; 4];

    for r in &rows {
        let w = weight_of(r);
        sw += w;
        swy += w * r.da_1e5;
        swz += w * r.z_abs;
        swz2 += w * r.z_abs * r.z_abs;
        swzy += w * r.z_abs * r.da_1e5;

        if r.is_keck {
            keck_count += 1;
            sw_k += w;
            swy_k += w * r.da_1e5;
        } else {
            vlt_count += 1;
            sw_v += w;
            swy_v += w * r.da_1e5;
        }

        // Design vector for 3D dipole + monopole: [1, nx, ny, nz]
        let x = [1.0, r.unit[0], r.unit[1], r.unit[2]];
        for i in 0..4 {
            normal_b[i] += w * x[i] * r.da_1e5;
            for j in 0..4 {
                normal_a[i][j] += w * x[i] * x[j];
            }
        }
    }

    let weighted_mean_1e5 = swy / sw.max(1e-9);
    let weighted_mean_err_1e5 = (1.0 / sw.max(1e-9)).sqrt();
    let keck_mean_1e5 = swy_k / sw_k.max(1e-9);
    let vlt_mean_1e5 = swy_v / sw_v.max(1e-9);

    // Weighted Linear Regression da/a(z) = slope * z + intercept
    let det = (sw * swz2 - swz * swz).max(1e-12);
    let drift_slope_per_z_1e5 = (sw * swzy - swz * swy) / det;
    let drift_slope_err_1e5 = (sw / det).sqrt();
    let drift_z_score = drift_slope_per_z_1e5 / drift_slope_err_1e5.max(1e-9);
    let drift_p_value = normal_two_sided_p(drift_z_score);

    // Exact 3D Spatial Dipole WLS Solution
    let beta = solve_4x4(normal_a, normal_b);
    let (m0, dx, dy, dz) = (beta[0], beta[1], beta[2], beta[3]);
    let dipole_amp_1e5 = (dx * dx + dy * dy + dz * dz).sqrt();
    let pole = if dipole_amp_1e5 > 1e-12 {
        [dx / dipole_amp_1e5, dy / dipole_amp_1e5, dz / dipole_amp_1e5]
    } else {
        [1.0, 0.0, 0.0]
    };
    let dipole_pole_ra_deg = pole[1].atan2(pole[0]).to_degrees().rem_euclid(360.0);
    let dipole_pole_dec_deg = pole[2].clamp(-1.0, 1.0).asin().to_degrees();

    let mut chi2_null = 0.0;
    let mut chi2_dip = 0.0;
    for r in &rows {
        let w = weight_of(r);
        chi2_null += w * (r.da_1e5 - weighted_mean_1e5).powi(2);
        let pred = m0 + dx * r.unit[0] + dy * r.unit[1] + dz * r.unit[2];
        chi2_dip += w * (r.da_1e5 - pred).powi(2);
    }
    let dipole_delta_chi2 = (chi2_null - chi2_dip).max(0.0);
    // Exact Wilks' theorem 3-DOF chi^2_3 survival probability & Gaussian-equivalent sigma for (dx, dy, dz):
    let dipole_p_value = chi2_dof3_upper_p(dipole_delta_chi2);
    let dipole_sigma = chi2_dof3_equiv_sigma(dipole_delta_chi2);
    let log_bf_drift = {
        let tau_sq = 0.5_f64.powi(2);
        let var_s = drift_slope_err_1e5 * drift_slope_err_1e5;
        0.5 * (var_s / (var_s + tau_sq)).ln()
            + 0.5 * drift_slope_per_z_1e5 * drift_slope_per_z_1e5 * (1.0 / var_s - 1.0 / (var_s + tau_sq))
    };

    let verdict = if drift_z_score.abs() >= 4.0 {
        "COSMIC-TIME DRIFT DETECTED (>4σ redshift trend in alpha!)"
    } else if dipole_delta_chi2 >= 16.0 {
        "NO GLOBAL TIME DRIFT — FAMOUS KECK/VLT HEMISPHERE DIPOLE SEEN (Debated: North/South spectrograph wavelength calibration vs. spatial dipole)"
    } else {
        "FINE-STRUCTURE CONSTANT STABLE OVER 12 GYR (Consistent with immutable physics constant alpha = 1/137.036)"
    };

    let points: Vec<(f64, f64, f64, u8, f64)> = rows
        .iter()
        .map(|r| {
            let cos_th = r.unit[0] * pole[0] + r.unit[1] * pole[1] + r.unit[2] * pole[2];
            (r.z_abs, r.da_1e5, r.err_1e5, u8::from(r.is_keck), cos_th)
        })
        .collect();

    AlphaDriftResult {
        dataset_name: "King, Webb, Murphy et al. (2012) Real Keck + VLT Quasar Absorbers".to_string(),
        doi: "10.26093/cds/vizier.74223370".to_string(),
        total_absorbers: n,
        keck_count,
        vlt_count,
        weighted_mean_1e5,
        weighted_mean_err_1e5,
        keck_mean_1e5,
        vlt_mean_1e5,
        drift_slope_per_z_1e5,
        drift_slope_err_1e5,
        drift_z_score,
        drift_p_value,
        dipole_amp_1e5,
        dipole_pole_ra_deg,
        dipole_pole_dec_deg,
        dipole_delta_chi2,
        dipole_p_value,
        dipole_sigma,
        log_bayes_factor_drift: log_bf_drift,
        verdict: verdict.to_string(),
        points,
    }
}

impl AlphaDriftResult {
    pub fn to_json(&self) -> String {
        let pts: Vec<String> = self
            .points
            .iter()
            .map(|(z, da, e, k, c)| {
                format!(
                    "[{},{},{},{},{}]",
                    json_f64(*z),
                    json_f64(*da),
                    json_f64(*e),
                    k,
                    json_f64(*c)
                )
            })
            .collect();
        format!(
            "{{\"dataset_name\":{},\"doi\":{},\"total_absorbers\":{},\"keck_count\":{},\"vlt_count\":{},\"weighted_mean_1e5\":{},\"weighted_mean_err_1e5\":{},\"keck_mean_1e5\":{},\"vlt_mean_1e5\":{},\"drift_slope_per_z_1e5\":{},\"drift_slope_err_1e5\":{},\"drift_z_score\":{},\"drift_p_value\":{},\"dipole_amp_1e5\":{},\"dipole_pole_ra_deg\":{},\"dipole_pole_dec_deg\":{},\"dipole_delta_chi2\":{},\"dipole_p_value\":{},\"dipole_sigma\":{},\"log_bayes_factor_drift\":{},\"verdict\":{},\"points\":[{}]}}",
            json_str(&self.dataset_name),
            json_str(&self.doi),
            self.total_absorbers,
            self.keck_count,
            self.vlt_count,
            json_f64(self.weighted_mean_1e5),
            json_f64(self.weighted_mean_err_1e5),
            json_f64(self.keck_mean_1e5),
            json_f64(self.vlt_mean_1e5),
            json_f64(self.drift_slope_per_z_1e5),
            json_f64(self.drift_slope_err_1e5),
            json_f64(self.drift_z_score),
            json_f64_sci(self.drift_p_value),
            json_f64(self.dipole_amp_1e5),
            json_f64(self.dipole_pole_ra_deg),
            json_f64(self.dipole_pole_dec_deg),
            json_f64(self.dipole_delta_chi2),
            json_f64_sci(self.dipole_p_value),
            json_f64(self.dipole_sigma),
            json_f64(self.log_bayes_factor_drift),
            json_str(&self.verdict),
            pts.join(","),
        )
    }
}
