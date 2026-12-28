# warcraft_core_identity

The identity of an object of Warcraft III. `ObjectIdentity` in `lib.rs` is a `ValueObject` and an
`Identifier` of `domain_driven_design_application`, and ignores the case of ASCII in every comparison.

It belongs to the layer of the domain and has the tags `warcraft` and `domain`. It declares no port.
Its tests are pure unit tests, run by `cargo nextest run --profile debug -p warcraft_core_identity`.

## The book

- [The identity](docs/identity/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
