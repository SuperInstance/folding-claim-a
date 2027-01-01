//! Dev-dependency parity against the published dna-snap crate.

use dna_snap::snap::snap as published_snap;
use folding_claim_a::codebook::{centroid_of, BasinId, AI, BI, BII};
use folding_claim_a::snapper::snap_step;

fn label(id: BasinId) -> &'static str {
    id.label()
}

#[test]
fn step_snap_matches_published_dna_snap_on_the_three_centroids() {
    let mut matched = 0_u64;
    for basin in [AI, BI, BII] {
        let ours = snap_step(&basin.centroid_md);
        let theirs = published_snap(&basin.centroid_md);
        assert_eq!(label(ours.basin), theirs.basin.label());
        assert_eq!(ours.max_deviation_md, theirs.max_deviation_md);
        assert_eq!(ours.sum_deviation_md, theirs.sum_deviation_md);
        assert_eq!(ours.slot_deviation_md, theirs.slot_deviation_md);
        matched += 1;
    }
    assert_eq!(matched, 3);
}

#[test]
fn centroids_match_the_published_table() {
    assert_eq!(centroid_of(BasinId::Ai), dna_snap::basin::AI.centroid_md);
    assert_eq!(centroid_of(BasinId::Bi), dna_snap::basin::BI.centroid_md);
    assert_eq!(centroid_of(BasinId::Bii), dna_snap::basin::BII.centroid_md);
}

#[test]
fn a_perturbed_bi_step_matches_published_deviation() {
    let mut measured = BI.centroid_md;
    measured[2] += 1_500;
    let ours = snap_step(&measured);
    let theirs = published_snap(&measured);
    assert_eq!(label(ours.basin), theirs.basin.label());
    assert_eq!(ours.max_deviation_md, theirs.max_deviation_md);
    assert_eq!(ours.sum_deviation_md, theirs.sum_deviation_md);
}
