//! Unit checks for the preserved library and the completed measurement path.

use folding_claim_a::codebook::{
    slot_coverage_count, slot_member_of_any, step_member_of_any, BasinId, Slot, BI,
    SHIPPED_HALF_WIDTH_MD,
};
use folding_claim_a::geometry::{build_backbone, clash_count};
use folding_claim_a::rng::SplitMix64;
use folding_claim_a::scale::{circular_distance_md, normalize_md, round_to_grid};
use folding_claim_a::snapper::{snap_angle, snap_step, ADMISSIBLE_RADIUS_MD};
use folding_claim_a::trig::sin_cos_q30;
use folding_claim_a::truth::{population, SEED, STEP_COUNT};

#[test]
fn circular_distance_wraps() {
    assert_eq!(normalize_md(-98_000), 262_000);
    assert_eq!(circular_distance_md(359_900, 100), 200);
    assert_eq!(round_to_grid(1_600, 1_000), 2_000);
}

#[test]
fn bi_centroid_is_a_member_and_snaps_with_zero_deviation() {
    let snap = snap_step(&BI.centroid_md);
    assert_eq!(snap.basin, BasinId::Bi);
    assert_eq!(snap.max_deviation_md, 0);
    assert!(step_member_of_any(&BI.centroid_md, SHIPPED_HALF_WIDTH_MD));
    let angle = snap_angle(Slot::Gamma, BI.centroid_md[0]);
    assert!(angle.snapped);
    assert_eq!(angle.deviation_md, Some(0));
}

#[test]
fn angle_snap_refuses_outside_the_radius() {
    let far = snap_angle(Slot::Gamma, 0);
    assert!(!far.snapped);
    assert_eq!(far.value_md, 0);
    assert!(far.nearest_distance_md > ADMISSIBLE_RADIUS_MD);
}

#[test]
fn coverage_is_not_the_full_circle() {
    let covered = slot_coverage_count(Slot::Gamma, SHIPPED_HALF_WIDTH_MD);
    assert!(covered < 360_000);
    assert!(covered > 0);
    assert!(!slot_member_of_any(Slot::Gamma, 0, SHIPPED_HALF_WIDTH_MD));
}

#[test]
fn splitmix_is_deterministic() {
    let mut a = SplitMix64::new(SEED);
    let mut b = SplitMix64::new(SEED);
    assert_eq!(a.next_u64(), b.next_u64());
    let pop_a = population(SEED);
    let pop_b = population(SEED);
    assert_eq!(pop_a.len(), STEP_COUNT);
    assert_eq!(pop_a, pop_b);
}

#[test]
fn cordic_matches_a_float_reference_within_the_stated_bound() {
    // Library path stays integer. The reference lives only in this test.
    let mut checked = 0_u64;
    for deg in [0_i64, 30, 45, 90, 180, 270] {
        let (s, c) = sin_cos_q30(deg * 1_000);
        let rad = (deg as f64).to_radians();
        let s_ref = (rad.sin() * ((1_i64 << 30) as f64)).round() as i64;
        let c_ref = (rad.cos() * ((1_i64 << 30) as f64)).round() as i64;
        assert!((s - s_ref).abs() < 128, "sin {deg}: {s} vs {s_ref}");
        assert!((c - c_ref).abs() < 128, "cos {deg}: {c} vs {c_ref}");
        checked += 1;
    }
    assert_eq!(checked, 6);
}

#[test]
fn backbone_builder_places_twelve_atoms() {
    let bb = build_backbone(&BI.centroid_md);
    assert_eq!(bb.atoms.len(), 12);
    let clashes = clash_count(&bb);
    // The count is a measurement, not a pass mark. It must be defined.
    assert!(clashes < 100);
}
