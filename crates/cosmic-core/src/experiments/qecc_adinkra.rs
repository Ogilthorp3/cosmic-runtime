//! Experiment 4: Adinkra Error-Correcting Codes ([8,4,4] Extended Hamming) &
//! HaPPY Holographic Quantum Error-Correcting Code ([[5,1,3]] Perfect Tensor Erasure Threshold).
//!
//! References:
//! - C. F. Doran, M. G. Faux, S. J. Gates Jr., T. Hubsch, K. M. Iga, G. D. Landweber (2008),
//!   "Relating Doubly-Even Error-Correcting Codes, Graphs, and Irreducible Representations of N-Extended Supersymmetry"
//! - F. Pastawski, B. Yoshida, D. Harlow, J. Preskill (2015),
//!   "Holographic quantum error-correcting codes: Toy models for the bulk/boundary correspondence" (HaPPY code)

use crate::math::{json_f64, Rng};

/// Generator matrix G (4 x 8) for the Extended Hamming [8, 4, 4] doubly-even self-dual code (e_8).
/// Every non-zero codeword has Hamming weight 4 or 8 (all divisible by 4), and G * G^T = 0 (mod 2).
pub const EXT_HAMMING_G: [u8; 4] = [
    0b1000_0111, // row 0: weight 4
    0b0100_1011, // row 1: weight 4
    0b0010_1101, // row 2: weight 4
    0b0001_1110, // row 3: weight 4
];

/// Parity-check matrix H (4 x 8) — identical to G because [8, 4, 4] is self-dual!
pub const EXT_HAMMING_H: [u8; 4] = EXT_HAMMING_G;

pub fn encode_ext_hamming(msg_4bit: u8) -> u8 {
    let mut cw = 0u8;
    for (row, &gen_row) in EXT_HAMMING_G.iter().enumerate() {
        if (msg_4bit >> (3 - row)) & 1 == 1 {
            cw ^= gen_row;
        }
    }
    cw
}

pub fn syndrome_ext_hamming(received: u8) -> u8 {
    let mut syn = 0u8;
    for (row, &chk_row) in EXT_HAMMING_H.iter().enumerate() {
        let parity = (received & chk_row).count_ones() & 1;
        syn |= (parity as u8) << (3 - row);
    }
    syn
}

/// Decodes an 8-bit received word.
/// Returns `(decoded_4bit_msg, status)` where status is:
/// - `0`: no error
/// - `1`: single-bit error corrected
/// - `2`: double-bit error detected (uncorrectable)
pub fn decode_ext_hamming(received: u8) -> (u8, u8) {
    let syn = syndrome_ext_hamming(received);
    if syn == 0 {
        return (received >> 4, 0);
    }
    // Check if syndrome matches any single-bit flip column
    for bit in 0..8 {
        let single_err = 1u8 << (7 - bit);
        if syndrome_ext_hamming(single_err) == syn {
            let corrected = received ^ single_err;
            return (corrected >> 4, 1);
        }
    }
    // Non-zero syndrome not matching any single-bit column => 2-bit error detected!
    (received >> 4, 2)
}

/// Checks recursively whether the bulk central logical qubit of a depth-`depth`
/// HaPPY [[5, 1, 3]] perfect-tensor holographic tree can be reconstructed from surviving boundary qubits.
/// Because a [[5, 1, 3]] perfect tensor has code distance d = 3, any erasure of <= 2 of its 5 legs
/// is exactly recoverable (so >= 3 surviving legs recover the node!).
fn happy_tree_recoverable(depth: u8, erasure_prob: f64, rng: &mut Rng) -> bool {
    if depth == 0 {
        return rng.next_f64() >= erasure_prob;
    }
    let mut surviving = 0u8;
    for _ in 0..5 {
        if happy_tree_recoverable(depth - 1, erasure_prob, rng) {
            surviving += 1;
        }
    }
    surviving >= 3
}

#[derive(Debug, Clone)]
pub struct QeccAdinkraResult {
    pub adinkra_self_dual_verified: bool,
    pub adinkra_doubly_even_verified: bool,
    pub adinkra_single_bit_recovery_rate: f64,
    pub adinkra_double_bit_detect_rate: f64,
    pub happy_tree_depth: u8,
    pub happy_boundary_qubits: usize,
    pub trials_per_point: usize,
    pub critical_erasure_threshold_p: f64,
    pub fidelity_at_p35: f64,
    pub fidelity_at_p50: f64,
    pub fidelity_at_p65: f64,
    pub erasure_curve: Vec<(f64, f64, f64)>, // (p_erase, happy_fidelity, uncoded_fidelity)
}

pub fn run_qecc_adinkra_test(tree_depth: u8, trials_per_point: usize, seed: u64) -> QeccAdinkraResult {
    let depth = tree_depth.clamp(2, 4);
    let trials = trials_per_point.clamp(100, 5000);
    let mut rng = Rng::from_seed(seed ^ 0x5145_4343_4144_494e);

    // 1. Verify [8,4,4] Extended Hamming doubly-even & self-dual properties exhaustively over all 16 codewords
    let mut doubly_even = true;
    let mut self_dual = true;
    for m in 0..16u8 {
        let cw = encode_ext_hamming(m);
        if !cw.count_ones().is_multiple_of(4) {
            doubly_even = false;
        }
        if syndrome_ext_hamming(cw) != 0 {
            self_dual = false;
        }
    }

    // Inject random 1-bit errors (1000 trials) and 2-bit errors (1000 trials)
    let mut single_ok = 0usize;
    let mut double_detected = 0usize;
    let adinkra_trials = 1000usize;
    for _ in 0..adinkra_trials {
        let msg = (rng.next_u64() & 0xF) as u8;
        let cw = encode_ext_hamming(msg);

        // 1-bit flip
        let b1 = (rng.next_u64() % 8) as u8;
        let (dec, status) = decode_ext_hamming(cw ^ (1u8 << b1));
        if dec == msg && status == 1 {
            single_ok += 1;
        }

        // 2-bit distinct flip
        let b2 = (b1 + 1 + (rng.next_u64() % 7) as u8) % 8;
        let (_, status2) = decode_ext_hamming(cw ^ (1u8 << b1) ^ (1u8 << b2));
        if status2 == 2 {
            double_detected += 1;
        }
    }

    // 2. Sweep boundary erasure probability p in [0.05, 0.95] for HaPPY [[5,1,3]] holographic tree
    let mut erasure_curve = Vec::with_capacity(19);
    let mut fidelity_at_p35 = 0.0;
    let mut fidelity_at_p50 = 0.0;
    let mut fidelity_at_p65 = 0.0;

    for step in 1..=19 {
        let p = (step as f64) * 0.05;
        let mut recovered = 0usize;
        for _ in 0..trials {
            if happy_tree_recoverable(depth, p, &mut rng) {
                recovered += 1;
            }
        }
        let fid = recovered as f64 / trials as f64;
        if step == 7 {
            fidelity_at_p35 = fid;
        } else if step == 10 {
            fidelity_at_p50 = fid;
        } else if step == 13 {
            fidelity_at_p65 = fid;
        }
        erasure_curve.push((p, fid, (1.0 - p).max(0.0)));
    }

    // Estimate empirical threshold p_c where fidelity crosses 0.5
    let mut p_c = 0.5;
    for w in erasure_curve.windows(2) {
        if w[0].1 >= 0.5 && w[1].1 <= 0.5 {
            let denom = (w[0].1 - w[1].1).max(1e-9);
            let frac = (w[0].1 - 0.5) / denom;
            p_c = w[0].0 + frac * (w[1].0 - w[0].0);
            break;
        }
    }

    QeccAdinkraResult {
        adinkra_self_dual_verified: self_dual,
        adinkra_doubly_even_verified: doubly_even,
        adinkra_single_bit_recovery_rate: single_ok as f64 / adinkra_trials as f64,
        adinkra_double_bit_detect_rate: double_detected as f64 / adinkra_trials as f64,
        happy_tree_depth: depth,
        happy_boundary_qubits: 5usize.pow(depth as u32),
        trials_per_point: trials,
        critical_erasure_threshold_p: p_c,
        fidelity_at_p35,
        fidelity_at_p50,
        fidelity_at_p65,
        erasure_curve,
    }
}

impl QeccAdinkraResult {
    pub fn to_json(&self) -> String {
        let curve: Vec<String> = self
            .erasure_curve
            .iter()
            .map(|(p, h, u)| format!("[{},{},{}]", json_f64(*p), json_f64(*h), json_f64(*u)))
            .collect();
        format!(
            "{{\"adinkra_self_dual_verified\":{},\"adinkra_doubly_even_verified\":{},\"adinkra_single_bit_recovery_rate\":{},\"adinkra_double_bit_detect_rate\":{},\"happy_tree_depth\":{},\"happy_boundary_qubits\":{},\"trials_per_point\":{},\"critical_erasure_threshold_p\":{},\"fidelity_at_p35\":{},\"fidelity_at_p50\":{},\"fidelity_at_p65\":{},\"erasure_curve\":[{}]}}",
            self.adinkra_self_dual_verified,
            self.adinkra_doubly_even_verified,
            json_f64(self.adinkra_single_bit_recovery_rate),
            json_f64(self.adinkra_double_bit_detect_rate),
            self.happy_tree_depth,
            self.happy_boundary_qubits,
            self.trials_per_point,
            json_f64(self.critical_erasure_threshold_p),
            json_f64(self.fidelity_at_p35),
            json_f64(self.fidelity_at_p50),
            json_f64(self.fidelity_at_p65),
            curve.join(","),
        )
    }
}
