// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Bolero harnesses for the matcher, the field constructors, and the footprint
//! geometry.
//!
//! Under `cargo test`/`cargo nextest` each harness replays its corpus and runs
//! a bounded number of random inputs. `cargo bolero test <name>` fuzzes it
//! without that bound.
//!
//! Invariants: nothing panics on arbitrary numbers (NaN, infinities, negative
//! or huge sizes); `rank` and `Matcher::query` agree; results are ascending by
//! separation; overlap fractions stay in `[0, 1]`.

mod common;

use common::{catalogue, deg, eq, ids_of};
use skymath::{gnomonic_unproject, Equatorial, GnomonicPoint};
use target_match::{
    compare_footprints, rank, Constraint, Field, FootprintProvenance, FootprintUnion, ImageParity,
    Matcher, Membership, Optics, Query, RadiusPolicy, SkyFootprint,
};

const ITERATIONS: usize = 300;

/// Full-sky `(ra, dec)` degrees from two raw words.
fn sky_degrees(ra_word: u32, dec_word: u32) -> (f64, f64) {
    let unit = |word: u32| f64::from(word) / f64::from(u32::MAX);
    (unit(ra_word) * 360.0, unit(dec_word) * 180.0 - 90.0)
}

/// Raw numbers for one query. The floats are deliberately unconstrained.
type ConstraintInput = (u8, (f64, f64, f64), (u8, u8, f64));

fn constraint_from(input: ConstraintInput) -> Constraint {
    let (shape, (a, b, pa), (query, n, max_radius)) = input;
    let membership = match shape % 3 {
        0 => Membership::Circular { radius: deg(a) },
        1 => Membership::Rectangle {
            fov: (deg(a), deg(b)),
        },
        _ => Membership::Rotated {
            fov: (deg(a), deg(b)),
            position_angle: deg(pa),
        },
    };
    let query = match query % 4 {
        0 => Query::AllWithinField,
        1 => Query::NearestOne,
        2 => Query::NearestN {
            n: usize::from(n),
            max_radius: None,
        },
        _ => Query::NearestN {
            n: usize::from(n),
            max_radius: Some(deg(max_radius)),
        },
    };
    Constraint {
        membership,
        query,
        pixel_scale: None,
    }
}

#[test]
fn fuzz_rank_and_matcher() {
    bolero::check!()
        .with_type::<(Vec<(u32, u32)>, (u32, u32), ConstraintInput)>()
        .with_iterations(ITERATIONS)
        .for_each(|(words, pointing, input)| {
            let points: Vec<_> = words.iter().map(|&(r, d)| sky_degrees(r, d)).collect();
            let cat = catalogue(&points);
            let (ra, dec) = sky_degrees(pointing.0, pointing.1);
            let pointing = eq(ra, dec);
            let c = constraint_from(*input);

            let hits = rank(pointing, &cat, c);
            assert!(hits.len() <= cat.len());
            assert!(hits
                .windows(2)
                .all(|w| w[0].separation.radians() <= w[1].separation.radians()));
            let matcher = Matcher::from_objects(cat.clone());
            assert_eq!(ids_of(&hits), ids_of(&matcher.query(pointing, c)));
        });
}

#[test]
fn fuzz_field_constructors() {
    bolero::check!()
        .with_type::<(f64, (f64, f64), (u32, u32), (u32, u32), (f64, f64), f64)>()
        .with_iterations(ITERATIONS)
        .for_each(
            |&(focal_mm, pixel_um, binning, pixels, scale, multiplier)| {
                let fields = [
                    Field::from_optics(Optics {
                        focal_mm,
                        pixel_um,
                        binning,
                        pixels,
                    }),
                    Field::from_pixel_scale(scale, pixels),
                    Field::from_fov(deg(scale.0), deg(scale.1)),
                ];
                for field in fields.into_iter().flatten() {
                    // Valid inputs can still underflow to a zero extent (e.g. a
                    // 1e-304 pixel size), so only "not negative, not NaN" holds.
                    assert!(field.width().degrees() >= 0.0 && field.height().degrees() >= 0.0);
                    for policy in [
                        RadiusPolicy::Circumscribed,
                        RadiusPolicy::Inscribed,
                        RadiusPolicy::Multiplier(multiplier),
                        RadiusPolicy::Explicit(deg(multiplier)),
                    ] {
                        let _ = field.radius(policy);
                    }
                    let _ = field.diagonal();
                }
            },
        );
}

/// A footprint around `centre` whose corners are the raw `(east, north)`
/// tangent-plane offsets (in 1e-5 radians).
fn footprint_from(id: &str, centre: Equatorial, offsets: &[(i16, i16)]) -> Option<SkyFootprint> {
    let corners = offsets
        .iter()
        .map(|&(east, north)| {
            let point = GnomonicPoint {
                east: f64::from(east) * 1e-5,
                north: f64::from(north) * 1e-5,
            };
            gnomonic_unproject(centre, point)
        })
        .collect::<Option<Vec<_>>>()?;
    SkyFootprint::new(
        centre,
        corners,
        deg(0.0),
        ImageParity::Direct,
        FootprintProvenance::new(id).ok()?,
    )
    .ok()
}

#[test]
fn fuzz_footprint_geometry() {
    bolero::check!()
        .with_type::<((u32, u32), Vec<(i16, i16)>, (i16, i16), Vec<(i16, i16)>)>()
        .with_iterations(ITERATIONS)
        .for_each(|(centre, left_offsets, shift, right_offsets)| {
            let (ra, dec) = sky_degrees(centre.0, centre.1);
            let left_centre = eq(ra, dec);
            let shifted = GnomonicPoint {
                east: f64::from(shift.0) * 1e-5,
                north: f64::from(shift.1) * 1e-5,
            };
            let Some(right_centre) = gnomonic_unproject(left_centre, shifted) else {
                return;
            };
            let (Some(left), Some(right)) = (
                footprint_from("left", left_centre, left_offsets),
                footprint_from("right", right_centre, right_offsets),
            ) else {
                return;
            };
            if let Ok(comparison) = compare_footprints(&left, &right) {
                assert!((0.0..=1.0 + 1e-9).contains(&comparison.normalized_coverage));
            }
            if let Ok(union) = FootprintUnion::new(&[left, right]) {
                let _ = union.contains_point(left_centre);
            }
        });
}
