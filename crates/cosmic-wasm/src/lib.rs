//! Zero-dependency WebAssembly FFI bridge for `cosmic-core` v3.0.
//!
//! Exports pure C-ABI functions returning a packed `u64` = `(ptr << 32) | len` pointing to
//! a UTF-8 JSON string in WASM linear memory. JavaScript decodes it with `TextDecoder` and
//! releases the buffer via `wasm_free(ptr, len)`.

use std::sync::Mutex;

use cosmic_core::experiments::alpha_drift::run_alpha_drift_test;
use cosmic_core::experiments::bayesian::{run_full_proof_suite, SimulationMode};
use cosmic_core::experiments::bell_chsh::run_bell_chsh_test;
use cosmic_core::experiments::cmb_axis_evil::run_cmb_axis_evil_test;
use cosmic_core::experiments::cosmic_web_fft::run_cosmic_web_fft_test;
use cosmic_core::experiments::fermi_grb::run_fermi_grb_test;
use cosmic_core::experiments::fullsky_uhecr::run_fullsky_uhecr_test;
use cosmic_core::experiments::future_breakthroughs::{
    run_future_breakthroughs, run_future_breakthroughs_dual,
};
use cosmic_core::experiments::gzk_lattice::run_gzk_lattice_test;
use cosmic_core::experiments::holometer::run_holometer_test;
use cosmic_core::experiments::infodynamics::run_infodynamics_test;
use cosmic_core::experiments::ligo_echoes::run_ligo_echo_test;
use cosmic_core::experiments::ligo_stack::run_ligo_stack_test;
use cosmic_core::experiments::planck_cmb::run_planck_cmb_test;
use cosmic_core::experiments::qecc_adinkra::run_qecc_adinkra_test;
use cosmic_core::experiments::quantum_rng::run_quantum_rng_test;
use cosmic_core::experiments::real_auger::analyze_real_auger;
use cosmic_core::experiments::reality_sandbox::SandboxEngine;
use cosmic_core::experiments::sim_probability::{
    run_simulation_probability_mc, run_simulation_probability_mc_with_channels, SimProbParams,
    TenDatasetEvidence,
};
use cosmic_core::null_cone::analyze_null_cone;

static SANDBOX: Mutex<Option<SandboxEngine>> = Mutex::new(None);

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

/// 1. 100,000-world Hierarchical Monte Carlo P(We Are in a Simulation | All Real Data).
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
        real_stealth_log_bf: 0.28,
    };
    leak_json(run_simulation_probability_mc(params, seed as u64).to_json())
}

/// 1b. v7.0 Full 10-Dataset Dual-Channel Hierarchical Monte Carlo + Exact Sequential Waterfall.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn run_sim_probability_v7(
    worlds: u32,
    f_posthuman: f64,
    f_interest: f64,
    log10_sims_median: f64,
    lazy_feasibility: f64,
    stealth_frac: f64,
    apply_kipping: u32,
    bf_uhecr: f64,
    bf_ligo_gw150914: f64,
    bf_ligo_stack_inc: f64,
    bf_fermi_grb: f64,
    bf_nist_qrng: f64,
    bf_alpha_quasars: f64,
    bf_twomrs_web: f64,
    bf_lit_bounds: f64,
    bf_planck_cmb: f64,
    bf_wmap_axis: f64,
    seed: u32,
) -> u64 {
    let channels = TenDatasetEvidence {
        uhecr_fullsky: bf_uhecr,
        ligo_gw150914: bf_ligo_gw150914,
        ligo_stack_inc: bf_ligo_stack_inc,
        fermi_grb090510: bf_fermi_grb,
        nist_beacon_qrng: bf_nist_qrng,
        alpha_quasars: bf_alpha_quasars,
        twomrs_web_fft: bf_twomrs_web,
        lit_bounds: bf_lit_bounds,
        planck_cmb_box: bf_planck_cmb,
        wmap_axis_evil: bf_wmap_axis,
    };
    let params = SimProbParams {
        preset_name: "interactive-10-dataset",
        worlds: worlds as usize,
        f_posthuman,
        f_interest,
        log10_sims_median,
        lazy_feasibility,
        stealth_architecture_frac: stealth_frac,
        apply_kipping_penalty: apply_kipping != 0,
        real_naive_log_bf: channels.naive_sum(),
        real_stealth_log_bf: channels.stealth_sum(),
    };
    leak_json(run_simulation_probability_mc_with_channels(params, channels, seed as u64).to_json())
}

/// 2. Real LIGO GW150914 H1×L1 Black Hole Merger & Horizon Echo Comb Detector.
#[no_mangle]
pub extern "C" fn run_ligo_echoes(inject_reflectivity: f64) -> u64 {
    leak_json(run_ligo_echo_test(inject_reflectivity).to_json())
}

/// 3. Real ESA Planck PR3 (2018) CMB Boot-Frame & Compact 3-Torus Box Test.
#[no_mangle]
pub extern "C" fn run_planck_cmb(test_cutoff_ell_c: f64, seed: u32) -> u64 {
    leak_json(run_planck_cmb_test(test_cutoff_ell_c, seed as u64).to_json())
}

/// 4. Real 4*pi Full-Sky UHECR Fusion (2,635 Pierre Auger South + 72 Telescope Array North).
#[no_mangle]
pub extern "C" fn run_fullsky_uhecr(e_min_eev: f64, scrambles: u32, seed: u32) -> u64 {
    leak_json(run_fullsky_uhecr_test(e_min_eev, scrambles as usize, seed as u64).to_json())
}

/// 5. Real NIST Randomness Beacon v2 Quantum Entropy / PRNG-Glitch Scanner (embedded or flawed control).
#[no_mangle]
pub extern "C" fn run_quantum_rng(inject_glitch: u32) -> u64 {
    leak_json(run_quantum_rng_test(None, inject_glitch != 0).to_json())
}

/// 5b. Live-ingested hex string Quantum Entropy Scanner (e.g., fetched live from beacon.nist.gov).
#[no_mangle]
pub extern "C" fn run_quantum_rng_hex(ptr: u32, len: u32) -> u64 {
    let hex = if ptr == 0 || len == 0 {
        ""
    } else {
        unsafe {
            let slice = std::slice::from_raw_parts(ptr as *const u8, len as usize);
            std::str::from_utf8(slice).unwrap_or("")
        }
    };
    leak_json(run_quantum_rng_test(Some(hex), false).to_json())
}

/// 6. Real King, Webb, Murphy et al. (2012) 295-Quasar Fine-Structure Constant Drift & 3D Dipole Test.
#[no_mangle]
pub extern "C" fn run_alpha_drift(include_scatter: u32, exclude_outliers: u32) -> u64 {
    leak_json(run_alpha_drift_test(include_scatter != 0, exclude_outliers != 0).to_json())
}

/// 7. Real 10,000-Galaxy 2MRS 3D Cosmic Web Octree/Chunking 32^3 Radix-2 FFT.
#[no_mangle]
pub extern "C" fn run_cosmic_web_fft(box_size_mpch: f64, null_scrambles: u32, seed: u32) -> u64 {
    leak_json(run_cosmic_web_fft_test(box_size_mpch, null_scrambles as usize, seed as u64).to_json())
}

/// 8. Real Pierre Auger 2022 Catalog standalone + custom CSV upload.
#[no_mangle]
pub extern "C" fn run_real_auger(e_min_eev: f64, scrambles: u32, seed: u32) -> u64 {
    leak_json(analyze_real_auger(None, e_min_eev, scrambles as usize, seed as u64).to_json())
}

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
    leak_json(analyze_real_auger(Some(csv), e_min_eev, scrambles as usize, seed as u64).to_json())
}

/// 9. Synthetic Detector Calibration Suite & Individual Physics Workbenches.
#[no_mangle]
pub extern "C" fn run_full_suite(mode_code: u32, sample_scale: u32, prior_sim: f64, seed: u32) -> u64 {
    let mode = match mode_code {
        1 => SimulationMode::LatticeAnomaly,
        2 => SimulationMode::HolographicAnomaly,
        _ => SimulationMode::RealWorldBaseline,
    };
    leak_json(run_full_proof_suite(mode, sample_scale as usize, prior_sim, seed as u64).to_json())
}

#[no_mangle]
pub extern "C" fn run_gzk(n_events: u32, lattice_eta: f64, seed: u32) -> u64 {
    leak_json(run_gzk_lattice_test(n_events as usize, lattice_eta, seed as u64).to_json())
}

#[no_mangle]
pub extern "C" fn run_bell(trials_per_setting: u32, quant_bits: u32, seed: u32) -> u64 {
    leak_json(run_bell_chsh_test(trials_per_setting as usize, quant_bits as u8, seed as u64).to_json())
}

#[no_mangle]
pub extern "C" fn run_holometer(arm_length_m: f64, holo_amp: f64, segments: u32, seed: u32) -> u64 {
    leak_json(run_holometer_test(arm_length_m, holo_amp, segments as usize, seed as u64).to_json())
}

#[no_mangle]
pub extern "C" fn run_diamond(area_s: f64, epsilon: f64, shear_sq: f64, max_clock: f64) -> u64 {
    leak_json(analyze_null_cone(area_s, epsilon, shear_sq, max_clock).to_json())
}

#[no_mangle]
pub extern "C" fn run_qecc(tree_depth: u32, trials: u32, seed: u32) -> u64 {
    leak_json(run_qecc_adinkra_test(tree_depth as u8, trials as usize, seed as u64).to_json())
}

#[no_mangle]
pub extern "C" fn run_infodynamics(grid_dim: u32, steps: u32, seed: u32) -> u64 {
    leak_json(run_infodynamics_test(grid_dim, steps as usize, seed as u64).to_json())
}

/// 10. Future Scientific & Tech Breakthrough Switchboard (50k-World Rust Monte Carlo).
#[no_mangle]
pub extern "C" fn run_future_switchboard(
    mask: u32,
    worlds: u32,
    base_real_naive_log_bf: f64,
    seed: u32,
) -> u64 {
    leak_json(
        run_future_breakthroughs(mask, worlds as usize, base_real_naive_log_bf, seed as u64)
            .to_json(),
    )
}

#[no_mangle]
pub extern "C" fn run_future_switchboard_v7(
    mask: u32,
    worlds: u32,
    base_real_naive_log_bf: f64,
    base_real_stealth_log_bf: f64,
    seed: u32,
) -> u64 {
    leak_json(
        run_future_breakthroughs_dual(
            mask,
            worlds as usize,
            base_real_naive_log_bf,
            base_real_stealth_log_bf,
            seed as u64,
        )
        .to_json(),
    )
}

/// 11. Playable 60-FPS Cosmic Architect / God-Mode Universe Simulator Engine.
#[no_mangle]
pub extern "C" fn sandbox_init(mode: u32, seed: u32) -> u64 {
    let eng = SandboxEngine::new(mode as u8, seed as u64);
    let out = eng.to_json();
    if let Ok(mut guard) = SANDBOX.lock() {
        *guard = Some(eng);
    }
    leak_json(out)
}

#[no_mangle]
pub extern "C" fn sandbox_step() -> u64 {
    let out = if let Ok(mut guard) = SANDBOX.lock() {
        let eng = guard.get_or_insert_with(|| SandboxEngine::new(0, 20261127));
        eng.step();
        eng.to_json()
    } else {
        "{}".to_string()
    };
    leak_json(out)
}

#[no_mangle]
pub extern "C" fn sandbox_config(
    lazy: u32,
    grid_bits: u32,
    rng_bits: u32,
    time_throttle: f64,
) -> u64 {
    let out = if let Ok(mut guard) = SANDBOX.lock() {
        let eng = guard.get_or_insert_with(|| SandboxEngine::new(0, 20261127));
        eng.set_config(lazy != 0, grid_bits as u8, rng_bits as u8, time_throttle);
        eng.to_json()
    } else {
        "{}".to_string()
    };
    leak_json(out)
}

/// Action codes:
/// 0 = click/collect orb or measure nearest EPR (or spawn observer if nothing nearby)
/// 1 = spawn Observer, 2 = drop Black Hole, 3 = fire UHECR burst, 4 = spawn EPR Pair,
/// 5 = Infodynamics GC Sweep, 6 = Force 5σ Glitch Breach!
#[no_mangle]
pub extern "C" fn sandbox_action(action: u32, x: f64, y: f64) -> u64 {
    let out = if let Ok(mut guard) = SANDBOX.lock() {
        let eng = guard.get_or_insert_with(|| SandboxEngine::new(0, 20261127));
        match action {
            0 => {
                if !eng.collect_orb_at(x, y) && !eng.measure_nearest_epr(x, y) {
                    eng.spawn_observer(x, y, eng.era.min(4));
                }
            }
            1 => eng.spawn_observer(x, y, eng.era.min(4)),
            2 => eng.spawn_black_hole(x, y),
            3 => eng.fire_cosmic_rays(x, y, 8),
            4 => eng.spawn_epr_pair(x, y),
            5 => eng.trigger_gc_sweep(),
            6 => eng.trigger_forced_breach(),
            _ => {}
        }
        eng.to_json()
    } else {
        "{}".to_string()
    };
    leak_json(out)
}

/// 12. Real NASA Fermi-LAT GRB 090510 Speed-of-Light / Lorentz-Invariance Dispersion Test.
#[no_mangle]
pub extern "C" fn run_fermi_grb(inject_liv_xi: f64, seed: u32) -> u64 {
    leak_json(run_fermi_grb_test(inject_liv_xi, seed as u64).to_json())
}

/// 13. Real NASA WMAP 9-Year Full-Sky ILC CMB "Axis of Evil" & Antipodal Topology Scan.
#[no_mangle]
pub extern "C" fn run_cmb_axis_evil(seed: u32) -> u64 {
    leak_json(run_cmb_axis_evil_test(seed as u64).to_json())
}

/// 14. Real 3-Black-Hole Coherent LIGO GWTC-1 Echo Stack (GW150914 + GW151226 + GW170814).
#[no_mangle]
pub extern "C" fn run_ligo_stack(inject_reflectivity: f64) -> u64 {
    leak_json(run_ligo_stack_test(inject_reflectivity).to_json())
}

/// 15. Experimental spectral-integer toy.
///
/// Unverified source: https://x.com/app0zai/status/2132949789365166278
/// Not wired into the P(Simulation) waterfall. `n` is an integer, `temperature_h`
/// damps prime tones, and `q >= 2` is the log-circle / base-q modulus.
#[no_mangle]
pub extern "C" fn run_spectral_integers(n: u32, temperature_h: f64, q: u32) -> u64 {
    use cosmic_core::experiments::spectral_integers::analyze_spectral_integer;
    let h = if temperature_h.is_finite() {
        temperature_h
    } else {
        1.0
    };
    leak_json(analyze_spectral_integer(u64::from(n), h, u64::from(q)).to_json())
}

