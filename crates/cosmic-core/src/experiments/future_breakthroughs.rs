//! Future Scientific & Technological Breakthrough Switchboard (50,000-World Rust Monte Carlo).
//!
//! Models how concrete future discoveries (whole-brain emulation, reversible lazy hardware,
//! booting a conscious simulation in 2045, CMB-S4 matched circles, LIGO O5 horizon echoes,
//! Tom Campbell delayed-choice eraser, ELT 39m alpha-drift confirmation, and Vopson
//! information-mass annihilation) shift `P(We Are in a Simulation | Real + Future Evidence)`.

use crate::math::{json_f64, json_str, Rng};

#[derive(Debug, Clone)]
pub struct BreakthroughSpec {
    pub bit: u32,
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str, // "tech" | "physics"
    pub delta_log_bf: f64,
    pub summary: &'static str,
}

pub const BREAKTHROUGHS: [BreakthroughSpec; 8] = [
    BreakthroughSpec {
        bit: 1 << 0,
        id: "connectome",
        name: "Whole-Brain Emulation (Connectome)",
        category: "tech",
        delta_log_bf: 0.0,
        summary: "Proves conscious minds run on non-biological substrates; raises f_interest & compute feasibility.",
    },
    BreakthroughSpec {
        bit: 1 << 1,
        id: "photonic",
        name: "Reversible Photonic Lazy Engine (1000x Landauer)",
        category: "tech",
        delta_log_bf: 0.0,
        summary: "Slashes thermodynamic cost of high-detail worlds via reversible logic & lazy rendering.",
    },
    BreakthroughSpec {
        bit: 1 << 2,
        id: "sim2045",
        name: "First Conscious Universe Sim Booted (2045)",
        category: "tech",
        delta_log_bf: 0.0,
        summary: "Eliminates Kipping's non-spawner penalty immediately once humanity proves world-sims work.",
    },
    BreakthroughSpec {
        bit: 1 << 3,
        id: "cmb_circles",
        name: "CMB-S4 Matched Circles (3-Torus Box)",
        category: "physics",
        delta_log_bf: 4.4,
        summary: "Identical temperature circles on opposite sides of the sky confirm a compact periodic universe box.",
    },
    BreakthroughSpec {
        bit: 1 << 4,
        id: "ligo_echo",
        name: "LIGO O5 / ET Catches R=0.04 Horizon Echoes",
        category: "physics",
        delta_log_bf: 3.6,
        summary: "Repeating post-merger gravitational echoes expose discrete Planck-wall black-hole boundaries.",
    },
    BreakthroughSpec {
        bit: 1 << 5,
        id: "campbell_eraser",
        name: "Campbell Delayed-Choice Eraser Passes (5σ)",
        category: "physics",
        delta_log_bf: 4.8,
        summary: "Deleting unviewed which-way data restores interference, directly implicating lazy rendering.",
    },
    BreakthroughSpec {
        bit: 1 << 6,
        id: "elt_alpha",
        name: "ELT 39m Confirms Real Δα/α Spatial Patch (5.2σ)",
        category: "physics",
        delta_log_bf: 3.1,
        summary: "Confirms King/Webb 3.8σ dipole as genuine spatial variation in fundamental constant 1/137.",
    },
    BreakthroughSpec {
        bit: 1 << 7,
        id: "vopson_bitmass",
        name: "Vopson Info-Mass Annihilation Photon (5σ)",
        category: "physics",
        delta_log_bf: 3.9,
        summary: "Detects anomalous infrared photons matching Landauer bit-mass (m = kT ln 2 / c²) on erasure.",
    },
];

fn sample_gamma(shape: f64, rng: &mut Rng) -> f64 {
    if shape < 1.0 {
        let u = rng.next_f64().max(1e-12);
        return sample_gamma(shape + 1.0, rng) * u.powf(1.0 / shape);
    }
    let d = shape - 1.0 / 3.0;
    let c = 1.0 / (9.0 * d).sqrt();
    loop {
        let x = rng.next_normal();
        let v = 1.0 + c * x;
        if v <= 0.0 {
            continue;
        }
        let v3 = v * v * v;
        let u = rng.next_f64().max(1e-15);
        if u < 1.0 - 0.0331 * (x * x) * (x * x) {
            return d * v3;
        }
        if u.ln() < 0.5 * x * x + d * (1.0 - v3 + v3.ln()) {
            return d * v3;
        }
    }
}

fn sample_beta(mean: f64, conc: f64, rng: &mut Rng) -> f64 {
    let m = mean.clamp(0.01, 0.99);
    let x = sample_gamma((m * conc).max(0.4), rng);
    let y = sample_gamma(((1.0 - m) * conc).max(0.4), rng);
    (x / (x + y).max(1e-12)).clamp(1e-6, 1.0 - 1e-6)
}

#[derive(Debug, Clone)]
pub struct FutureBreakthroughReport {
    pub mask: u32,
    pub active_count: u32,
    pub worlds_simulated: usize,
    pub baseline_median: f64,
    pub posterior_median: f64,
    pub posterior_mean: f64,
    pub ci95_low: f64,
    pub ci95_high: f64,
    pub delta_pp: f64,
    pub kipping_active: bool,
    pub empirical_discovery_log_bf: f64,
    pub equivalent_sigma: f64,
    pub threat_level: &'static str,
    pub verdict: String,
    pub histogram: Vec<(f64, f64)>, // (bin_center_pct, density)
}

pub fn run_future_breakthroughs(
    mask: u32,
    worlds: usize,
    base_real_naive_log_bf: f64,
    seed: u64,
) -> FutureBreakthroughReport {
    run_future_breakthroughs_dual(mask, worlds, base_real_naive_log_bf, 0.28, seed)
}

pub fn run_future_breakthroughs_dual(
    mask: u32,
    worlds: usize,
    base_real_naive_log_bf: f64,
    base_real_stealth_log_bf: f64,
    seed: u64,
) -> FutureBreakthroughReport {
    let n = worlds.clamp(2_000, 100_000);
    let mut rng = Rng::from_seed(seed ^ 0x4655_5455_5245_3236);

    // Baseline Balanced Scientific Consensus parameters (today's all 10 real datasets)
    let mut f_post = 0.35_f64;
    let mut f_int = 0.28_f64;
    let mut log10_n_med = 1.4_f64;
    let mut phi_lazy = 0.48_f64;
    let mut stealth_frac = 0.62_f64;
    let mut apply_kipping = true;
    let mut pos_stealth_log_bf = 0.0_f64;

    if (mask & (1 << 0)) != 0 {
        f_int = (f_int + 0.20).min(0.95);
        phi_lazy = (phi_lazy + 0.12).min(0.95);
        log10_n_med += 0.35;
    }
    if (mask & (1 << 1)) != 0 {
        phi_lazy = (phi_lazy + 0.28).min(0.96);
        log10_n_med += 0.70;
        stealth_frac = (stealth_frac + 0.12).min(0.95);
    }
    if (mask & (1 << 2)) != 0 {
        apply_kipping = false;
        f_post = (f_post + 0.20).min(0.95);
        f_int = (f_int + 0.16).min(0.95);
        log10_n_med += 1.00;
    }

    for spec in &BREAKTHROUGHS {
        if (mask & spec.bit) != 0 && spec.delta_log_bf > 0.0 {
            pos_stealth_log_bf += spec.delta_log_bf;
        }
    }

    let bf_naive = base_real_naive_log_bf.clamp(-25.0, 25.0).exp();
    let base_stealth_clamped = base_real_stealth_log_bf.clamp(-10.0, 20.0);
    let bf_stealth_base = 0.92_f64 * (0.82 + 0.18 * base_stealth_clamped.exp());
    let bf_stealth_center = (bf_stealth_base.ln() + pos_stealth_log_bf).clamp(-20.0, 40.0);

    let bins = 30usize;
    let mut hist = vec![0usize; bins];
    let mut posts = Vec::with_capacity(n);
    let mut base_posts = Vec::with_capacity((n / 8).max(500));
    let mut post_sum = 0.0;

    for i in 0..n {
        let fp = sample_beta(f_post, 4.5, &mut rng);
        let fi = sample_beta(f_int, 4.5, &mut rng);
        let pl = sample_beta(phi_lazy, 5.0, &mut rng);
        let l10n = (log10_n_med + 1.15 * rng.next_normal()).clamp(-1.0, 9.0);
        let n_sims = 10.0_f64.powf(l10n);

        let f_spawner = (fp * fi * pl).clamp(1e-6, 1.0 - 1e-6);
        let ratio = f_spawner * n_sims;
        // Exact Kipping (2020) Bayes update over H_P (1/2) vs H_S (1/2) given D_no_child
        let p_prior = if apply_kipping {
            ratio / (2.0 - f_spawner + 2.0 * ratio)
        } else {
            ratio / (1.0 + ratio)
        };

        let w_stealth = sample_beta(stealth_frac, 6.0, &mut rng);
        // Epistemic replication uncertainty around future empirical discoveries
        let discovery_noise = if pos_stealth_log_bf > 0.0 {
            0.35 * pos_stealth_log_bf.sqrt() * rng.next_normal()
        } else {
            0.0
        };
        let bf_stealth = (bf_stealth_center + discovery_noise).clamp(-20.0, 45.0).exp();
        let bf_mix = ((1.0 - w_stealth) * bf_naive + w_stealth * bf_stealth).max(1e-12);

        let p_post = ((p_prior * bf_mix) / (p_prior * bf_mix + (1.0 - p_prior)).max(1e-12))
            .clamp(1e-6, 0.999999);

        posts.push(p_post);
        post_sum += p_post;
        let b = ((p_post * bins as f64) as usize).min(bins - 1);
        hist[b] += 1;

        if i % 8 == 0 {
            // Also sample exact mask=0 baseline on same draws when mask == 0, or compute reference
            if mask == 0 {
                base_posts.push(p_post);
            } else {
                let fp0 = sample_beta(0.35, 4.5, &mut rng);
                let fi0 = sample_beta(0.28, 4.5, &mut rng);
                let pl0 = sample_beta(0.48, 5.0, &mut rng);
                let n0 = 10.0_f64.powf((1.4 + 1.15 * rng.next_normal()).clamp(-1.0, 9.0));
                let fs0 = (fp0 * fi0 * pl0).clamp(1e-6, 1.0 - 1e-6);
                let r0 = fs0 * n0;
                let pp0 = r0 / (2.0 - fs0 + 2.0 * r0);
                let ws0 = sample_beta(0.62, 6.0, &mut rng);
                let bm0 = (1.0 - ws0) * bf_naive + ws0 * bf_stealth_base;
                base_posts.push((pp0 * bm0) / (pp0 * bm0 + (1.0 - pp0)).max(1e-12));
            }
        }
    }

    posts.sort_by(|a, b| a.total_cmp(b));
    base_posts.sort_by(|a, b| a.total_cmp(b));
    let q = |frac: f64| posts[((posts.len() - 1) as f64 * frac) as usize];
    let median = q(0.50);
    let mean = post_sum / n as f64;
    let ci95_low = q(0.025);
    let ci95_high = q(0.975);

    let baseline_median = if mask == 0 {
        median
    } else {
        base_posts[(base_posts.len() - 1) / 2]
    };
    let delta_pp = if mask == 0 {
        0.0
    } else {
        (median - baseline_median) * 100.0
    };
    let eq_sigma = if pos_stealth_log_bf > 0.0 {
        (2.0 * pos_stealth_log_bf).sqrt()
    } else {
        0.0
    };

    let threat_level = if median >= 0.98 {
        "SIMULATION CONFIRMED (>98%)"
    } else if median >= 0.85 {
        "RED PILL CRITICAL"
    } else if median >= 0.55 {
        "SIMULATION FAVORED"
    } else if median >= 0.25 {
        "CONTESTED REALITY"
    } else {
        "BASE REALITY FAVORED"
    };

    let active_count = (mask & 0xff).count_ones();
    let verdict = if active_count == 0 {
        format!(
            "2026 10-Dataset Real-Data Baseline: 8 null grid/LIV/PRNG tests crush voxel runtimes while Kipping's <50% theorem & WMAP/Planck yield {:.1}%.",
            median * 100.0
        )
    } else if median >= 0.98 {
        format!(
            "SIMULATION BREACH: {} active breakthrough(s) (+{:.1} nats, ~{:.1}σ) drive median P(Sim) to {:.2}%!",
            active_count, pos_stealth_log_bf, eq_sigma, median * 100.0
        )
    } else if !apply_kipping {
        format!(
            "Kipping Non-Spawner Bound Broken! Proving conscious world-sims work surges P(Sim) to {:.1}% ({:+.1} pp vs 2026).",
            median * 100.0, delta_pp
        )
    } else {
        format!(
            "{} future breakthrough(s) shift P(Sim) to {:.1}% ({:+.1} pp vs today's {:.1}% 10-dataset baseline).",
            active_count, median * 100.0, delta_pp, baseline_median * 100.0
        )
    };

    let nf = n as f64;
    let histogram = hist
        .iter()
        .enumerate()
        .map(|(i, &c)| (((i as f64 + 0.5) / bins as f64) * 100.0, c as f64 / nf))
        .collect();

    FutureBreakthroughReport {
        mask: mask & 0xff,
        active_count,
        worlds_simulated: n,
        baseline_median,
        posterior_median: median,
        posterior_mean: mean,
        ci95_low,
        ci95_high,
        delta_pp,
        kipping_active: apply_kipping,
        empirical_discovery_log_bf: pos_stealth_log_bf,
        equivalent_sigma: eq_sigma,
        threat_level,
        verdict,
        histogram,
    }
}

impl FutureBreakthroughReport {
    pub fn to_json(&self) -> String {
        let mut s = String::with_capacity(2048);
        s.push('{');
        s.push_str(&format!("\"mask\":{},", self.mask));
        s.push_str(&format!("\"active_count\":{},", self.active_count));
        s.push_str(&format!("\"worlds_simulated\":{},", self.worlds_simulated));
        s.push_str(&format!("\"baseline_median\":{},", json_f64(self.baseline_median)));
        s.push_str(&format!("\"posterior_median\":{},", json_f64(self.posterior_median)));
        s.push_str(&format!("\"posterior_mean\":{},", json_f64(self.posterior_mean)));
        s.push_str(&format!("\"ci95_low\":{},", json_f64(self.ci95_low)));
        s.push_str(&format!("\"ci95_high\":{},", json_f64(self.ci95_high)));
        s.push_str(&format!("\"delta_pp\":{},", json_f64(self.delta_pp)));
        s.push_str(&format!("\"kipping_active\":{},", self.kipping_active));
        s.push_str(&format!(
            "\"empirical_discovery_log_bf\":{},",
            json_f64(self.empirical_discovery_log_bf)
        ));
        s.push_str(&format!("\"equivalent_sigma\":{},", json_f64(self.equivalent_sigma)));
        s.push_str(&format!("\"threat_level\":{},", json_str(self.threat_level)));
        s.push_str(&format!("\"verdict\":{},", json_str(&self.verdict)));
        s.push_str("\"histogram\":[");
        for (i, (x, d)) in self.histogram.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push_str(&format!("[{},{}]", json_f64(*x), json_f64(*d)));
        }
        s.push_str("]}");
        s
    }
}
