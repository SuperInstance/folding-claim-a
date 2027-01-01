//! # folding-claim-a
//!
//! A **pre-registered spike** for claim A of the exact-substrate thesis:
//!
//! > **Claim A (validity per FLOP).** The exact substrate removes a class of
//! > error at no accuracy cost.
//!
//! The class of error under test is the **rotamer-basin constraint**: a
//! torsion that lies outside the envelope of every basin in the codebook.
//! The arms are:
//!
//! - **baseline (C)**: a continuous predictor whose emitted torsions are
//!   rounded to a fixed grid, and whose geometry is built from those values;
//! - **exact (E)**: the *same* emitted torsions, snapped onto the Svozil 2008
//!   rotamer-basin codebook by an exact integer lattice decision that
//!   **refuses** any step whose nearest basin is further away than a declared
//!   admissible radius.
//!
//! Every number in the measurement path is an integer or a fixed-point
//! quantity: there is no floating point in the library or in the binary.
//!
//! # What this crate does not claim
//!
//! - The codebook holds three of the more than 120 DNA clusters Svozil et al.
//!   (2008) reported. Its coverage of the torsion circle and of that
//!   compilation are measured here and printed beside the violation counts.
//! - The geometry is a phosphate-sugar backbone with an idealized bond table.
//!   Base planes are not modelled, so the clash metric covers backbone atoms.
//! - The truth is synthetic: a published-anchored mixture of cluster means
//!   with a published-anchored spread. No coordinate file was parsed.
//!
//! # Where the numbers come from
//!
//! - Svozil, Kalina, Omelka, Schneider (2008), *NAR* 36:3690 — the canonical
//!   cluster means and the cluster sizes.
//! - NAKB valence geometry (1996 lineage) — the phosphate angles and lengths
//!   printed in `research/nightshift/DNA-ANGULAR-GEOMETRY.md`.
//! - Archambault et al. (2026), *NAR* 54:gkag668 — the mean 27.6 degree
//!   deviation of the ideal B-helix torsions from the B circular means.
//! - Svozil et al. (2008) — the BI/BII anticorrelation law
//!   (epsilon = -0.73 zeta + 367 degrees, R^2 = 0.85, N = 2022).
//! - Saenger (1984) fiber averages — the Z-DNA form used for the uncovered
//!   part of the truth mixture.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod codebook;
pub mod experiment;
pub mod geometry;
pub mod kills;
pub mod metrics;
pub mod rng;
pub mod scale;
pub mod snapper;
pub mod trig;
pub mod truth;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
