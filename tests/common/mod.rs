// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Helpers shared by the integration tests that build catalogues from raw
//! `(ra, dec)` degrees.
#![allow(dead_code)]

use proptest::test_runner::{Config, RngSeed};
use skymath::{Angle, Equatorial};
use target_match::{Match, SkyObject};

/// Seed pinned for PR runs, so every property sees the same inputs each time.
const PINNED_SEED: u64 = 20_260_514;

/// A proptest config with `cases` cases and a fixed seed, so a PR run is
/// reproducible. A `PROPTEST_RNG_SEED` in the environment replaces the pinned
/// seed, so a stress run explores new inputs by setting it to a fresh value.
pub fn pinned_cases(cases: u32) -> Config {
    let mut config = Config::with_cases(cases);
    if matches!(config.rng_seed, RngSeed::Random) {
        config.rng_seed = RngSeed::Fixed(PINNED_SEED);
    }
    config
}

/// A catalogue object identified by its insertion index.
#[derive(Clone, Debug)]
pub struct Obj {
    pub id: usize,
    pub ra: f64,
    pub dec: f64,
}

impl SkyObject for Obj {
    fn position(&self) -> Equatorial {
        eq(self.ra, self.dec)
    }
}

/// A J2000 position from degrees. Panics on out-of-range input.
pub fn eq(ra: f64, dec: f64) -> Equatorial {
    Equatorial::j2000(Angle::from_degrees(ra), Angle::from_degrees(dec)).unwrap()
}

pub fn deg(d: f64) -> Angle {
    Angle::from_degrees(d)
}

/// Catalogue from `(ra, dec)` pairs, ids in input order.
pub fn catalogue(points: &[(f64, f64)]) -> Vec<Obj> {
    points
        .iter()
        .enumerate()
        .map(|(id, &(ra, dec))| Obj { id, ra, dec })
        .collect()
}

/// Object ids of a result list, in result order.
pub fn ids_of(hits: &[Match<'_, Obj>]) -> Vec<usize> {
    hits.iter().map(|m| m.object.id).collect()
}
