//! The rotamer-basin codebook this spike snaps onto.
//!
//! # Where the numbers come from
//!
//! Svozil, Kalina, Omelka and Schneider (2008), *Nucleic Acids Research*
//! 36:3690, clustered 7739 dinucleotides from 447 crystal structures into
//! named basins and printed the canonical cluster means in a 0-360 degree
//! convention. This table carries the three basins the codebook holds:
//!
//! | basin | N (dinucleotides) | source |
//! |---|---|---|
//! | AI | 192 | Svozil 2008 Table 4 |
//! | BI | 1531 | Svozil 2008 Table 4 |
//! | BII | 340 | Svozil 2008 Table 4 |
//!
//! The `N` values are cluster sizes inside that one 2008 compilation of 7739
//! dinucleotides. They are **not** a population frequency in solution, and the
//! three basins hold 2063 of the 7739: the codebook covers a minority of the
//! clusters Svozil reported (more than 120).
//!
//! The slot layout is the dinucleotide-step layout: the four backbone torsions
//! of the first residue (`gamma`, `delta`, `epsilon`, `zeta`), the first
//! two of the next residue (`alpha_next`, `beta_next`), the next residue's
//! `gamma` and `delta`, and the glycosidic `chi` of both residues.
//!
//! The numbers here are re-implemented from the published table so that this
//! crate stays dependency-free. The test suite composes the published
//! `dna-snap` crate by version and checks that this table and this crate's
//! snap semantics agree with it.

use crate::scale::{circular_distance_md, FULL_TURN_MD};

/// The number of torsion slots in a step vector.
pub const SLOT_COUNT: usize = 10;

/// The basin-envelope half-width shipped by `dna-snap` 0.1.0, in millidegrees.
///
/// This is a `[design]` choice, not a measured dispersion: no rotamer-basin
/// spread was measured for these clusters. For scale, the 79-157 degree spread
/// of `delta` inside one B-DNA crystal is wider than this window.
pub const SHIPPED_HALF_WIDTH_MD: i64 = 10_000;

/// One torsion slot of a dinucleotide step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Slot {
    /// The `gamma` torsion of the first residue.
    Gamma,
    /// The `delta` torsion of the first residue.
    Delta,
    /// The `epsilon` torsion of the first residue.
    Epsilon,
    /// The `zeta` torsion of the first residue.
    Zeta,
    /// The `alpha` torsion of the next residue.
    AlphaNext,
    /// The `beta` torsion of the next residue.
    BetaNext,
    /// The `gamma` torsion of the next residue.
    GammaNext,
    /// The `delta` torsion of the next residue.
    DeltaNext,
    /// The glycosidic `chi` torsion of the first residue.
    Chi,
    /// The glycosidic `chi` torsion of the next residue.
    ChiNext,
}

impl Slot {
    /// Every slot, in step order.
    pub const ALL: [Slot; SLOT_COUNT] = [
        Slot::Gamma,
        Slot::Delta,
        Slot::Epsilon,
        Slot::Zeta,
        Slot::AlphaNext,
        Slot::BetaNext,
        Slot::GammaNext,
        Slot::DeltaNext,
        Slot::Chi,
        Slot::ChiNext,
    ];

    /// The slot's position in a step vector.
    #[must_use]
    pub const fn index(self) -> usize {
        self as usize
    }

    /// The slot's name as the source table prints it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Slot::Gamma => "gamma",
            Slot::Delta => "delta",
            Slot::Epsilon => "epsilon",
            Slot::Zeta => "zeta",
            Slot::AlphaNext => "alpha+1",
            Slot::BetaNext => "beta+1",
            Slot::GammaNext => "gamma+1",
            Slot::DeltaNext => "delta+1",
            Slot::Chi => "chi",
            Slot::ChiNext => "chi+1",
        }
    }
}

/// Which basin a torsion vector was snapped onto.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BasinId {
    /// The canonical A-form cluster.
    Ai,
    /// The canonical B-form cluster.
    Bi,
    /// The second B-form cluster (the crankshaft partner of BI).
    Bii,
}

impl BasinId {
    /// Every basin, in codebook order.
    pub const ALL: [BasinId; 3] = [BasinId::Ai, BasinId::Bi, BasinId::Bii];

    /// The basin's label as the source table prints it.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            BasinId::Ai => "AI",
            BasinId::Bi => "BI",
            BasinId::Bii => "BII",
        }
    }

    /// The basin's position in the codebook, used as the deterministic
    /// tie-break when two basins are exactly as close.
    #[must_use]
    pub const fn codebook_index(self) -> usize {
        self as usize
    }
}

/// One basin: its centroid, its cluster size, and where the numbers came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Basin {
    /// Which basin this is.
    pub id: BasinId,
    /// The number of dinucleotides in the cluster, as printed by the source.
    pub cluster_n: u32,
    /// The source the centroid came from.
    pub source: &'static str,
    /// The canonical cluster mean of every slot, in millidegrees.
    pub centroid_md: [i64; SLOT_COUNT],
}

/// The canonical A-form cluster: 192 dinucleotides.
pub const AI: Basin = Basin {
    id: BasinId::Ai,
    cluster_n: 192,
    source: "Svozil et al. 2008 (NAR 36:3690) canonical cluster means",
    centroid_md: [
        54_000, 82_000, 205_000, 285_000, 294_000, 172_000, 55_000, 83_000, 201_000, 202_000,
    ],
};

/// The canonical B-form cluster: 1531 dinucleotides.
pub const BI: Basin = Basin {
    id: BasinId::Bi,
    cluster_n: 1531,
    source: "Svozil et al. 2008 (NAR 36:3690) canonical cluster means",
    centroid_md: [
        47_000, 136_000, 184_000, 262_000, 302_000, 179_000, 45_000, 138_000, 251_000, 260_000,
    ],
};

/// The second B-form cluster: 340 dinucleotides.
pub const BII: Basin = Basin {
    id: BasinId::Bii,
    cluster_n: 340,
    source: "Svozil et al. 2008 (NAR 36:3690) canonical cluster means",
    centroid_md: [
        46_000, 143_000, 245_000, 172_000, 297_000, 142_000, 46_000, 141_000, 269_000, 259_000,
    ],
};

/// Every basin in the codebook, in codebook order.
pub const BASINS: [Basin; 3] = [AI, BI, BII];

/// The basin with the given id.
#[must_use]
pub const fn basin(id: BasinId) -> &'static Basin {
    match id {
        BasinId::Ai => &AI,
        BasinId::Bi => &BI,
        BasinId::Bii => &BII,
    }
}

/// The centroid of the given basin, in millidegrees.
#[must_use]
pub const fn centroid_of(id: BasinId) -> [i64; SLOT_COUNT] {
    match id {
        BasinId::Ai => AI.centroid_md,
        BasinId::Bi => BI.centroid_md,
        BasinId::Bii => BII.centroid_md,
    }
}

/// Whether a millidegree value lies inside the envelope of any basin, in the
/// given slot.
///
/// The envelope of a basin is the closed window of half-width
/// `half_width_md` around its centroid; the test is the circular distance,
/// which is the same set as the two-interval wrap the `dna-snap` crate
/// builds, without the interval machinery.
#[must_use]
pub fn slot_member_of_any(slot: Slot, value_md: i64, half_width_md: i64) -> bool {
    BASINS.iter().any(|candidate| {
        circular_distance_md(value_md, candidate.centroid_md[slot.index()]) <= half_width_md
    })
}

/// Whether a whole step vector lies inside the envelope of some basin.
///
/// This is the non-vacuous membership test: a vector with one slot outside is
/// not a member.
#[must_use]
pub fn step_member_of_any(step: &[i64; SLOT_COUNT], half_width_md: i64) -> bool {
    Slot::ALL
        .iter()
        .all(|slot| slot_member_of_any(*slot, step[slot.index()], half_width_md))
}

/// The exact number of millidegree points of one slot's circle that the
/// codebook's envelopes cover.
///
/// This is an exhaustive enumeration of the whole circle (360000 points), not
/// a sample, so the coverage figure carries no sampling error.
#[must_use]
pub fn slot_coverage_count(slot: Slot, half_width_md: i64) -> usize {
    (0..FULL_TURN_MD)
        .filter(|value| slot_member_of_any(slot, *value, half_width_md))
        .count()
}
