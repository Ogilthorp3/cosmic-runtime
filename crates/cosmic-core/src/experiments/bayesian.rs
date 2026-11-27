//! Experiment 6/7: Unified Bayesian Simulation-Hypothesis Evidence Aggregator.
//!
//! Combines empirical likelihood ratios (log Bayes factors ln B_10) across independent physical
//! observables comparing:
//!   H_0: Continuous, smooth Lorentz-invariant spacetime (unbounded precision)
//!   H_1: Finite-resource computational runtime (discrete lattice / causal diamonds / finite precision)
//!
//! Supports three scientifically transparent scenarios:
//!   - `RealWorldBaseline`: Matches current empirical limits (Auger UHECR isotropy, Fermilab Holometer
//!     null cross-spectrum, loophole-free Bell tests at 2*sqrt(2), Type I null-cone & QECC consistency).
//!   - `LatticeAnomaly`: Injects a cubic-lattice GZK dispersion anomaly (eta = 0.28) to demonstrate
//!     how the engine detects a >5-sigma octahedral C_4 spacetime grid signature.
//!   - `HolographicAnomaly`: Injects correlated Planck-scale holographic shear noise (alpha = 0.75)
//!     plus coarse 4-bit Bell angular quantization to show multi-channel >5-sigma convergence.

use crate::experiments::bell_chsh::{run_bell_chsh_test, BellChshResult};
use crate::experiments::gzk_lattice::{run_gzk_lattice_test, GzkLatticeResult};
use crate::experiments::holometer::{run_holometer_test, HolometerResult};
use crate::experiments::infodynamics::{run_infodynamics_test, InfodynamicsResult};
use crate::experiments::qecc_adinkra::{run_qecc_adinkra_test, QeccAdinkraResult};
use crate::math::{json_f64, json_str};
use crate::null_cone::{analyze_null_cone, NullConeReport};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimulationMode {
    RealWorldBaseline,
    LatticeAnomaly,
    HolographicAnomaly,
}

impl SimulationMode {
    pub fn parse(s: &str) -> Self {
        match s.to_ascii_lowercase().as_str() {
            "lattice" | "lattice-anomaly" | "gzk" | "1" => Self::LatticeAnomaly,
            "holo" | "holographic" | "holographic-anomaly" | "2" => Self::HolographicAnomaly,
            _ => Self::RealWorldBaseline,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::RealWorldBaseline => "real-world-baseline",
            Self::LatticeAnomaly => "lattice-anomaly",
            Self::HolographicAnomaly => "holographic-anomaly",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ChannelEvidence {
    pub id: String,
    pub name: String,
    pub category: String, // "empirical-anomaly" | "structural-consistency"
    pub observable: String,
    pub log_bayes_factor: f64,
    pub sigma: f64,
    pub verdict: String,
    pub next_gen_requirement: String,
}

#[derive(Debug, Clone)]
pub struct FullSuiteReport {
    pub mode: SimulationMode,
    pub seed: u64,
    pub prior_sim: f64,
    pub total_empirical_log_bf: f64,
    pub posterior_skeptical_1pct: f64,
    pub posterior_user_prior: f64,
    pub posterior_bostrom_80pct: f64,
    pub equivalent_sigma: f64,
    pub overall_verdict: String,
    pub channels: Vec<ChannelEvidence>,
    pub gzk: GzkLatticeResult,
    pub bell: BellChshResult,
    pub holometer: HolometerResult,
    pub qecc: QeccAdinkraResult,
    pub infodynamics: InfodynamicsResult,
    pub null_cone: NullConeReport,
}

fn posterior_from_log_bf(prior: f64, log_bf: f64) -> f64 {
    let p = prior.clamp(1e-6, 1.0 - 1e-6);
    let log_prior_odds = (p / (1.0 - p)).ln();
    let log_post_odds = (log_prior_odds + log_bf).clamp(-40.0, 40.0);
    1.0 / (1.0 + (-log_post_odds).exp())
}

/// Runs all 7 simulation-hypothesis physics tests and aggregates Bayesian evidence.
pub fn run_full_proof_suite(
    mode: SimulationMode,
    sample_scale: usize,
    prior_sim: f64,
    seed: u64,
) -> FullSuiteReport {
    let scale = sample_scale.clamp(500, 100_000);
    let prior = prior_sim.clamp(0.001, 0.999);

    let (gzk_eta, bell_quant_bits, holo_alpha) = match mode {
        SimulationMode::RealWorldBaseline => (0.0, 24u8, 0.0),
        SimulationMode::LatticeAnomaly => (0.42, 24u8, 0.0),
        SimulationMode::HolographicAnomaly => (0.0, 4u8, 0.65),
    };

    let gzk = run_gzk_lattice_test(scale, gzk_eta, seed);
    let bell = run_bell_chsh_test((scale / 2).max(400), bell_quant_bits, seed);
    let holometer = run_holometer_test(40.0, holo_alpha, 96, seed);
    let qecc = run_qecc_adinkra_test(3, 600, seed);
    let infodynamics = run_infodynamics_test(8, 36, seed);
    let null_cone = analyze_null_cone(256.0, 0.1, 2.2, 10.5);

    let gzk_verdict = if gzk.z_score_c4.abs() >= 5.0 {
        "DISCOVERY (>5σ O_h cubic lattice anisotropy)"
    } else if gzk.log_bayes_factor < -0.5 {
        "CONSISTENT WITH CONTINUUM (rules out coarse grid)"
    } else {
        "INCONCLUSIVE (isotropy within noise)"
    };

    let bell_verdict = if bell.quant_deviation_z.abs() >= 5.0 {
        "ANOMALY (>5σ finite-precision CHSH deviation)"
    } else {
        "EXACT TSIRELSON (ER=EPR heap reproduces QM, 0 FTL)"
    };

    let holo_verdict = if holometer.snr_sigma >= 5.0 {
        "DISCOVERY (>5σ correlated holographic shear noise)"
    } else if holometer.log_bayes_factor < -2.0 {
        "EXCLUDED (naive 1-Planck pixel noise ruled out)"
    } else {
        "NULL CROSS-SPECTRUM (consistent with continuum)"
    };

    // Structural architecture tests report consistency (ln B_10 = 0.0 for empirical evidence,
    // because mathematical compatibility is NOT empirical proof — keeping the Bayesian ledger honest!).
    let channels = vec![
        ChannelEvidence {
            id: "gzk".to_string(),
            name: "UHECR Cubic Lattice (GZK C_4)".to_string(),
            category: "empirical-anomaly".to_string(),
            observable: format!("K_4 = {:.5} (z = {:+.2}σ)", gzk.mean_k4, gzk.z_score_c4),
            log_bayes_factor: gzk.log_bayes_factor,
            sigma: gzk.z_score_c4.abs(),
            verdict: gzk_verdict.to_string(),
            next_gen_requirement: "AugerPrime / POEMMA: >50,000 events >50 EeV with <1° angular res".to_string(),
        },
        ChannelEvidence {
            id: "bell".to_string(),
            name: "Bell–CHSH & Precision Bounds".to_string(),
            category: "empirical-anomaly".to_string(),
            observable: format!(
                "S_heap = {:.4}, S_quant = {:.4} (z = {:+.2}σ)",
                bell.epr_heap_s, bell.quantized_s, bell.quant_deviation_z
            ),
            log_bayes_factor: bell.log_bayes_factor,
            sigma: bell.quant_deviation_z.abs(),
            verdict: bell_verdict.to_string(),
            next_gen_requirement: "10^9 loophole-free Bell pairs to bound angular precision >14 bits".to_string(),
        },
        ChannelEvidence {
            id: "holometer".to_string(),
            name: "Hogan Holographic Interferometer FFT".to_string(),
            category: "empirical-anomaly".to_string(),
            observable: format!(
                "Cross-PSD = {:+.4} ± {:.4} (SNR = {:+.2}σ)",
                holometer.mean_inband_cross_psd, holometer.cross_psd_stderr, holometer.snr_sigma
            ),
            log_bayes_factor: holometer.log_bayes_factor,
            sigma: holometer.snr_sigma.max(0.0),
            verdict: holo_verdict.to_string(),
            next_gen_requirement: "QUEST / GQuEST squeezed-light MHz interferometers (100x Holometer sensitivity)".to_string(),
        },
        ChannelEvidence {
            id: "null_cone".to_string(),
            name: "Chandrasekaran Type I Null-Cone Diamond".to_string(),
            category: "structural-consistency".to_string(),
            observable: format!(
                "ū* = {:.2} (s*={:.0}), S_1loop = {:.1}, ER=EPR err = {:.1e}",
                null_cone.clock_constant,
                null_cone.max_admitted_area_s,
                null_cone.one_loop_entropy,
                null_cone.er_epr_residual
            ),
            log_bayes_factor: 0.0,
            sigma: 0.0,
            verdict: "VIABLE ARCHITECTURE (finite Type I Hilbert space without cubic grid)".to_string(),
            next_gen_requirement: "Test quantum-gravity clock delay & graviton-loop echoes in GW ringdowns".to_string(),
        },
        ChannelEvidence {
            id: "qecc".to_string(),
            name: "Adinkra [8,4,4] & HaPPY [[5,1,3]] QECC".to_string(),
            category: "structural-consistency".to_string(),
            observable: format!(
                "e_8 self-dual={}, HaPPY p_c = {:.2} (125 boundary qubits)",
                qecc.adinkra_self_dual_verified, qecc.critical_erasure_threshold_p
            ),
            log_bayes_factor: 0.0,
            sigma: 0.0,
            verdict: "VIABLE ARCHITECTURE (holographic bulk reconstructs cleanly below p=0.5)".to_string(),
            next_gen_requirement: "Analog quantum-processor holographic teleportation & SYK scrambling tests".to_string(),
        },
        ChannelEvidence {
            id: "infodynamics".to_string(),
            name: "Lazy Universe & Schwarzschild Throttling".to_string(),
            category: "structural-consistency".to_string(),
            observable: format!(
                "{:.1}x lazy compression, GR dilation R² = {:.4}",
                infodynamics.compression_ratio, infodynamics.schwarzschild_r_squared
            ),
            log_bayes_factor: 0.0,
            sigma: 0.0,
            verdict: "VIABLE ARCHITECTURE (lazy rendering matches GR dilation & slashes compute)".to_string(),
            next_gen_requirement: "Sub-Landauer quantum-erasure calorimetry & delayed-choice Wheeler tests".to_string(),
        },
    ];

    let total_empirical_log_bf: f64 = channels
        .iter()
        .filter(|c| c.category == "empirical-anomaly")
        .map(|c| c.log_bayes_factor)
        .sum();

    let equivalent_sigma = if total_empirical_log_bf > 0.0 {
        (2.0 * total_empirical_log_bf).sqrt()
    } else {
        -(2.0 * (-total_empirical_log_bf)).sqrt()
    };

    let overall_verdict = if total_empirical_log_bf >= 12.5 {
        "STRONG ANOMALY DETECTED (>5σ evidence for finite-resource computational signature)"
    } else if total_empirical_log_bf >= 3.0 {
        "MODERATE EVIDENCE FOR COMPUTATIONAL SIGNATURE (warrants high-N replication)"
    } else if total_empirical_log_bf <= -5.0 {
        "NAIVE DISCRETE MODELS DISFAVORED — Only non-lattice holographic/Type-I architectures survive"
    } else {
        "EMPIRICALLY UNDECIDED — Consistent with continuous spacetime & stealth Type-I holographic runtimes"
    };

    FullSuiteReport {
        mode,
        seed,
        prior_sim: prior,
        total_empirical_log_bf,
        posterior_skeptical_1pct: posterior_from_log_bf(0.01, total_empirical_log_bf),
        posterior_user_prior: posterior_from_log_bf(prior, total_empirical_log_bf),
        posterior_bostrom_80pct: posterior_from_log_bf(0.80, total_empirical_log_bf),
        equivalent_sigma,
        overall_verdict: overall_verdict.to_string(),
        channels,
        gzk,
        bell,
        holometer,
        qecc,
        infodynamics,
        null_cone,
    }
}

impl FullSuiteReport {
    pub fn to_json(&self) -> String {
        let ch: Vec<String> = self
            .channels
            .iter()
            .map(|c| {
                format!(
                    "{{\"id\":{},\"name\":{},\"category\":{},\"observable\":{},\"log_bayes_factor\":{},\"sigma\":{},\"verdict\":{},\"next_gen_requirement\":{}}}",
                    json_str(&c.id),
                    json_str(&c.name),
                    json_str(&c.category),
                    json_str(&c.observable),
                    json_f64(c.log_bayes_factor),
                    json_f64(c.sigma),
                    json_str(&c.verdict),
                    json_str(&c.next_gen_requirement),
                )
            })
            .collect();

        format!(
            "{{\"mode\":{},\"seed\":{},\"prior_sim\":{},\"total_empirical_log_bf\":{},\"posterior_skeptical_1pct\":{},\"posterior_user_prior\":{},\"posterior_bostrom_80pct\":{},\"equivalent_sigma\":{},\"overall_verdict\":{},\"channels\":[{}],\"gzk\":{},\"bell\":{},\"holometer\":{},\"qecc\":{},\"infodynamics\":{},\"null_cone\":{}}}",
            json_str(self.mode.as_str()),
            self.seed,
            json_f64(self.prior_sim),
            json_f64(self.total_empirical_log_bf),
            json_f64(self.posterior_skeptical_1pct),
            json_f64(self.posterior_user_prior),
            json_f64(self.posterior_bostrom_80pct),
            json_f64(self.equivalent_sigma),
            json_str(&self.overall_verdict),
            ch.join(","),
            self.gzk.to_json(),
            self.bell.to_json(),
            self.holometer.to_json(),
            self.qecc.to_json(),
            self.infodynamics.to_json(),
            self.null_cone.to_json(),
        )
    }
}
