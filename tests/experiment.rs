//! Integration check: the registered experiment prints denominators.

use folding_claim_a::experiment::run_registered;
use folding_claim_a::kills::evaluate;
use folding_claim_a::metrics::report;

#[test]
fn registered_report_carries_denominators_and_a_verdict() {
    let exp = run_registered();
    let text = report(&exp);
    for needle in [
        "steps=512/512",
        "baseline_violations=",
        "exact_violations=",
        "/5120",
        "exact_refused_steps=",
        "/512",
        "baseline_accuracy_error_md=",
        "exact_accuracy_error_md=",
        "baseline_clashes=",
        "exact_clashes=",
        "coverage gamma=",
        "/360000",
        "claim_a=",
    ] {
        assert!(text.contains(needle), "report missing {needle}\n{text}");
    }
    let results = evaluate(&exp);
    assert_eq!(results.len(), 6);
}
