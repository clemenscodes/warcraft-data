{
  name = "extraction_presentation_command_line";
  check = ./check.nix;
  testPaths = [ "crates/extraction/infrastructure/archive/casc/tests/assets" ];
}
