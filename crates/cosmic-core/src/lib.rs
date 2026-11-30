pub mod causal;
pub mod experiments;
pub mod heap;
pub mod math;
pub mod null_cone;
pub mod shard;

use std::collections::BTreeMap;

use causal::{CausalCommit, CausalLog};
use heap::{BornSampler, EntanglementHeap};
use shard::{ShardState, SpatialShard};

/// Summary telemetry snapshot of the simulated universe runtime.
#[derive(Debug, Clone)]
pub struct RuntimeTelemetry {
    pub shard_count: usize,
    pub lazy_shards: usize,
    pub committed_shards: usize,
    pub black_hole_horizons: usize,
    pub active_epr_pairs: usize,
    pub total_commits: usize,
    pub total_committed_bits: u64,
    pub total_gc_reclaimed_bits: u64,
    pub cumulative_landauer_heat: f64,
}

/// Top-level Universe Runtime:
/// `Universe = (Seed, CausalLog, EntanglementHeap, SpatialShards, BornSampler)`
pub struct CosmicRuntime {
    pub seed: u64,
    pub default_area_budget: u64,
    pub sampler: BornSampler,
    pub log: CausalLog,
    pub heap: EntanglementHeap,
    pub shards: BTreeMap<u32, SpatialShard>,
    pub gc_reclaimed_bits: u64,
    pub cumulative_landauer_heat: f64,
}

impl CosmicRuntime {
    pub fn new(seed: u64, default_area_budget: u64) -> Self {
        Self {
            seed,
            default_area_budget,
            sampler: BornSampler::from_seed(seed),
            log: CausalLog::new(),
            heap: EntanglementHeap::new(),
            shards: BTreeMap::new(),
            gc_reclaimed_bits: 0,
            cumulative_landauer_heat: 0.0,
        }
    }

    pub fn spawn_shard(&mut self, id: u32, coords: (i32, i32, i32)) {
        let shard_seed = self.seed ^ ((id as u64).wrapping_mul(0x517cc1b727220a95));
        self.shards.insert(
            id,
            SpatialShard::new_lazy(id, coords, shard_seed, self.default_area_budget),
        );
    }

    /// Query a spatial shard at a requested Level of Detail (1..=8).
    /// Forces lazy thunks into classical records and triggers horizon collapse past the area bound.
    pub fn query_shard(&mut self, shard_id: u32, lod: u8) -> Option<&CausalCommit> {
        let shard = self.shards.get_mut(&shard_id)?;
        let (bits, heat) = shard.query(lod, &mut self.sampler);
        let clock = shard.clock.clone();
        let is_bh = matches!(shard.state, ShardState::HorizonAreaHash { .. });
        self.cumulative_landauer_heat += heat;
        let label = if is_bh {
            format!("HORIZON_HASH_COMMIT shard={} lod={}", shard_id, lod)
        } else {
            format!("FORCE_THUNK shard={} lod={}", shard_id, lod)
        };
        Some(self.log.append(shard_id, clock, label, bits))
    }

    /// Allocates an ER=EPR entangled singlet shared between two distant shards.
    pub fn entangle(&mut self, shard_a: u32, shard_b: u32) -> u64 {
        self.heap.allocate_singlet(shard_a, shard_b)
    }

    /// Measures one wing of an entangled EPR pair directly in the non-spatial heap.
    pub fn measure_epr(&mut self, pair_id: u64, is_a: bool, theta_rad: f64) -> Option<i8> {
        let spin = self.heap.measure(pair_id, is_a, theta_rad, &mut self.sampler)?;
        let shard_id = if is_a { 1 } else { 2 };
        let clock = self
            .shards
            .get_mut(&shard_id)
            .map(|s| {
                s.clock.increment(shard_id);
                s.clock.clone()
            })
            .unwrap_or_default();
        self.cumulative_landauer_heat += std::f64::consts::LN_2;
        self.log.append(
            shard_id,
            clock,
            format!(
                "EPR_SAMPLE pair={} wing={} spin={:+}",
                pair_id,
                if is_a { "A" } else { "B" },
                spin
            ),
            1,
        );
        Some(spin)
    }

    /// Syncs causal vector clocks between two shards (simulating a speed-of-light c message).
    pub fn sync_shards(&mut self, from_id: u32, to_id: u32) -> bool {
        let from_clock = match self.shards.get(&from_id) {
            Some(s) => s.clock.clone(),
            None => return false,
        };
        if let Some(target) = self.shards.get_mut(&to_id) {
            target.clock.merge(&from_clock);
            target.clock.increment(to_id);
            let merged = target.clock.clone();
            self.log
                .append(to_id, merged, format!("CRDT_SYNC {}->{}", from_id, to_id), 2);
            return true;
        }
        false
    }

    /// Runs one pass of the Infodynamics Garbage Collector across all shards and the EPR heap.
    pub fn run_infodynamics_gc(&mut self) -> (u64, usize) {
        let mut reclaimed_bits = 0u64;
        for shard in self.shards.values_mut() {
            reclaimed_bits += shard.run_gc_pass();
        }
        let reclaimed_pairs = self.heap.compact_resolved();
        self.gc_reclaimed_bits += reclaimed_bits;
        (reclaimed_bits, reclaimed_pairs)
    }

    pub fn telemetry(&self) -> RuntimeTelemetry {
        let mut lazy = 0;
        let mut committed = 0;
        let mut horizons = 0;
        for shard in self.shards.values() {
            match shard.state {
                ShardState::LazyThunk { .. } => lazy += 1,
                ShardState::CommittedMipmap { .. } => committed += 1,
                ShardState::HorizonAreaHash { .. } => horizons += 1,
            }
        }
        RuntimeTelemetry {
            shard_count: self.shards.len(),
            lazy_shards: lazy,
            committed_shards: committed,
            black_hole_horizons: horizons,
            active_epr_pairs: self.heap.active_count(),
            total_commits: self.log.len(),
            total_committed_bits: self.log.total_bits(),
            total_gc_reclaimed_bits: self.gc_reclaimed_bits,
            cumulative_landauer_heat: self.cumulative_landauer_heat,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::experiments::bayesian::{run_full_proof_suite, SimulationMode};
    use crate::experiments::bell_chsh::{run_bell_chsh_test, TSIRELSON_BOUND};
    use crate::experiments::gzk_lattice::run_gzk_lattice_test;
    use crate::experiments::holometer::run_holometer_test;
    use crate::experiments::infodynamics::run_infodynamics_test;
    use crate::experiments::qecc_adinkra::run_qecc_adinkra_test;
    use crate::math::Complex;
    use crate::null_cone::{
        er_epr_complex_residual, er_epr_null_residual, graviton_pair_amplitude,
        one_loop_schwarzschild_entropy, CausalDiamond, ShearProfile, SEN_ONE_LOOP_COEFF,
    };

    #[test]
    fn epr_singlet_is_strictly_anticorrelated_at_same_angle() {
        let mut rt = CosmicRuntime::new(42, 4096);
        rt.spawn_shard(1, (-100, 0, 0));
        rt.spawn_shard(2, (100, 0, 0));

        for _ in 0..64 {
            let pair = rt.entangle(1, 2);
            let spin_a = rt.measure_epr(pair, true, 0.0).unwrap();
            let spin_b = rt.measure_epr(pair, false, 0.0).unwrap();
            assert_eq!(spin_a, -spin_b, "Singlet wings must be anti-correlated");
        }

        let (_, compacted) = rt.run_infodynamics_gc();
        assert_eq!(compacted, 64);
        assert_eq!(rt.heap.active_count(), 0);
    }

    #[test]
    fn overloading_area_budget_collapses_shard_into_black_hole_horizon() {
        let mut rt = CosmicRuntime::new(7, 1024);
        rt.spawn_shard(1, (0, 0, 0));
        assert!((rt.shards[&1].local_clock_rate() - 1.0).abs() < 1e-6);

        rt.query_shard(1, 7);
        assert!(matches!(
            rt.shards[&1].state,
            ShardState::HorizonAreaHash { .. }
        ));
        assert!(rt.shards[&1].local_clock_rate() < 0.1);
        let s_ent = rt.shards[&1].horizon_one_loop_entropy().unwrap();
        assert!(s_ent > 1024.0);
    }

    #[test]
    fn causal_vector_clocks_detect_concurrency_and_merge() {
        let mut rt = CosmicRuntime::new(99, 4096);
        rt.spawn_shard(1, (-10, 0, 0));
        rt.spawn_shard(2, (10, 0, 0));

        rt.query_shard(1, 2);
        rt.query_shard(2, 2);
        assert!(rt.shards[&1].clock.is_concurrent_with(&rt.shards[&2].clock));

        rt.sync_shards(1, 2);
        assert!(rt.shards[&1].clock.happened_before(&rt.shards[&2].clock));
    }

    #[test]
    fn infodynamics_gc_reclaims_unreferenced_mipmap_bits() {
        let mut rt = CosmicRuntime::new(123, 8192);
        rt.spawn_shard(1, (0, 0, 0));
        rt.query_shard(1, 4);
        let (r1, _) = rt.run_infodynamics_gc();
        assert_eq!(r1, 0);
        let (r2, _) = rt.run_infodynamics_gc();
        assert_eq!(r2, 64);
    }

    #[test]
    fn null_cone_shear_delays_clock_and_numerical_quadrature_matches_analytic() {
        let mut d = CausalDiamond::new(100.0, 0.1, 8.0);
        let base_clock = d.clock_reading();
        assert!(d.is_admitted());

        d.shear_sq = 6.0;
        let delayed_clock = d.clock_reading();
        let num_clock = d.clock_reading_profile(ShearProfile::Constant);
        assert!((delayed_clock - num_clock).abs() < 1e-9);
        assert!(delayed_clock > base_clock);
        assert!(!d.is_admitted());
    }

    #[test]
    fn graviton_pair_amplitude_converges_and_complex_er_epr_residual_vanishes() {
        let (re1, im1) = graviton_pair_amplitude(50.0, 200);
        let (re2, im2) = graviton_pair_amplitude(50.0, 2000);
        assert!((re1 - re2).abs() < 1e-5);
        assert!((im1 - im2).abs() < 1e-5);

        let n_m = vec![vec![0.6, 0.2], vec![0.2, 0.75]];
        assert!(er_epr_null_residual(&n_m) < 1e-12);

        let c_m = vec![
            vec![Complex::new(0.5, 0.3), Complex::new(-0.2, 0.4)],
            vec![Complex::new(0.1, -0.6), Complex::new(0.8, 0.2)],
        ];
        assert!(er_epr_complex_residual(&c_m) < 1e-12);

        let ent = one_loop_schwarzschild_entropy(1000.0);
        let expected = 1000.0 + SEN_ONE_LOOP_COEFF * 1000.0_f64.ln();
        assert!((ent - expected).abs() < 1e-9);
    }

    #[test]
    fn gzk_lattice_distinguishes_isotropic_sky_from_cubic_grid() {
        let iso = run_gzk_lattice_test(6000, 0.0, 777);
        assert!(iso.z_score_c4.abs() < 3.5, "Isotropic sky should stay near K_4=0.6");

        let lat = run_gzk_lattice_test(6000, 0.45, 777);
        assert!(
            lat.z_score_c4 > 5.0,
            "Cubic lattice coupling eta=0.45 must exceed 5 sigma, got {}",
            lat.z_score_c4
        );
        assert!(lat.log_bayes_factor > 12.0);
    }

    #[test]
    fn bell_chsh_heap_violates_bell_bound_while_lhv_respects_it() {
        let res = run_bell_chsh_test(6000, 24, 2026);
        assert!(res.lhv_s <= 2.05, "LHV must stay below 2, got {}", res.lhv_s);
        assert!(
            (res.epr_heap_s - TSIRELSON_BOUND).abs() < 0.08,
            "ER=EPR heap must match Tsirelson 2*sqrt(2), got {}",
            res.epr_heap_s
        );
        assert!(res.no_signaling_bias < 0.03);
    }

    #[test]
    fn holometer_fft_separates_null_from_correlated_holographic_shear() {
        let null = run_holometer_test(40.0, 0.0, 96, 101);
        assert!(null.snr_sigma.abs() < 3.5);
        assert!(null.log_bayes_factor < 0.0);

        let sig = run_holometer_test(40.0, 0.9, 96, 101);
        assert!(sig.snr_sigma > 5.0, "Expected >5 sigma FFT cross-PSD, got {}", sig.snr_sigma);
        assert!(sig.log_bayes_factor > 10.0);
    }

    #[test]
    fn adinkra_code_is_doubly_even_self_dual_and_happy_threshold_is_half() {
        let q = run_qecc_adinkra_test(3, 400, 55);
        assert!(q.adinkra_self_dual_verified);
        assert!(q.adinkra_doubly_even_verified);
        assert!((q.adinkra_single_bit_recovery_rate - 1.0).abs() < 1e-9);
        assert!((q.adinkra_double_bit_detect_rate - 1.0).abs() < 1e-9);
        assert!(q.fidelity_at_p35 > 0.85);
        assert!(q.fidelity_at_p65 < 0.15);
        assert!((q.critical_erasure_threshold_p - 0.5).abs() < 0.08);
    }

    #[test]
    fn infodynamics_lazy_engine_achieves_huge_compression_and_gr_dilation_fit() {
        let info = run_infodynamics_test(8, 36, 999);
        assert!(info.compression_ratio > 20.0);
        assert!(info.black_holes_formed >= 1);
        assert!(info.schwarzschild_r_squared > 0.99);
    }

    #[test]
    fn bayesian_suite_distinguishes_baseline_from_anomaly_modes() {
        let base = run_full_proof_suite(SimulationMode::RealWorldBaseline, 4000, 0.25, 42);
        let lat = run_full_proof_suite(SimulationMode::LatticeAnomaly, 4000, 0.25, 42);
        let holo = run_full_proof_suite(SimulationMode::HolographicAnomaly, 4000, 0.25, 42);
        assert!(base.total_empirical_log_bf < 0.0);
        assert!(lat.total_empirical_log_bf > 10.0);
        assert!(holo.total_empirical_log_bf > 10.0);
        assert!(base.to_json().starts_with('{'));
    }

    #[test]
    fn real_pierre_auger_2022_catalog_ingests_and_runs_exposure_corrected_scan() {
        use crate::experiments::real_auger::analyze_real_auger;
        let res = analyze_real_auger(None, 32.0, 200, 2026);
        assert_eq!(res.total_catalog_events, 2635);
        assert_eq!(res.events_used, 2635);
        assert!(res.e_max_eev > 160.0);
        assert!(res.post_trial_p_value > 0.0 && res.post_trial_p_value <= 1.0);
        assert!(res.lattice_upper_bound_m > 0.0 && res.lattice_upper_bound_m < 1e-24);
        assert!(res.to_json().starts_with('{'));
    }

    #[test]
    fn monte_carlo_simulation_probability_responds_to_presets_and_real_data() {
        use crate::experiments::sim_probability::{run_simulation_probability_mc, SimProbParams};
        let skeptic = run_simulation_probability_mc(SimProbParams::preset(2, -1.5), 42);
        let consensus = run_simulation_probability_mc(SimProbParams::preset(0, -1.5), 42);
        let bostrom = run_simulation_probability_mc(SimProbParams::preset(3, -1.5), 42);
        assert!(skeptic.posterior_median < consensus.posterior_median);
        assert!(consensus.posterior_median < bostrom.posterior_median);
        assert!(consensus.ci95_low < consensus.posterior_median);
        assert!(consensus.posterior_median < consensus.ci95_high);
        assert!(consensus.real_data_shift_pp < 0.0, "Real null data should pull down naive-grid odds");
        assert!(consensus.to_json().starts_with('{'));
    }

    #[test]
    fn ligo_gw150914_detects_real_merger_and_injected_echo_comb() {
        use crate::experiments::ligo_echoes::run_ligo_echo_test;
        let real = run_ligo_echo_test(0.0);
        assert!(real.merger_peak_snr > 8.0, "Expected strong real GW150914 merger SNR, got {}", real.merger_peak_snr);
        assert!(
            (real.best_h1_l1_lag_ms - 6.9).abs() < 2.5,
            "Expected H1-L1 light travel lag near +6.9 ms, got {:.2} ms",
            real.best_h1_l1_lag_ms
        );
        assert!(real.to_json().starts_with('{'));

        let inj = run_ligo_echo_test(0.30);
        assert!(
            inj.snr_at_predicted_dt > real.snr_at_predicted_dt + 2.5,
            "Injected echo comb at 0.2925s should boost SNR: real={}, inj={}",
            real.snr_at_predicted_dt,
            inj.snr_at_predicted_dt
        );
    }

    #[test]
    fn planck_pr3_real_cmb_reproduces_quadrupole_deficit_and_lcdm_peaks() {
        use crate::experiments::planck_cmb::run_planck_cmb_test;
        let cmb = run_planck_cmb_test(0.0, 2026);
        assert!(cmb.total_points > 140);
        assert!((cmb.quadrupole_obs_uk2 - 225.9).abs() < 5.0);
        assert!(cmb.quadrupole_ratio < 0.30);
        assert!(cmb.high_ell_reduced_chi2 > 0.3 && cmb.high_ell_reduced_chi2 < 3.5);
        assert!(cmb.to_json().starts_with('{'));
    }

    #[test]
    fn fullsky_uhecr_fuses_real_auger_and_telescope_array_both_hemispheres() {
        use crate::experiments::fullsky_uhecr::run_fullsky_uhecr_test;
        let fs = run_fullsky_uhecr_test(57.0, 120, 2026);
        assert!(fs.auger_events > 300);
        assert_eq!(fs.ta_events, 72);
        assert!(fs.dec_min_deg < -80.0 && fs.dec_max_deg > 75.0);
        assert!(fs.sky_coverage_pct > 95.0);
        assert!(fs.to_json().starts_with('{'));
    }

    #[test]
    fn quantum_rng_passes_real_nist_beacon_and_catches_flawed_prng() {
        use crate::experiments::quantum_rng::run_quantum_rng_test;
        let real = run_quantum_rng_test(None, false);
        assert_eq!(real.total_bits, 16_384);
        assert!(real.monobit_z.abs() < 4.0);
        assert!(real.lz78_incompressibility_ratio > 0.90);

        let flawed = run_quantum_rng_test(None, true);
        assert!(flawed.max_autocorr_z > 5.0 || flawed.fft_z.abs() > 4.0);
        assert!(flawed.log_bayes_factor_prng_glitch > 10.0);
        assert!(real.to_json().starts_with('{'));
    }

    #[test]
    fn alpha_drift_ingests_real_king_webb_2012_keck_vlt_catalog() {
        use crate::experiments::alpha_drift::run_alpha_drift_test;
        let a = run_alpha_drift_test(true, true);
        assert!(a.total_absorbers >= 290);
        assert!(a.keck_count >= 135 && a.vlt_count >= 150);
        assert!(a.keck_mean_1e5 < 0.0 && a.vlt_mean_1e5 > 0.0, "Famous Keck<0 / VLT>0 split");
        assert!(a.dipole_amp_1e5 > 0.5);
        assert!(a.to_json().starts_with('{'));
    }

    #[test]
    fn cosmic_web_3d_fft_ingests_real_10000_2mrs_galaxies() {
        use crate::experiments::cosmic_web_fft::run_cosmic_web_fft_test;
        let web = run_cosmic_web_fft_test(220.0, 12, 2026);
        assert_eq!(web.total_galaxies_catalog, 10_000);
        assert!(web.galaxies_in_box > 5_000);
        assert_eq!(web.pk_shells.len(), 12);
        assert!(web.to_json().starts_with('{'));
    }

    #[test]
    fn future_breakthrough_switchboard_escalates_from_baseline_to_red_pill() {
        use crate::experiments::future_breakthroughs::run_future_breakthroughs;
        let base = run_future_breakthroughs(0, 10_000, -10.99, 2026);
        let sim2045 = run_future_breakthroughs(1 << 2, 10_000, -10.99, 2026);
        let full = run_future_breakthroughs(0xff, 10_000, -10.99, 2026);
        assert!(base.posterior_median < 0.25, "baseline should stay modest");
        assert!(
            sim2045.posterior_median > 0.75,
            "breaking Kipping non-spawner penalty must surge P(Sim)"
        );
        assert!(
            full.posterior_median > 0.98,
            "all 8 breakthroughs must drive P(Sim) > 98%"
        );
        assert!(full.to_json().starts_with('{'));
    }

    #[test]
    fn reality_sandbox_game_runs_lazy_culling_gc_and_breach_mechanics() {
        use crate::experiments::reality_sandbox::SandboxEngine;
        let mut eng = SandboxEngine::new(0, 20261127);
        assert!(!eng.game_over);
        for _ in 0..30 {
            eng.step();
        }
        assert!(eng.lazy_compression > 1.5, "lazy culling should compress shards");
        eng.trigger_gc_sweep();
        assert!(eng.gc_reclaimed_total > 0);
        eng.set_config(true, 4, 6, 0.35);
        eng.fire_cosmic_rays(0.5, 0.5, 10);
        assert!(eng.rays.iter().any(|r| r.snapped), "4-bit grid must snap cosmic rays");
        eng.trigger_forced_breach();
        assert!(eng.suspicion_sigma >= 5.0);
        assert!(eng.to_json().starts_with('{'));
    }

    #[test]
    fn fermi_grb090510_real_photons_constrain_speed_of_light_and_catch_injection() {
        use crate::experiments::fermi_grb::run_fermi_grb_test;
        let real = run_fermi_grb_test(0.0, 2026);
        assert!(real.total_photons_catalog >= 600);
        assert!(real.prompt_photons_used >= 200);
        assert!(real.eqg1_lower_bound_gev > 1e17);
        assert!(real.to_json().starts_with('{'));

        let inj = run_fermi_grb_test(1.5, 2026);
        assert!(inj.z_score > 4.0, "synthetic pixel dispersion must trigger >4σ");
    }

    #[test]
    fn wmap9_real_fullsky_cmb_reproduces_axis_of_evil_quadrupole_octupole_alignment() {
        use crate::experiments::cmb_axis_evil::run_cmb_axis_evil_test;
        let cmb = run_cmb_axis_evil_test(2026);
        assert_eq!(cmb.pixels_analyzed, 3072);
        assert!(cmb.d2_quadrupole_uk2 > 150.0 && cmb.d2_quadrupole_uk2 < 400.0);
        assert!(cmb.d3_octupole_uk2 > 700.0 && cmb.d3_octupole_uk2 < 1400.0);
        assert!(
            cmb.alignment_angle_deg < 25.0,
            "Real WMAP 9yr Quadrupole & Octupole must show Axis of Evil alignment, got {:.1}°",
            cmb.alignment_angle_deg
        );
        assert!(cmb.to_json().starts_with('{'));
    }

    #[test]
    fn ligo_three_black_hole_coherent_stack_detects_real_mergers_and_faint_echo_injection() {
        use crate::experiments::ligo_stack::run_ligo_stack_test;
        let pure = run_ligo_stack_test(0.0);
        assert_eq!(pure.events_stacked, 3);
        assert!(pure.events[0].merger_snr > 8.0);
        assert!(pure.reflectivity_upper_bound_95 < 0.16);
        assert!(pure.to_json().starts_with('{'));

        let inj = run_ligo_stack_test(0.18);
        assert!(
            inj.stacked_snr_at_x1 > 4.0,
            "Coherent 3-event stack must amplify injected echoes above 4σ, got {:.2}σ",
            inj.stacked_snr_at_x1
        );
    }

    #[test]
    fn carbon_kipping_theorem_strictly_respects_50pct_ceiling_across_all_worlds() {
        use crate::experiments::sim_probability::{run_simulation_probability_mc, SimProbParams};
        let mut p = SimProbParams::preset(1, -1.5);
        p.worlds = 50_000;
        p.log10_sims_median = 5.0; // even with 100,000 child sims per civ!
        let rep = run_simulation_probability_mc(p, 2026);
        assert!(
            rep.max_prior_world < 0.50,
            "Exact Kipping non-spawner prior must NEVER reach 50%, got {:.6}",
            rep.max_prior_world
        );
        assert!(
            rep.prior_median > 0.45 && rep.prior_median < 0.50,
            "Kipping indifference asymptote must approach 50% from below, got {:.4}",
            rep.prior_median
        );
    }

    #[test]
    fn carbon_wilks_3dof_chi2_prevents_alpha_dipole_significance_inflation() {
        use crate::experiments::alpha_drift::run_alpha_drift_test;
        use crate::math::chi2_dof3_equiv_sigma;
        let z22 = chi2_dof3_equiv_sigma(22.0);
        assert!(
            (z22 - 3.993).abs() < 0.02,
            "Delta-chi2=22 with 3 DOF must equal 3.99σ (not sqrt(22)=4.69σ), got {:.3}σ",
            z22
        );
        let a = run_alpha_drift_test(true, true);
        assert!(
            a.dipole_sigma < a.dipole_delta_chi2.sqrt() - 0.5,
            "3-DOF dipole sigma ({:.2}) must be strictly below 1-DOF sqrt(Δχ²) ({:.2})",
            a.dipole_sigma,
            a.dipole_delta_chi2.sqrt()
        );
    }

    #[test]
    fn carbon_ten_dataset_waterfall_responds_to_stealth_and_naive_channels() {
        use crate::experiments::sim_probability::{
            run_simulation_probability_mc_with_channels, SimProbParams, TenDatasetEvidence,
        };
        let mut p = SimProbParams::preset(0, -1.4);
        p.worlds = 20_000;
        let base_ev = TenDatasetEvidence::from_totals(-14.0, 0.0);
        let boost_ev = TenDatasetEvidence {
            wmap_axis_evil: 2.0,
            planck_cmb_box: 1.5,
            ..base_ev
        };
        let r0 = run_simulation_probability_mc_with_channels(p, base_ev, 99);
        let r1 = run_simulation_probability_mc_with_channels(p, boost_ev, 99);
        assert_eq!(r0.waterfall.len(), 12);
        assert!(
            r1.posterior_median > r0.posterior_median + 0.15,
            "Positive stealth/topology evidence must raise posterior: r0={:.3}, r1={:.3}",
            r0.posterior_median,
            r1.posterior_median
        );
    }

    #[test]
    fn carbon_sandbox_resets_combo_on_expired_orb_and_tracks_landauer_heat() {
        use crate::experiments::reality_sandbox::{EnergyOrb, SandboxEngine};
        let mut eng = SandboxEngine::new(0, 777);
        eng.orbs.push(EnergyOrb { x: 0.5, y: 0.5, ttl: 20 });
        assert!(eng.collect_orb_at(0.5, 0.5));
        assert!(eng.combo >= 2);
        // Spawn an orb that expires in 1 tick without collection -> combo must reset to 1!
        eng.orbs.push(EnergyOrb { x: 0.2, y: 0.2, ttl: 1 });
        eng.step();
        assert_eq!(eng.combo, 1, "Missed coolant orb must reset combo streak to 1x");

        // Without black-hole horizon sinks, classical observer records emit positive Landauer heat
        eng.black_holes.clear();
        eng.trigger_gc_sweep();
        assert!(eng.landauer_heat_total > 0.0, "Irreversible erasure without BH sink must emit Landauer kT ln 2 heat");
        assert!(eng.to_json().contains("\"landauer_heat_kt\":"));
    }

    #[test]
    fn carbon_healpix_equal_area_antipode_pairing_is_exact_without_polar_bias() {
        use crate::experiments::cmb_axis_evil::build_healpix_antipode_map;
        use crate::math::Rng;
        let mut rng = Rng::from_seed(12345);
        // Generate 1,000 uniform S^2 vectors paired with exact negatives -> dot must be -1.0
        let mut pts = Vec::with_capacity(2000);
        for _ in 0..1000 {
            let v = rng.next_unit_vec3();
            pts.push((v[0], v[1], v[2]));
            pts.push((-v[0], -v[1], -v[2]));
        }
        let anti = build_healpix_antipode_map(&pts);
        for (i, &j) in anti.iter().enumerate() {
            let (ax, ay, az) = pts[i];
            let (bx, by, bz) = pts[j];
            let dot = ax * bx + ay * by + az * bz;
            assert!(dot < -0.999999, "Antipode must point opposite on S^2, got dot={}", dot);
        }
    }
}
