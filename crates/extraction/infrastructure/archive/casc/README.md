# extraction_infrastructure_archive_casc

The port `extraction_application::archive::Archive` filled with the storage CASC of the game, read by
CascLib through the crate `casclib`. `Archive::try_from(directory)` opens the storage of an
installation.

It belongs to the layer of the infrastructure and has the tags `extraction` and `infrastructure`.
CascLib is written in C++: the build script of `casclib-sys` compiles the sources that `CASCLIB_DIR`
names with cmake and links zlib and the standard library of C++. The dev shell provides them, and
`nix/check.nix` provides them to the checks. A crate that depends on this one compiles CascLib too,
so its `nix/default.nix` names `nix/check.nix` of this crate or the same inputs, tools and
environment in its attribute `check`.

Its tests open a storage on the disk, so they are end-to-end tests and are run by
`gates coverage extraction_infrastructure_archive_casc`.

## The book

- [The archive](docs/archive/README.md)
- [The error](docs/error/README.md)
- [The storage of the tests](docs/storage/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
