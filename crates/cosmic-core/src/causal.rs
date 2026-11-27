use std::collections::BTreeMap;

/// Vector clock tracking causal frontiers per spatial shard (Relativity as a CRDT).
/// There is no global "now" — only partial causal order across shards.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VectorClock {
    pub ticks: BTreeMap<u32, u64>,
}

impl VectorClock {
    pub fn increment(&mut self, shard_id: u32) -> u64 {
        let entry = self.ticks.entry(shard_id).or_insert(0);
        *entry += 1;
        *entry
    }

    pub fn merge(&mut self, other: &VectorClock) {
        for (&shard, &tick) in &other.ticks {
            let entry = self.ticks.entry(shard).or_insert(0);
            if tick > *entry {
                *entry = tick;
            }
        }
    }

    /// Returns true if `self` strictly happened before `other` (timelike causal order).
    pub fn happened_before(&self, other: &VectorClock) -> bool {
        let mut strictly_less = false;
        for (&shard, &t_self) in &self.ticks {
            let t_other = *other.ticks.get(&shard).unwrap_or(&0);
            if t_self > t_other {
                return false;
            }
            if t_self < t_other {
                strictly_less = true;
            }
        }
        for (&shard, &t_other) in &other.ticks {
            if !self.ticks.contains_key(&shard) && t_other > 0 {
                strictly_less = true;
            }
        }
        strictly_less
    }

    /// Returns true if two commits are spacelike-separated (concurrent / no causal order).
    pub fn is_concurrent_with(&self, other: &VectorClock) -> bool {
        !self.happened_before(other) && !other.happened_before(self) && self != other
    }
}

#[derive(Debug, Clone)]
pub struct CausalCommit {
    pub id: u64,
    pub shard_id: u32,
    pub clock: VectorClock,
    pub label: String,
    pub bits_committed: u64,
    pub hash: u64,
}

/// Append-only causal history log (the thermodynamic Arrow of Time).
#[derive(Debug, Default)]
pub struct CausalLog {
    commits: Vec<CausalCommit>,
    chain_hash: u64,
}

impl CausalLog {
    pub fn new() -> Self {
        Self {
            commits: Vec::new(),
            chain_hash: 0xcbf29ce484222325,
        }
    }

    pub fn append(
        &mut self,
        shard_id: u32,
        clock: VectorClock,
        label: impl Into<String>,
        bits_committed: u64,
    ) -> &CausalCommit {
        let label = label.into();
        let id = self.commits.len() as u64 + 1;
        // FNV-1a content-addressed commit hash
        let mut h = self.chain_hash ^ id ^ (shard_id as u64) ^ bits_committed;
        for b in label.as_bytes() {
            h ^= *b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        self.chain_hash = h;
        self.commits.push(CausalCommit {
            id,
            shard_id,
            clock,
            label,
            bits_committed,
            hash: h,
        });
        self.commits.last().expect("commit pushed")
    }

    pub fn len(&self) -> usize {
        self.commits.len()
    }

    pub fn is_empty(&self) -> bool {
        self.commits.is_empty()
    }

    pub fn recent(&self, count: usize) -> &[CausalCommit] {
        let start = self.commits.len().saturating_sub(count);
        &self.commits[start..]
    }

    pub fn total_bits(&self) -> u64 {
        self.commits.iter().map(|c| c.bits_committed).sum()
    }
}
