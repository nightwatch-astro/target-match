// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Property-based tests of the matcher invariants (SC-007, SC-008).
//!
//! The coordinate-math properties this suite once carried (separation
//! symmetry, sexagesimal and precession round-trips) moved to `skymath`,
//! which owns that geometry; only matcher behaviour is tested here.
//!
//! Each property names its invariant. Case counts are set explicitly so every
//! property stays well under 100 ms.

mod common;

use common::{catalogue, deg, eq, ids_of, Obj};
use proptest::prelude::*;
use skymath::{Angle, Epoch, Equatorial};
use target_match::{is_framed, rank, Constraint, Match, Matcher, Membership, Offset, Query};

type Point = (f64, f64);

fn point() -> impl Strategy<Value = Point> {
    (0.0..360.0f64, -90.0..=90.0f64)
}

/// Catalogue points drawn from a coarse grid, so duplicated positions (exact
/// separation ties) are common.
fn grid_point() -> impl Strategy<Value = Point> {
    (0u8..4, 0u8..4).prop_map(|(i, j)| (10.0 + f64::from(i) * 0.1, 41.0 + f64::from(j) * 0.1))
}

fn pointing_of_date(ra: f64, dec: f64, year: f64) -> Equatorial {
    Equatorial::at_epoch(deg(ra), deg(dec), Epoch::OfDate(year)).unwrap()
}

fn separations(hits: &[Match<'_, Obj>]) -> Vec<f64> {
    hits.iter().map(|m| m.separation.radians()).collect()
}

fn is_subset(small: &[usize], large: &[usize]) -> bool {
    small.iter().all(|id| large.contains(id))
}

/// A membership shape from a selector and raw parameters, for shape-generic
/// properties.
fn membership(kind: u8, a: f64, b: f64, pa: f64) -> Membership {
    match kind % 3 {
        0 => Membership::Circular { radius: deg(a) },
        1 => Membership::Rectangle {
            fov: (deg(a), deg(b)),
        },
        _ => Membership::Rotated {
            fov: (deg(a), deg(b)),
            position_angle: deg(pa),
        },
    }
}

fn constraint(membership: Membership, query: Query) -> Constraint {
    Constraint {
        membership,
        query,
        pixel_scale: None,
    }
}

fn query_of(kind: u8, n: usize, max_radius: f64) -> Query {
    match kind % 4 {
        0 => Query::AllWithinField,
        1 => Query::NearestOne,
        2 => Query::NearestN {
            n,
            max_radius: None,
        },
        _ => Query::NearestN {
            n,
            max_radius: Some(deg(max_radius)),
        },
    }
}

/// Finite values mixed with the awkward ones: NaN, infinities, zero, negatives
/// and huge magnitudes.
fn hostile_f64() -> impl Strategy<Value = f64> {
    prop_oneof![
        6 => -400.0..400.0f64,
        1 => Just(f64::NAN),
        1 => Just(f64::INFINITY),
        1 => Just(f64::NEG_INFINITY),
        1 => Just(0.0),
        1 => any::<f64>(),
    ]
}

/// Every field of a result list, for exact comparison between the stateless
/// and prebuilt paths.
fn geometry_of(hits: &[Match<'_, Obj>]) -> Vec<(usize, Angle, bool, Offset, Angle)> {
    hits.iter()
        .map(|m| {
            (
                m.object.id,
                m.separation,
                m.in_frame,
                m.offset,
                m.position_angle,
            )
        })
        .collect()
}

/// Case count for the SC-007 sample. The default keeps PR runs fast; the
/// stress run reaches the 1,000 cases the spec asks for with
/// `PROPTEST_CASES=1000 cargo nextest run --profile stress matcher_equals_rank`.
fn sc007_cases() -> u32 {
    std::env::var("PROPTEST_CASES")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(64)
}

proptest! {
    #![proptest_config(common::pinned_cases(sc007_cases()))]

    /// SC-007 / SC-008: the prebuilt Matcher returns identical results to the
    /// stateless scan (objects, order, and every geometry field) for the same
    /// objects, pointing, shape, and query mode. One planted object sits on the
    /// pointing, so the in-frame path with real offsets is always exercised.
    #[test]
    fn matcher_equals_rank(
        points in prop::collection::vec(point(), 0..40),
        pointing in point(), year in 1900.0..2100.0f64, of_date in any::<bool>(),
        kind in 0u8..3, a in 0.05..40.0f64, b in 0.05..40.0f64, pa in -360.0..360.0f64,
        query_kind in 0u8..4, n in 0usize..8, max_radius in 0.0..60.0f64,
    ) {
        let planted = points.len();
        let mut all = points;
        all.push(pointing);
        let cat = catalogue(&all);
        let p = if of_date { pointing_of_date(pointing.0, pointing.1, year) } else { eq(pointing.0, pointing.1) };
        let matcher = Matcher::from_objects(cat.clone());

        let c = constraint(membership(kind, a, b, pa), query_of(query_kind, n, max_radius));
        prop_assert_eq!(geometry_of(&rank(p, &cat, c)), geometry_of(&matcher.query(p, c)));

        // Precession moves the planted object under 2 degrees in 100 years, so
        // a 5 degree circle always frames it.
        let wide = constraint(Membership::Circular { radius: deg(5.0) }, Query::AllWithinField);
        let via_rank = rank(p, &cat, wide);
        let via_index = matcher.query(p, wide);
        prop_assert!(via_rank.iter().any(|m| m.object.id == planted && m.in_frame));
        prop_assert_eq!(geometry_of(&via_rank), geometry_of(&via_index));
    }

    /// SC-007 with a plate scale: a rectangle with different positive scales on
    /// each axis frames an object planted off-centre on both axes, and the
    /// stateless and prebuilt paths report the same pixel offsets, equal to
    /// the frame offset in arcseconds over the scale of that axis.
    #[test]
    fn matcher_equals_rank_with_pixel_scale(
        points in prop::collection::vec(point(), 0..20),
        pointing in point(), year in 1900.0..2100.0f64, of_date in any::<bool>(),
        rotated in any::<bool>(), pa in -360.0..360.0f64,
        scale_x in 0.1..20.0f64, scale_y in 0.1..20.0f64,
        east_sign in prop::sample::select(vec![-1.0f64, 1.0]),
    ) {
        let mut all = points;
        // 0.2 degrees towards the equator and 0.3 degrees of right ascension
        // (capped near the poles), so both frame axes see a non-zero offset.
        let dec = pointing.1 - pointing.1.signum() * 0.2;
        let ra_step = (0.3 / dec.to_radians().cos()).min(10.0) * east_sign;
        let planted = all.len();
        all.push(((pointing.0 + ra_step).rem_euclid(360.0), dec));
        let cat = catalogue(&all);
        let matcher = Matcher::from_objects(cat.clone());
        let p = if of_date { pointing_of_date(pointing.0, pointing.1, year) } else { eq(pointing.0, pointing.1) };

        // A 10 degree square frames the planted object whatever the rotation,
        // even after precession moves the pointing under 2 degrees.
        let shape = if rotated { membership(2, 10.0, 10.0, pa) } else { membership(1, 10.0, 10.0, pa) };
        let c = Constraint {
            membership: shape,
            query: Query::AllWithinField,
            pixel_scale: Some((scale_x, scale_y)),
        };
        let via_rank = rank(p, &cat, c);
        let via_index = matcher.query(p, c);
        prop_assert_eq!(geometry_of(&via_rank), geometry_of(&via_index));

        let hit = via_rank.iter().find(|m| m.object.id == planted);
        let hit = hit.expect("the off-centre object is inside the 10 degree square");
        let (frame_x, frame_y) = hit.offset.frame.expect("a rectangle reports a frame offset");
        let pixels = hit.offset.pixels.expect("a supplied scale yields pixel offsets");
        prop_assert_eq!(pixels, (frame_x.arcseconds() / scale_x, frame_y.arcseconds() / scale_y));
        prop_assert!(pixels.0 != 0.0 && pixels.1 != 0.0, "offset is off-centre on both axes");
    }
}

proptest! {
    #![proptest_config(common::pinned_cases(64))]

    /// Ranking is ascending by separation; equal separations keep input order
    /// (so the result is reproducible), and input order changes nothing but the
    /// order of exact ties.
    #[test]
    fn rank_is_ascending_with_input_order_tie_break(
        points in prop::collection::vec(grid_point(), 1..30),
        pointing in grid_point(),
    ) {
        let cat = catalogue(&points);
        let c = Constraint::circular(deg(5.0)).all();
        let hits = rank(eq(pointing.0, pointing.1), &cat, c);
        prop_assert_eq!(hits.len(), cat.len(), "5 degrees covers the whole grid");
        for pair in hits.windows(2) {
            let (first, second) = (pair[0].separation.radians(), pair[1].separation.radians());
            prop_assert!(first <= second, "not ascending: {first} then {second}");
            if first == second {
                prop_assert!(pair[0].object.id < pair[1].object.id, "tie not in input order");
            }
        }

        let mut reversed = cat.clone();
        reversed.reverse();
        let reversed_hits = rank(eq(pointing.0, pointing.1), &reversed, c);
        prop_assert_eq!(separations(&hits), separations(&reversed_hits));
    }

    /// Threshold monotonicity: growing a radius or a field never drops an
    /// object that was already in frame.
    #[test]
    fn larger_shapes_keep_every_earlier_match(
        points in prop::collection::vec(point(), 0..40),
        pointing in point(),
        kind in 0u8..3, a in 0.05..40.0f64, b in 0.05..40.0f64, pa in -360.0..360.0f64,
        grow_a in 0.0..40.0f64, grow_b in 0.0..40.0f64,
    ) {
        let cat = catalogue(&points);
        let p = eq(pointing.0, pointing.1);
        let small = ids_of(&rank(p, &cat, constraint(membership(kind, a, b, pa), Query::AllWithinField)));
        let large = ids_of(&rank(p, &cat, constraint(membership(kind, a + grow_a, b + grow_b, pa), Query::AllWithinField)));
        prop_assert!(is_subset(&small, &large), "{small:?} not within {large:?}");
    }

    /// Both rectangle shapes are bounded by their circumscribed circle.
    #[test]
    fn rectangle_matches_lie_inside_circumscribed_circle(
        points in prop::collection::vec(point(), 0..40),
        pointing in point(),
        w in 0.05..40.0f64, h in 0.05..40.0f64, pa in -360.0..360.0f64,
    ) {
        let cat = catalogue(&points);
        let p = eq(pointing.0, pointing.1);
        let circle = ids_of(&rank(p, &cat, Constraint::circular(deg(w.hypot(h) / 2.0)).all()));
        for shape in [membership(1, w, h, pa), membership(2, w, h, pa)] {
            let rect = ids_of(&rank(p, &cat, constraint(shape, Query::AllWithinField)));
            prop_assert!(is_subset(&rect, &circle), "{rect:?} not within {circle:?}");
        }
    }

    /// A rectangle is symmetric under a half turn, and turning the camera a
    /// quarter turn is the same as swapping its width and height.
    #[test]
    fn rotated_rectangle_symmetries(
        points in prop::collection::vec(point(), 0..40),
        pointing in point(),
        w in 0.05..40.0f64, h in 0.05..40.0f64, pa in -360.0..360.0f64,
    ) {
        let cat = catalogue(&points);
        let p = eq(pointing.0, pointing.1);
        let hits = |shape| ids_of(&rank(p, &cat, constraint(shape, Query::AllWithinField)));
        let base = hits(membership(2, w, h, pa));
        prop_assert_eq!(&base, &hits(membership(2, w, h, pa + 180.0)), "half turn");
        prop_assert_eq!(&base, &hits(membership(2, h, w, pa + 90.0)), "quarter turn with swapped sides");
    }

    /// Symmetry: whether two points are within a radius of each other does not
    /// depend on which one is the pointing.
    #[test]
    fn circular_membership_is_symmetric(
        a in point(), b in point(), radius in 0.05..90.0f64,
    ) {
        let shape = Membership::Circular { radius: deg(radius) };
        let (obj_a, obj_b) = (Obj { id: 0, ra: a.0, dec: a.1 }, Obj { id: 1, ra: b.0, dec: b.1 });
        let forward = is_framed(eq(a.0, a.1), &obj_b, shape);
        let backward = is_framed(eq(b.0, b.1), &obj_a, shape);
        prop_assert!((forward.separation.radians() - backward.separation.radians()).abs() < 1e-12);
        let margin = (forward.separation.degrees() - radius).abs();
        prop_assume!(margin > 1e-9);
        prop_assert_eq!(forward.in_frame, backward.in_frame);
    }

    /// `AllWithinField` returns exactly the objects `is_framed` reports in frame.
    #[test]
    fn rank_agrees_with_is_framed(
        points in prop::collection::vec(point(), 0..40),
        pointing in point(),
        kind in 0u8..3, a in 0.05..40.0f64, b in 0.05..40.0f64, pa in -360.0..360.0f64,
    ) {
        let cat = catalogue(&points);
        let p = eq(pointing.0, pointing.1);
        let shape = membership(kind, a, b, pa);
        let mut expected: Vec<usize> = cat.iter().filter(|o| is_framed(p, *o, shape).in_frame).map(|o| o.id).collect();
        let mut got = ids_of(&rank(p, &cat, constraint(shape, Query::AllWithinField)));
        expected.sort_unstable();
        got.sort_unstable();
        prop_assert_eq!(expected, got);
    }

    /// Nearest-N: `n` results are a prefix of `n + 1` results, ignore the frame
    /// shape, and never exceed a stated maximum radius; nearest-one is the
    /// first in-frame match.
    #[test]
    fn nearest_queries_are_prefixes_of_the_ranking(
        points in prop::collection::vec(point(), 1..40),
        pointing in point(),
        n in 0usize..10, radius in 0.05..60.0f64,
    ) {
        let cat = catalogue(&points);
        let p = eq(pointing.0, pointing.1);
        let circle = Constraint::circular(deg(5.0));
        let few = ids_of(&rank(p, &cat, circle.nearest_n(n)));
        let more = ids_of(&rank(p, &cat, circle.nearest_n(n + 1)));
        prop_assert_eq!(few.len(), n.min(cat.len()));
        prop_assert_eq!(&few[..], &more[..few.len()]);

        let bounded = rank(p, &cat, circle.nearest_n_within(n, deg(radius)));
        prop_assert!(bounded.len() <= n);
        prop_assert!(bounded.iter().all(|m| m.separation.degrees() <= radius));

        let all = ids_of(&rank(p, &cat, Constraint::circular(deg(radius)).all()));
        let one = ids_of(&rank(p, &cat, Constraint::circular(deg(radius)).nearest_one()));
        prop_assert_eq!(&one[..], &all[..all.len().min(1)]);
    }

    /// No panic on arbitrary input: whatever the shape parameters (NaN,
    /// infinite, negative, huge), `rank` and `Matcher::query` return without
    /// panicking, agree with each other, never return more than the catalogue,
    /// and keep the ordering and in-frame contracts.
    #[test]
    fn arbitrary_constraints_never_panic(
        points in prop::collection::vec(point(), 0..20),
        pointing in point(), year in 1900.0..2100.0f64,
        kind in 0u8..3, a in hostile_f64(), b in hostile_f64(), pa in hostile_f64(),
        query_kind in 0u8..4, n in 0usize..30, max_radius in hostile_f64(),
        scale in prop::option::of((hostile_f64(), hostile_f64())),
    ) {
        let cat = catalogue(&points);
        let p = pointing_of_date(pointing.0, pointing.1, year);
        let mut c = constraint(membership(kind, a, b, pa), query_of(query_kind, n, max_radius));
        c.pixel_scale = scale;

        let hits = rank(p, &cat, c);
        prop_assert!(hits.len() <= cat.len());
        prop_assert!(hits.iter().all(|m| m.separation.radians().is_finite()));
        prop_assert!(hits.windows(2).all(|w| w[0].separation.radians() <= w[1].separation.radians()));
        if matches!(c.query, Query::AllWithinField | Query::NearestOne) {
            prop_assert!(hits.iter().all(|m| m.in_frame));
        }
        let via_index = ids_of(&Matcher::from_objects(cat.clone()).query(p, c));
        prop_assert_eq!(ids_of(&hits), via_index);
    }
}
