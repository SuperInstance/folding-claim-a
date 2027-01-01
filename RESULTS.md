# RESULTS — folding-claim-a 0.1.0

Measured from a real run:

```text
cargo run --locked --bin folding-claim-a-spike
```

The truth population is synthetic. No coordinate file was parsed. No
structure was folded. Pre-registration hash, unchanged after the run:

```text
cf25ee555edc5c5fa1141666950054c9c320d184f7b5c4aaea14732c2e1d1be1  PRE-REGISTRATION.md
```

The spike on disk stated Claim A and the two arms. It did not state
numeric kills. The battery in `PRE-REGISTRATION.md` was frozen before the
first `cargo test` of the completed crate. No test of this crate predates
that freeze. The kills were not re-tuned after the run.

## Headline

Claim A is **NOT-SUPPORTED**.

The exact arm refused every step: `512/512`. It therefore emitted the
predictor torsions unchanged, and it did not remove the out-of-envelope
class. Exact-arm violations were `3433/5120`. Baseline violations were
`3361/5120`. The frozen validity kill required exact violations strictly
below baseline violations. That kill fired.

The registered truth spread has half-range `27600` millidegrees, and the
admissible radius is `10000` millidegrees. The step snap refuses when the
largest slot deviation exceeds that radius. On this population the radius
rejected the whole sample. That is a result of the frozen parameters, not
a threshold changed after the run.

## Counts

| Measurement | Value |
|---|---|
| steps | 512/512 |
| baseline slot violations | 3361/5120 |
| exact slot violations | 3433/5120 |
| exact refused steps | 512/512 |
| baseline accuracy error | 12865708/5120 md |
| exact accuracy error | 12774302/5120 md |
| baseline clashes | 0/512 |
| exact clashes | 0/512 |
| Svozil covered clusters | 2063/7739 |

Accuracy held: exact error `12774302/5120` md is not above baseline error
`12865708/5120` md. The clash kill held at `0/512` on both arms. Both
arms recorded zero clashes, so the clash metric did not discriminate on
this idealized backbone.

## Coverage

The three-basin codebook does not cover the torsion circle. Measured
coverage at half-width `10000` millidegrees:

| Slot | Coverage |
|---|---|
| gamma | 28001/360000 |
| delta | 47002/360000 |
| epsilon | 60003/360000 |
| zeta | 60003/360000 |
| alpha+1 | 28001/360000 |
| beta+1 | 47002/360000 |
| gamma+1 | 30001/360000 |
| delta+1 | 43002/360000 |
| chi | 58002/360000 |
| chi+1 | 41002/360000 |

## Kills

| Kill | Result | Detail |
|---|---|---|
| K-clean | PASS | BI snap deviation 0/0; member 1/1; clean claim accepted 1/1 |
| K-wrong | PASS | wrong violation claim refused; full-circle coverage claim refused; zero step refused, deviation 172000/10000 |
| K-missing | PASS | missing-denominator claims refused 3/3 |
| K-validity | FIRED | exact 3433/5120 is not below baseline 3361/5120 |
| K-accuracy | HOLD | exact 12774302/5120 md; baseline 12865708/5120 md |
| K-clash | HOLD | exact 0/512; baseline 0/512 |

## Repair disclosed

The preserved CORDIC rotation updated the residual angle with the wrong
sign, and it did not fold angles past `-90` degrees back into the
convergence range. Those two defects were repaired so the builder could
run. The draft module claimed a sine/cosine error below 40 Q30 units.
After the repair, the measured error on every whole degree in
`[-180, 180]` stayed within 128 Q30 units. The test checks that measured
bound.

## Gates

| Gate | Result |
|---|---|
| `cargo test --locked` on stable rustc 1.99.1 | 16/16 passed |
| `cargo test --locked` on rustc 1.86.0 | 16/16 passed |
| `cargo clippy --all-targets -- -D warnings` | clean |
| `cargo fmt --check` | clean |

## What this run does not show

- No crystal structure and no AlphaFold coordinates.
- No claim that a 10 degree snap would remove violations on a narrower
  population. That narrower run was not pre-registered and was not done.
- The clash count of `0/512` is a fact about this idealized builder and
  this cut, not a structural validation.
