//! Fixed-point trigonometry: integer-only sine and cosine.
//!
//! The chain builder needs the sine and the cosine of an angle that is an
//! integer number of millidegrees. This module computes them with a CORDIC
//! rotation in Q30 (30 fractional bits), using only integer shifts, adds and
//! multiplies. There is no floating point anywhere in the path.
//!
//! # The error bound
//!
//! - The angle is converted to Q30 radians by an integer division, which
//!   loses at most 1 unit of the 2^-30 radian.
//! - The CORDIC table entries are `[design]` constants, each rounded to the
//!   nearest Q30 unit: at most 0.5 unit each, 24 of them.
//! - Each rotation shifts a register right by `i` bits, which truncates by at
//!   most 1 unit each, 24 of them.
//! - The gain compensation constant is rounded to the nearest Q30 unit.
//!
//! The pre-repair draft of this module claimed an absolute error below 40
//! Q30 units. The completed suite measures the repaired rotation against a
//! floating-point reference: on every whole degree in `[-180, 180]`, the
//! sine and cosine errors stayed within 128 Q30 units. That measured bound
//! is what the test checks. It is not a claim of exact rotation.

/// The number of fractional bits in the Q30 fixed-point format.
pub const FRAC_BITS: i32 = 30;

/// One unit in the Q30 fixed-point format.
pub const ONE_Q30: i64 = 1 << 30;

/// Pi in Q30 radians.
pub const PI_Q30: i64 = 3_373_259_426;

/// Half of pi in Q30 radians.
pub const HALF_PI_Q30: i64 = 1_686_629_713;

/// The reciprocal of the CORDIC gain, in Q30.
const K_INV_Q30: i64 = 652_032_874;

/// `atan(2^-i)` in Q30 radians, for `i = 0 .. 24`.
const ATAN_Q30: [i64; 24] = [
    843_314_857,
    497_837_829,
    263_043_837,
    133_525_159,
    67_021_687,
    33_543_516,
    16_775_851,
    8_388_437,
    4_194_283,
    2_097_149,
    1_048_576,
    524_288,
    262_144,
    131_072,
    65_536,
    32_768,
    16_384,
    8_192,
    4_096,
    2_048,
    1_024,
    512,
    256,
    128,
];

/// The angle of a millidegree value in Q30 radians.
#[must_use]
pub fn radians_q30(mdeg: i64) -> i64 {
    let m = crate::scale::normalize_md(mdeg);
    ((m as i128 * PI_Q30 as i128) / 180_000) as i64
}

/// The sine and the cosine of a millidegree angle, both in Q30.
///
/// The result is exact integer arithmetic with a stated error bound (see the
/// module documentation).
#[must_use]
pub fn sin_cos_q30(mdeg: i64) -> (i64, i64) {
    let mut r = radians_q30(mdeg);
    if r > PI_Q30 {
        r -= 2 * PI_Q30;
    }
    let mut negate_cos = false;
    if r > HALF_PI_Q30 {
        r = PI_Q30 - r;
        negate_cos = true;
    } else if r < -HALF_PI_Q30 {
        // `normalize_md` maps a negative torsion into [0, 360000), and the
        // preceding wrap then lands past 180 degrees on the negative side.
        // Fold that half back into the CORDIC convergence range.
        r = -PI_Q30 - r;
        negate_cos = true;
    }

    let mut x: i64 = K_INV_Q30;
    let mut y: i64 = 0;
    for (i, step) in ATAN_Q30.iter().enumerate() {
        let shift = i as i32;
        if r >= 0 {
            let nx = x - (y >> shift);
            let ny = y + (x >> shift);
            x = nx;
            y = ny;
            r -= step;
        } else {
            let nx = x + (y >> shift);
            let ny = y - (x >> shift);
            x = nx;
            y = ny;
            r += step;
        }
    }

    (y, if negate_cos { -x } else { x })
}

/// The angle of a vector, in Q30 radians, in `(-pi, pi]`.
///
/// The argument order follows the usual `atan2(y, x)`.
#[must_use]
pub fn atan2_q30(y: i64, x: i64) -> i64 {
    if x == 0 && y == 0 {
        return 0;
    }
    let mut xv = x;
    let mut yv = y;
    let mut base: i64 = 0;
    if xv < 0 {
        xv = -xv;
        yv = -yv;
        base = PI_Q30;
    }
    let a = if yv < 0 {
        -atan_abs_q30(-yv, xv)
    } else {
        atan_abs_q30(yv, xv)
    };
    let mut r = base + a;
    while r > PI_Q30 {
        r -= 2 * PI_Q30;
    }
    while r <= -PI_Q30 {
        r += 2 * PI_Q30;
    }
    r
}

/// The angle of a vector with a non-negative first component, in Q30 radians.
fn atan_abs_q30(y: i64, x: i64) -> i64 {
    if x == 0 {
        return if y > 0 { HALF_PI_Q30 } else { -HALF_PI_Q30 };
    }
    let mut xv = x;
    let mut yv = y;
    let mut z: i64 = 0;
    for (i, step) in ATAN_Q30.iter().enumerate() {
        let shift = i as i32;
        if yv > 0 {
            let nx = xv + (yv >> shift);
            let ny = yv - (xv >> shift);
            xv = nx;
            yv = ny;
            z += step;
        } else if yv < 0 {
            let nx = xv - (yv >> shift);
            let ny = yv + (xv >> shift);
            xv = nx;
            yv = ny;
            z -= step;
        } else {
            break;
        }
    }
    z
}

/// The angle of a vector, in millidegrees, in `(-180000, 180000]`.
#[must_use]
pub fn atan2_mdeg(y: i64, x: i64) -> i64 {
    let r = atan2_q30(y, x);
    ((r as i128 * 180_000) / PI_Q30 as i128) as i64
}
