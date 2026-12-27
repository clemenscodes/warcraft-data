final: _previous: {
  test-processes = final.callPackage ../packages/test_processes { };

  casclib = final.fetchFromGitHub {
    owner = "ladislav-zezula";
    repo = "CascLib";
    rev = "07ab5f37ad282cc101d5c17793c550a0a6d4637f";
    hash = "sha256-E1Z4Y1i3KbMuG17M0L3xCLVVcvAGzF5NWWOadAAw3ZQ=";
  };

  rust-formatter = final.callPackage ../packages/rustfmt { };

  rust-language-server = final.callPackage ../packages/rust_analyzer {
    nixpkgs-rust-analyzer = final.rust-analyzer-unwrapped;
  };
}
