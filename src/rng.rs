//! A deterministic integer generator, for the synthetic truth population.
//!
//! The population has to be the same on every machine, so the generator is
//! written out here in full: splitmix64, no dependency, no clock, no entropy
//! from the address space. The same seed gives the same population
//! everywhere.
//!
//! The generator is not a cryptographic one, and `next_below` is a plain
//! modulo, which carries a modulo bias below one part in `bound`. That is
//! acceptable here: the population is a measurement fixture, not a security
//! boundary, and the bias is far below the sampling error of the census it
//! feeds.

/// A splitmix64 generator.
#[derive(Clone, Debug)]
pub struct SplitMix64 {
    /// The generator state.
    state: u64,
}

impl SplitMix64 {
    /// A generator with a fixed seed.
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// The next 64 bits.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// The next value below `bound`.
    ///
    /// `bound` must be positive.
    pub fn next_below(&mut self, bound: u64) -> u64 {
        assert!(bound > 0, "bound must be positive");
        self.next_u64() % bound
    }
}
