# SPDX-License-Identifier: Unlicense
#
# Thin wrappers. Run from the repo root, not from inside `nix develop`.
# On a host without just: nix run nixpkgs#just -- <recipe>
# Never nest a just recipe inside nix develop.

check:
    nix flake check --print-build-logs

build:
    nix build .#flaresolver --print-build-logs

develop:
    nix develop

run:
    nix run .#flaresolver --

lock:
    nix flake lock
    nix develop --command cargo generate-lockfile

fetch:
    nix develop --command cargo fetch --locked

deny:
    nix develop --command cargo deny check

test:
    nix develop --command cargo test --workspace

deploy HOST:
    nixos-rebuild switch --flake .#{{HOST}}
