use std::env;
use std::fs;
use std::io::{self, BufRead, Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::time::Instant;

use cosmic_core::experiments::bayesian::{run_full_proof_suite, SimulationMode};
use cosmic_core::experiments::bell_chsh::run_bell_chsh_test;
use cosmic_core::experiments::gzk_lattice::run_gzk_lattice_test;
use cosmic_core::experiments::holometer::run_holometer_test;
use cosmic_core::experiments::infodynamics::run_infodynamics_test;
use cosmic_core::experiments::qecc_adinkra::run_qecc_adinkra_test;
use cosmic_core::experiments::real_auger::analyze_real_auger;
use cosmic_core::experiments::sim_probability::{run_simulation_probability_mc, SimProbParams};
use cosmic_core::null_cone::{
    analyze_null_cone, er_epr_null_residual, graviton_pair_amplitude, CausalDiamond,
    SEN_ONE_LOOP_COEFF,
};
use cosmic_core::shard::ShardState;
use cosmic_core::CosmicRuntime;

fn print_help() {
    println!(
        "crun — Cosmic Runtime v2.0.0 (Real-Data Simulation Falsification & Monte Carlo Probability Engine)\n\
         \n\
         USAGE:\n\
         \x20 crun auger [--emin 32] [--scrambles 400] [--csv FILE] [--json]\n\
         \x20                   Run exposure-corrected O_h lattice test on REAL Pierre Auger 2022 data (2,635 UHECRs)\n\
         \x20 crun prob  [--preset consensus|kipping|skeptic|bostrom] [--worlds 100000] [--json]\n\
         \x20                   Run 100,000-world Hierarchical Monte Carlo P(Simulation | Real Data)\n\
         \x20 crun prove [--mode baseline|lattice|holo] [--samples N] [--prior P] [--seed S] [--json]\n\
         \x20                   Run the full falsification & Bayesian evidence suite\n\
         \x20 crun exp <name>   Run one experiment: gzk | bell | holo | diamond | qecc | infodynamics\n\
         \x20 crun bench        Run high-throughput native Rust physics benchmark\n\
         \x20 crun demo         Run end-to-end showcase (thunks, EPR, GC, horizons, null-cone diamond)\n\
         \x20 crun repl         Launch interactive runtime console\n\
         \x20 crun serve [PORT] Serve docs/ (3D Atlas + live Rust WASM Proof Lab) over local Wi-Fi\n"
    );
}

fn run_auger_cmd(args: &[String]) {
    let mut emin = 32.0_f64;
    let mut scrambles = 400usize;
    let mut csv_path: Option<String> = None;
    let mut as_json = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--emin" if i + 1 < args.len() => {
                if let Ok(v) = args[i + 1].parse() { emin = v; }
                i += 2;
            }
            "--scrambles" if i + 1 < args.len() => {
                if let Ok(v) = args[i + 1].parse() { scrambles = v; }
                i += 2;
            }
            "--csv" if i + 1 < args.len() => {
                csv_path = Some(args[i + 1].clone());
                i += 2;
            }
            "--json" => { as_json = true; i += 1; }
            _ => i += 1,
        }
    }
    let custom = csv_path.as_ref().map(|p| fs::read_to_string(p).expect("failed to read CSV"));
    let t0 = Instant::now();
    let res = analyze_real_auger(custom.as_deref(), emin, scrambles, 2026_1126);
    let dt = t0.elapsed().as_secs_f64() * 1000.0;
    if as_json {
        println!("{}", res.to_json());
        return;
    }
    println!("================================================================================");
    println!("  REAL OPEN-DATA TEST: {} ({:.1} ms)", res.dataset_name, dt);
    println!("  DOI: {} | Events: {}/{} (E >= {:.1} EeV, max {:.1} EeV)",
        res.doi, res.events_used, res.total_catalog_events, res.e_min_eev, res.e_max_eev);
    println!("  Declination Exposure Range: [{:.1}°, {:+.1}°] | RA Scrambles: {} | SO(3) Orientations: {}",
        res.dec_min_deg, res.dec_max_deg, res.scrambles, res.orientations_scanned);
    println!("--------------------------------------------------------------------------------");
    println!("  Equatorial K_4   : {:.5} vs exposure-matched null {:.5} ± {:.5} (Z = {:+.2}σ)",
        res.observed_k4_equatorial, res.null_k4_equatorial_mean, res.null_k4_equatorial_std, res.z_equatorial);
    println!("  Galactic K_4     : {:.5} (Z = {:+.2}σ)", res.observed_k4_galactic, res.z_galactic);
    println!("  64-Orient Max|Z| : {:+.2}σ (orient #{}) -> Post-Trial p = {:.4}",
        res.best_orientation_z_pre_trial, res.best_orientation_idx, res.post_trial_p_value);
    println!("  Orientation-Avg ln(B_10) : {:+.3} | 95% CL Lattice Bound a < {:.2e} m",
        res.log_bayes_factor, res.lattice_upper_bound_m);
    println!("  VERDICT          : {}", res.verdict);
    println!("================================================================================");
}

fn run_prob_cmd(args: &[String]) {
    let mut preset_code = 0u32;
    let mut worlds = 100_000usize;
    let mut as_json = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--preset" if i + 1 < args.len() => {
                preset_code = match args[i + 1].to_ascii_lowercase().as_str() {
                    "kipping" | "1" => 1,
                    "skeptic" | "2" => 2,
                    "bostrom" | "virk" | "3" => 3,
                    _ => 0,
                };
                i += 2;
            }
            "--worlds" if i + 1 < args.len() => {
                if let Ok(v) = args[i + 1].parse() { worlds = v; }
                i += 2;
            }
            "--json" => { as_json = true; i += 1; }
            _ => i += 1,
        }
    }
    let auger = analyze_real_auger(None, 32.0, 250, 2026_1126);
    let mut params = SimProbParams::preset(preset_code, auger.log_bayes_factor);
    params.worlds = worlds;
    let t0 = Instant::now();
    let rep = run_simulation_probability_mc(params, 2026_1126);
    let dt = t0.elapsed().as_secs_f64() * 1000.0;
    if as_json {
        println!("{}", rep.to_json());
        return;
    }
    println!("================================================================================");
    println!("  MONTE CARLO P(WE ARE IN A SIMULATION | REAL DATA) — {} WORLDS ({:.1} ms)",
        rep.worlds_simulated, dt);
    println!("  Preset: {} | Real Auger ln(B_10)={:+.2} | Combined Naive-Grid ln(B_10)={:+.2}",
        rep.preset_name, auger.log_bayes_factor, rep.real_naive_log_bf);
    println!("--------------------------------------------------------------------------------");
    println!("  POSTERIOR MEDIAN : {:.1}%   (Mean: {:.1}%)", rep.posterior_median * 100.0, rep.posterior_mean * 100.0);
    println!("  95% CREDIBLE INT : [{:.1}% – {:.1}%]   (IQR: [{:.1}% – {:.1}%])",
        rep.ci95_low * 100.0, rep.ci95_high * 100.0, rep.iqr_low * 100.0, rep.iqr_high * 100.0);
    println!("  REAL-DATA SHIFT  : {:+.2} pp (Prior median {:.1}% -> Posterior {:.1}%)",
        rep.real_data_shift_pp, rep.prior_median * 100.0, rep.posterior_median * 100.0);
    println!("  WORLDS WITH P>50%: {:.1}%", rep.prob_above_50pct * 100.0);
    println!("  TOP DRIVERS OF UNCERTAINTY:");
    for d in &rep.drivers {
        println!("    • {:<46} {:5.1}% variance (r = {:+.2})", d.factor, d.variance_share_pct, d.correlation_r);
    }
    println!("================================================================================");
}

fn print_status(rt: &CosmicRuntime) {
    let t = rt.telemetry();
    println!(
        "  [TELEMETRY] shards={} (lazy={} mipmap={} black_holes={}) | epr_heap={} | commits={} | bits={} | gc_reclaimed={} | landauer_heat={:.1} kT",
        t.shard_count,
        t.lazy_shards,
        t.committed_shards,
        t.black_hole_horizons,
        t.active_epr_pairs,
        t.total_commits,
        t.total_committed_bits,
        t.total_gc_reclaimed_bits,
        t.cumulative_landauer_heat
    );
}

fn run_prove(args: &[String]) {
    let mut mode = SimulationMode::RealWorldBaseline;
    let mut samples = 10_000usize;
    let mut prior = 0.25_f64;
    let mut seed = 2026_1126_u64;
    let mut as_json = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--mode" if i + 1 < args.len() => {
                mode = SimulationMode::parse(&args[i + 1]);
                i += 2;
            }
            "--samples" if i + 1 < args.len() => {
                if let Ok(v) = args[i + 1].parse() {
                    samples = v;
                }
                i += 2;
            }
            "--prior" if i + 1 < args.len() => {
                if let Ok(v) = args[i + 1].parse() {
                    prior = v;
                }
                i += 2;
            }
            "--seed" if i + 1 < args.len() => {
                if let Ok(v) = args[i + 1].parse() {
                    seed = v;
                }
                i += 2;
            }
            "--json" => {
                as_json = true;
                i += 1;
            }
            _ => i += 1,
        }
    }

    let t0 = Instant::now();
    let report = run_full_proof_suite(mode, samples, prior, seed);
    let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;

    if as_json {
        println!("{}", report.to_json());
        return;
    }

    println!("================================================================================");
    println!(
        "  COSMIC RUNTIME v1.0 — SIMULATION HYPOTHESIS FALSIFICATION SUITE ({:.1} ms)",
        elapsed_ms
    );
    println!(
        "  Mode: {} | Samples: {} | Seed: {}",
        report.mode.as_str(),
        samples,
        seed
    );
    println!("================================================================================");
    for ch in &report.channels {
        println!("\n[{}] ({})", ch.name, ch.category);
        println!("  Observable : {}", ch.observable);
        if ch.category == "empirical-anomaly" {
            println!(
                "  ln(B_10)   : {:+.3}   |   |z| = {:.2}σ",
                ch.log_bayes_factor, ch.sigma
            );
        }
        println!("  Verdict    : {}", ch.verdict);
        println!("  Next-Gen   : {}", ch.next_gen_requirement);
    }
    println!("\n--------------------------------------------------------------------------------");
    println!(
        "  COMBINED EMPIRICAL LOG BAYES FACTOR : {:+.3}  (equiv {:+.2}σ)",
        report.total_empirical_log_bf, report.equivalent_sigma
    );
    println!(
        "  Posterior P(H_sim | D) -> Skeptical(1%): {:.2}% | User({:.0}%): {:.2}% | Bostrom(80%): {:.2}%",
        report.posterior_skeptical_1pct * 100.0,
        report.prior_sim * 100.0,
        report.posterior_user_prior * 100.0,
        report.posterior_bostrom_80pct * 100.0
    );
    println!("  OVERALL VERDICT : {}", report.overall_verdict);
    println!("================================================================================");
}

fn run_single_exp(args: &[String]) {
    let name = args.first().map(String::as_str).unwrap_or("");
    let t0 = Instant::now();
    let json = match name {
        "gzk" => {
            let n = args.get(1).and_then(|v| v.parse().ok()).unwrap_or(20_000);
            let eta = args.get(2).and_then(|v| v.parse().ok()).unwrap_or(0.30);
            run_gzk_lattice_test(n, eta, 42).to_json()
        }
        "bell" => {
            let n = args.get(1).and_then(|v| v.parse().ok()).unwrap_or(15_000);
            let bits = args.get(2).and_then(|v| v.parse().ok()).unwrap_or(24);
            run_bell_chsh_test(n, bits, 42).to_json()
        }
        "holo" | "holometer" => {
            let amp = args.get(1).and_then(|v| v.parse().ok()).unwrap_or(0.0);
            let segs = args.get(2).and_then(|v| v.parse().ok()).unwrap_or(128);
            run_holometer_test(40.0, amp, segs, 42).to_json()
        }
        "diamond" | "null-cone" => {
            let area = args.get(1).and_then(|v| v.parse().ok()).unwrap_or(256.0);
            let shear = args.get(2).and_then(|v| v.parse().ok()).unwrap_or(2.2);
            analyze_null_cone(area, 0.1, shear, 10.5).to_json()
        }
        "qecc" | "adinkra" => {
            let depth = args.get(1).and_then(|v| v.parse().ok()).unwrap_or(3);
            let trials = args.get(2).and_then(|v| v.parse().ok()).unwrap_or(1000);
            run_qecc_adinkra_test(depth, trials, 42).to_json()
        }
        "infodynamics" | "lazy" => {
            let dim = args.get(1).and_then(|v| v.parse().ok()).unwrap_or(10);
            let steps = args.get(2).and_then(|v| v.parse().ok()).unwrap_or(48);
            run_infodynamics_test(dim, steps, 42).to_json()
        }
        _ => {
            eprintln!("Unknown experiment '{}'. Use: gzk | bell | holo | diamond | qecc | infodynamics", name);
            return;
        }
    };
    eprintln!("[exp:{}] completed in {:.2} ms", name, t0.elapsed().as_secs_f64() * 1000.0);
    println!("{}", json);
}

fn run_bench() {
    println!("=== COSMIC RUNTIME v1.0 NATIVE RUST BENCHMARK ===");
    let t1 = Instant::now();
    let gzk = run_gzk_lattice_test(100_000, 0.25, 1337);
    let dt1 = t1.elapsed().as_secs_f64();
    println!(
        "  1) UHECR Cubic-Lattice Monte Carlo : 100,000 events in {:.1} ms ({:.0} events/s) | z={:+.2}σ",
        dt1 * 1000.0,
        100_000.0 / dt1.max(1e-6),
        gzk.z_score_c4
    );

    let t2 = Instant::now();
    let bell = run_bell_chsh_test(50_000, 24, 1337);
    let dt2 = t2.elapsed().as_secs_f64();
    println!(
        "  2) Bell–CHSH ER=EPR Heap + LHV     : 200,000 pairs  in {:.1} ms ({:.0} pairs/s)  | S={:.4}",
        dt2 * 1000.0,
        200_000.0 / dt2.max(1e-6),
        bell.epr_heap_s
    );

    let t3 = Instant::now();
    let holo = run_holometer_test(40.0, 0.75, 256, 1337);
    let dt3 = t3.elapsed().as_secs_f64();
    println!(
        "  3) Holometer Dual 512-pt FFT Welch : 512 FFT frames in {:.1} ms ({:.0} FFTs/s)   | SNR={:+.2}σ",
        dt3 * 1000.0,
        512.0 / dt3.max(1e-6),
        holo.snr_sigma
    );

    let t4 = Instant::now();
    let qecc = run_qecc_adinkra_test(4, 500, 1337);
    let dt4 = t4.elapsed().as_secs_f64();
    println!(
        "  4) HaPPY [[5,1,3]] 625-qubit Tree  : 9,500 erasures in {:.1} ms                 | p_c={:.3}",
        dt4 * 1000.0,
        qecc.critical_erasure_threshold_p
    );

    let t5 = Instant::now();
    let info = run_infodynamics_test(10, 60, 1337);
    let dt5 = t5.elapsed().as_secs_f64();
    println!(
        "  5) 3D 1,000-Shard Lazy Runtime     : 60 ticks       in {:.1} ms                 | {:.1}x compression",
        dt5 * 1000.0,
        info.compression_ratio
    );
}

fn run_demo() {
    println!("=== COSMIC RUNTIME v1.0 DEMO ===");
    let mut rt = CosmicRuntime::new(2026_1126, 1024);
    for id in 1..=8 {
        rt.spawn_shard(id, (id as i32 * 10, 0, 0));
    }
    println!("\n1) Booted 8 spatial shards as cheap Lazy Thunks (zero allocated geometry):");
    print_status(&rt);

    println!("\n2) Querying Shard #1 at LOD 3 (force(thunk) -> commits 64 bits):");
    if let Some(c) = rt.query_shard(1, 3) {
        println!("   commit #{} [{}] hash={:#018x}", c.id, c.label, c.hash);
    }
    println!(
        "   Shard #1 local clock rate: {:.1}%",
        rt.shards[&1].local_clock_rate() * 100.0
    );

    println!("\n3) Allocating ER=EPR Singlet between Shard #1 and Shard #8 (non-spatial heap):");
    let pair_id = rt.entangle(1, 8);
    let spin_a = rt.measure_epr(pair_id, true, 0.0).unwrap();
    let spin_b = rt.measure_epr(pair_id, false, 0.0).unwrap();
    println!(
        "   Pair #{} measured -> Alice={:+} Bob={:+} (Bell anti-correlated, 0 FTL packets)",
        pair_id, spin_a, spin_b
    );

    println!("\n4) Overloading Shard #4 past Bekenstein-Hawking Area Budget (1024 bits):");
    rt.query_shard(4, 7);
    if let ShardState::HorizonAreaHash {
        surface_area_tiles,
        area_hash,
        ..
    } = rt.shards[&4].state
    {
        let ent = rt.shards[&4].horizon_one_loop_entropy().unwrap_or(0.0);
        println!(
            "   Shard #4 COLLAPSED -> HORIZON AREA-HASH (area_tiles={}, hash={:#018x})",
            surface_area_tiles, area_hash
        );
        println!(
            "   One-loop Schwarzschild entropy (A/4G + (106/45) ln s): {:.2} (coeff={:.4})",
            ent, SEN_ONE_LOOP_COEFF
        );
        println!(
            "   Shard #4 CPU tick throttled to {:.1}% (Gravitational Time Dilation!)",
            rt.shards[&4].local_clock_rate() * 100.0
        );
    }

    println!("\n5) Running Infodynamics GC Compactor (2 sweeps):");
    rt.run_infodynamics_gc();
    let (reclaimed_bits, reclaimed_pairs) = rt.run_infodynamics_gc();
    println!(
        "   Reclaimed {} unused mipmap bits & {} resolved EPR heap entries.",
        reclaimed_bits, reclaimed_pairs
    );
    print_status(&rt);

    println!("\n6) Null-Cone Causal Diamond Check (Chandrasekaran 2026 / arXiv:2611.34924):");
    let mut diamond = CausalDiamond::new(256.0, 0.1, 10.5);
    println!(
        "   Shear-free clock ū* = {:.3} <= bound {:.2} (admitted={})",
        diamond.clock_reading(),
        diamond.max_clock_bound,
        diamond.is_admitted()
    );
    diamond.shear_sq = 4.5;
    println!(
        "   With Raychaudhuri shear σ²=4.5 -> delayed clock ū* = {:.3} (admitted={})",
        diamond.clock_reading(),
        diamond.is_admitted()
    );
    let (re, im) = graviton_pair_amplitude(256.0, 5000);
    println!(
        "   Nonperturbative graviton pair loop Li_2(e^{{-2i/s}})/(2s^2) = {:.3e} {:+.3e}i (finite!)",
        re, im
    );
    let res = er_epr_null_residual(&[vec![0.7, 0.1], vec![0.1, 0.7]]);
    println!(
        "   ER=EPR wormhole vs. entangled-caps null residual = {:.2e}",
        res
    );

    println!("\n7) Quick Falsification Suite Snapshot (run `crun prove` for full report):");
    let report = run_full_proof_suite(SimulationMode::RealWorldBaseline, 2000, 0.25, 42);
    println!(
        "   Baseline ln(B_10) = {:+.2} | Verdict: {}",
        report.total_empirical_log_bf, report.overall_verdict
    );
}

fn run_repl() {
    let mut rt = CosmicRuntime::new(42, 1024);
    for id in 1..=6 {
        rt.spawn_shard(id, (id as i32 * 5, 0, 0));
    }
    println!(
        "COSMIC RUNTIME REPL v1.0 — commands:\n  \
         query <id> <lod> | epr | sync <a> <b> | gc | diamond <shear_sq> | pair <s> | prove [baseline|lattice|holo] | stats | log | quit"
    );
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    loop {
        print!("crun> ");
        let _ = stdout.flush();
        let mut line = String::new();
        if stdin.lock().read_line(&mut line).unwrap_or(0) == 0 {
            break;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }
        match parts[0] {
            "quit" | "exit" => break,
            "stats" => print_status(&rt),
            "query" if parts.len() >= 3 => {
                if let (Ok(id), Ok(lod)) = (parts[1].parse::<u32>(), parts[2].parse::<u8>()) {
                    let committed = rt.query_shard(id, lod).map(|c| (c.id, c.label.clone()));
                    match committed {
                        Some((cid, label)) => println!(
                            "  commit #{} [{}] clock_rate={:.1}%",
                            cid,
                            label,
                            rt.shards[&id].local_clock_rate() * 100.0
                        ),
                        None => println!("  unknown shard {}", id),
                    }
                }
            }
            "epr" => {
                let p = rt.entangle(1, 2);
                let a = rt.measure_epr(p, true, 0.0).unwrap();
                let b = rt.measure_epr(p, false, 0.0).unwrap();
                println!("  EPR pair #{} -> Alice={:+} Bob={:+}", p, a, b);
            }
            "sync" if parts.len() >= 3 => {
                if let (Ok(a), Ok(b)) = (parts[1].parse::<u32>(), parts[2].parse::<u32>()) {
                    if rt.sync_shards(a, b) {
                        println!("  CRDT vector clocks merged {} -> {}", a, b);
                    } else {
                        println!("  invalid shard ids");
                    }
                }
            }
            "gc" => {
                let (bits, pairs) = rt.run_infodynamics_gc();
                println!("  GC reclaimed {} bits, {} EPR pairs", bits, pairs);
            }
            "diamond" if parts.len() >= 2 => {
                if let Ok(sh) = parts[1].parse::<f64>() {
                    let mut d = CausalDiamond::new(256.0, 0.1, 10.5);
                    d.shear_sq = sh.max(0.0);
                    println!(
                        "  CausalDiamond(s=256, σ²={:.2}) -> ū*={:.3} (bound={:.2}, admitted={}) | 1-loop S={:.2}",
                        d.shear_sq,
                        d.clock_reading(),
                        d.max_clock_bound,
                        d.is_admitted(),
                        d.one_loop_entropy()
                    );
                }
            }
            "pair" if parts.len() >= 2 => {
                if let Ok(s) = parts[1].parse::<f64>() {
                    let (re, im) = graviton_pair_amplitude(s, 4000);
                    println!("  Li_2(e^{{-2i/{:.1}}}) / (2s^2) = {:.4e} {:+.4e}i", s, re, im);
                }
            }
            "prove" => {
                let mode_str = parts.get(1).copied().unwrap_or("baseline");
                let report = run_full_proof_suite(SimulationMode::parse(mode_str), 4000, 0.25, 42);
                println!(
                    "  [{}] ln(B_10)={:+.3} ({:+.2}σ) | P_post(25%)={:.1}% | {}",
                    report.mode.as_str(),
                    report.total_empirical_log_bf,
                    report.equivalent_sigma,
                    report.posterior_user_prior * 100.0,
                    report.overall_verdict
                );
            }
            "log" => {
                for c in rt.log.recent(8) {
                    println!(
                        "  #{:03} shard={} bits={} {}",
                        c.id, c.shard_id, c.bits_committed, c.label
                    );
                }
            }
            _ => println!(
                "  commands: query <1-6> <1-8> | epr | sync <a> <b> | gc | diamond <shear_sq> | pair <s> | prove [baseline|lattice|holo] | stats | log | quit"
            ),
        }
    }
}

fn content_type_for(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" | "htm" => "text/html; charset=utf-8",
        "js" | "mjs" => "application/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "wasm" => "application/wasm",
        "json" => "application/json; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        _ => "application/octet-stream",
    }
}

fn resolve_docs_path(raw_target: &str) -> Option<PathBuf> {
    let clean = raw_target.split('?').next().unwrap_or("/");
    let rel = clean.trim_start_matches('/');
    let rel = if rel.is_empty() { "index.html" } else { rel };
    if rel.contains("..") {
        return None;
    }
    let root = fs::canonicalize("docs").ok()?;
    let candidate = fs::canonicalize(root.join(rel)).ok()?;
    if candidate.starts_with(&root) && candidate.is_file() {
        Some(candidate)
    } else {
        None
    }
}

fn run_serve(port: u16) {
    if !Path::new("docs/index.html").is_file() {
        eprintln!("Could not find docs/index.html. Run from the repo root!");
        return;
    }
    let addr = format!("0.0.0.0:{}", port);
    let listener = TcpListener::bind(&addr).expect("failed to bind TCP port");
    println!(
        "Serving Cosmic Runtime 3D Atlas + Rust WASM Proof Lab at:\n  Atlas    : http://localhost:{}/\n  ProofLab : http://localhost:{}/lab.html",
        port, port
    );
    println!("(Open http://<your-mac-ip>:{} in iPad Safari over local Wi-Fi!)", port);

    for stream in listener.incoming().flatten() {
        let mut s = stream;
        let mut req_buf = [0u8; 2048];
        let n = s.read(&mut req_buf).unwrap_or(0);
        let req_line = String::from_utf8_lossy(&req_buf[..n]);
        let target = req_line
            .lines()
            .next()
            .and_then(|l| l.split_whitespace().nth(1))
            .unwrap_or("/");

        match resolve_docs_path(target) {
            Some(path) => match fs::read(&path) {
                Ok(body) => {
                    let mime = content_type_for(&path);
                    let header = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n",
                        mime,
                        body.len()
                    );
                    let _ = s.write_all(header.as_bytes());
                    let _ = s.write_all(&body);
                }
                Err(_) => {
                    let _ = s.write_all(b"HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                }
            },
            None => {
                let body = b"404 Not Found";
                let header = format!(
                    "HTTP/1.1 404 Not Found\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = s.write_all(header.as_bytes());
                let _ = s.write_all(body);
            }
        }
        let _ = s.flush();
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("auger") => run_auger_cmd(&args[2..]),
        Some("prob") => run_prob_cmd(&args[2..]),
        Some("prove") => run_prove(&args[2..]),
        Some("exp") => run_single_exp(&args[2..]),
        Some("bench") => run_bench(),
        Some("demo") => run_demo(),
        Some("repl") => run_repl(),
        Some("serve") => {
            let port = args.get(2).and_then(|p| p.parse().ok()).unwrap_or(8080);
            run_serve(port);
        }
        _ => print_help(),
    }
}
