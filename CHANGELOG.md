# Changelog

## [0.6.0](https://github.com/nightwatch-astro/target-match/compare/v0.5.2...v0.6.0) (2026-12-30)


### ⚠ BREAKING CHANGES

* the skymath types in the public API (Angle, Equatorial, Epoch and the rest) are now skymath 0.7.x types. Consumers on skymath 0.6 must move to 0.7; target-match's own functions and signatures are unchanged.

### Features

* depend on skymath 0.7 instead of =0.6.0 ([#60](https://github.com/nightwatch-astro/target-match/issues/60)) ([7c425b7](https://github.com/nightwatch-astro/target-match/commit/7c425b71418a0b78697914a9efffeccdbddfdca9))

## [0.5.2](https://github.com/nightwatch-astro/target-match/compare/v0.5.1...v0.5.2) (2026-12-24)


### Bug Fixes

* **deps:** update rust crate geo to v0.34.0 ([#46](https://github.com/nightwatch-astro/target-match/issues/46)) ([e743c0c](https://github.com/nightwatch-astro/target-match/commit/e743c0c06970f46b6d120ee6e0efeb1c340064bc))
* ship only the crate sources in the published package ([#62](https://github.com/nightwatch-astro/target-match/issues/62)) ([54896f4](https://github.com/nightwatch-astro/target-match/commit/54896f457216e73860499b5a4b5c05b3171f3b4f))

## [0.5.1](https://github.com/nightwatch-astro/target-match/compare/v0.5.0...v0.5.1) (2026-07-22)


### Bug Fixes

* allow consumers to select compatible time versions ([#26](https://github.com/nightwatch-astro/target-match/issues/26)) ([2fc2e5b](https://github.com/nightwatch-astro/target-match/commit/2fc2e5b23a77dc8eb8f026541e53b2db80115f91))

## [0.5.0](https://github.com/nightwatch-astro/target-match/compare/v0.4.2...v0.5.0) (2026-07-22)


### Features

* add sky footprint geometry ([#24](https://github.com/nightwatch-astro/target-match/issues/24)) ([5b51327](https://github.com/nightwatch-astro/target-match/commit/5b51327d6f749a5841030510d248d0cda31c89a7))

## [0.4.2](https://github.com/nightwatch-astro/target-match/compare/v0.4.1...v0.4.2) (2026-07-21)


### Bug Fixes

* **deps:** bump skymath to 0.5 ([#22](https://github.com/nightwatch-astro/target-match/issues/22)) ([faf7247](https://github.com/nightwatch-astro/target-match/commit/faf7247e8d83ddfe2d5f44a5153f0b5f598d482e))

## [0.4.1](https://github.com/nightwatch-astro/target-match/compare/v0.4.0...v0.4.1) (2026-07-17)


### Bug Fixes

* **deps:** pick up skymath 0.4 parse_date_obs trailing-Z fix ([#20](https://github.com/nightwatch-astro/target-match/issues/20)) ([a7f5355](https://github.com/nightwatch-astro/target-match/commit/a7f5355cff55c0f60b4a604e5d557d22214d3653))

## [0.4.0](https://github.com/nightwatch-astro/target-match/compare/v0.3.3...v0.4.0) (2026-07-17)


### ⚠ BREAKING CHANGES

* relicense from Apache-2.0 to MPL-2.0 ([#14](https://github.com/nightwatch-astro/target-match/issues/14))

### Bug Fixes

* store CLA signatures on unprotected branch, allowlist owner ([#17](https://github.com/nightwatch-astro/target-match/issues/17)) ([00f79dc](https://github.com/nightwatch-astro/target-match/commit/00f79dc1e9343acc7be5d11ee68dd1ec9967394e))
* use GitHub App token for CLA bot instead of PAT ([#16](https://github.com/nightwatch-astro/target-match/issues/16)) ([c90de4e](https://github.com/nightwatch-astro/target-match/commit/c90de4e02f1f7a1eef45bec22dbeb0e88ce75539))


### Miscellaneous Chores

* relicense from Apache-2.0 to MPL-2.0 ([#14](https://github.com/nightwatch-astro/target-match/issues/14)) ([3ac3064](https://github.com/nightwatch-astro/target-match/commit/3ac3064d863ade76f27d2da8dc10e041fbea2724))

## [0.3.3](https://github.com/nightwatch-astro/target-match/compare/v0.3.2...v0.3.3) (2026-07-13)


### Documentation

* add status badges ([#12](https://github.com/nightwatch-astro/target-match/issues/12)) ([85d7d1e](https://github.com/nightwatch-astro/target-match/commit/85d7d1ec565b4ccdf62ddd06108f712c74e04a92))

## [0.3.2](https://github.com/nightwatch-astro/target-match/compare/v0.3.1...v0.3.2) (2026-07-13)


### Documentation

* render README and guide on docs.rs, add per-method examples ([#10](https://github.com/nightwatch-astro/target-match/issues/10)) ([f71eadc](https://github.com/nightwatch-astro/target-match/commit/f71eadcb6bf3793ee0edb4ab81183294416bd0f9))

## [0.3.1](https://github.com/nightwatch-astro/target-match/compare/v0.3.0...v0.3.1) (2026-07-13)


### Bug Fixes

* crate-root docs.rs links now resolve ([#8](https://github.com/nightwatch-astro/target-match/issues/8)) ([e1bcf69](https://github.com/nightwatch-astro/target-match/commit/e1bcf6935a76833c81838be7b049585a3f51727f))

## [0.3.0](https://github.com/nightwatch-astro/target-match/compare/v0.2.0...v0.3.0) (2026-07-12)


### ⚠ BREAKING CHANGES

* public API types now come from skymath 0.3; consumers on skymath 0.1 must bump their own skymath dependency to match.

### Features

* move to skymath 0.3 shared types ([#6](https://github.com/nightwatch-astro/target-match/issues/6)) ([e8179cc](https://github.com/nightwatch-astro/target-match/commit/e8179cc4f2346545140ea29386c82bf62c69d7b5))

## [0.2.0](https://github.com/nightwatch-astro/target-match/compare/v0.1.0...v0.2.0) (2026-07-12)


### ⚠ BREAKING CHANGES

* target_match::{Angle, Epoch, Equatorial, precess, separation} are gone from the root - use the skymath crate (re-exported as target_match::skymath). Equatorial::parse_j2000 now takes ParseMode; Equatorial::new is at_epoch. Error::{ParseCoord, OutOfRange} removed.

### Features

* adopt skymath for coordinates, angles, and spherical geometry ([#3](https://github.com/nightwatch-astro/target-match/issues/3)) ([0b9f8f1](https://github.com/nightwatch-astro/target-match/commit/0b9f8f1f962521778323fecf32c50cd1581b9b65))
