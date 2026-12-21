// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Property-based tests of plate-scale and field-of-view geometry (SC-005,
//! SC-009): binning scaling, axis independence, agreement between the three
//! ways to build a [`Field`], radius-policy ordering, and input validation.

mod common;

use common::deg;
use proptest::prelude::*;
use target_match::{Error, Field, Optics, RadiusPolicy};

fn close(left: f64, right: f64) -> bool {
    (left - right).abs() <= 1e-9 * left.abs().max(right.abs()).max(1e-12)
}

fn optics() -> impl Strategy<Value = Optics> {
    (
        50.0..5000.0f64,
        (1.0..20.0f64, 1.0..20.0f64),
        (1u32..8, 1u32..8),
        (100u32..10_000, 100u32..10_000),
    )
        .prop_map(|(focal_mm, pixel_um, binning, pixels)| Optics {
            focal_mm,
            pixel_um,
            binning,
            pixels,
        })
}

/// Finite and awkward values: NaN, infinities, zero, negatives, huge.
fn hostile_f64() -> impl Strategy<Value = f64> {
    prop_oneof![
        4 => 0.5..5000.0f64,
        1 => Just(f64::NAN),
        1 => Just(f64::INFINITY),
        1 => Just(f64::NEG_INFINITY),
        1 => Just(0.0),
        1 => -5000.0..0.0f64,
        1 => any::<f64>(),
    ]
}

fn unbinned(o: Optics) -> Optics {
    Optics {
        binning: (1, 1),
        ..o
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    /// SC-009: binning by `(bx, by)` multiplies the pixel scale and the field
    /// by `bx` and `by` on their own axes.
    #[test]
    fn binning_scales_each_axis_independently(o in optics()) {
        let base = Field::from_optics(unbinned(o)).unwrap();
        let binned = Field::from_optics(o).unwrap();
        let (bx, by) = (f64::from(o.binning.0), f64::from(o.binning.1));
        let ((bsx, bsy), (sx, sy)) = (binned.pixel_scale().unwrap(), base.pixel_scale().unwrap());
        prop_assert!(close(bsx, sx * bx) && close(bsy, sy * by));
        prop_assert!(close(binned.width().degrees(), base.width().degrees() * bx));
        prop_assert!(close(binned.height().degrees(), base.height().degrees() * by));
    }

    /// Axis independence: swapping every x/y input swaps the width and height.
    #[test]
    fn swapping_axes_swaps_width_and_height(o in optics()) {
        let swapped = Optics {
            focal_mm: o.focal_mm,
            pixel_um: (o.pixel_um.1, o.pixel_um.0),
            binning: (o.binning.1, o.binning.0),
            pixels: (o.pixels.1, o.pixels.0),
        };
        let (a, b) = (Field::from_optics(o).unwrap(), Field::from_optics(swapped).unwrap());
        prop_assert!(close(a.width().degrees(), b.height().degrees()));
        prop_assert!(close(a.height().degrees(), b.width().degrees()));
    }

    /// A field built from optics equals one built from that optics' plate scale
    /// and pixel counts, and from its width and height (minus the plate scale).
    #[test]
    fn construction_paths_agree(o in optics()) {
        let from_optics = Field::from_optics(o).unwrap();
        let by_scale = Field::from_pixel_scale(from_optics.pixel_scale().unwrap(), o.pixels).unwrap();
        let by_fov = Field::from_fov(from_optics.width(), from_optics.height()).unwrap();
        prop_assert!(close(by_scale.width().degrees(), from_optics.width().degrees()));
        prop_assert!(close(by_scale.height().degrees(), from_optics.height().degrees()));
        prop_assert_eq!(by_fov.pixel_scale(), None);
        prop_assert_eq!(by_fov.width(), from_optics.width());
        prop_assert_eq!(by_fov.height(), from_optics.height());
    }

    /// Radius policies: inscribed <= circumscribed, a multiplier scales the
    /// circumscribed radius, and an explicit radius is returned untouched.
    #[test]
    fn radius_policies_are_ordered_and_scale(
        width in 0.01..90.0f64, height in 0.01..90.0f64,
        multiplier in 0.0..10.0f64, explicit in 0.0..90.0f64,
    ) {
        let field = Field::from_fov(deg(width), deg(height)).unwrap();
        let circumscribed = field.radius(RadiusPolicy::Circumscribed).degrees();
        let inscribed = field.radius(RadiusPolicy::Inscribed).degrees();
        prop_assert!(inscribed <= circumscribed);
        prop_assert!(close(circumscribed, width.hypot(height) / 2.0));
        prop_assert!(close(inscribed, width.min(height) / 2.0));
        prop_assert!(close(field.radius(RadiusPolicy::Multiplier(multiplier)).degrees(), circumscribed * multiplier));
        prop_assert_eq!(field.radius(RadiusPolicy::Explicit(deg(explicit))), deg(explicit));
    }

    /// Validation: `from_optics` accepts exactly the inputs that are all finite
    /// and positive, rejects everything else with `InvalidOptics`, and never
    /// panics.
    #[test]
    fn from_optics_accepts_exactly_valid_inputs(
        focal_mm in hostile_f64(), pixel_um in (hostile_f64(), hostile_f64()),
        binning in (0u32..4, 0u32..4), pixels in (0u32..9000, 0u32..9000),
    ) {
        let valid = [focal_mm, pixel_um.0, pixel_um.1].iter().all(|v| v.is_finite() && *v > 0.0)
            && binning.0 > 0 && binning.1 > 0 && pixels.0 > 0 && pixels.1 > 0;
        let result = Field::from_optics(Optics { focal_mm, pixel_um, binning, pixels });
        match result {
            Ok(_) => prop_assert!(valid, "accepted invalid optics"),
            Err(e) => {
                prop_assert!(!valid, "rejected valid optics: {e}");
                prop_assert!(matches!(e, Error::InvalidOptics(_)), "wrong error {e:?}");
            }
        }
    }

    /// Validation for the direct constructors, same contract as `from_optics`.
    /// `from_fov` validates the represented angle, so a subnormal degree value
    /// that rounds to zero radians is rejected; `from_pixel_scale` validates the
    /// raw scale.
    #[test]
    fn direct_constructors_accept_exactly_valid_inputs(
        x in hostile_f64(), y in hostile_f64(), pixels in (0u32..9000, 0u32..9000),
    ) {
        let positive = |v: f64| v.is_finite() && v > 0.0;
        let positive_angle = |v: f64| positive(deg(v).degrees());
        prop_assert_eq!(
            Field::from_fov(deg(x), deg(y)).is_ok(),
            positive_angle(x) && positive_angle(y)
        );
        prop_assert_eq!(
            Field::from_pixel_scale((x, y), pixels).is_ok(),
            positive(x) && positive(y) && pixels.0 > 0 && pixels.1 > 0
        );
    }
}

/// A subnormal width converts to zero radians, so the represented angle is not
/// positive and `from_fov` rejects it even though the raw degrees are.
#[test]
fn from_fov_rejects_subnormal_degrees_that_round_to_zero() {
    let tiny = f64::from_bits(1);
    assert!(tiny > 0.0 && deg(tiny).degrees() == 0.0);
    assert!(matches!(
        Field::from_fov(deg(tiny), deg(1.0)).unwrap_err(),
        Error::InvalidOptics(_)
    ));
    assert!(matches!(
        Field::from_fov(deg(1.0), deg(tiny)).unwrap_err(),
        Error::InvalidOptics(_)
    ));
    assert!(Field::from_fov(deg(1.0), deg(1.0)).is_ok());
}
