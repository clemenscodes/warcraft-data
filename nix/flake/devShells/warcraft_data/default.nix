{
  cargo-nextest,
  casclib,
  cmake,
  deadnix,
  formatter,
  gates,
  git,
  jq,
  llvmPackages_22,
  mdbook,
  mkShell,
  moon,
  nil,
  nixfmt,
  pkg-config,
  rust-formatter,
  rust-language-server,
  rustToolchain,
  shellcheck,
  statix,
  test-processes,
  zlib,
}:
mkShell {
  name = "warcraft_data";

  packages = [
    rust-formatter
    rust-language-server
    cargo-nextest
    cmake
    jq
    deadnix
    formatter
    gates
    git
    llvmPackages_22.llvm
    mdbook
    moon
    nil
    nixfmt
    pkg-config
    rustToolchain
    shellcheck
    statix
  ];

  buildInputs = [ zlib ];

  CASCLIB_DIR = casclib;

  RUSTFMT = "${rust-formatter}/bin/rustfmt";

  NATIVE_TEST_RUNNER = "${test-processes}/bin/test-processes";

  shellHook = ''
    git config hook.commit_gate.event commit-msg
    git config hook.commit_gate.command "${gates}/bin/gates commit"
    moon sync > /dev/null
  '';
}
