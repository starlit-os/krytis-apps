# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/).
From the first release in krytis-apps on, versions are calendar versions,
`<year>.<month>.<n>`: the nth release in that month (UTC).

## [2027.1.1](https://github.com/starlit-os/krytis-apps/compare/krytis-prompter-v2026.12.5...krytis-prompter-v2027.1.1) (2027-01-02)


### Dependencies

* update rust crate zbus to v6.12.0 [security] ([#51](https://github.com/starlit-os/krytis-apps/issues/51)) ([c50f74a](https://github.com/starlit-os/krytis-apps/commit/c50f74ac128cdaabe8c1f18200bdbcb7a844acb7))

## [2026.12.5](https://github.com/starlit-os/krytis-apps/compare/krytis-prompter-v2026.12.4...krytis-prompter-v2026.12.5) (2026-12-31)


### Dependencies

* update rust crate zbus to v6.11.0 ([#45](https://github.com/starlit-os/krytis-apps/issues/45)) ([9bd0575](https://github.com/starlit-os/krytis-apps/commit/9bd0575a007be01779091ccbb4e6be701fb26d0f))
* update rust crate zbus to v6.11.1 ([#49](https://github.com/starlit-os/krytis-apps/issues/49)) ([9f12172](https://github.com/starlit-os/krytis-apps/commit/9f12172e7e05829f9a9d8bbd2b54221e6d842d05))

## [2026.12.4](https://github.com/starlit-os/krytis-apps/compare/krytis-prompter-v2026.12.3...krytis-prompter-v2026.12.4) (2026-12-30)


### Dependencies

* update rust crate zbus to v6.10.0 [security] ([#43](https://github.com/starlit-os/krytis-apps/issues/43)) ([7b58406](https://github.com/starlit-os/krytis-apps/commit/7b584062427bff99e8eaee059e13566dd99fb89e))

## [2026.12.3](https://github.com/starlit-os/krytis-apps/compare/krytis-prompter-v2026.12.2...krytis-prompter-v2026.12.3) (2026-12-28)


### Fixed

* **krytis-prompter:** hide access-key underscores in labels ([#37](https://github.com/starlit-os/krytis-apps/issues/37)) ([878a6b0](https://github.com/starlit-os/krytis-apps/commit/878a6b05425112262d667be359c90c39f1abafae))


### Dependencies

* update rust crate zbus to v6.9.0 ([#34](https://github.com/starlit-os/krytis-apps/issues/34)) ([884bf96](https://github.com/starlit-os/krytis-apps/commit/884bf963e92b6719035d853cab774f803bb654cd))

## [2026.12.2](https://github.com/starlit-os/krytis-apps/compare/krytis-prompter-v2026.12.1...krytis-prompter-v2026.12.2) (2026-12-24)


### Added

* **krytis-prompter:** exit with an error without layer shell ([#26](https://github.com/starlit-os/krytis-apps/issues/26)) ([d51d77b](https://github.com/starlit-os/krytis-apps/commit/d51d77bd7c761c4722b7dd2374db0045e936fb47)), refs [#25](https://github.com/starlit-os/krytis-apps/issues/25)
* **krytis-prompter:** follow Noctalia's borders, shadow and accessibility settings ([#24](https://github.com/starlit-os/krytis-apps/issues/24)) ([cde11d8](https://github.com/starlit-os/krytis-apps/commit/cde11d831c4f7430c346525981ad67b3dba26807)), refs [#19](https://github.com/starlit-os/krytis-apps/issues/19)
* **krytis-prompter:** shrink the prompt to fit a small screen ([#24](https://github.com/starlit-os/krytis-apps/issues/24)) ([3a76293](https://github.com/starlit-os/krytis-apps/commit/3a76293f0545b493d99fb5c0bd5802772b25399f))


### Dependencies

* update rust crate zbus to v6.8.0 ([#16](https://github.com/starlit-os/krytis-apps/issues/16)) ([9edcea3](https://github.com/starlit-os/krytis-apps/commit/9edcea35efaf0c772e5f906cf843150b2c646889))

## [2026.12.1](https://github.com/starlit-os/krytis-apps/compare/krytis-prompter-v0.1.1...krytis-prompter-v2026.12.1) (2026-12-21)


### Fixed

* **deps:** update rust crate zeroize to v1.9.2 ([#2](https://github.com/starlit-os/krytis-apps/issues/2)) ([b4e48c8](https://github.com/starlit-os/krytis-apps/commit/b4e48c81144d944001f7bf3146e799483843af57))


### Dependencies

* update rust crate gtk4-layer-shell to 0.9 ([#12](https://github.com/starlit-os/krytis-apps/issues/12)) ([b93cb9c](https://github.com/starlit-os/krytis-apps/commit/b93cb9cc47d3ee83dbc2eb21518e7e116876a798))
* update rust crate toml to v1.2.3 ([#13](https://github.com/starlit-os/krytis-apps/issues/13)) ([d39ce2d](https://github.com/starlit-os/krytis-apps/commit/d39ce2d4c7b0836e0b0cbef0311c3d00b58f1d03))

## [0.1.1](https://github.com/kitten-lily/krytis-prompter/compare/v0.1.0...v0.1.1) - 2026-11-03

### Fixed

- *(daemon)* serve the call that activated the prompter

## [0.1.0](https://github.com/kitten-lily/krytis-prompter/releases/tag/v0.1.0) - 2026-11-03

### Added

- add standalone secret prompter

### Fixed

- *(protocol)* complete queued session teardown
