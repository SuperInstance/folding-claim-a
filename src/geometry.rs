//! Idealized phosphate-sugar backbone, built from integer torsions.
//!
//! Base planes are not modelled. Coordinates are picometres. Directions
//! come from the crate's Q30 sine and cosine. There is no floating point.
//!
//! Bond lengths printed by the NAKB 1996 table are used as printed, rounded
//! to the nearest picometre: P–O5′ `1593`, P–O3′ `1607`. Every other length
//! and angle in this builder is a `[design]` idealized value, named on the
//! constant that holds it.

use crate::codebook::SLOT_COUNT;
use crate::trig::{sin_cos_q30, ONE_Q30};

/// Clash cut: non-bonded backbone atoms closer than this, in picometres.
pub const CLASH_CUT_PM: i64 = 220;

/// NAKB 1996 P–O5′, picometres.
pub const BOND_P_O5_PM: i64 = 1_593;
/// NAKB 1996 P–O3′, picometres.
pub const BOND_P_O3_PM: i64 = 1_607;
/// `[design]` O5′–C5′, picometres.
pub const BOND_O5_C5_PM: i64 = 1_420;
/// `[design]` C5′–C4′, picometres.
pub const BOND_C5_C4_PM: i64 = 1_510;
/// `[design]` C4′–C3′, picometres.
pub const BOND_C4_C3_PM: i64 = 1_520;
/// `[design]` C3′–O3′, picometres.
pub const BOND_C3_O3_PM: i64 = 1_420;

/// NAKB 1996 P–O5′–C5′, millidegrees.
pub const ANGLE_P_O5_C5_MD: i64 = 120_900;
/// NAKB 1996 C3′–O3′–P, millidegrees.
pub const ANGLE_C3_O3_P_MD: i64 = 119_700;
/// `[design]` tetrahedral sugar angle, millidegrees.
pub const ANGLE_TET_MD: i64 = 109_500;
/// `[design]` O3′–P–O5′, millidegrees. NAKB prints 104.0 degrees.
pub const ANGLE_O3_P_O5_MD: i64 = 104_000;

/// Saenger 1984 B-DNA fiber alpha, used only to anchor residue 0.
///
/// The step vector starts at gamma, so residue-0 alpha is not a measured
/// slot. This anchor is `[design]`.
pub const ANCHOR_ALPHA0_MD: i64 = 319_000;
/// Saenger 1984 B-DNA fiber beta, residue-0 anchor. `[design]`.
pub const ANCHOR_BETA0_MD: i64 = 136_000;

/// One backbone atom.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Atom {
    /// Picometre x.
    pub x: i64,
    /// Picometre y.
    pub y: i64,
    /// Picometre z.
    pub z: i64,
}

/// Built backbone for one dinucleotide step: two residues, 12 atoms.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Backbone {
    /// Atoms in chain order.
    pub atoms: [Atom; 12],
}

fn add(a: Atom, dx: i64, dy: i64, dz: i64) -> Atom {
    Atom {
        x: a.x + dx,
        y: a.y + dy,
        z: a.z + dz,
    }
}

fn sub(a: Atom, b: Atom) -> (i64, i64, i64) {
    (a.x - b.x, a.y - b.y, a.z - b.z)
}

fn scale_q30(v: (i64, i64, i64), length_pm: i64) -> (i64, i64, i64) {
    (
        ((v.0 as i128 * length_pm as i128) / ONE_Q30 as i128) as i64,
        ((v.1 as i128 * length_pm as i128) / ONE_Q30 as i128) as i64,
        ((v.2 as i128 * length_pm as i128) / ONE_Q30 as i128) as i64,
    )
}

fn norm_q30(v: (i64, i64, i64)) -> i64 {
    let n2 = (v.0 as i128) * (v.0 as i128)
        + (v.1 as i128) * (v.1 as i128)
        + (v.2 as i128) * (v.2 as i128);
    isqrt_i128(n2) as i64
}

fn isqrt_i128(n: i128) -> i128 {
    if n <= 0 {
        return 0;
    }
    let mut x = n;
    let mut y = (x + 1) / 2;
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}

fn normalize_q30(v: (i64, i64, i64)) -> (i64, i64, i64) {
    let n = norm_q30(v);
    if n == 0 {
        return (ONE_Q30, 0, 0);
    }
    (
        ((v.0 as i128 * ONE_Q30 as i128) / n as i128) as i64,
        ((v.1 as i128 * ONE_Q30 as i128) / n as i128) as i64,
        ((v.2 as i128 * ONE_Q30 as i128) / n as i128) as i64,
    )
}

fn cross(a: (i64, i64, i64), b: (i64, i64, i64)) -> (i64, i64, i64) {
    (
        ((a.1 as i128 * b.2 as i128 - a.2 as i128 * b.1 as i128) / ONE_Q30 as i128) as i64,
        ((a.2 as i128 * b.0 as i128 - a.0 as i128 * b.2 as i128) / ONE_Q30 as i128) as i64,
        ((a.0 as i128 * b.1 as i128 - a.1 as i128 * b.0 as i128) / ONE_Q30 as i128) as i64,
    )
}

fn dot(a: (i64, i64, i64), b: (i64, i64, i64)) -> i64 {
    (((a.0 as i128 * b.0 as i128) + (a.1 as i128 * b.1 as i128) + (a.2 as i128 * b.2 as i128))
        / ONE_Q30 as i128) as i64
}

/// Place atom D from A-B-C, bond length, bond angle, and torsion.
fn place(a: Atom, b: Atom, c: Atom, bond_pm: i64, angle_md: i64, torsion_md: i64) -> Atom {
    let bc = normalize_q30(sub(c, b));
    let ba = normalize_q30(sub(a, b));
    // Local frame: axis along C-> next is opposite bc, rotated by the bond angle.
    let mut n = cross(ba, bc);
    if norm_q30(n) == 0 {
        n = cross(bc, (0, ONE_Q30, 0));
        if norm_q30(n) == 0 {
            n = cross(bc, (ONE_Q30, 0, 0));
        }
    }
    let n = normalize_q30(n);
    let m = normalize_q30(cross(n, bc));
    let (sin_a, cos_a) = sin_cos_q30(angle_md);
    let (sin_t, cos_t) = sin_cos_q30(torsion_md);
    // Direction from C: rotate -bc by (180deg - angle) in the torsion frame.
    // Use the standard natural-extension frame:
    // d = -bc * cos(angle) + m * sin(angle) * cos(torsion) + n * sin(angle) * sin(torsion)
    let dx = ((-bc.0 as i128 * cos_a as i128) / ONE_Q30 as i128
        + (m.0 as i128 * sin_a as i128 * cos_t as i128) / (ONE_Q30 as i128 * ONE_Q30 as i128)
        + (n.0 as i128 * sin_a as i128 * sin_t as i128) / (ONE_Q30 as i128 * ONE_Q30 as i128))
        as i64;
    let dy = ((-bc.1 as i128 * cos_a as i128) / ONE_Q30 as i128
        + (m.1 as i128 * sin_a as i128 * cos_t as i128) / (ONE_Q30 as i128 * ONE_Q30 as i128)
        + (n.1 as i128 * sin_a as i128 * sin_t as i128) / (ONE_Q30 as i128 * ONE_Q30 as i128))
        as i64;
    let dz = ((-bc.2 as i128 * cos_a as i128) / ONE_Q30 as i128
        + (m.2 as i128 * sin_a as i128 * cos_t as i128) / (ONE_Q30 as i128 * ONE_Q30 as i128)
        + (n.2 as i128 * sin_a as i128 * sin_t as i128) / (ONE_Q30 as i128 * ONE_Q30 as i128))
        as i64;
    let dir = normalize_q30((dx, dy, dz));
    let step = scale_q30(dir, bond_pm);
    add(c, step.0, step.1, step.2)
}

fn dist2(a: Atom, b: Atom) -> i128 {
    let dx = (a.x - b.x) as i128;
    let dy = (a.y - b.y) as i128;
    let dz = (a.z - b.z) as i128;
    dx * dx + dy * dy + dz * dz
}

/// Build the idealized backbone for one step.
///
/// Atom order: residue0 P, O5, C5, C4, C3, O3, then residue1 P, O5, C5, C4,
/// C3, O3.
#[must_use]
pub fn build_backbone(step_md: &[i64; SLOT_COUNT]) -> Backbone {
    let gamma = step_md[0];
    let delta = step_md[1];
    let epsilon = step_md[2];
    let zeta = step_md[3];
    let alpha1 = step_md[4];
    let beta1 = step_md[5];
    let gamma1 = step_md[6];
    let delta1 = step_md[7];

    let p0 = Atom { x: 0, y: 0, z: 0 };
    let o5_0 = Atom {
        x: BOND_P_O5_PM,
        y: 0,
        z: 0,
    };
    let c5_0 = Atom {
        x: BOND_P_O5_PM
            + ((BOND_O5_C5_PM as i128 * sin_cos_q30(ANGLE_P_O5_C5_MD).1 as i128) / ONE_Q30 as i128)
                as i64,
        y: ((BOND_O5_C5_PM as i128 * sin_cos_q30(ANGLE_P_O5_C5_MD).0 as i128) / ONE_Q30 as i128)
            as i64,
        z: 0,
    };
    // Residue 0 alpha/beta are anchors, used to place C4 from the opening frame.
    let c4_0 = place(p0, o5_0, c5_0, BOND_C5_C4_PM, ANGLE_TET_MD, ANCHOR_BETA0_MD);
    let c3_0 = place(o5_0, c5_0, c4_0, BOND_C4_C3_PM, ANGLE_TET_MD, gamma);
    let o3_0 = place(c5_0, c4_0, c3_0, BOND_C3_O3_PM, ANGLE_TET_MD, delta);
    let p1 = place(c4_0, c3_0, o3_0, BOND_P_O3_PM, ANGLE_C3_O3_P_MD, epsilon);
    let o5_1 = place(c3_0, o3_0, p1, BOND_P_O5_PM, ANGLE_O3_P_O5_MD, zeta);
    let c5_1 = place(o3_0, p1, o5_1, BOND_O5_C5_PM, ANGLE_P_O5_C5_MD, alpha1);
    let c4_1 = place(p1, o5_1, c5_1, BOND_C5_C4_PM, ANGLE_TET_MD, beta1);
    let c3_1 = place(o5_1, c5_1, c4_1, BOND_C4_C3_PM, ANGLE_TET_MD, gamma1);
    let o3_1 = place(c5_1, c4_1, c3_1, BOND_C3_O3_PM, ANGLE_TET_MD, delta1);

    let _ = ANCHOR_ALPHA0_MD;
    Backbone {
        atoms: [
            p0, o5_0, c5_0, c4_0, c3_0, o3_0, p1, o5_1, c5_1, c4_1, c3_1, o3_1,
        ],
    }
}

/// Count non-bonded atom pairs closer than [`CLASH_CUT_PM`].
///
/// Directly bonded neighbors, and pairs two bonds apart, are excluded.
#[must_use]
pub fn clash_count(backbone: &Backbone) -> u64 {
    let cut2 = (CLASH_CUT_PM as i128) * (CLASH_CUT_PM as i128);
    let mut clashes = 0_u64;
    for i in 0..backbone.atoms.len() {
        for j in (i + 1)..backbone.atoms.len() {
            if j <= i + 2 {
                continue;
            }
            if dist2(backbone.atoms[i], backbone.atoms[j]) < cut2 {
                clashes += 1;
            }
        }
    }
    clashes
}

/// Dot product helper kept for the frame check in tests.
#[must_use]
pub fn frame_dot(a: Atom, b: Atom) -> i64 {
    dot((a.x, a.y, a.z), (b.x, b.y, b.z))
}
