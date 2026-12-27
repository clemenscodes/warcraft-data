# overlays

The overlay of nixpkgs that the flake applies beside `rust-overlay`. It adds `rust-formatter`, the
rustfmt of `nix/flake/packages/rustfmt`, which the dev shell and the check `rustfmt` run instead of
the rustfmt of the toolchain, `test-processes`, the runner of the native end-to-end tests of `nix/flake/packages/test_processes`,
and `casclib`, the sources of CascLib, which the build script of the crate `casclib-sys` compiles
from the directory in `CASCLIB_DIR`.
