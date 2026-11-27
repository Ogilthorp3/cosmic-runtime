use crate::causal::VectorClock;
use crate::heap::BornSampler;
use crate::null_cone::one_loop_schwarzschild_entropy;

/// Dual-resolution representation of a spatial shard (a 4D null-cone causal diamond):
/// - `LazyThunk`: Unobserved coherent amplitude state (cheap storage).
/// - `CommittedMipmap`: Decohered classical texture constrained by past queries & shear focusing.
/// - `HorizonAreaHash`: Exceeded Bekenstein-Hawking area bit budget -> collapsed to Black Hole surface hash!
#[derive(Debug, Clone)]
pub enum ShardState {
    LazyThunk {
        seed: u64,
        amplitude_entropy_bits: f64,
    },
    CommittedMipmap {
        lod: u8,
        committed_bits: u64,
        mean_energy: f64,
        shear_sq: f64,
        unreferenced_ticks: u64,
    },
    HorizonAreaHash {
        surface_area_tiles: u64,
        area_hash: u64,
        mass_energy: f64,
    },
}

#[derive(Debug, Clone)]
pub struct SpatialShard {
    pub id: u32,
    pub coords: (i32, i32, i32),
    pub clock: VectorClock,
    /// Bekenstein-Hawking memory ceiling proportional to enclosing boundary area.
    pub area_bit_budget: u64,
    pub state: ShardState,
}

impl SpatialShard {
    pub fn new_lazy(id: u32, coords: (i32, i32, i32), seed: u64, area_bit_budget: u64) -> Self {
        Self {
            id,
            coords,
            clock: VectorClock::default(),
            area_bit_budget,
            state: ShardState::LazyThunk {
                seed,
                amplitude_entropy_bits: 16.0,
            },
        }
    }

    /// Current committed bit load relative to Bekenstein-Hawking boundary area budget.
    pub fn saturation_ratio(&self) -> f64 {
        match self.state {
            ShardState::LazyThunk { .. } => 0.0,
            ShardState::CommittedMipmap {
                committed_bits,
                shear_sq,
                ..
            } => {
                let effective_bits = (committed_bits as f64) * (0.125 * shear_sq).exp();
                (effective_bits / self.area_bit_budget.max(1) as f64).min(1.0)
            }
            ShardState::HorizonAreaHash { .. } => 1.0,
        }
    }

    /// Effective local clock tick rate (gravitational time dilation & shear delay as CPU throttling).
    /// Returns 1.0 in empty space and approaches 0.0 as density hits the horizon bound.
    pub fn local_clock_rate(&self) -> f64 {
        let sat = self.saturation_ratio();
        (1.0 - sat * 0.995).max(0.005).sqrt()
    }

    /// One-loop entropy for collapsed horizon shards (S_BH + (106/45) ln s).
    pub fn horizon_one_loop_entropy(&self) -> Option<f64> {
        match self.state {
            ShardState::HorizonAreaHash {
                surface_area_tiles, ..
            } => Some(one_loop_schwarzschild_entropy(surface_area_tiles as f64)),
            _ => None,
        }
    }

    /// Forces evaluation of a lazy thunk (`force(thunk)`) or refines an existing mipmap.
    /// Returns `(newly_committed_bits, landauer_heat_vented)`.
    pub fn query(&mut self, requested_lod: u8, sampler: &mut BornSampler) -> (u64, f64) {
        self.clock.increment(self.id);
        let lod = requested_lod.clamp(1, 8);
        let added_bits = 16u64 << (lod - 1);
        let added_shear = (lod as f64) * 0.08;

        match &mut self.state {
            ShardState::LazyThunk { .. } => {
                let energy = 1.0 + sampler.next_f64() * 4.0;
                if added_bits >= self.area_bit_budget {
                    self.collapse_to_horizon(added_bits, energy);
                } else {
                    self.state = ShardState::CommittedMipmap {
                        lod,
                        committed_bits: added_bits,
                        mean_energy: energy,
                        shear_sq: added_shear,
                        unreferenced_ticks: 0,
                    };
                }
                (added_bits, (added_bits as f64) * std::f64::consts::LN_2)
            }
            ShardState::CommittedMipmap {
                lod: cur_lod,
                committed_bits,
                mean_energy,
                shear_sq,
                unreferenced_ticks,
            } => {
                *unreferenced_ticks = 0;
                *cur_lod = (*cur_lod).max(lod);
                *committed_bits = committed_bits.saturating_add(added_bits);
                *mean_energy += (added_bits as f64) * 0.02;
                *shear_sq += added_shear;
                let total = *committed_bits;
                let e = *mean_energy;
                if total >= self.area_bit_budget {
                    self.collapse_to_horizon(total, e);
                }
                (added_bits, (added_bits as f64) * std::f64::consts::LN_2)
            }
            ShardState::HorizonAreaHash {
                surface_area_tiles,
                area_hash,
                mass_energy,
            } => {
                // Feeding bits into a Black Hole expands its surface area linearly in bits!
                *surface_area_tiles = surface_area_tiles.saturating_add(added_bits);
                *mass_energy += (added_bits as f64) * 0.05;
                *area_hash = area_hash
                    .wrapping_mul(0x100000001b3)
                    ^ *surface_area_tiles;
                (added_bits, (added_bits as f64) * std::f64::consts::LN_2)
            }
        }
    }

    fn collapse_to_horizon(&mut self, bits: u64, mass_energy: f64) {
        let hash = bits
            .wrapping_mul(0x9e3779b97f4a7c15)
            ^ (self.id as u64).wrapping_shl(32);
        self.state = ShardState::HorizonAreaHash {
            surface_area_tiles: bits,
            area_hash: hash,
            mass_energy,
        };
    }

    /// Infodynamics GC: ages unreferenced committed shards and compacts unused micro-distinctions
    /// back down to coarser mipmaps, returning how many bits were reclaimed.
    pub fn run_gc_pass(&mut self) -> u64 {
        if let ShardState::CommittedMipmap {
            lod,
            committed_bits,
            shear_sq,
            unreferenced_ticks,
            ..
        } = &mut self.state
        {
            *unreferenced_ticks += 1;
            if *unreferenced_ticks >= 2 && *lod > 1 {
                let reclaimed = *committed_bits / 2;
                *committed_bits -= reclaimed;
                *shear_sq *= 0.65;
                *lod -= 1;
                return reclaimed;
            }
        }
        0
    }
}
