// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Exercises the optional `serde` feature end-to-end (FR-X3).
//! Only compiled/run with `--features serde`.
#![cfg(feature = "serde")]

use serde::{de::DeserializeOwned, Serialize};
use skymath::{gnomonic_unproject, Angle, Equatorial, GnomonicPoint};
use target_match::{
    CoverageBand, FootprintProvenance, ImageParity, Optics, RadiusPolicy, RotationSearch,
    SkyEllipse, SkyFootprint,
};

fn assert_serde<T: Serialize + DeserializeOwned>() {}

/// FR-X3: the plain-derive public types stay serializable. Compile-time only:
/// removing either serde derive breaks this build.
#[test]
fn plain_derive_types_implement_both_serde_traits() {
    assert_serde::<Optics>();
    assert_serde::<RadiusPolicy>();
}

fn footprint() -> SkyFootprint {
    let centre = Equatorial::j2000(Angle::from_degrees(10.0), Angle::from_degrees(20.0)).unwrap();
    let corners = [
        (-0.01, -0.005),
        (0.01, -0.005),
        (0.01, 0.005),
        (-0.01, 0.005),
    ]
    .into_iter()
    .map(|(east, north)| gnomonic_unproject(centre, GnomonicPoint { east, north }).unwrap())
    .collect();
    SkyFootprint::new(
        centre,
        corners,
        Angle::from_degrees(15.0),
        ImageParity::Direct,
        FootprintProvenance::new("serde-footprint").unwrap(),
    )
    .unwrap()
}

#[test]
fn validated_types_round_trip_through_json() {
    // Only types whose `Deserialize` re-runs a validating constructor
    // (`serde(try_from)`): the round trip proves a serialized valid value is
    // accepted again. Plain derives are covered by compile-time bounds instead.
    let footprint = footprint();
    let back_footprint: SkyFootprint =
        serde_json::from_str(&serde_json::to_string(&footprint).unwrap()).unwrap();
    assert_eq!(footprint, back_footprint);

    let band = CoverageBand::new(0.5, 0.9).unwrap();
    let back_band: CoverageBand =
        serde_json::from_str(&serde_json::to_string(&band).unwrap()).unwrap();
    assert_eq!(band, back_band);

    let search = RotationSearch::new(
        Angle::from_degrees(-20.0),
        Angle::from_degrees(20.0),
        Angle::from_degrees(1.0),
        Angle::from_degrees(0.01),
    )
    .unwrap();
    let back_search: RotationSearch =
        serde_json::from_str(&serde_json::to_string(&search).unwrap()).unwrap();
    assert_eq!(search, back_search);

    let ellipse = SkyEllipse::new(
        footprint.centre(),
        Angle::from_degrees(0.1),
        Angle::from_degrees(0.05),
        Angle::from_degrees(30.0),
        64,
    )
    .unwrap();
    let back_ellipse: SkyEllipse =
        serde_json::from_str(&serde_json::to_string(&ellipse).unwrap()).unwrap();
    assert_eq!(ellipse, back_ellipse);
}

#[test]
fn invariant_bearing_types_reject_malformed_json() {
    assert!(serde_json::from_str::<FootprintProvenance>(r#"" ""#).is_err());

    let mut footprint_json = serde_json::to_value(footprint()).unwrap();
    footprint_json["corners"]
        .as_array_mut()
        .expect("corners serialize as an array")
        .truncate(2);
    assert!(serde_json::from_value::<SkyFootprint>(footprint_json).is_err());

    let mut band_json = serde_json::to_value(CoverageBand::new(0.2, 0.8).unwrap()).unwrap();
    band_json["minimum"] = serde_json::json!(0.9);
    assert!(serde_json::from_value::<CoverageBand>(band_json).is_err());

    let search = RotationSearch::new(
        Angle::from_degrees(-10.0),
        Angle::from_degrees(10.0),
        Angle::from_degrees(1.0),
        Angle::from_degrees(0.1),
    )
    .unwrap();
    let mut search_json = serde_json::to_value(search).unwrap();
    search_json["sample_step"] = serde_json::to_value(Angle::from_degrees(0.0)).unwrap();
    assert!(serde_json::from_value::<RotationSearch>(search_json).is_err());

    let ellipse = SkyEllipse::new(
        footprint().centre(),
        Angle::from_degrees(0.1),
        Angle::from_degrees(0.05),
        Angle::from_degrees(30.0),
        64,
    )
    .unwrap();
    let mut ellipse_json = serde_json::to_value(ellipse).unwrap();
    ellipse_json["segments"] = serde_json::json!(0);
    assert!(serde_json::from_value::<SkyEllipse>(ellipse_json).is_err());
}
