//! Measurement report. Every rate carries its denominator.

use crate::codebook::{slot_coverage_count, Slot, SHIPPED_HALF_WIDTH_MD};
use crate::experiment::Experiment;
use crate::scale::FULL_TURN_MD;
use crate::truth::{STEP_COUNT, SVOZIL_N};

/// Render the registered measurement.
#[must_use]
pub fn report(exp: &Experiment) -> String {
    let slots = exp.baseline.slot_decisions;
    let steps = exp.truth.len() as u64;
    let mut coverage = String::new();
    for slot in Slot::ALL {
        let covered = slot_coverage_count(slot, SHIPPED_HALF_WIDTH_MD) as u64;
        coverage.push_str(&format!(
            "coverage {}={}/{}\n",
            slot.name(),
            covered,
            FULL_TURN_MD
        ));
    }
    format!(
        "\
folding-claim-a measurement
seed={}
steps={}/{}
baseline_violations={}/{}
exact_violations={}/{}
exact_refused_steps={}/{}
baseline_accuracy_error_md={}/{}
exact_accuracy_error_md={}/{}
baseline_clashes={}/{}
exact_clashes={}/{}
svozil_covered_clusters={}/{}
{}claim_a={}
",
        exp.seed,
        steps,
        STEP_COUNT,
        exp.baseline.violations,
        slots,
        exp.exact.violations,
        slots,
        exp.exact.refused_steps,
        steps,
        exp.baseline.accuracy_error_md,
        slots,
        exp.exact.accuracy_error_md,
        slots,
        exp.baseline.clashes,
        steps,
        exp.exact.clashes,
        steps,
        crate::truth::COVERED_N,
        SVOZIL_N,
        coverage,
        crate::kills::claim_a_verdict(exp),
    )
}
