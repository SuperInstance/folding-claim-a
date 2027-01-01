//! The millidegree scale and the circular arithmetic that goes with it.
//!
//! Every angle in this crate is an integer number of millidegrees (1 degree =
//! 1000 millidegrees, so a full turn is 360000). This is a `[design]` scale
//! choice, not a measurement; it is what lets a comparison of two torsions be
//! exact integer arithmetic.

/// Millidegrees in one degree.
pub const MILLIDEG_PER_DEGREE: i64 = 1_000;

/// A full turn, in millidegrees.
pub const FULL_TURN_MD: i64 = 360_000;

/// A half turn, in millidegrees.
pub const HALF_TURN_MD: i64 = 180_000;

/// Normalize a millidegree value into `[0, 360000)`.
///
/// Negative inputs are the signed convention (a torsion of -98 degrees is
/// 262 degrees) and are brought up into the canonical range here.
#[inline]
pub fn normalize_md(value: i64) -> i64 {
    let r = value % FULL_TURN_MD;
    if r < 0 {
        r + FULL_TURN_MD
    } else {
        r
    }
}

/// The circular distance between two millidegree values.
///
/// The result is in `[0, 180000]`: the shorter way around the circle. Values
/// 359900 and 100 are 200 millidegrees apart.
#[inline]
pub fn circular_distance_md(a: i64, b: i64) -> i64 {
    let d = (normalize_md(a) - normalize_md(b)).abs();
    if d > HALF_TURN_MD {
        FULL_TURN_MD - d
    } else {
        d
    }
}

/// Round a millidegree value onto a grid of the given step, in millidegrees.
///
/// The grid step must divide a full turn exactly, so that the rounding is a
/// projection onto a finite set of values rather than an accumulation of
/// drift.
pub fn round_to_grid(value_md: i64, grid_md: i64) -> i64 {
    assert!(grid_md > 0, "the grid step must be positive");
    assert!(
        FULL_TURN_MD % grid_md == 0,
        "the grid step must divide a full turn"
    );
    let half = grid_md / 2;
    let v = normalize_md(value_md);
    (v + half) % FULL_TURN_MD / grid_md * grid_md
}
