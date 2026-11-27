//! Zero-dependency WebAssembly FFI bridge for `cosmic-core`.
//!
//! Exports pure C-ABI functions returning a packed `u64` = `(ptr << 32) | len` pointing to
//! a UTF-8 JSON string in WASM linear memory. JavaScript decodes it with `TextDecoder` and
//! releases the buffer via `wasm_free(ptr, len)`.

use cosmic_core::experiments::bayesian::{run_full_proof_suite, SimulationMode};
use cosmic_core::experiments::bell_chsh::run_bell_chsh_test;
use cosmic_core::experiments::gzk_lattice::run_gzk_lattice_test;
use cosmic_core::experiments::holometer::run_holometer_test;
use cosmic_core::experiments::infodynamics::run_infodynamics_test;
use cosmic_core::experiments::qecc_adinkra::run_qecc_adinkra_test;
use cosmic_core::experiments::real_auger::analyze_real_auger;
use cosmic_core::experiments::sim_probability::{run_simulation_probability_mc, SimProbParams};
use cosmic_core::null_cone::analyze_null_cone;

fn leak_json(s: String) -> u64 {
    let bytes = s.into_bytes().into_boxed_slice();
    let len = bytes.len() as u64;
    let ptr = Box::into_raw(bytes) as *mut u8 as usize as u64;
    (ptr << 32) | (len & 0xffff_ffff)
}

#[no_mangle]
pub extern "C" fn wasm_alloc(len: u32) -> u32 {
    if len == 0 {
        return 0;
    }
    let buf = vec![0u8; len as usize].into_boxed_slice();
    Box::into_raw(buf) as *mut u8 as usize as u32
}

#[no_mangle]
pub extern "C" fn wasm_free(ptr: u32, len: u32) {
    if ptr == 0 || len == 0 {
        return;
    }
    unsafe {
        let slice_ptr = std::ptr::slice_from_raw_parts_mut(ptr as *mut u8, len as usize);
        let _ = Box::from_raw(slice_ptr);
    }
}

/// Runs the complete falsification & Bayesian evidence pipeline.
#[no_mangle]
pub extern "C" fn run_full_suite(mode_code: u32, sample_scale: u32, prior_sim: f64, seed: u32) -> u64 {
    let mode = match mode_code {
        1 => SimulationMode::LatticeAnomaly,
        2 => SimulationMode::HolographicAnomaly,
        _ => SimulationMode::RealWorldBaseline,
    };
    let report = run_full_proof_suite(mode, sample_scale as usize, prior_sim, seed as u64);
    leak_json(report.to_json())
}

/// Runs the exposure-corrected O_h cubic-lattice scan on the embedded REAL Pierre Auger 2022 catalog (2,635 events).
#[no_mangle]
pub extern "C" fn run_real_auger(e_min_eev: f64, scrambles: u32, seed: u32) -> u64 {
    let res = analyze_real_auger(None, e_min_eev, scrambles as usize, seed as u64);
    leak_json(res.to_json())
}

/// Runs the exposure-corrected O_h cubic-lattice scan on a user-uploaded CSV string in WASM memory.
#[no_mangle]
pub extern "C" fn run_custom_auger_csv(
    ptr: u32,
    len: u32,
    e_min_eev: f64,
    scrambles: u32,
    seed: u32,
) -> u64 {
    let csv = if ptr == 0 || len == 0 {
        ""
    } else {
        unsafe {
            let slice = std::slice::from_raw_parts(ptr as *const u8, len as usize);
            std::str::from_utf8(slice).unwrap_or("")
        }
    };
    let res = analyze_real_auger(Some(csv), e_min_eev, scrambles as usize, seed as u64);
    leak_json(res.to_json())
}

/// Runs the 100,000-world Hierarchical Monte Carlo P(We Are in a Simulation | Real Data) estimator.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn run_sim_probability(
    worlds: u32,
    f_posthuman: f64,
    f_interest: f64,
    log10_sims_median: f64,
    lazy_feasibility: f64,
    stealth_frac: f64,
    apply_kipping: u32,
    real_naive_log_bf: f64,
    seed: u32,
) -> u64 {
    let params = SimProbParams {
        preset_name: "interactive-custom",
        worlds: worlds as usize,
        f_posthuman,
        f_interest,
        log10_sims_median,
        lazy_feasibility,
        stealth_architecture_frac: stealth_frac,
        apply_kipping_penalty: apply_kipping != 0,
        real_naive_log_bf,
    };
    let rep = run_simulation_probability_mc(params, seed as u64);
    leak_json(rep.to_json())
}

#[no_mangle]
pub extern "C" fn run_gzk(n_events: u32, lattice_eta: f64, seed: u32) -> u64 {
    let res = run_gzk_lattice_test(n_events as usize, lattice_eta, seed as u64);
    leak_json(res.to_json())
}

#[no_mangle]
pub extern "C" fn run_bell(trials_per_setting: u32, quant_bits: u32, seed: u32) -> u64 {
    let res = run_bell_chsh_test(trials_per_setting as usize, quant_bits as u8, seed as u64);
    leak_json(res.to_json())
}

#[no_mangle]
pub extern "C" fn run_holometer(arm_length_m: f64, holo_amp: f64, segments: u32, seed: u32) -> u64 {
    let res = run_holometer_test(arm_length_m, holo_amp, segments as usize, seed as u64);
    leak_json(res.to_json())
}

#[no_mangle]
pub extern "C" fn run_diamond(area_s: f64, epsilon: f64, shear_sq: f64, max_clock: f64) -> u64 {
    let res = analyze_null_cone(area_s, epsilon, shear_sq, max_clock);
    leak_json(res.to_json())
}

#[no_mangle]
pub extern "C" fn run_qecc(tree_depth: u32, trials: u32, seed: u32) -> u64 {
    let res = run_qecc_adinkra_test(tree_depth as u8, trials as usize, seed as u64);
    leak_json(res.to_json())
}

#[no_mangle]
pub extern "C" fn run_infodynamics(grid_dim: u32, steps: u32, seed: u32) -> u64 {
    let res = run_infodynamics_test(grid_dim, steps as usize, seed as u64);
    leak_json(res.to_json())
}
