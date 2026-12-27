{
  name = "extraction_presentation_command_line";
  check = ../../../infrastructure/archive/casc/nix/check.nix;
  testPaths = [ "crates/extraction/infrastructure/archive/casc/tests/assets" ];
}
