//! Measurement binary: run the registered Claim A experiment and print it.

use folding_claim_a::kills::evaluate_registered;
use folding_claim_a::metrics::report;

fn main() {
    let (exp, kills) = evaluate_registered();
    print!("{}", report(&exp));
    for kill in kills {
        println!("kill {} {} {}", kill.id, kill.status, kill.detail);
    }
}
