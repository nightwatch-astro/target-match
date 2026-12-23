// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A consumer that depends on `skymath` directly (as PlateVault does) passes
//! its own skymath types straight into target-match, with no conversion through
//! degrees and no aliased second skymath crate.

use skymath::{separation, Angle, Equatorial};
use target_match::{rank, Constraint, Field, SkyObject};

struct Catalogued {
    name: &'static str,
    position: Equatorial,
}

impl SkyObject for Catalogued {
    fn position(&self) -> Equatorial {
        self.position
    }
}

#[test]
fn consumer_skymath_types_are_target_match_skymath_types() {
    // Compiles only when the `skymath` this test names is the same crate
    // version target-match re-exports; two versions would be distinct types.
    fn same_equatorial(a: Equatorial) -> target_match::skymath::Equatorial {
        a
    }
    fn same_angle(a: Angle) -> target_match::skymath::Angle {
        a
    }
    let p = Equatorial::j2000(Angle::from_degrees(10.0), Angle::from_degrees(41.0)).unwrap();
    assert_eq!(same_equatorial(p), p);
    assert_eq!(
        same_angle(Angle::from_degrees(1.5)),
        Angle::from_degrees(1.5)
    );
}

#[test]
fn skymath_values_flow_into_rank_and_back() {
    let pointing =
        Equatorial::j2000(Angle::from_degrees(10.6847), Angle::from_degrees(41.2688)).unwrap();
    let near = Catalogued {
        name: "near",
        position: Equatorial::j2000(Angle::from_degrees(10.70), Angle::from_degrees(41.27))
            .unwrap(),
    };
    let far = Catalogued {
        name: "far",
        position: Equatorial::j2000(Angle::from_degrees(83.8), Angle::from_degrees(-5.4)).unwrap(),
    };
    let catalog = [far, near];
    let field = Field::from_fov(Angle::from_degrees(2.0), Angle::from_degrees(1.5)).unwrap();

    let hits = rank(pointing, &catalog, Constraint::frame(&field).all());
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].object.name, "near");
    // The returned angle is a skymath `Angle`, comparable with skymath's own result.
    let direct = separation(pointing, hits[0].object.position());
    assert_eq!(hits[0].separation, direct);
}
