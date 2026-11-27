use std::collections::BTreeMap;

/// Deterministic xorshift64* PRNG serving as the Born-rule sampler.
#[derive(Debug, Clone)]
pub struct BornSampler {
    state: u64,
}

impl BornSampler {
    pub fn from_seed(seed: u64) -> Self {
        Self {
            state: if seed == 0 { 0x9e3779b97f4a7c15 } else { seed },
        }
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }

    /// Samples a uniform float in [0.0, 1.0).
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / ((1u64 << 53) as f64)
    }

    /// Samples a binary spin outcome (+1 or -1) with probability `p_up`.
    pub fn sample_spin(&mut self, p_up: f64) -> i8 {
        if self.next_f64() < p_up { 1 } else { -1 }
    }
}

/// Shared non-spatial EPR allocation: two distant shards hold pointers to ONE heap object.
/// Measuring either wing mutates the joint object directly — reproducing Bell anti-correlations
/// without sending a faster-than-light packet across the spatial index (ER=EPR).
#[derive(Debug, Clone)]
pub struct EprPair {
    pub id: u64,
    pub shard_a: u32,
    pub shard_b: u32,
    pub outcome_a: Option<(f64, i8)>,
    pub outcome_b: Option<(f64, i8)>,
}

#[derive(Debug, Default)]
pub struct EntanglementHeap {
    next_id: u64,
    pairs: BTreeMap<u64, EprPair>,
}

impl EntanglementHeap {
    pub fn new() -> Self {
        Self {
            next_id: 1,
            pairs: BTreeMap::new(),
        }
    }

    pub fn allocate_singlet(&mut self, shard_a: u32, shard_b: u32) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.pairs.insert(
            id,
            EprPair {
                id,
                shard_a,
                shard_b,
                outcome_a: None,
                outcome_b: None,
            },
        );
        id
    }

    /// Measures wing A (`is_a = true`) or wing B (`is_a = false`) at detector angle `theta_rad`.
    /// Follows the exact quantum singlet correlation: P(same) = sin^2((theta_a - theta_b) / 2).
    pub fn measure(
        &mut self,
        pair_id: u64,
        is_a: bool,
        theta_rad: f64,
        sampler: &mut BornSampler,
    ) -> Option<i8> {
        let pair = self.pairs.get_mut(&pair_id)?;
        if is_a {
            if let Some((_, spin)) = pair.outcome_a {
                return Some(spin);
            }
            let spin = match pair.outcome_b {
                None => sampler.sample_spin(0.5),
                Some((theta_b, spin_b)) => {
                    let delta = theta_rad - theta_b;
                    let p_same = (delta * 0.5).sin().powi(2);
                    let same = sampler.next_f64() < p_same;
                    if same { spin_b } else { -spin_b }
                }
            };
            pair.outcome_a = Some((theta_rad, spin));
            Some(spin)
        } else {
            if let Some((_, spin)) = pair.outcome_b {
                return Some(spin);
            }
            let spin = match pair.outcome_a {
                None => sampler.sample_spin(0.5),
                Some((theta_a, spin_a)) => {
                    let delta = theta_rad - theta_a;
                    let p_same = (delta * 0.5).sin().powi(2);
                    let same = sampler.next_f64() < p_same;
                    if same { spin_a } else { -spin_a }
                }
            };
            pair.outcome_b = Some((theta_rad, spin));
            Some(spin)
        }
    }

    pub fn active_count(&self) -> usize {
        self.pairs.len()
    }

    /// Infodynamics GC: reclaims EPR pairs where both wings have already committed classical bits.
    pub fn compact_resolved(&mut self) -> usize {
        let before = self.pairs.len();
        self.pairs
            .retain(|_, p| p.outcome_a.is_none() || p.outcome_b.is_none());
        before - self.pairs.len()
    }
}
