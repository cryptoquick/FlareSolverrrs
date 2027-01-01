# SPDX-License-Identifier: Unlicense
#
# packages.flaresolver, nixosModules.flaresolver, services.flaresolver.
# just is not in the devShell. justfile recipes already invoke nix.
{
  description = "flaresolver: Rust rewrite of the FlareSolverr 3.5.2 HTTP contract";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    crane.url = "github:ipetkov/crane";
    # Pin RustSec advisory-db so flaresolver-deny can check advisories in the
    # Nix sandbox without cloning. Horizon must not run nix flake lock.
    # On surmount-1, record this input with:
    #   nix run nixpkgs#just -- lock
    # or `nix flake lock`.
    advisory-db = {
      url = "github:rustsec/advisory-db";
      flake = false;
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      crane,
      advisory-db,
    }:
    let
      inherit (nixpkgs) lib;
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      forEachSystem = lib.genAttrs systems;

      rustToolchainFor =
        pkgs:
        pkgs.rust-bin.stable.latest.default.override {
          extensions = [
            "rust-src"
            "rust-analyzer"
            "clippy"
            "rustfmt"
          ];
        };

      pkgsFor =
        system:
        import nixpkgs {
          inherit system;
          overlays = [ rust-overlay.overlays.default ];
        };

      craneLibFor =
        pkgs: (crane.mkLib pkgs).overrideToolchain (p: rustToolchainFor p);

      packageSetFor =
        system:
        let
          pkgs = pkgsFor system;
        in
        pkgs.callPackage ./nix/package.nix {
          craneLib = craneLibFor pkgs;
          repoRoot = ./.;
          inherit advisory-db;
        };
    in
    {
      packages = forEachSystem (
        system:
        let
          set = packageSetFor system;
        in
        {
          flaresolver = set.flaresolver;
          flaresolver-unwrapped = set.unwrapped;
          default = set.flaresolver;
        }
      );

      checks = forEachSystem (
        system:
        let
          set = packageSetFor system;
        in
        set.checks
        // lib.optionalAttrs (set.checks != { }) {
          flaresolver = set.flaresolver;
        }
      );

      devShells = forEachSystem (
        system:
        let
          pkgs = pkgsFor system;
          rustToolchain = rustToolchainFor pkgs;
        in
        {
          default = pkgs.mkShell {
            packages = [
              rustToolchain
              pkgs.chromium
              pkgs.xvfb-run
              pkgs.cargo-deny
            ];
            env.CHROME_PATH = lib.getExe pkgs.chromium;
            # just is intentionally absent so recipes are not nested in this shell.
          };
        }
      );

      nixosModules.flaresolver = import ./nix/module.nix { inherit self; };
      nixosModules.default = self.nixosModules.flaresolver;
      nixosModules.exampleConfiguration = import ./nix/example-configuration.nix;

      overlays.default = _final: prev: {
        flaresolver = self.packages.${prev.stdenv.hostPlatform.system}.flaresolver;
      };
    };
}
