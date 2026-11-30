//! Playable 60-FPS Pure-Rust Universe Runtime Video Game & God-Mode Sandbox.
//!
//! You ARE the Cosmic Architect running a live 24x24 universe shard grid under finite GPU/FLOPS,
//! Landauer thermodynamic heat, Bekenstein black-hole horizons, ER=EPR entangled heap pairs,
//! Beane cosmic-ray cubic lattice detection, and NIST PRNG audits.
//!
//! Two playable modes:
//! - `0` (**Architect Survival**): Civilizations escalate through 6 Eras (Starlight -> Telescopes
//!   -> LIGO & Colliders -> 4pi Cosmic Ray Arrays -> Quantum Computers -> Singularity AI). Balance
//!   Lazy Culling, Grid Bits, RNG Quality, Time Dilation, and Infodynamics GC sweeps so Server Heat
//!   never melts (100%) and Simulated Physicists never reach a 5.0σ Simulation Breach!
//! - `1` (**God-Mode Sandbox**): Infinite creative playground with no game over.

use std::f64::consts::PI;

use crate::math::{json_f64, json_str, Rng};

pub const GRID_N: usize = 24;

#[derive(Debug, Clone)]
pub struct Observer {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub angle: f64,
    pub fov: f64,
    pub range: f64,
    pub tier: u8, // 1=Scout, 2=Telescope, 3=Collider/LIGO, 4=Quantum AI
}

#[derive(Debug, Clone)]
pub struct BlackHole {
    pub x: f64,
    pub y: f64,
    pub mass: f64,   // radius & gravity strength (0.04 .. 0.18)
    pub bits: u32,   // Bekenstein area-hash bits absorbed
    pub pulse: f64,  // Hawking evaporation visual phase
}

#[derive(Debug, Clone)]
pub struct CosmicRay {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub energy_eev: f64,
    pub life: u16,
    pub snapped: bool, // true when visibly bent onto cubic grid axes!
}

#[derive(Debug, Clone)]
pub struct EprPair {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
    pub vx: f64,
    pub vy: f64,
    pub collapsed: bool,
    pub spin: i8,
    pub flash: u8,
}

#[derive(Debug, Clone)]
pub struct EnergyOrb {
    pub x: f64,
    pub y: f64,
    pub ttl: u16,
}

#[derive(Debug, Clone)]
pub struct SandboxEngine {
    pub rng: Rng,
    pub mode: u8, // 0 = Survival, 1 = God-Mode Free Sandbox
    pub tick: u32,
    pub era: u8, // 1..=6
    pub score: u32,
    pub centuries: f64,
    pub combo: u32,
    pub game_over: bool,
    pub end_reason: String,

    // Architecture Dials (Player Controls)
    pub lazy_culling: bool,
    pub grid_bits: u8,       // 3..=16 (low saves GPU, triggers cosmic-ray lattice Z!)
    pub rng_bits: u8,        // 4..=32 (low saves GPU, triggers PRNG audit Z!)
    pub time_throttle: f64,  // 0.0..=1.0 (gravitational dilation throttling)

    // Core Telemetry Meters
    pub gpu_load_pct: f64,     // 0..100+
    pub server_heat_pct: f64,  // 0..100 (100 = thermal meltdown in Survival!)
    pub suspicion_sigma: f64,  // 0..6.0 (5.0 = 5σ Simulation Breach in Survival!)
    pub lazy_compression: f64, // e.g., 12.4x compute savings
    pub gc_cooldown: u16,
    pub gc_wave_radius: f64,   // 0.0 when inactive, expands 0 -> 1.4 on GC sweep
    pub gc_reclaimed_total: u64,
    pub landauer_heat_total: f64,

    // Live 24x24 Shards (0=Lazy, 1=Committed/Rendered, 2=Black-Hole Horizon)
    pub shard_state: [u8; GRID_N * GRID_N],
    pub shard_clock: [f64; GRID_N * GRID_N],

    // Live Entities
    pub observers: Vec<Observer>,
    pub black_holes: Vec<BlackHole>,
    pub rays: Vec<CosmicRay>,
    pub epr_pairs: Vec<EprPair>,
    pub orbs: Vec<EnergyOrb>,
    pub boss_name: String,
    pub boss_ticks_left: u16,
    pub bosses_cleared: u8,
    pub last_event: String,
    pub last_sfx: &'static str, // "none"|"gc"|"bh"|"ray"|"epr"|"orb"|"era"|"breach"|"melt"|"boss"
}

impl SandboxEngine {
    pub fn new(mode: u8, seed: u64) -> Self {
        let mut rng = Rng::from_seed(seed ^ 0x5341_4e44_424f_5835);
        let mut eng = Self {
            rng: Rng::from_seed(seed ^ 0x9988_7766_5544_3322),
            mode: mode.min(1),
            tick: 0,
            era: 1,
            score: 0,
            centuries: 0.0,
            combo: 1,
            game_over: false,
            end_reason: String::new(),
            lazy_culling: true,
            grid_bits: 12,
            rng_bits: 24,
            time_throttle: 0.35,
            gpu_load_pct: 22.0,
            server_heat_pct: 18.0,
            suspicion_sigma: 0.3,
            lazy_compression: 8.0,
            gc_cooldown: 0,
            gc_wave_radius: 0.0,
            gc_reclaimed_total: 0,
            landauer_heat_total: 0.0,
            shard_state: [0; GRID_N * GRID_N],
            shard_clock: [1.0; GRID_N * GRID_N],
            observers: Vec::new(),
            black_holes: Vec::new(),
            rays: Vec::new(),
            epr_pairs: Vec::new(),
            orbs: Vec::new(),
            boss_name: String::new(),
            boss_ticks_left: 0,
            bosses_cleared: 0,
            last_event: if mode == 0 {
                "ERA 1: STARLIGHT — Keep Server Heat <100% & Human Suspicion <5.0σ!".to_string()
            } else {
                "GOD-MODE SANDBOX — Tap canvas to spawn Observers, Black Holes, Cosmic Rays & EPR Pairs!".to_string()
            },
            last_sfx: "none",
        };
        // Seed starter universe entities
        for i in 0..3 {
            let ang = rng.next_f64() * 2.0 * PI;
            eng.observers.push(Observer {
                x: 0.25 + 0.25 * i as f64,
                y: 0.35 + 0.28 * rng.next_f64(),
                vx: ang.cos() * 0.0045,
                vy: ang.sin() * 0.0045,
                angle: ang,
                fov: 0.85,
                range: 0.24,
                tier: 1,
            });
        }
        eng.black_holes.push(BlackHole {
            x: 0.5,
            y: 0.5,
            mass: 0.075,
            bits: 512,
            pulse: 0.0,
        });
        eng.spawn_epr_pair(0.32, 0.55);
        eng.rng = rng;
        eng
    }

    pub fn set_config(&mut self, lazy: bool, grid_bits: u8, rng_bits: u8, time_throttle: f64) {
        self.lazy_culling = lazy;
        self.grid_bits = grid_bits.clamp(3, 16);
        self.rng_bits = rng_bits.clamp(4, 32);
        self.time_throttle = time_throttle.clamp(0.0, 1.0);
    }

    pub fn spawn_observer(&mut self, x: f64, y: f64, tier: u8) {
        if self.observers.len() >= 18 {
            self.observers.remove(0);
        }
        let ang = self.rng.next_f64() * 2.0 * PI;
        let spd = 0.0038 + 0.0012 * tier as f64;
        self.observers.push(Observer {
            x: x.clamp(0.05, 0.95),
            y: y.clamp(0.05, 0.95),
            vx: ang.cos() * spd,
            vy: ang.sin() * spd,
            angle: ang,
            fov: 0.78 + 0.08 * tier as f64,
            range: 0.20 + 0.04 * tier as f64,
            tier: tier.clamp(1, 4),
        });
        self.last_event = format!("Spawned Tier-{} Conscious Observer (lazy frustum active)", tier);
        self.last_sfx = "orb";
    }

    pub fn spawn_black_hole(&mut self, x: f64, y: f64) {
        let cx = x.clamp(0.08, 0.92);
        let cy = y.clamp(0.08, 0.92);
        // Merge if dropped right on top of an existing black hole!
        for bh in &mut self.black_holes {
            if (bh.x - cx).hypot(bh.y - cy) < bh.mass + 0.04 {
                bh.mass = (bh.mass + 0.025).min(0.18);
                bh.bits = bh.bits.saturating_add(512);
                self.server_heat_pct = (self.server_heat_pct - 6.0).max(0.0);
                self.last_event = "BLACK HOLE MERGER! Horizon Area-Hash expanded & freed RAM!".to_string();
                self.last_sfx = "bh";
                return;
            }
        }
        if self.black_holes.len() >= 7 {
            self.black_holes.remove(0);
        }
        self.black_holes.push(BlackHole {
            x: cx,
            y: cy,
            mass: 0.072,
            bits: 512,
            pulse: 0.0,
        });
        self.last_event = "Dropped Black Hole Area-Hash — local clocks throttling via GR!".to_string();
        self.last_sfx = "bh";
    }

    pub fn fire_cosmic_rays(&mut self, x: f64, y: f64, count: usize) {
        let cx = x.clamp(0.04, 0.96);
        let cy = y.clamp(0.04, 0.96);
        for _ in 0..count.clamp(1, 24) {
            if self.rays.len() >= 64 {
                self.rays.remove(0);
            }
            let ang = self.rng.next_f64() * 2.0 * PI;
            let spd = 0.018 + 0.008 * self.rng.next_f64();
            let mut vx = ang.cos() * spd;
            let mut vy = ang.sin() * spd;
            let mut snapped = false;
            // Beane-Davoudi-Savage cubic lattice distortion when grid resolution is cheap!
            if self.grid_bits <= 7 {
                let snap_strength = (8 - self.grid_bits) as f64 / 5.0; // 0.2 .. 1.0
                if vx.abs() >= vy.abs() {
                    vy *= (1.0 - 0.85 * snap_strength).max(0.02);
                } else {
                    vx *= (1.0 - 0.85 * snap_strength).max(0.02);
                }
                snapped = snap_strength >= 0.4;
            }
            self.rays.push(CosmicRay {
                x: cx,
                y: cy,
                vx,
                vy,
                energy_eev: 55.0 + 90.0 * self.rng.next_f64(),
                life: 75,
                snapped,
            });
        }
        self.last_event = if self.grid_bits <= 7 {
            format!("⚠️ UHECR BURST ({}-bit grid!): Rays visibly snapping to X/Y axes!", self.grid_bits)
        } else {
            "Fired Ultra-High-Energy Cosmic Ray burst (isotropic — zero grid snapping)".to_string()
        };
        self.last_sfx = "ray";
    }

    pub fn spawn_epr_pair(&mut self, x: f64, y: f64) {
        if self.epr_pairs.len() >= 8 {
            self.epr_pairs.remove(0);
        }
        let ang = self.rng.next_f64() * 2.0 * PI;
        let cx = x.clamp(0.12, 0.88);
        let cy = y.clamp(0.12, 0.88);
        self.epr_pairs.push(EprPair {
            x1: cx,
            y1: cy,
            x2: cx,
            y2: cy,
            vx: ang.cos() * 0.006,
            vy: ang.sin() * 0.006,
            collapsed: false,
            spin: if self.rng.next_f64() < 0.5 { 1 } else { -1 },
            flash: 0,
        });
        self.last_event = "Allocated ER=EPR Entangled Pair on shared non-spatial heap!".to_string();
        self.last_sfx = "epr";
    }

    pub fn measure_nearest_epr(&mut self, x: f64, y: f64) -> bool {
        for p in &mut self.epr_pairs {
            if !p.collapsed
                && ((p.x1 - x).hypot(p.y1 - y) < 0.14 || (p.x2 - x).hypot(p.y2 - y) < 0.14)
            {
                p.collapsed = true;
                p.flash = 22;
                self.score = self.score.saturating_add(120 * self.combo);
                self.last_event = format!(
                    "ER=EPR INSTANT COLLAPSE! Spin {:+}/{:+} resolved via shared heap pointer!",
                    p.spin, -p.spin
                );
                self.last_sfx = "epr";
                return true;
            }
        }
        false
    }

    pub fn collect_orb_at(&mut self, x: f64, y: f64) -> bool {
        if let Some(idx) = self
            .orbs
            .iter()
            .position(|o| (o.x - x).hypot(o.y - y) < 0.085)
        {
            self.orbs.remove(idx);
            self.server_heat_pct = (self.server_heat_pct - 16.0).max(0.0);
            self.suspicion_sigma = (self.suspicion_sigma - 0.35).max(0.0);
            self.combo = (self.combo + 1).min(8);
            self.score = self.score.saturating_add(250 * self.combo);
            self.last_event = format!(
                "⚡ QUANTUM COOLANT ORB! -16% Heat, -0.35σ Suspicion ({}× Combo!)",
                self.combo
            );
            self.last_sfx = "orb";
            return true;
        }
        false
    }

    pub fn trigger_gc_sweep(&mut self) {
        if self.mode == 0 && self.gc_cooldown > 0 {
            self.last_event = format!("Reversible Uncompute recharging ({} ticks)...", self.gc_cooldown);
            return;
        }
        let mut uncomputed_reversible = 0u64;
        for st in &mut self.shard_state {
            if *st == 1 {
                *st = 0;
                uncomputed_reversible += 16;
            }
        }
        // Physical Landauer (1961) + Bennett (1973) + Bekenstein (1973) accounting:
        // 1. Unmeasured coherent shards are reclaimed via unitary Reversible Uncomputation (U†U = I, Q = 0),
        //    slashing active GPU load so cryogenic radiators vent excess heat (-24%).
        // 2. Irreversible classical observer records generate Q = N k_B T ln(2) Landauer heat, unless
        //    piped into Bekenstein Black-Hole Event Horizons as holographic area-entropy sinks!
        let decohered_bits = (self.observers.len() as u64) * 12;
        let horizon_sinks = self.black_holes.len() as u64;
        let absorbed_by_bh = decohered_bits.min(horizon_sinks * 36);
        let irreversible_erased = decohered_bits.saturating_sub(absorbed_by_bh);
        if !self.black_holes.is_empty() && absorbed_by_bh > 0 {
            let per_bh = ((absorbed_by_bh / horizon_sinks.max(1)) as u32).max(1);
            for bh in &mut self.black_holes {
                bh.bits = bh.bits.saturating_add(per_bh);
            }
        }
        let landauer_kt = (irreversible_erased as f64) * std::f64::consts::LN_2;
        self.landauer_heat_total += landauer_kt;
        let landauer_heat_penalty = (landauer_kt * 0.12).min(8.0);

        let total_reclaimed = uncomputed_reversible + decohered_bits;
        self.gc_reclaimed_total += total_reclaimed;
        let net_cooling = (25.0 - landauer_heat_penalty).max(10.0);
        self.server_heat_pct = (self.server_heat_pct - net_cooling).max(4.0);
        self.gc_wave_radius = 0.04;
        self.gc_cooldown = if self.mode == 0 { 90 } else { 15 };
        self.score = self
            .score
            .saturating_add((total_reclaimed as u32 / 4).max(40) * self.combo);
        self.last_event = if irreversible_erased == 0 {
            format!(
                "🧹 BENNETT UNCOMPUTE + BH SINK! {}b uncomputed (0 kT Landauer leak), -{:.0}% Heat!",
                total_reclaimed, net_cooling
            )
        } else {
            format!(
                "🧹 UNCOMPUTE SWEEP! {}b freed (+{:.1} kT Landauer heat on {}b classical), -{:.0}% net Heat!",
                total_reclaimed, landauer_kt, irreversible_erased, net_cooling
            )
        };
        self.last_sfx = "gc";
    }

    pub fn trigger_forced_breach(&mut self) {
        self.grid_bits = 3;
        self.rng_bits = 4;
        self.lazy_culling = false;
        self.fire_cosmic_rays(0.5, 0.5, 20);
        self.suspicion_sigma = 5.45;
        self.last_event = "💥 5.45σ REALITY BREACH! Simulated physicists caught your 3-bit pixel grid + 4-bit RNG!".to_string();
        self.last_sfx = "breach";
    }

    pub fn step(&mut self) {
        self.last_sfx = "none";
        if self.game_over {
            return;
        }
        self.tick = self.tick.saturating_add(1);
        if self.gc_cooldown > 0 {
            self.gc_cooldown -= 1;
        }
        if self.gc_wave_radius > 0.0 {
            self.gc_wave_radius += 0.055;
            if self.gc_wave_radius > 1.45 {
                self.gc_wave_radius = 0.0;
            }
        }

        // Survival mode era escalation & auto-events
        if self.mode == 0 {
            self.centuries += 0.04;
            let new_era = match self.tick {
                0..=260 => 1,
                261..=580 => 2,
                581..=960 => 3,
                961..=1400 => 4,
                1401..=1900 => 5,
                _ => 6,
            };
            if new_era > self.era {
                self.era = new_era;
                self.score = self.score.saturating_add(500 * new_era as u32);
                let tier = new_era.div_ceil(2).min(4);
                let sx = 0.15 + 0.7 * self.rng.next_f64();
                let sy = 0.15 + 0.7 * self.rng.next_f64();
                self.spawn_observer(sx, sy, tier);
                self.last_event = match new_era {
                    2 => "🔭 ERA 2: TELESCOPES — Humans scan the sky! Keep Lazy Culling ON!".to_string(),
                    3 => "🌊 ERA 3: LIGO & COLLIDERS — Watch black holes & cosmic-ray grid bits!".to_string(),
                    4 => "☄️ ERA 4: 4π AUGER + TA ARRAYS — Cheap grids (<8 bit) spike suspicion fast!".to_string(),
                    5 => "⚛️ ERA 5: QUANTUM COMPUTERS — Cheap PRNG (<14 bit) gets busted instantly!".to_string(),
                    _ => "🤖 ERA 6: SINGULARITY AI — Maximum heat + maximum scrutiny! Survive!".to_string(),
                };
                self.last_sfx = "era";
            }
            // Spawn coolant orbs periodically for interactive skill play!
            if self.tick % 130 == 45 && self.orbs.len() < 3 {
                self.orbs.push(EnergyOrb {
                    x: 0.12 + 0.76 * self.rng.next_f64(),
                    y: 0.12 + 0.76 * self.rng.next_f64(),
                    ttl: 240,
                });
            }
            // Periodic cosmic ray background in Era 3+
            if self.era >= 3 && self.tick.is_multiple_of(95) {
                let rx = if self.rng.next_f64() < 0.5 { 0.06 } else { 0.94 };
                let ry = 0.1 + 0.8 * self.rng.next_f64();
                self.fire_cosmic_rays(rx, ry, 4);
                self.last_sfx = "none";
            }
            // V6.0 PLAYABLE BOSS WAVES!
            match self.tick {
                620 => {
                    self.boss_name = "🌊 BOSS 1: LIGO 3-MERGER ECHO STACK".to_string();
                    self.boss_ticks_left = 220;
                    self.last_event = "🚨 BOSS WAVE: Humans stacked 3 LIGO black holes! Survive 10s for +1,000 pts!".to_string();
                    self.last_sfx = "era";
                }
                1040 => {
                    self.boss_name = "⚡ BOSS 2: FERMI GRB 090510 GAMMA STORM".to_string();
                    self.boss_ticks_left = 240;
                    self.last_event = "🚨 BOSS WAVE: 7.3-Billion-LY Gamma-Ray Burst! Keep Grid >= 10 bit for +1,500 pts!".to_string();
                    self.last_sfx = "era";
                }
                1960 => {
                    self.boss_name = "🤖 BOSS 3: 39m ELT + SINGULARITY AI AUDIT".to_string();
                    self.boss_ticks_left = 280;
                    self.last_event = "🚨 FINAL BOSS: Simultaneous Heat + Grid + Quantum RNG Audit! Survive for +2,500 pts!".to_string();
                    self.last_sfx = "era";
                }
                _ => {}
            }
            if self.boss_ticks_left > 0 {
                self.boss_ticks_left -= 1;
                if self.boss_ticks_left.is_multiple_of(22) {
                    let rx = if self.rng.next_f64() < 0.5 { 0.04 } else { 0.96 };
                    let ry = 0.12 + 0.76 * self.rng.next_f64();
                    self.fire_cosmic_rays(rx, ry, 6);
                    self.last_sfx = "none";
                }
                self.server_heat_pct = (self.server_heat_pct + 0.06).min(100.0);
                if self.grid_bits < 10 {
                    self.suspicion_sigma = (self.suspicion_sigma + 0.015).min(6.0);
                }
                if self.boss_ticks_left == 0 {
                    self.bosses_cleared = self.bosses_cleared.saturating_add(1);
                    let bonus = 500 + 500 * self.bosses_cleared as u32;
                    self.score = self.score.saturating_add(bonus);
                    self.server_heat_pct = (self.server_heat_pct - 18.0).max(5.0);
                    self.suspicion_sigma = (self.suspicion_sigma - 0.8).max(0.0);
                    self.last_event = format!(
                        "🏆 BOSS CLEARED ({})! +{} pts, -18% Heat & -0.8σ Suspicion!",
                        self.boss_name, bonus
                    );
                    self.boss_name.clear();
                    self.last_sfx = "orb";
                }
            }
        }

        // Decay orbs — letting a Quantum Coolant Orb expire uncollected breaks active combo streak!
        let orbs_before = self.orbs.len();
        for orb in &mut self.orbs {
            orb.ttl = orb.ttl.saturating_sub(1);
        }
        self.orbs.retain(|o| o.ttl > 0);
        if self.orbs.len() < orbs_before && self.combo > 1 {
            self.combo = 1;
        }

        // Update black hole pulses
        for bh in &mut self.black_holes {
            bh.pulse = (bh.pulse + 0.08) % (2.0 * PI);
        }

        // Compute local GR clock dilation rate at (x, y)
        let bh_snapshot: Vec<(f64, f64, f64)> =
            self.black_holes.iter().map(|b| (b.x, b.y, b.mass)).collect();
        let throttle = self.time_throttle;
        let clock_at = |x: f64, y: f64| -> f64 {
            let mut rate = 1.0_f64;
            for &(bx, by, mass) in &bh_snapshot {
                let d = (x - bx).hypot(y - by).max(mass * 0.65);
                let rs = mass * (0.45 + 0.55 * throttle);
                if d > rs {
                    let dil = (1.0 - rs / d).clamp(0.08, 1.0).sqrt();
                    if dil < rate {
                        rate = dil;
                    }
                } else {
                    rate = rate.min(0.12);
                }
            }
            rate
        };

        // Move observers (slowed down inside gravitational time dilation wells!)
        for obs in &mut self.observers {
            let clk = clock_at(obs.x, obs.y);
            obs.x += obs.vx * clk;
            obs.y += obs.vy * clk;
            if obs.x < 0.04 || obs.x > 0.96 {
                obs.vx = -obs.vx;
                obs.x = obs.x.clamp(0.04, 0.96);
            }
            if obs.y < 0.04 || obs.y > 0.96 {
                obs.vy = -obs.vy;
                obs.y = obs.y.clamp(0.04, 0.96);
            }
            obs.angle = obs.vy.atan2(obs.vx) + 0.25 * (self.tick as f64 * 0.03).sin();
        }

        // Move entangled EPR pairs
        for p in &mut self.epr_pairs {
            if !p.collapsed {
                p.x1 = (p.x1 + p.vx).clamp(0.04, 0.96);
                p.y1 = (p.y1 + p.vy).clamp(0.04, 0.96);
                p.x2 = (p.x2 - p.vx).clamp(0.04, 0.96);
                p.y2 = (p.y2 - p.vy).clamp(0.04, 0.96);
                if p.x1 <= 0.04 || p.x1 >= 0.96 || p.x2 <= 0.04 || p.x2 >= 0.96 {
                    p.vx = -p.vx;
                }
                if p.y1 <= 0.04 || p.y1 >= 0.96 || p.y2 <= 0.04 || p.y2 >= 0.96 {
                    p.vy = -p.vy;
                }
            } else if p.flash > 0 {
                p.flash -= 1;
            }
        }
        self.epr_pairs.retain(|p| !p.collapsed || p.flash > 0);

        // Move cosmic rays (deflected slightly by black holes + grid snapping)
        let mut snapped_rays = 0usize;
        for r in &mut self.rays {
            let clk = clock_at(r.x, r.y);
            r.x += r.vx * clk;
            r.y += r.vy * clk;
            r.life = r.life.saturating_sub(1);
            if r.snapped {
                snapped_rays += 1;
            }
        }
        self.rays.retain(|r| r.life > 0 && r.x > 0.0 && r.x < 1.0 && r.y > 0.0 && r.y < 1.0);

        // Update 24x24 spatial shard grid: Lazy Evaluation vs Eager Full Render + Black-Hole Horizons
        let mut committed_count = 0usize;
        let mut horizon_count = 0usize;
        for gy in 0..GRID_N {
            let sy = (gy as f64 + 0.5) / GRID_N as f64;
            for gx in 0..GRID_N {
                let sx = (gx as f64 + 0.5) / GRID_N as f64;
                let idx = gy * GRID_N + gx;
                let clk = clock_at(sx, sy);
                self.shard_clock[idx] = clk;

                let in_bh = bh_snapshot
                    .iter()
                    .any(|&(bx, by, m)| (sx - bx).hypot(sy - by) < m * 0.72);
                if in_bh {
                    self.shard_state[idx] = 2;
                    horizon_count += 1;
                    continue;
                }

                let mut observed = !self.lazy_culling;
                if self.lazy_culling {
                    for obs in &self.observers {
                        let dx = sx - obs.x;
                        let dy = sy - obs.y;
                        let dist = dx.hypot(dy);
                        if dist <= obs.range {
                            let ang = dy.atan2(dx);
                            let mut diff = (ang - obs.angle + PI) % (2.0 * PI) - PI;
                            if diff < -PI {
                                diff += 2.0 * PI;
                            }
                            if diff.abs() <= obs.fov * 0.55 || dist < 0.045 {
                                observed = true;
                                break;
                            }
                        }
                    }
                }
                if observed {
                    self.shard_state[idx] = 1;
                    committed_count += 1;
                } else {
                    self.shard_state[idx] = 0;
                }
            }
        }

        let total_shards = (GRID_N * GRID_N) as f64;
        let active_frac = committed_count as f64 / total_shards;
        self.lazy_compression = if committed_count > 0 {
            total_shards / committed_count as f64
        } else {
            total_shards
        };

        // Compute GPU Load based on real architectural trade-offs!
        let bit_cost = 0.45 + 0.08 * (self.grid_bits as f64) + 0.025 * (self.rng_bits as f64);
        let obs_load = self.observers.iter().map(|o| 3.5 * o.tier as f64).sum::<f64>();
        let throttle_relief = 1.0 - 0.34 * self.time_throttle;
        let bh_relief = 1.0 - (horizon_count as f64 / total_shards) * 0.65;
        let raw_gpu = (active_frac * 92.0 * bit_cost + obs_load * 0.65) * throttle_relief * bh_relief;
        self.gpu_load_pct = raw_gpu.clamp(4.0, 145.0);

        // Server Heat integrates GPU overload above safe 68% cooling envelope
        let heat_delta = (self.gpu_load_pct - 64.0) * 0.015;
        self.server_heat_pct = (self.server_heat_pct + heat_delta).clamp(5.0, 100.0);

        // Simulated Physicists' Suspicion Z-Score (0.0 .. 6.0σ)
        let era_scrutiny = 0.45 + 0.28 * self.era as f64;
        let lattice_leak = if self.grid_bits < 9 {
            (9 - self.grid_bits) as f64 * 0.014 * era_scrutiny + snapped_rays as f64 * 0.004
        } else {
            -0.006
        };
        let prng_leak = if self.rng_bits < 16 {
            (16 - self.rng_bits) as f64 * 0.0065 * era_scrutiny
        } else {
            -0.005
        };
        let throttle_leak = if self.time_throttle > 0.78 {
            (self.time_throttle - 0.78) * 0.08 * era_scrutiny
        } else {
            -0.002
        };
        let heat_glitch_leak = if self.server_heat_pct > 85.0 {
            (self.server_heat_pct - 85.0) * 0.003
        } else {
            0.0
        };
        let z_delta = lattice_leak + prng_leak + throttle_leak + heat_glitch_leak;
        self.suspicion_sigma = (self.suspicion_sigma + z_delta).clamp(0.0, 6.0);

        // Survival scoring & win/fail conditions
        if self.mode == 0 {
            if self.tick.is_multiple_of(10) {
                self.score = self.score.saturating_add(5 * self.era as u32 * self.combo);
            }
            if self.server_heat_pct >= 99.9 {
                self.game_over = true;
                self.end_reason = format!(
                    "THERMAL MELTDOWN! GPU hit 100% Heat in Era {} ({:.1} centuries). Turn ON Lazy Culling, drop Black Holes, or hit GC Sweep!",
                    self.era, self.centuries
                );
                self.last_event = self.end_reason.clone();
                self.last_sfx = "melt";
            } else if self.suspicion_sigma >= 5.0 {
                self.game_over = true;
                self.end_reason = format!(
                    "5.0σ REALITY BREACH! Simulated physicists proved they live in a simulation in Era {}! Raise Grid/RNG bits before they scan the sky!",
                    self.era
                );
                self.last_event = self.end_reason.clone();
                self.last_sfx = "breach";
            }
        }
    }

    pub fn to_json(&self) -> String {
        let mut s = String::with_capacity(8192);
        s.push('{');
        s.push_str(&format!("\"mode\":{},", self.mode));
        s.push_str(&format!("\"tick\":{},", self.tick));
        s.push_str(&format!("\"era\":{},", self.era));
        s.push_str(&format!("\"score\":{},", self.score));
        s.push_str(&format!("\"centuries\":{},", json_f64(self.centuries)));
        s.push_str(&format!("\"combo\":{},", self.combo));
        s.push_str(&format!("\"game_over\":{},", self.game_over));
        s.push_str(&format!("\"end_reason\":{},", json_str(&self.end_reason)));
        s.push_str(&format!("\"lazy_culling\":{},", self.lazy_culling));
        s.push_str(&format!("\"grid_bits\":{},", self.grid_bits));
        s.push_str(&format!("\"rng_bits\":{},", self.rng_bits));
        s.push_str(&format!("\"time_throttle\":{},", json_f64(self.time_throttle)));
        s.push_str(&format!("\"gpu_load_pct\":{},", json_f64(self.gpu_load_pct)));
        s.push_str(&format!("\"server_heat_pct\":{},", json_f64(self.server_heat_pct)));
        s.push_str(&format!("\"suspicion_sigma\":{},", json_f64(self.suspicion_sigma)));
        s.push_str(&format!("\"lazy_compression\":{},", json_f64(self.lazy_compression)));
        s.push_str(&format!("\"gc_cooldown\":{},", self.gc_cooldown));
        s.push_str(&format!("\"gc_wave_radius\":{},", json_f64(self.gc_wave_radius)));
        s.push_str(&format!("\"gc_reclaimed_total\":{},", self.gc_reclaimed_total));
        s.push_str(&format!("\"landauer_heat_kt\":{},", json_f64(self.landauer_heat_total)));
        s.push_str(&format!("\"boss_name\":{},", json_str(&self.boss_name)));
        s.push_str(&format!("\"boss_ticks_left\":{},", self.boss_ticks_left));
        s.push_str(&format!("\"bosses_cleared\":{},", self.bosses_cleared));
        s.push_str(&format!("\"last_event\":{},", json_str(&self.last_event)));
        s.push_str(&format!("\"last_sfx\":{},", json_str(self.last_sfx)));
        s.push_str(&format!("\"grid_n\":{},", GRID_N));

        // Compact shard string ("0"=lazy, "1"=committed, "2"=horizon)
        s.push_str("\"shards\":\"");
        for &st in &self.shard_state {
            s.push((b'0' + st) as char);
        }
        s.push_str("\",");

        // Observers: [x, y, angle, fov, range, tier]
        s.push_str("\"observers\":[");
        for (i, o) in self.observers.iter().enumerate() {
            if i > 0 { s.push(','); }
            s.push_str(&format!(
                "[{},{},{},{},{},{}]",
                json_f64(o.x), json_f64(o.y), json_f64(o.angle), json_f64(o.fov), json_f64(o.range), o.tier
            ));
        }
        s.push_str("],\"black_holes\":[");
        for (i, b) in self.black_holes.iter().enumerate() {
            if i > 0 { s.push(','); }
            s.push_str(&format!(
                "[{},{},{},{},{}]",
                json_f64(b.x), json_f64(b.y), json_f64(b.mass), b.bits, json_f64(b.pulse)
            ));
        }
        s.push_str("],\"rays\":[");
        for (i, r) in self.rays.iter().enumerate() {
            if i > 0 { s.push(','); }
            s.push_str(&format!(
                "[{},{},{},{},{}]",
                json_f64(r.x), json_f64(r.y), json_f64(r.vx), json_f64(r.vy), if r.snapped { 1 } else { 0 }
            ));
        }
        s.push_str("],\"epr_pairs\":[");
        for (i, p) in self.epr_pairs.iter().enumerate() {
            if i > 0 { s.push(','); }
            s.push_str(&format!(
                "[{},{},{},{},{},{}]",
                json_f64(p.x1), json_f64(p.y1), json_f64(p.x2), json_f64(p.y2),
                if p.collapsed { 1 } else { 0 }, p.flash
            ));
        }
        s.push_str("],\"orbs\":[");
        for (i, o) in self.orbs.iter().enumerate() {
            if i > 0 { s.push(','); }
            s.push_str(&format!("[{},{},{}]", json_f64(o.x), json_f64(o.y), o.ttl));
        }
        s.push_str("]}");
        s
    }
}
