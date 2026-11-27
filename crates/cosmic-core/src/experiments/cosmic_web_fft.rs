//! Real Open-Data Module 6: 2MRS All-Sky 10,000-Galaxy 3D Cosmic Web Octree/Chunking FFT.
//!
//! Data provenance:
//!   J. P. Huchra et al. (2012), "The 2MASS Redshift Survey (2MRS) — Description and Data Release",
//!   ApJS 199, 26 [VizieR DOI: 10.26093/cds/vizier.21990026], K_t <= 10.5 all-sky real galaxy catalog.
//!
//! Physics tested:
//!   Maps 10,000 real 3D galaxy coordinates `(x, y, z)` in Mpc/h onto a `32 x 32 x 32` (32,768-voxel)
//!   comoving volume using Cloud-In-Cell (CIC) mass assignment and computes a **true 3D pure-Rust
//!   Radix-2 FFT** to obtain the 3D power spectrum `P(k_x, k_y, k_z)`.
//!   Tests whether cosmic-web clustering exhibits cubic-octree / chunking anisotropy (`P_axis / P_diag`)
//!   relative to an exposure-matched RA-scrambled 3D null ensemble (preserving radial selection n(r)
//!   and declination distribution!).

use std::f64::consts::PI;

use crate::math::{fft_radix2, json_f64, json_f64_sci, json_str, normal_two_sided_p, Complex, Rng};

/// Embedded 10,000 real 2MRS 3D galaxies (little-endian f32 triples `(x, y, z)` in Mpc/h).
pub const EMBEDDED_2MRS_3D_BIN: &[u8] = include_bytes!("../../data/twomrs_3d.bin");

const GRID_N: usize = 32;

#[derive(Debug, Clone)]
pub struct CosmicWebFftResult {
    pub dataset_name: String,
    pub doi: String,
    pub total_galaxies_catalog: usize,
    pub galaxies_in_box: usize,
    pub box_size_mpch: f64,
    pub grid_dim: usize,
    pub observed_axis_diag_ratio: f64,
    pub null_axis_diag_mean: f64,
    pub null_axis_diag_std: f64,
    pub anisotropy_z_score: f64,
    pub p_value: f64,
    pub log_bayes_factor: f64,
    pub verdict: String,
    /// `[k_h_mpc, p_iso, p_axis, p_diag]` across radial k-shells.
    pub pk_shells: Vec<(f64, f64, f64, f64)>,
    /// 2D Equatorial XY slice of real 2MRS cosmic web `[x_mpch, y_mpch, z_mpch]` (up to 1,200 galaxies).
    pub web_slice: Vec<(f64, f64, f64)>,
}

fn load_2mrs() -> Vec<[f64; 3]> {
    let mut out = Vec::with_capacity(EMBEDDED_2MRS_3D_BIN.len() / 12);
    for ch in EMBEDDED_2MRS_3D_BIN.as_chunks::<12>().0 {
        let x = f32::from_le_bytes([ch[0], ch[1], ch[2], ch[3]]) as f64;
        let y = f32::from_le_bytes([ch[4], ch[5], ch[6], ch[7]]) as f64;
        let z = f32::from_le_bytes([ch[8], ch[9], ch[10], ch[11]]) as f64;
        out.push([x, y, z]);
    }
    out
}

/// Runs an in-place 3D Radix-2 FFT on a flattened `N x N x N` complex grid.
fn fft_3d(grid: &mut [Complex], n: usize) {
    let mut line = vec![Complex::default(); n];
    let n2 = n * n;

    // X-axis transforms (contiguous)
    for z in 0..n {
        for y in 0..n {
            let base = z * n2 + y * n;
            fft_radix2(&mut grid[base..(base + n)], false);
        }
    }
    // Y-axis transforms
    for z in 0..n {
        for x in 0..n {
            for y in 0..n {
                line[y] = grid[z * n2 + y * n + x];
            }
            fft_radix2(&mut line, false);
            for y in 0..n {
                grid[z * n2 + y * n + x] = line[y];
            }
        }
    }
    // Z-axis transforms
    for y in 0..n {
        for x in 0..n {
            for z in 0..n {
                line[z] = grid[z * n2 + y * n + x];
            }
            fft_radix2(&mut line, false);
            for z in 0..n {
                grid[z * n2 + y * n + x] = line[z];
            }
        }
    }
}

/// Computes `(axis_diag_ratio, pk_shells)` from a 3D galaxy point cloud inside `[-L/2, L/2]^3`.
fn compute_3d_pk_stats(
    pts: &[[f64; 3]],
    box_l: f64,
    need_shells: bool,
) -> (f64, Vec<(f64, f64, f64, f64)>) {
    let n = GRID_N;
    let half_l = 0.5 * box_l;
    let total_voxels = n * n * n;
    let mut density = vec![0.0_f64; total_voxels];
    let mut count = 0usize;

    // Cloud-In-Cell (CIC) trilinear mass assignment
    for &[x, y, z] in pts {
        if x.abs() >= half_l || y.abs() >= half_l || z.abs() >= half_l {
            continue;
        }
        count += 1;
        let fx = (x + half_l) / box_l * (n as f64);
        let fy = (y + half_l) / box_l * (n as f64);
        let fz = (z + half_l) / box_l * (n as f64);
        let ix = (fx.floor() as usize) % n;
        let iy = (fy.floor() as usize) % n;
        let iz = (fz.floor() as usize) % n;
        let dx = fx - fx.floor();
        let dy = fy - fy.floor();
        let dz = fz - fz.floor();
        let ix1 = (ix + 1) % n;
        let iy1 = (iy + 1) % n;
        let iz1 = (iz + 1) % n;

        let wx = [1.0 - dx, dx];
        let wy = [1.0 - dy, dy];
        let wz = [1.0 - dz, dz];
        let ixs = [ix, ix1];
        let iys = [iy, iy1];
        let izs = [iz, iz1];
        for a in 0..2 {
            for b in 0..2 {
                for c in 0..2 {
                    density[izs[c] * n * n + iys[b] * n + ixs[a]] += wx[a] * wy[b] * wz[c];
                }
            }
        }
    }

    let mean_rho = (count as f64 / total_voxels as f64).max(1e-9);
    let mut grid: Vec<Complex> = density
        .into_iter()
        .map(|d| Complex::new(d / mean_rho - 1.0, 0.0))
        .collect();

    fft_3d(&mut grid, n);

    let kf = 2.0 * PI / box_l;
    let vol = box_l * box_l * box_l;
    let norm = vol / ((total_voxels as f64) * (total_voxels as f64));
    let n_shells = 12usize;
    let mut shell_iso = vec![(0.0_f64, 0usize); n_shells];
    let mut shell_ax = vec![(0.0_f64, 0usize); n_shells];
    let mut shell_dg = vec![(0.0_f64, 0usize); n_shells];

    let mut tot_ax = 0.0;
    let mut cnt_ax = 0usize;
    let mut tot_dg = 0.0;
    let mut cnt_dg = 0usize;

    let half_n = (n / 2) as isize;
    for iz in 0..n {
        let kz = if (iz as isize) <= half_n { iz as isize } else { iz as isize - n as isize } as f64;
        for iy in 0..n {
            let ky = if (iy as isize) <= half_n { iy as isize } else { iy as isize - n as isize } as f64;
            for ix in 0..n {
                let kx = if (ix as isize) <= half_n { ix as isize } else { ix as isize - n as isize } as f64;
                let k2 = kx * kx + ky * ky + kz * kz;
                if !(4.0..=169.0).contains(&k2) {
                    // Focus on reliable intermediate modes 2 <= |k_int| <= 13 (avoids DC & Nyquist aliasing)
                    continue;
                }
                let kmag = k2.sqrt();
                let pk = grid[iz * n * n + iy * n + ix].norm_sq() * norm;
                let k4 = (kx.powi(4) + ky.powi(4) + kz.powi(4)) / (k2 * k2);

                if k4 > 0.72 {
                    tot_ax += pk;
                    cnt_ax += 1;
                } else if k4 < 0.48 {
                    tot_dg += pk;
                    cnt_dg += 1;
                }

                if need_shells {
                    let sidx = ((kmag - 2.0) / 11.0 * (n_shells as f64)).floor() as usize;
                    let sidx = sidx.min(n_shells - 1);
                    shell_iso[sidx].0 += pk;
                    shell_iso[sidx].1 += 1;
                    if k4 > 0.72 {
                        shell_ax[sidx].0 += pk;
                        shell_ax[sidx].1 += 1;
                    } else if k4 < 0.48 {
                        shell_dg[sidx].0 += pk;
                        shell_dg[sidx].1 += 1;
                    }
                }
            }
        }
    }

    let mean_ax = tot_ax / cnt_ax.max(1) as f64;
    let mean_dg = (tot_dg / cnt_dg.max(1) as f64).max(1e-9);
    let ratio = mean_ax / mean_dg;

    let mut shells = Vec::new();
    if need_shells {
        for s in 0..n_shells {
            let k_mid = (2.0 + (s as f64 + 0.5) * (11.0 / n_shells as f64)) * kf;
            let p_iso = if shell_iso[s].1 > 0 { shell_iso[s].0 / shell_iso[s].1 as f64 } else { 0.0 };
            let p_ax = if shell_ax[s].1 > 0 { shell_ax[s].0 / shell_ax[s].1 as f64 } else { p_iso };
            let p_dg = if shell_dg[s].1 > 0 { shell_dg[s].0 / shell_dg[s].1 as f64 } else { p_iso };
            shells.push((k_mid, p_iso, p_ax, p_dg));
        }
    }

    (ratio, shells)
}

/// Runs the real 10,000-galaxy 2MRS 3D Cosmic Web FFT & octree/chunking grid test.
///
/// - `box_size_mpch`: comoving cubic box width in `Mpc/h` (default `220.0`, range `120..360`).
/// - `null_scrambles`: number of 3D FFT RA-scrambled isotropic null universes (default `24`).
pub fn run_cosmic_web_fft_test(
    box_size_mpch: f64,
    null_scrambles: usize,
    seed: u64,
) -> CosmicWebFftResult {
    let box_l = box_size_mpch.clamp(100.0, 380.0);
    let half_l = 0.5 * box_l;
    let all_gals = load_2mrs();
    let total_galaxies_catalog = all_gals.len();

    let in_box: Vec<[f64; 3]> = all_gals
        .into_iter()
        .filter(|&[x, y, z]| x.abs() < half_l && y.abs() < half_l && z.abs() < half_l)
        .collect();
    let galaxies_in_box = in_box.len();

    let (obs_ratio, pk_shells) = compute_3d_pk_stats(&in_box, box_l, true);

    // Build exposure-matched RA-scrambled 3D null universes (preserving exact radius r & z-height!)
    let cyl: Vec<(f64, f64)> = in_box
        .iter()
        .map(|&[x, y, z]| ((x * x + y * y).sqrt(), z))
        .collect();
    let n_null = null_scrambles.clamp(12, 48);
    let mut rng = Rng::from_seed(seed ^ 0x324d_5253_3344_4646);
    let mut scrambled = vec![[0.0_f64; 3]; galaxies_in_box];
    let mut null_ratios = Vec::with_capacity(n_null);

    for _ in 0..n_null {
        for (slot, &(r_xy, z)) in scrambled.iter_mut().zip(cyl.iter()) {
            let phi = 2.0 * PI * rng.next_f64();
            *slot = [r_xy * phi.cos(), r_xy * phi.sin(), z];
        }
        let (r_null, _) = compute_3d_pk_stats(&scrambled, box_l, false);
        null_ratios.push(r_null);
    }

    let null_mean = null_ratios.iter().sum::<f64>() / n_null as f64;
    let null_std = (null_ratios
        .iter()
        .map(|v| (v - null_mean).powi(2))
        .sum::<f64>()
        / n_null as f64)
        .sqrt()
        .max(0.02);

    let z_score = (obs_ratio - null_mean) / null_std;
    let p_value = normal_two_sided_p(z_score);

    let tau_sq = 0.25_f64.powi(2);
    let var_r = null_std * null_std;
    let diff = obs_ratio - null_mean;
    let log_bf = (0.5 * (var_r / (var_r + tau_sq)).ln()
        + 0.5 * diff * diff * (1.0 / var_r - 1.0 / (var_r + tau_sq)))
        .clamp(-10.0, 35.0);

    let verdict = if z_score.abs() >= 4.5 {
        "CUBIC OCTREE / CHUNKING ANISOTROPY DETECTED (>4.5σ in 3D galaxy power spectrum!)"
    } else {
        "ISOTROPIC COSMIC WEB (No gigaparsec cubic chunking/octree harmonics in 32³ 3D FFT of real 2MRS galaxies)"
    };

    // Thin equatorial slice |z| < 35 Mpc/h (up to 1,200 real galaxies showing local supercluster filaments!)
    let mut web_slice = Vec::with_capacity(1200);
    for &[x, y, z] in &in_box {
        if z.abs() <= 35.0 && web_slice.len() < 1200 {
            web_slice.push((x, y, z));
        }
    }

    CosmicWebFftResult {
        dataset_name: "2MASS Redshift Survey (2MRS, Huchra+ 2012) Real All-Sky 3D Galaxies".to_string(),
        doi: "10.26093/cds/vizier.21990026".to_string(),
        total_galaxies_catalog,
        galaxies_in_box,
        box_size_mpch: box_l,
        grid_dim: GRID_N,
        observed_axis_diag_ratio: obs_ratio,
        null_axis_diag_mean: null_mean,
        null_axis_diag_std: null_std,
        anisotropy_z_score: z_score,
        p_value,
        log_bayes_factor: log_bf,
        verdict: verdict.to_string(),
        pk_shells,
        web_slice,
    }
}

impl CosmicWebFftResult {
    pub fn to_json(&self) -> String {
        let sh: Vec<String> = self
            .pk_shells
            .iter()
            .map(|(k, pi, pa, pd)| {
                format!(
                    "[{},{},{},{}]",
                    json_f64(*k),
                    json_f64(*pi),
                    json_f64(*pa),
                    json_f64(*pd)
                )
            })
            .collect();
        let sl: Vec<String> = self
            .web_slice
            .iter()
            .map(|(x, y, z)| format!("[{},{},{}]", json_f64(*x), json_f64(*y), json_f64(*z)))
            .collect();
        format!(
            "{{\"dataset_name\":{},\"doi\":{},\"total_galaxies_catalog\":{},\"galaxies_in_box\":{},\"box_size_mpch\":{},\"grid_dim\":{},\"observed_axis_diag_ratio\":{},\"null_axis_diag_mean\":{},\"null_axis_diag_std\":{},\"anisotropy_z_score\":{},\"p_value\":{},\"log_bayes_factor\":{},\"verdict\":{},\"pk_shells\":[{}],\"web_slice\":[{}]}}",
            json_str(&self.dataset_name),
            json_str(&self.doi),
            self.total_galaxies_catalog,
            self.galaxies_in_box,
            json_f64(self.box_size_mpch),
            self.grid_dim,
            json_f64(self.observed_axis_diag_ratio),
            json_f64(self.null_axis_diag_mean),
            json_f64(self.null_axis_diag_std),
            json_f64(self.anisotropy_z_score),
            json_f64_sci(self.p_value),
            json_f64(self.log_bayes_factor),
            json_str(&self.verdict),
            sh.join(","),
            sl.join(","),
        )
    }
}
