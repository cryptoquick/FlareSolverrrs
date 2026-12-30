# License boundary

SPDX-License-Identifier: Unlicense

New Rust rewrite files are dedicated to the public domain under **The Unlicense**.
Listed upstream FlareSolverr paths stay **MIT** at their original paths. Do not
rewrite those files to Unlicense. Do not move `src/` or replace root `LICENSE`.

## MIT (upstream FlareSolverr, do not rewrite)

These paths remain MIT from upstream FlareSolverr:

| Path | License | Notes |
|------|---------|-------|
| `LICENSE` | MIT | Upstream license text. Leave in place. |
| `src/` | MIT | Upstream Python. Side-by-side reference forever. |
| `html_samples/` | MIT | Upstream challenge HTML fixtures. |
| `flaresolverr.service` | MIT | Upstream systemd unit at repo root. |
| `Dockerfile` | MIT | Upstream. |
| `docker-compose.yml` | MIT | Upstream. |
| `.dockerignore` | MIT | Upstream. |
| `.gitignore` | MIT | Upstream. |
| `requirements.txt` | MIT | Upstream Python deps. |
| `test-requirements.txt` | MIT | Upstream. |
| `package.json` | MIT | Upstream version field (3.5.2). |
| `resources/` | MIT | Upstream logos and assets. |
| `CHANGELOG.md` | MIT | Upstream. |
| `README.md` | MIT | Upstream public docs. Keep mergeable. |
| `SECURITY.md` | MIT | Upstream. |
| `.github/ISSUE_TEMPLATE/bug_report.yml` | MIT | Upstream. |
| `.github/ISSUE_TEMPLATE/config.yml` | MIT | Upstream (`config.yml` under ISSUE_TEMPLATE). |
| `.github/workflows/autotag.yml` | MIT | Upstream. |
| `.github/workflows/release.yml` | MIT | Upstream. |
| `.github/workflows/release-docker.yml` | MIT | Upstream. |

## Unlicense (new work)

These paths are Unlicense. New Rust, Nix, justfile, systemd unit under
`contrib/systemd/`, docs we add, lockfiles, and the new GitHub check workflow
are Unlicense. The only new Unlicense file under `.github/` is
`.github/workflows/check.yml`.

| Path | License | Notes |
|------|---------|-------|
| `UNLICENSE` | Unlicense | Dedication for new work (workspace skeleton). |
| `crates/` | Unlicense | `flaresolver`, `flaresolver-protocol`, `flaresolver-browser`. |
| `flake.nix` | Unlicense | Nix flake. |
| `flake.lock` | Unlicense | Generated on surmount-1. |
| `nix/` | Unlicense | Package, NixOS module, example configuration. |
| `justfile` | Unlicense | Thin wrappers around nix/cargo. |
| `deny.toml` | Unlicense | cargo-deny policy. |
| `contrib/systemd/` | Unlicense | New `flaresolver.service` (not the upstream root unit). |
| `docs/DEPENDENCIES.md` | Unlicense | Lockfile audit. |
| `docs/LICENSE.md` | Unlicense | This file. |
| `Cargo.lock` | Unlicense | Generated on surmount-1. |
| `.github/workflows/check.yml` | Unlicense | Optional CI mirror of `nix flake check`. |
