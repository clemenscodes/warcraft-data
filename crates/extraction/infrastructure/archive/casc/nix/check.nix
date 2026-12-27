{
  casclib,
  cmake,
  pkg-config,
  test-processes,
  zlib,
}:
{
  inputs = [ zlib ];
  tools = [
    cmake
    pkg-config
  ];
  environment = {
    CASCLIB_DIR = casclib;
    CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER = "${test-processes}/bin/test-processes";
  };
}
