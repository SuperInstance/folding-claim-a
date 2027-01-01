//! The two Claim A arms, run on one emitted population.

use crate::codebook::{slot_member_of_any, Slot, BASINS, SHIPPED_HALF_WIDTH_MD, SLOT_COUNT};
use crate::geometry::{build_backbone, clash_count};
use crate::scale::{circular_distance_md, round_to_grid};
use crate::snapper::{snap_step, ADMISSIBLE_RADIUS_MD};
use crate::truth::{population, TruthStep, SEED, STEP_COUNT};

/// Baseline grid, millidegrees.
pub const GRID_MD: i64 = 1_000;

/// One arm's emitted steps and the counts taken from them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArmResult {
    /// Emitted torsions after the arm.
    pub steps: Vec<[i64; SLOT_COUNT]>,
    /// Slots outside every basin envelope.
    pub violations: u64,
    /// Slot decisions, the violation denominator.
    pub slot_decisions: u64,
    /// Sum of circular millidegree error against truth.
    pub accuracy_error_md: u64,
    /// Backbone clashes across the built steps.
    pub clashes: u64,
    /// Steps refused by the exact arm. Zero on the baseline.
    pub refused_steps: u64,
}

/// Both arms and the population they share.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Experiment {
    /// Seed used.
    pub seed: u64,
    /// Truth steps.
    pub truth: Vec<TruthStep>,
    /// Baseline arm.
    pub baseline: ArmResult,
    /// Exact arm.
    pub exact: ArmResult,
}

fn slot_violations(step: &[i64; SLOT_COUNT]) -> u64 {
    let mut n = 0_u64;
    for slot in Slot::ALL {
        if !slot_member_of_any(slot, step[slot.index()], SHIPPED_HALF_WIDTH_MD) {
            n += 1;
        }
    }
    n
}

fn accuracy_error(emitted: &[i64; SLOT_COUNT], truth: &[i64; SLOT_COUNT]) -> u64 {
    let mut sum = 0_u64;
    for slot in 0..SLOT_COUNT {
        sum += circular_distance_md(emitted[slot], truth[slot]) as u64;
    }
    sum
}

fn baseline_step(emitted: &[i64; SLOT_COUNT]) -> [i64; SLOT_COUNT] {
    let mut out = [0_i64; SLOT_COUNT];
    for (slot, value) in out.iter_mut().enumerate() {
        *value = round_to_grid(emitted[slot], GRID_MD);
    }
    out
}

fn exact_step(emitted: &[i64; SLOT_COUNT]) -> ([i64; SLOT_COUNT], bool) {
    let snap = snap_step(emitted);
    if snap.max_deviation_md > ADMISSIBLE_RADIUS_MD {
        (*emitted, true)
    } else {
        (crate::codebook::centroid_of(snap.basin), false)
    }
}

fn score_arm(
    truth: &[TruthStep],
    emit: impl Fn(&[i64; SLOT_COUNT]) -> ([i64; SLOT_COUNT], bool),
) -> ArmResult {
    let mut steps = Vec::with_capacity(truth.len());
    let mut violations = 0_u64;
    let mut accuracy_error_md = 0_u64;
    let mut clashes = 0_u64;
    let mut refused_steps = 0_u64;
    for item in truth {
        let (emitted, refused) = emit(&item.emitted_md);
        if refused {
            refused_steps += 1;
        }
        violations += slot_violations(&emitted);
        accuracy_error_md += accuracy_error(&emitted, &item.truth_md);
        clashes += clash_count(&build_backbone(&emitted));
        steps.push(emitted);
    }
    ArmResult {
        steps,
        violations,
        slot_decisions: (truth.len() * SLOT_COUNT) as u64,
        accuracy_error_md,
        clashes,
        refused_steps,
    }
}

/// Run both arms on the pre-registered population for `seed`.
#[must_use]
pub fn run_experiment(seed: u64) -> Experiment {
    let truth = population(seed);
    let baseline = score_arm(&truth, |emitted| (baseline_step(emitted), false));
    let exact = score_arm(&truth, exact_step);
    Experiment {
        seed,
        truth,
        baseline,
        exact,
    }
}

/// Run the pre-registered seed.
#[must_use]
pub fn run_registered() -> Experiment {
    run_experiment(SEED)
}

/// Step count expected by the registration.
#[must_use]
pub fn registered_steps() -> usize {
    STEP_COUNT
}

/// Codebook size, exposed so the binary can print it beside coverage.
#[must_use]
pub fn codebook_basins() -> usize {
    BASINS.len()
}
