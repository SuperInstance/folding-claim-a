//! Synthetic truth population for the Claim A spike.
//!
//! The population is a published-anchored mixture. Covered draws use the
//! AI, BI and BII centroids already in the codebook. Uncovered draws use
//! the Saenger 1984 Z-DNA C-then-G torsions, mapped onto the ten step
//! slots. Each slot then receives a circular spread. No coordinate file is
//! parsed.

use crate::codebook::{centroid_of, BasinId, SLOT_COUNT};
use crate::rng::SplitMix64;
use crate::scale::{normalize_md, FULL_TURN_MD};

/// Pre-registered seed.
pub const SEED: u64 = 0xC1A1_2027_0000_0001;

/// Pre-registered step count.
pub const STEP_COUNT: usize = 512;

/// Svozil 2008 compilation size.
pub const SVOZIL_N: u64 = 7739;

/// Dinucleotides in AI+BI+BII inside that compilation.
pub const COVERED_N: u64 = 2063;

/// Half-range of the truth spread, in millidegrees.
///
/// Anchored to the Archambault 2026 mean deviation of 27.6 degrees. This is
/// a half-range, not a claim that the sample mean equals 27.6 degrees.
pub const SPREAD_HALF_MD: i64 = 27_600;

/// Half-range of the predictor emission offset, in millidegrees.
pub const PREDICTOR_HALF_MD: i64 = 5_000;

/// One synthetic dinucleotide step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TruthStep {
    /// Basin the covered draw came from, or `None` for the uncovered Z form.
    pub source: Option<BasinId>,
    /// Truth torsions, millidegrees, normalized to `[0, 360000)`.
    pub truth_md: [i64; SLOT_COUNT],
    /// Predictor emission before either arm acts.
    pub emitted_md: [i64; SLOT_COUNT],
}

/// Saenger 1984 Z-DNA, C then G, mapped onto the ten step slots.
///
/// Order: gamma, delta, epsilon, zeta, alpha+1, beta+1, gamma+1, delta+1,
/// chi, chi+1. Signed degrees from the fiber table.
const Z_STEP_DEG: [i64; SLOT_COUNT] = [56, 138, -95, 80, 47, 179, -169, 99, -159, 68];

fn signed_deg_md(deg: i64) -> i64 {
    normalize_md(deg * 1_000)
}

fn draw_offset(rng: &mut SplitMix64, half: i64) -> i64 {
    let span = (half as u64) * 2 + 1;
    let raw = rng.next_below(span) as i64;
    raw - half
}

fn apply_spread(rng: &mut SplitMix64, base: [i64; SLOT_COUNT], half: i64) -> [i64; SLOT_COUNT] {
    let mut out = [0_i64; SLOT_COUNT];
    for (slot, value) in out.iter_mut().enumerate() {
        *value = normalize_md(base[slot] + draw_offset(rng, half));
    }
    out
}

fn draw_covered_basin(rng: &mut SplitMix64) -> BasinId {
    // Weights 192 : 1531 : 340, sum 2063.
    let ticket = rng.next_below(COVERED_N);
    if ticket < 192 {
        BasinId::Ai
    } else if ticket < 192 + 1531 {
        BasinId::Bi
    } else {
        BasinId::Bii
    }
}

fn z_centroid() -> [i64; SLOT_COUNT] {
    let mut out = [0_i64; SLOT_COUNT];
    for (slot, deg) in Z_STEP_DEG.iter().enumerate() {
        out[slot] = signed_deg_md(*deg);
    }
    out
}

/// Build the pre-registered truth population.
#[must_use]
pub fn population(seed: u64) -> Vec<TruthStep> {
    let mut rng = SplitMix64::new(seed);
    let z = z_centroid();
    let mut steps = Vec::with_capacity(STEP_COUNT);
    for _ in 0..STEP_COUNT {
        let covered = rng.next_below(SVOZIL_N) < COVERED_N;
        let (source, base) = if covered {
            let basin = draw_covered_basin(&mut rng);
            (Some(basin), centroid_of(basin))
        } else {
            (None, z)
        };
        let truth_md = apply_spread(&mut rng, base, SPREAD_HALF_MD);
        let mut emitted_md = [0_i64; SLOT_COUNT];
        for (slot, value) in emitted_md.iter_mut().enumerate() {
            *value = normalize_md(truth_md[slot] + draw_offset(&mut rng, PREDICTOR_HALF_MD));
        }
        steps.push(TruthStep {
            source,
            truth_md,
            emitted_md,
        });
    }
    let _ = FULL_TURN_MD;
    steps
}
