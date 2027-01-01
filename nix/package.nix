# SPDX-License-Identifier: Unlicense
#
# Crane workspace build for packages.flaresolver.
# CHROME_PATH is set with wrapProgram to nixpkgs chromium. The Chromium
# sandbox stays on (no --no-sandbox).
{
  lib,
  craneLib,
  chromium,
  xvfb-run,
  makeWrapper,
  symlinkJoin,
  stdenvNoCC,
  repoRoot,
  advisory-db,
}:
let
  pname = "flaresolver";
  version = "0.1.0";
  missingMsg = "flaresolver: workspace Cargo.toml and Cargo.lock are required (just lock after the workspace lands)";
  hasCargoToml = builtins.pathExists "${toString repoRoot}/Cargo.toml";
  hasCargoLock = builtins.pathExists "${toString repoRoot}/Cargo.lock";
  canBuild = hasCargoToml && hasCargoLock;
  unitAbs = "${toString repoRoot}/contrib/systemd/flaresolver.service";
  hasUnit = builtins.pathExists unitAbs;
  unitFile = if hasUnit then /. + unitAbs else null;

  src = lib.cleanSourceWith {
    src = repoRoot;
    name = "flaresolver-src";
    filter =
      path: type:
      let
        baseName = baseNameOf path;
      in
      (craneLib.filterCargoSources path type)
      || baseName == "deny.toml"
      || baseName == "html_samples"
      || lib.hasInfix "/html_samples/" path
      || baseName == "fixtures"
      || lib.hasInfix "/tests/fixtures/" path;

  };

  commonArgs = {
    inherit src pname version;
    strictDeps = true;
  };

  cargoArtifacts = craneLib.buildDepsOnly commonArgs;

  unwrapped = craneLib.buildPackage (
    commonArgs
    // {
      inherit cargoArtifacts;
      cargoExtraArgs = "--locked -p flaresolver";
      doCheck = false;
      meta = {
        description = "flaresolver HTTP challenge proxy (unwrapped)";
        mainProgram = "flaresolver";
        license = lib.licenses.unlicense;
      };
    }
  );

  wrapPostBuild =
    ''
      wrapProgram $out/bin/flaresolver \
        --set CHROME_PATH ${lib.escapeShellArg (lib.getExe chromium)} \
        --prefix PATH : ${lib.escapeShellArg (lib.makeBinPath [ chromium xvfb-run ])}
    ''
    + lib.optionalString hasUnit ''
      mkdir -p $out/lib/systemd/system
      cp ${unitFile} $out/lib/systemd/system/flaresolver.service
    '';

  flaresolver = symlinkJoin {
    name = "${pname}-${version}";
    paths = [ unwrapped ];
    nativeBuildInputs = [ makeWrapper ];
    postBuild = wrapPostBuild;
    passthru = {
      inherit unwrapped;
      inherit chromium;
    };
    meta = {
      description = "flaresolver HTTP challenge proxy";
      mainProgram = "flaresolver";
      license = lib.licenses.unlicense;
    };
  };

  checks = {
    flaresolver-clippy = craneLib.cargoClippy (
      commonArgs
      // {
        inherit cargoArtifacts;
        cargoExtraArgs = "--locked --workspace";
        cargoClippyExtraArgs = "--all-targets -- --deny warnings";
      }
    );
    flaresolver-fmt = craneLib.cargoFmt {
      inherit src pname version;
    };
    # cargo-deny has no --advisory-db flag. Equivalent: --offline plus a
    # sandbox copy of the flake-pinned advisory-db at cargo-deny's hashed
    # path for https://github.com/rustsec/advisory-db
    # (advisory-db-3157b0e258782691). Do not add git; do not skip advisories.
    # crane runs:
    #   cargo --offline deny --offline check advisories bans licenses sources
    flaresolver-deny = craneLib.cargoDeny {
      inherit src pname version;
      cargoDenyChecks = "advisories bans licenses sources";
      cargoDenyExtraArgs = "--offline";
      preBuild = ''
        db="$CARGO_HOME/advisory-dbs/advisory-db-3157b0e258782691"
        mkdir -p "$db"
        cp -R ${lib.escapeShellArg (toString advisory-db)}/. "$db/"
        mkdir -p "$db/.git"
        : > "$db/.git/HEAD"
        : > "$db/.git/FETCH_HEAD"
      '';
    };
    flaresolver-test = craneLib.cargoTest (
      commonArgs
      // {
        inherit cargoArtifacts;
        # crane cargoTest concatenates cargoExtraArgs and cargoTestExtraArgs
        # (default ""). Do not put --workspace on both.
        cargoExtraArgs = "--locked --workspace";
      }
    );
  };

  missing = stdenvNoCC.mkDerivation {
    inherit pname version;
    dontUnpack = true;
    preferLocalBuild = true;
    allowSubstitutes = false;
    installPhase = ''
      echo ${lib.escapeShellArg missingMsg} >&2
      exit 1
    '';
    meta = {
      description = "flaresolver placeholder until Cargo.toml and Cargo.lock exist";
      mainProgram = "flaresolver";
      license = lib.licenses.unlicense;
    };
  };
in
if canBuild then
  {
    inherit unwrapped flaresolver checks src;
  }
else
  {
    unwrapped = missing;
    flaresolver = missing;
    checks = { };
    inherit src;
  }
