{
  name = "extraction_infrastructure_archive_casc";
  check = ./check.nix;
  testPaths = [ "crates/extraction/infrastructure/archive/casc/tests/assets" ];
}
