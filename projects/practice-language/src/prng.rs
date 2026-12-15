use crate::domain::Seed;

/// Self-contained SplitMix64 generator used to expand a 64-bit seed into the
/// 256-bit state of [`Xoshiro256PlusPlus`].
#[derive(Debug, Clone)]
pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    pub const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    pub const fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

/// Self-contained Xoshiro256++ deterministic PRNG (Pseudorandom Number Generator)
/// by David Blackman and Sebastiano Vigna.
///
/// Keeping this implementation in-tree guarantees that identical quiz seeds
/// always produce identical question sequences across dependency upgrades and
/// CPU architectures.
#[derive(Debug, Clone)]
pub struct Xoshiro256PlusPlus {
    s: [u64; 4],
}

impl Xoshiro256PlusPlus {
    pub const fn from_seed(seed: u64) -> Self {
        let mut sm = SplitMix64::new(seed);
        let s0 = sm.next_u64();
        let s1 = sm.next_u64();
        let s2 = sm.next_u64();
        let s3 = sm.next_u64();
        Self {
            s: [s0, s1, s2, s3],
        }
    }

    pub const fn next_u64(&mut self) -> u64 {
        let result = self.s[0]
            .wrapping_add(self.s[3])
            .rotate_left(23)
            .wrapping_add(self.s[0]);
        let t = self.s[1] << 17;

        self.s[2] ^= self.s[0];
        self.s[3] ^= self.s[1];
        self.s[1] ^= self.s[2];
        self.s[0] ^= self.s[3];

        self.s[2] ^= t;
        self.s[3] = self.s[3].rotate_left(45);

        result
    }

    /// Returns a uniformly distributed integer in `[0, upper_bound)` using
    /// rejection sampling to avoid modulo bias. Returns `0` when
    /// `upper_bound <= 1`.
    pub fn next_bounded(&mut self, upper_bound: u64) -> u64 {
        if upper_bound <= 1 {
            return 0;
        }
        let threshold = upper_bound.wrapping_neg() % upper_bound;
        loop {
            let value = self.next_u64();
            if value >= threshold {
                return value % upper_bound;
            }
        }
    }
}

/// Generates a fresh operating-system random [`Seed`] for sessions whose user
/// left the seed field empty.
pub fn generate_random_seed() -> Result<Seed, getrandom::Error> {
    let mut bytes = [0u8; 8];
    getrandom::fill(&mut bytes)?;
    Ok(Seed::from_u64(u64::from_le_bytes(bytes)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splitmix64_matches_reference_sequence() {
        let mut sm = SplitMix64::new(0);
        // Reference outputs of SplitMix64 seeded with 0.
        assert_eq!(sm.next_u64(), 0xe220_a839_7b1d_cdaf);
        assert_eq!(sm.next_u64(), 0x6e78_9e6a_a1b9_65f4);
        assert_eq!(sm.next_u64(), 0x06c4_5d18_8009_454f);
        assert_eq!(sm.next_u64(), 0xf88b_b8a8_724c_81ec);
    }

    #[test]
    fn xoshiro256pp_is_deterministic_and_seed_sensitive() {
        let mut a = Xoshiro256PlusPlus::from_seed(42);
        let mut b = Xoshiro256PlusPlus::from_seed(42);
        let mut c = Xoshiro256PlusPlus::from_seed(43);

        let seq_a: Vec<u64> = (0..16).map(|_| a.next_u64()).collect();
        let seq_b: Vec<u64> = (0..16).map(|_| b.next_u64()).collect();
        let seq_c: Vec<u64> = (0..16).map(|_| c.next_u64()).collect();

        assert_eq!(seq_a, seq_b);
        assert_ne!(seq_a, seq_c);

        // Regression-lock the first four outputs for seed 0 against the
        // reference SplitMix64 -> Xoshiro256++ specification so future
        // refactors cannot silently drift deterministic quiz orderings.
        let mut zero = Xoshiro256PlusPlus::from_seed(0);
        assert_eq!(zero.next_u64(), 0x5317_5d61_490b_23df);
        assert_eq!(zero.next_u64(), 0x61da_6f3d_c380_d507);
        assert_eq!(zero.next_u64(), 0x5c0f_df91_ec9a_7bfc);
        assert_eq!(zero.next_u64(), 0x02ee_bf8c_3bbe_5e1a);
    }

    #[test]
    fn next_bounded_respects_range() {
        let mut rng = Xoshiro256PlusPlus::from_seed(999);
        assert_eq!(rng.next_bounded(0), 0);
        assert_eq!(rng.next_bounded(1), 0);
        for bound in [2u64, 3, 7, 20, 50, 100] {
            for _ in 0..200 {
                let v = rng.next_bounded(bound);
                assert!(v < bound);
            }
        }
    }

    #[test]
    fn generate_random_seed_succeeds_and_varies() {
        let seeds: Vec<u64> = (0..8)
            .map(|_| generate_random_seed().unwrap().get())
            .collect();
        // Probability of 8 independent 64-bit OS random draws all being equal is 2^-448.
        assert!(seeds.iter().any(|&s| s != seeds[0]));
    }
}
