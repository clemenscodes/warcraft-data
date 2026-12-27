{
  casclib,
  cmake,
  pkg-config,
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
  };
}
