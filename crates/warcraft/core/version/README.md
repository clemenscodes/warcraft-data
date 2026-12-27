# warcraft_core_version

The versions of Warcraft III. `Version` in `lib.rs` has a major version, a minor version, a patch and
a build. `Version::SUPPORTED_VERSION` is the version this repository supports, and
`Version::SUPPORTED_VERSION_TEXT` is its text for whatever needs it at compile time.

The crate belongs to the layer of the domain and declares no port. Its tests are pure unit tests,
run by `cargo nextest run --profile debug -p warcraft_core_version`.

## The book

- [The version](docs/version/README.md)
- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
