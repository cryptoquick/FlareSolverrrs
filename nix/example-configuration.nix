# SPDX-License-Identifier: Unlicense
#
# Example NixOS configuration fragment. Import from a host nixosSystem:
#   imports = [
#     inputs.flaresolver.nixosModules.flaresolver
#     inputs.flaresolver.nixosModules.exampleConfiguration
#   ];
# This is not a complete machine (no boot or filesystems).
# `just deploy HOST` expects nixosConfigurations.HOST on a flake.
{ ... }:
{
  services.flaresolver.enable = true;
  services.flaresolver.host = "127.0.0.1";
  services.flaresolver.port = 8191;
}
