//! The exact snap: an integer lattice decision on the torsion circle.
//!
//! Two decisions live here, and they are deliberately kept apart.
//!
//! - **The angle snap** ([ `snap_angle` ]) is the one this spike measures.
//!   It takes one torsion angle and one slot, finds the nearest basin
//!   centroid *for that slot*, and returns the snapped value together with
//!   the exact integer deviation. It **refuses**: an angle whose nearest
//!   basin is farther away than the admissible radius is not snapped, and
//!   the emitted value is the input, unchanged.
//! - **The step snap** ([ `snap_step` ]) is the published `dna-snap`
//!   semantics, re-implemented here so that the crate has no runtime
//!   dependency on it: the distance between a measured ten-slot vector and
//!   a basin centroid is the **largest** circular distance over the ten
//!   slots, and the nearest basin wins, with the sum of the distances and
//!   then the codebook order as the tie-break.
//!
//! Every number here is an integer number of millidegrees. No floating
//! point takes part in either decision, and neither decision uses the
//! interval machinery that the membership test uses.
//!
//! # The admissible radius
//!
//! The radius is the basin half-width, [ `crate::codebook::SHIPPED_HALF_WIDTH_MD` ],
//! which is a `[design]` choice inherited from `dna-snap` 0.1.0: no
//! rotamer-basin dispersion was measured for these clusters.

use crate::codebook::{basin, BasinId, Slot, BASINS, SLOT_COUNT};
use crate::scale::{circular_distance_md, normalize_md};

/// The largest deviation from a basin centroid that the angle snap accepts.
///
/// A `[design]` choice, inherited from `dna-snap` 0.1.0.
pub const ADMISSIBLE_RADIUS_MD: i64 = crate::codebook::SHIPPED_HALF_WIDTH_MD;

/// The decision the angle snap took on one torsion angle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AngleSnap {
    /// Whether the angle was snapped at all.
    ///
    /// A refused angle is emitted unchanged.
    pub snapped: bool,
    /// The basin the angle was snapped onto, when it was snapped.
    pub basin: Option<BasinId>,
    /// The emitted value: the basin centroid when snapped, the input when
    /// refused.
    pub value_md: i64,
    /// The exact deviation from the snapped centroid, in millidegrees.
    ///
    /// `None` when the angle was refused.
    pub deviation_md: Option<i64>,
    /// The nearest basin, whether or not the angle was snapped.
    pub nearest_basin: BasinId,
    /// The exact circular distance to that nearest basin, in millidegrees.
    pub nearest_distance_md: i64,
    /// Another basin that is exactly as close, if there is one.
    ///
    /// The snap still picks one basin, deterministically, but the distance
    /// alone does not name it.
    pub ambiguous_with: Option<BasinId>,
}

/// The nearest basin for one slot and one angle, and the exact distance to it.
///
/// Two basins can be exactly as close; the tie is broken by the codebook
/// order and reported in the third element.
#[must_use]
pub fn nearest_basin(slot: Slot, value_md: i64) -> (BasinId, i64, Option<BasinId>) {
    let value = normalize_md(value_md);
    let mut best: Option<(i64, usize, BasinId)> = None;
    for candidate in BASINS.iter() {
        let distance = circular_distance_md(value, candidate.centroid_md[slot.index()]);
        let index = candidate.id.codebook_index();
        let better = match &best {
            None => true,
            Some((best_distance, best_index, _)) => {
                (distance, index) < (*best_distance, *best_index)
            }
        };
        if better {
            best = Some((distance, index, candidate.id));
        }
    }
    let (distance, _, id) = best.expect("the codebook is not empty");
    let ambiguous_with = BASINS
        .iter()
        .find(|other| {
            other.id != id
                && circular_distance_md(value, other.centroid_md[slot.index()]) == distance
        })
        .map(|other| other.id);
    (id, distance, ambiguous_with)
}

/// Snap one torsion angle onto the nearest basin centroid for its slot.
///
/// The snap refuses when the nearest basin is farther away than
/// [ `ADMISSIBLE_RADIUS_MD` ]: the emitted value is then the input,
/// unchanged, and `deviation_md` is `None`.
#[must_use]
pub fn snap_angle(slot: Slot, value_md: i64) -> AngleSnap {
    let value = normalize_md(value_md);
    let (nearest_basin, distance, ambiguous_with) = nearest_basin(slot, value);
    if distance <= ADMISSIBLE_RADIUS_MD {
        AngleSnap {
            snapped: true,
            basin: Some(nearest_basin),
            value_md: basin(nearest_basin).centroid_md[slot.index()],
            deviation_md: Some(distance),
            nearest_basin,
            nearest_distance_md: distance,
            ambiguous_with,
        }
    } else {
        AngleSnap {
            snapped: false,
            basin: None,
            value_md: value,
            deviation_md: None,
            nearest_basin,
            nearest_distance_md: distance,
            ambiguous_with: None,
        }
    }
}

/// The decision the step snap took on one ten-slot torsion vector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepSnap {
    /// The basin the vector was snapped onto.
    pub basin: BasinId,
    /// The largest circular distance to the snapped basin, in millidegrees.
    pub max_deviation_md: i64,
    /// The sum of the per-slot distances, in millidegrees.
    pub sum_deviation_md: i64,
    /// The circular distance to the snapped basin, slot by slot.
    pub slot_deviation_md: [i64; SLOT_COUNT],
    /// Another basin that is exactly as far, if there is one.
    pub ambiguous_with: Option<BasinId>,
}

/// The circular distance from a measured vector to a basin centroid, slot by
/// slot.
#[must_use]
pub fn deviations_to(id: BasinId, measured_md: &[i64; SLOT_COUNT]) -> [i64; SLOT_COUNT] {
    let centroid = crate::codebook::centroid_of(id);
    let mut out = [0_i64; SLOT_COUNT];
    for (slot, out_slot) in out.iter_mut().enumerate() {
        *out_slot = circular_distance_md(measured_md[slot], centroid[slot]);
    }
    out
}

/// Snap a measured ten-slot torsion vector onto the nearest basin.
///
/// This is the published `dna-snap` semantics, re-implemented: the
/// distance is the largest circular distance over the ten slots, the sum of
/// the distances breaks a tie, and the codebook order breaks the rest.
#[must_use]
pub fn snap_step(measured_md: &[i64; SLOT_COUNT]) -> StepSnap {
    let mut best: Option<(i64, i64, usize, [i64; SLOT_COUNT], BasinId)> = None;
    for candidate in BASINS.iter() {
        let deviations = deviations_to(candidate.id, measured_md);
        let max = deviations.iter().copied().max().unwrap_or(0);
        let sum: i64 = deviations.iter().sum();
        let index = candidate.id.codebook_index();
        let better = match &best {
            None => true,
            Some((best_max, best_sum, best_index, _, _)) => {
                (max, sum, index) < (*best_max, *best_sum, *best_index)
            }
        };
        if better {
            best = Some((max, sum, index, deviations, candidate.id));
        }
    }
    let (max, sum, _, deviations, basin) = best.expect("the codebook is not empty");
    let ambiguous_with = BASINS.iter().find(|other| {
        other.id != basin
            && deviations_to(other.id, measured_md)
                .iter()
                .copied()
                .max()
                .unwrap_or(0)
                == max
    });
    StepSnap {
        basin,
        max_deviation_md: max,
        sum_deviation_md: sum,
        slot_deviation_md: deviations,
        ambiguous_with: ambiguous_with.map(|other| other.id),
    }
}
