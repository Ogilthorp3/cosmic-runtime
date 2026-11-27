//! Experiment 2: Bell–CHSH Non-Spatial Entanglement Heap & Delayed-Choice Lazy Rendering Test.
//!
//! Compares three physical architectures on identical CHSH detector settings
//! (a = 0, a' = pi/2, b = pi/4, b' = 3*pi/4):
//!   1. Local Hidden Variable (LHV) classical engine -> strictly bounded by |S| <= 2.
//!   2. Non-Spatial ER=EPR Entanglement Heap -> reproduces Tsirelson's 2*sqrt(2) ≈ 2.8284
//!      with zero faster-than-light spatial packets and zero no-signaling violation.
//!   3. Quantized-Precision / Finite-Clock Runtime -> tests whether finite angular bit-depth
//!      (e.g. 4..16 bits) leaks measurable deviations from Tsirelson's bound.
//!
//! Also tests Campbell et al. (2017) On-Demand / Lazy Rendering duality:
//!   V^2 + D^2 <= 1 (interference visibility vs. which-way path distinguishability)
//!   alongside Landauer classical-commit heat cost Q = N_bits * ln(2) kT.

use std::f64::consts::PI;

use crate::heap::{BornSampler, EntanglementHeap};
use crate::math::{json_f64, json_f64_sci, normal_two_sided_p, Rng};

pub const TSIRELSON_BOUND: f64 = 2.8284271247461903;

#[derive(Debug, Clone)]
pub struct BellChshResult {
    pub trials_per_setting: usize,
    pub total_pairs: usize,
    pub angle_quant_bits: u8,
    pub lhv_s: f64,
    pub epr_heap_s: f64,
    pub quantized_s: f64,
    pub tsirelson_bound: f64,
    pub no_signaling_bias: f64,
    pub quant_deviation_z: f64,
    pub quant_p_value: f64,
    pub log_bayes_factor: f64,
    pub convergence_trace: Vec<(usize, f64, f64, f64)>, // (n, lhv_s, heap_s, quant_s)
    pub lazy_duality_curve: Vec<(f64, f64, f64, f64)>, // (kappa, visibility V, distinguishability D, landauer_kT)
}

fn quantize_angle(theta: f64, bits: u8) -> f64 {
    if bits == 0 || bits >= 32 {
        return theta;
    }
    let levels = (1u64 << bits) as f64;
    let step = (2.0 * PI) / levels;
    (theta / step).round() * step
}

/// Runs the Bell-CHSH + Campbell Delayed-Choice Lazy Rendering experiment suite.
///
/// - `trials_per_setting`: number of entangled pairs per CHSH angle pair (total pairs = 4 * trials).
/// - `angle_quant_bits`: angular precision of the quantized runtime test (`0` or `>=20` = continuum,
///   `3..8` = coarse discrete runtime grid producing testable deviations from Tsirelson's 2*sqrt(2)).
pub fn run_bell_chsh_test(
    trials_per_setting: usize,
    angle_quant_bits: u8,
    seed: u64,
) -> BellChshResult {
    let n = trials_per_setting.max(200);
    // Apply an arbitrary lab-frame rotation (0.137 rad): exact continuous QM is rotationally invariant
    // so S stays 2*sqrt(2), while a coarse power-of-2 quantized angular grid exposes real snapping errors!
    let phi0 = 0.137_f64;
    let settings = [
        (phi0 + 0.0, phi0 + PI / 4.0),
        (phi0 + 0.0, phi0 + 3.0 * PI / 4.0),
        (phi0 + PI / 2.0, phi0 + PI / 4.0),
        (phi0 + PI / 2.0, phi0 + 3.0 * PI / 4.0),
    ];

    let mut lhv_rng = Rng::from_seed(seed ^ 0x4c48_565f_4245_4c4c);
    let mut heap_sampler = BornSampler::from_seed(seed ^ 0x4550_525f_4845_4150);
    let mut quant_sampler = BornSampler::from_seed(seed ^ 0x5155_414e_545f_4249);
    let mut heap = EntanglementHeap::new();
    let mut qheap = EntanglementHeap::new();

    let mut lhv_corr = [0i64; 4];
    let mut heap_corr = [0i64; 4];
    let mut quant_corr = [0i64; 4];
    let mut marginal_a_sum = 0i64;
    let mut marginal_b_sum = 0i64;

    let mut trace = Vec::with_capacity(24);
    let checkpoints = 20usize;
    let stride = (n / checkpoints).max(1);

    for step in 1..=n {
        for (idx, &(a, b)) in settings.iter().enumerate() {
            // 1. Classical Local Hidden Variable (shared 2D hidden polarization angle lambda)
            let lambda = 2.0 * PI * lhv_rng.next_f64();
            let lhv_a = if (lambda - a).cos() >= 0.0 { 1 } else { -1 };
            let lhv_b = if (lambda - b).cos() >= 0.0 { -1 } else { 1 };
            lhv_corr[idx] += (lhv_a * lhv_b) as i64;

            // 2. Non-Spatial ER=EPR Entanglement Heap (exact quantum singlet, 0 FTL packets)
            let p = heap.allocate_singlet(1, 2);
            let ha = heap.measure(p, true, a, &mut heap_sampler).unwrap();
            let hb = heap.measure(p, false, b, &mut heap_sampler).unwrap();
            heap_corr[idx] += (ha * hb) as i64;
            marginal_a_sum += ha as i64;
            marginal_b_sum += hb as i64;

            // 3. Quantized-Precision Runtime (finite angular bit resolution)
            let qa = quantize_angle(a, angle_quant_bits);
            let qb = quantize_angle(b, angle_quant_bits);
            let qp = qheap.allocate_singlet(1, 2);
            let qsa = qheap.measure(qp, true, qa, &mut quant_sampler).unwrap();
            let qsb = qheap.measure(qp, false, qb, &mut quant_sampler).unwrap();
            quant_corr[idx] += (qsa * qsb) as i64;
        }

        // Compact resolved pairs periodically (Infodynamics GC on the EPR heap)
        if step % 256 == 0 {
            heap.compact_resolved();
            qheap.compact_resolved();
        }

        if step % stride == 0 || step == n {
            let s_from = |c: [i64; 4]| {
                let e = [
                    c[0] as f64 / step as f64,
                    c[1] as f64 / step as f64,
                    c[2] as f64 / step as f64,
                    c[3] as f64 / step as f64,
                ];
                // Singlet E(a,b) = -cos(a-b), so |E(0,pi/4) - E(0,3pi/4) + E(pi/2,pi/4) + E(pi/2,3pi/4)|
                // Wait: E(0,pi/4)=-0.707, E(0,3pi/4)=+0.707, E(pi/2,pi/4)=-0.707, E(pi/2,3pi/4)=-0.707
                // => |E0 - E1 + E2 + E3| = |-0.707 - 0.707 - 0.707 - 0.707| = 2*sqrt(2)!
                (e[0] - e[1] + e[2] + e[3]).abs()
            };
            trace.push((step * 4, s_from(lhv_corr), s_from(heap_corr), s_from(quant_corr)));
        }
    }

    let &(_, lhv_s, epr_heap_s, quantized_s) = trace.last().unwrap();
    let total_pairs = n * 4;
    let no_signaling_bias = (marginal_a_sum.abs().max(marginal_b_sum.abs()) as f64) / (total_pairs as f64);

    // Exact variance of CHSH estimator S at Tsirelson point:
    // Each E_i has Var(E_i) = (1 - E_i^2)/n = 0.5/n, so Var(S) = 4 * (0.5/n) = 2/n.
    let se_s = (2.0 / (n as f64)).sqrt();
    let quant_deviation_z = (quantized_s - TSIRELSON_BOUND) / se_s;
    let quant_p_value = normal_two_sided_p(quant_deviation_z);

    // Log Bayes Factor comparing quantized-precision runtime anomaly vs exact quantum continuum
    let tau_sq = 0.15_f64.powi(2);
    let var_s = 2.0 / (n as f64);
    let diff = quantized_s - TSIRELSON_BOUND;
    let log_bf = 0.5 * (var_s / (var_s + tau_sq)).ln()
        + 0.5 * (diff * diff) * (1.0 / var_s - 1.0 / (var_s + tau_sq));

    // Campbell Delayed-Choice Lazy Rendering duality sweep (kappa = 0 lazy wave -> kappa = 1 classical commit)
    let mut lazy_duality_curve = Vec::with_capacity(11);
    for i in 0..=10 {
        let kappa = i as f64 / 10.0;
        let distinguishability = kappa;
        let visibility = (1.0 - kappa * kappa).max(0.0).sqrt();
        // Shannon binary entropy committed per photon multiplied by ln(2) kT Landauer cost
        let p_det = 0.5 * (1.0 + kappa);
        let h_info = if kappa <= 1e-9 {
            0.0
        } else if kappa >= 1.0 - 1e-9 {
            1.0
        } else {
            1.0 + p_det * p_det.log2() + (1.0 - p_det) * (1.0 - p_det).log2()
        };
        let landauer_kt = (n as f64) * h_info * std::f64::consts::LN_2;
        lazy_duality_curve.push((kappa, visibility, distinguishability, landauer_kt));
    }

    BellChshResult {
        trials_per_setting: n,
        total_pairs,
        angle_quant_bits,
        lhv_s,
        epr_heap_s,
        quantized_s,
        tsirelson_bound: TSIRELSON_BOUND,
        no_signaling_bias,
        quant_deviation_z,
        quant_p_value,
        log_bayes_factor: log_bf,
        convergence_trace: trace,
        lazy_duality_curve,
    }
}

impl BellChshResult {
    pub fn to_json(&self) -> String {
        let trace: Vec<String> = self
            .convergence_trace
            .iter()
            .map(|(n, l, h, q)| format!("[{},{},{},{}]", n, json_f64(*l), json_f64(*h), json_f64(*q)))
            .collect();
        let duality: Vec<String> = self
            .lazy_duality_curve
            .iter()
            .map(|(k, v, d, q)| format!("[{},{},{},{}]", json_f64(*k), json_f64(*v), json_f64(*d), json_f64(*q)))
            .collect();
        format!(
            "{{\"trials_per_setting\":{},\"total_pairs\":{},\"angle_quant_bits\":{},\"lhv_s\":{},\"epr_heap_s\":{},\"quantized_s\":{},\"tsirelson_bound\":{},\"no_signaling_bias\":{},\"quant_deviation_z\":{},\"quant_p_value\":{},\"log_bayes_factor\":{},\"convergence_trace\":[{}],\"lazy_duality_curve\":[{}]}}",
            self.trials_per_setting,
            self.total_pairs,
            self.angle_quant_bits,
            json_f64(self.lhv_s),
            json_f64(self.epr_heap_s),
            json_f64(self.quantized_s),
            json_f64(self.tsirelson_bound),
            json_f64(self.no_signaling_bias),
            json_f64(self.quant_deviation_z),
            json_f64_sci(self.quant_p_value),
            json_f64(self.log_bayes_factor),
            trace.join(","),
            duality.join(","),
        )
    }
}
