# folding-claim-a

Does snapping DNA backbone torsions onto a three-basin rotamer codebook
remove out-of-envelope torsions without making the emitted angles worse?

This crate is a pre-registered spike for that question, Claim A of the
exact-substrate thesis. The library keeps every measurement on integers
or fixed-point values. The truth population is synthetic. No coordinate
file is parsed, and no structure is folded.

## What a stranger can verify

```text
cargo test --locked
cargo clippy --all-targets -- -D warnings
cargo fmt --check
cargo run --locked --bin folding-claim-a-spike
```

Those commands re-derive the registered population, both arms, and the
kill battery. Every printed rate carries its denominator.

```rust
use folding_claim_a::codebook::{BasinId, BI};
use folding_claim_a::kills::{check_claim, Claim};
use folding_claim_a::snapper::snap_step;

let snap = snap_step(&BI.centroid_md);
assert_eq!(snap.basin, BasinId::Bi);
assert_eq!(snap.max_deviation_md, 0);

let clean = Claim { text: "violations 0/5120".to_string() };
assert!(check_claim(&clean, "violations 0/5120").is_ok());
assert!(check_claim(&Claim { text: "violations removed".to_string() }, "violations 0/5120").is_err());
```

## What the library computes

- A millidegree circular distance and a grid round.
- The Svozil 2008 AI, BI, and BII centroids, re-implemented so the
  library has no runtime dependency.
- An angle snap that refuses a torsion farther than `10000` millidegrees
  from every basin, and a ten-slot step snap with the published
  `dna-snap` tie-break.
- A synthetic truth mixture and two arms on the same emitted torsions:
  baseline grid rounding, and exact snap with refusal.
- An idealized backbone clash count. Base planes are not modelled.

The published `dna-snap` crate is a dev-dependency only. The test suite
checks that this crate's centroids and step snap agree with it.

## Limits

- The codebook holds 3 of the more than 120 clusters Svozil et al. (2008)
  reported. Coverage of each slot's circle is printed beside the
  violation counts.
- The basin half-width of 10 degrees is a design choice, not a measured
  dispersion.
- The backbone bond table mixes NAKB 1996 lengths with named `[design]`
  lengths.
- Claim A is supported only if the frozen kills hold. A fired kill is
  reported as fired. See `PRE-REGISTRATION.md` and `RESULTS.md`.

`publish = false`. This crate is not a folding predictor.
