# PRE-REGISTRATION — folding-claim-a 0.1.0

Frozen before the first `cargo test` of the completed battery. The spike on
disk stated the claim and the two arms. It did not state numeric kills.
The kills below are the battery for that stated claim. They are not
re-tuned after measurement. A kill that fires is reported as fired.

The E-EXACT-1 kills in `research/nightshift/EXACT-GEOMETRY-FOLDING-COMPUTE.md`
(K1–K5, lDDT on held-out chains) are a different experiment. This spike
does not run them and does not borrow their margins.

## Claim under test

Claim A, as stated by the crate: the exact substrate removes a class of
error at no accuracy cost.

The class of error is the rotamer-basin constraint: a torsion that lies
outside the envelope of every basin in the codebook.

Arms, on the same emitted torsions:

- **baseline (C):** round each emitted torsion to a fixed grid and build
  geometry from those values;
- **exact (E):** snap the same emitted torsions onto the Svozil 2008
  codebook. A step whose nearest basin is farther than the admissible
  radius is refused. A refused step is emitted unchanged.

## Fixed measurement

- Seed: `0xC1A1202700000001`
- Population: `512` dinucleotide steps
- Slots per step: `10`
- Slot decisions: `5120`
- Codebook: AI, BI, BII centroids already in `src/codebook.rs`
- Admissible radius: `10000` millidegrees (`SHIPPED_HALF_WIDTH_MD`)
- Baseline grid: `1000` millidegrees
- Covered draws: `2063/7739` of the Svozil 2008 compilation, split
  AI:BI:BII = `192:1531:340`
- Uncovered draws: `5676/7739`, Saenger 1984 Z-DNA C-then-G torsions
  mapped onto the ten step slots
- Truth spread: each slot receives a circular offset drawn uniformly from
  `[-27600, 27600]` millidegrees. The `27600` figure is anchored to the
  Archambault 2026 mean deviation of `27.6` degrees. It is a half-range,
  not a claim that the sample mean equals `27.6` degrees.
- Predictor offset: each emitted slot is the truth plus a circular offset
  drawn uniformly from `[-5000, 5000]` millidegrees
- Clash threshold: non-bonded backbone atoms closer than `220` picometres
- Bond lengths taken from the NAKB 1996 table where that table prints
  them (P–O5′ `1593` pm, P–O3′ `1607` pm). Other backbone lengths and
  angles in the idealized builder are `[design]` and are named in
  `src/geometry.rs`.

No coordinate file is parsed. The truth is synthetic.

## Kill battery

### K-clean — clean control passes

The BI centroid step must:

- snap to BI with max deviation `0`;
- lie inside the BI envelope at half-width `10000`;
- be accepted by the claim checker when the claim text carries the
  matching numerator and denominator.

If any of those fail, the battery is NOT-READY.

### K-wrong — a wrong claim is refused

A claim that does not match the measurement is refused. Fixtures:

1. claim text `violations 0/5120` when the measured exact-arm violation
   count is not `0`;
2. claim text `coverage 360000/360000` for a slot whose measured coverage
   is not the full circle;
3. a step with every slot at `0` millidegrees, which is outside every
   basin envelope at radius `10000`. The exact arm must refuse that step.
   Accepting it is a detector failure and the battery is NOT-READY.

### K-missing — a missing claim is refused

A claim with no denominator is refused. Fixtures:

1. `violations removed`;
2. `coverage 12%`;
3. an empty claim.

The clean control still passes. If a missing claim is accepted, the
battery is NOT-READY.

### K-validity — Claim A validity

Let `V_c` be baseline slot violations and `V_e` exact-arm slot violations,
both over `5120` slots. Refused steps stay in the denominator.

- Claim A validity HOLDS only if `V_e < V_c`.
- If `V_e >= V_c`, Claim A is NOT-SUPPORTED on validity.
- The threshold is not relaxed to `<=`.

### K-accuracy — Claim A accuracy cost

Let `A_c` and `A_e` be the sums of circular millidegree error against
truth, over the same `5120` slots.

- Claim A accuracy HOLDS only if `A_e <= A_c`.
- If `A_e > A_c`, Claim A is NOT-SUPPORTED on accuracy.
- No slack is added after the run.

### K-clash — Claim A clash cost

Let `C_c` and `C_e` be backbone clash counts over the `512` built steps.

- Claim A clash HOLDS only if `C_e <= C_c`.
- If `C_e > C_c`, Claim A is NOT-SUPPORTED on clashes.

Claim A is SUPPORTED only if K-validity, K-accuracy, and K-clash all
HOLD, and K-clean, K-wrong, and K-missing all pass as instrument checks.
Otherwise the scientific verdict is NOT-SUPPORTED. Instrument failure is
NOT-READY.

## What this registration does not claim

- No crystal structure, no AlphaFold output, no live folding run.
- No claim that the three-basin codebook covers the Svozil compilation.
- No claim that the idealized backbone is a measured structure.
- No floating-point number in the library or the measurement binary.
- The millidegree scale and the `220` pm clash cut are design choices.
