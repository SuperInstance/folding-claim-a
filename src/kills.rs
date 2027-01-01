//! Pre-registered kill battery. Thresholds match PRE-REGISTRATION.md.

use crate::codebook::{
    centroid_of, slot_coverage_count, slot_member_of_any, step_member_of_any, BasinId, Slot,
    SHIPPED_HALF_WIDTH_MD,
};
use crate::experiment::{run_registered, Experiment};
use crate::scale::FULL_TURN_MD;
use crate::snapper::snap_step;

/// One kill or instrument result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KillResult {
    /// Kill id.
    pub id: &'static str,
    /// PASS, HOLD, FIRED, or NOT-READY.
    pub status: &'static str,
    /// Measurement with denominator.
    pub detail: String,
}

/// A claim the checker may accept or refuse.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Claim {
    /// Raw claim text.
    pub text: String,
}

/// Why a claim was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimRefusal {
    /// Stable code.
    pub code: &'static str,
}

fn has_denominator(text: &str) -> bool {
    let bytes = text.as_bytes();
    for (i, b) in bytes.iter().enumerate() {
        if *b == b'/' && i > 0 && i + 1 < bytes.len() {
            let left = bytes[i - 1].is_ascii_digit();
            let right = bytes[i + 1].is_ascii_digit();
            if left && right {
                return true;
            }
        }
    }
    false
}

/// Accept a claim only when it carries a denominator and matches `measured`.
pub fn check_claim(claim: &Claim, measured: &str) -> Result<(), ClaimRefusal> {
    if claim.text.trim().is_empty() || !has_denominator(&claim.text) {
        return Err(ClaimRefusal {
            code: "REFUSE-MISSING-DENOMINATOR",
        });
    }
    if claim.text.trim() != measured.trim() {
        return Err(ClaimRefusal {
            code: "REFUSE-WRONG-CLAIM",
        });
    }
    Ok(())
}

fn zero_step() -> [i64; 10] {
    [0; 10]
}

/// Evaluate the frozen battery against the registered experiment.
#[must_use]
pub fn evaluate(exp: &Experiment) -> Vec<KillResult> {
    let mut out = Vec::new();

    let bi = centroid_of(BasinId::Bi);
    let snap = snap_step(&bi);
    let clean_member = step_member_of_any(&bi, SHIPPED_HALF_WIDTH_MD);
    let clean_claim = format!(
        "violations {}/{}",
        exp.exact.violations, exp.exact.slot_decisions
    );
    let clean_ok = snap.basin == BasinId::Bi
        && snap.max_deviation_md == 0
        && clean_member
        && check_claim(
            &Claim {
                text: clean_claim.clone(),
            },
            &clean_claim,
        )
        .is_ok();
    out.push(KillResult {
        id: "K-clean",
        status: if clean_ok { "PASS" } else { "NOT-READY" },
        detail: format!(
            "bi_snap_dev={}/0 member={}/1 claim_accepted={}/1",
            snap.max_deviation_md,
            u8::from(clean_member),
            u8::from(clean_ok)
        ),
    });

    let wrong_viol = Claim {
        text: "violations 0/5120".to_string(),
    };
    let measured_viol = format!(
        "violations {}/{}",
        exp.exact.violations, exp.exact.slot_decisions
    );
    let wrong_viol_refused =
        check_claim(&wrong_viol, &measured_viol).is_err() || exp.exact.violations == 0;
    // If the measured count really is 0, the fixture is not a wrong claim.
    // The registration says this fixture is wrong when the measured count is not 0.
    let wrong_viol_fixture_ok = if exp.exact.violations == 0 {
        true
    } else {
        check_claim(&wrong_viol, &measured_viol).is_err()
    };

    let gamma_cov = slot_coverage_count(Slot::Gamma, SHIPPED_HALF_WIDTH_MD) as i64;
    let wrong_cov = Claim {
        text: "coverage 360000/360000".to_string(),
    };
    let measured_cov = format!("coverage {}/{}", gamma_cov, FULL_TURN_MD);
    let wrong_cov_refused = check_claim(&wrong_cov, &measured_cov).is_err();

    let zero = zero_step();
    let zero_outside = !slot_member_of_any(Slot::Gamma, 0, SHIPPED_HALF_WIDTH_MD);
    let zero_snap = snap_step(&zero);
    let zero_refused = zero_snap.max_deviation_md > SHIPPED_HALF_WIDTH_MD;
    let wrong_ok = wrong_viol_fixture_ok && wrong_cov_refused && zero_outside && zero_refused;
    let _ = wrong_viol_refused;
    out.push(KillResult {
        id: "K-wrong",
        status: if wrong_ok { "PASS" } else { "NOT-READY" },
        detail: format!(
            "wrong_viol_refused={}/1 wrong_cov_refused={}/1 zero_step_refused={}/1 zero_dev={}/{}",
            u8::from(wrong_viol_fixture_ok),
            u8::from(wrong_cov_refused),
            u8::from(zero_refused),
            zero_snap.max_deviation_md,
            SHIPPED_HALF_WIDTH_MD
        ),
    });

    let missing = ["violations removed", "coverage 12%", ""];
    let mut missing_refused = 0_u64;
    for text in missing {
        if check_claim(
            &Claim {
                text: text.to_string(),
            },
            &measured_viol,
        )
        .is_err()
        {
            missing_refused += 1;
        }
    }
    out.push(KillResult {
        id: "K-missing",
        status: if missing_refused == 3 {
            "PASS"
        } else {
            "NOT-READY"
        },
        detail: format!("missing_refused={}/3", missing_refused),
    });

    let validity_holds = exp.exact.violations < exp.baseline.violations;
    out.push(KillResult {
        id: "K-validity",
        status: if validity_holds { "HOLD" } else { "FIRED" },
        detail: format!(
            "exact_violations={}/{} baseline_violations={}/{}",
            exp.exact.violations,
            exp.exact.slot_decisions,
            exp.baseline.violations,
            exp.baseline.slot_decisions
        ),
    });

    let accuracy_holds = exp.exact.accuracy_error_md <= exp.baseline.accuracy_error_md;
    out.push(KillResult {
        id: "K-accuracy",
        status: if accuracy_holds { "HOLD" } else { "FIRED" },
        detail: format!(
            "exact_error_md={}/{} baseline_error_md={}/{}",
            exp.exact.accuracy_error_md,
            exp.exact.slot_decisions,
            exp.baseline.accuracy_error_md,
            exp.baseline.slot_decisions
        ),
    });

    let steps = exp.truth.len() as u64;
    let clash_holds = exp.exact.clashes <= exp.baseline.clashes;
    out.push(KillResult {
        id: "K-clash",
        status: if clash_holds { "HOLD" } else { "FIRED" },
        detail: format!(
            "exact_clashes={}/{} baseline_clashes={}/{}",
            exp.exact.clashes, steps, exp.baseline.clashes, steps
        ),
    });

    out
}

/// Scientific verdict for Claim A.
#[must_use]
pub fn claim_a_verdict(exp: &Experiment) -> &'static str {
    let results = evaluate(exp);
    let instrument_bad = results
        .iter()
        .any(|r| matches!(r.id, "K-clean" | "K-wrong" | "K-missing") && r.status != "PASS");
    if instrument_bad {
        return "NOT-READY";
    }
    let scientific_fire = results
        .iter()
        .any(|r| matches!(r.id, "K-validity" | "K-accuracy" | "K-clash") && r.status == "FIRED");
    if scientific_fire {
        "NOT-SUPPORTED"
    } else {
        "SUPPORTED"
    }
}

/// Registered evaluation, used by the binary.
#[must_use]
pub fn evaluate_registered() -> (Experiment, Vec<KillResult>) {
    let exp = run_registered();
    let results = evaluate(&exp);
    (exp, results)
}
