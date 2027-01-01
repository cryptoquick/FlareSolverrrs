# SPDX-License-Identifier: Unlicense
#
# NixOS module: services.flaresolver
# CHROME_PATH comes from wrapProgram on packages.flaresolver.
# Chromium sandbox stays on. Do not pass --no-sandbox.
{ self }:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.services.flaresolver;
  system = pkgs.stdenv.hostPlatform.system;
  defaultPackage =
    self.packages.${system}.flaresolver
      or (throw "flaresolver: no package for ${system}; set services.flaresolver.package");
  unitAbs = "${self.outPath}/contrib/systemd/flaresolver.service";
  hasUnit = builtins.pathExists unitAbs;
in
{
  options.services.flaresolver = {
    enable = lib.mkEnableOption "flaresolver (FlareSolverr v3.5.2 HTTP contract)";

    package = lib.mkOption {
      type = lib.types.package;
      default = defaultPackage;
      defaultText = lib.literalExpression "flake packages.flaresolver";
      description = ''
        flaresolver package. The default binary is wrapped so CHROME_PATH is
        nixpkgs chromium with the Chromium sandbox left on.
      '';
    };

    host = lib.mkOption {
      type = lib.types.str;
      default = "127.0.0.1";
      description = "Bind address (HOST). Default is localhost, not upstream 0.0.0.0.";
    };

    port = lib.mkOption {
      type = lib.types.port;
      default = 8191;
      description = "Listen port (PORT).";
    };

    profilesOnTmpfs = lib.mkOption {
      type = lib.types.bool;
      default = true;
      description = ''
        Put Chromium profiles on tmpfs via systemd RuntimeDirectory under
        /run/flaresolver.
      '';
    };
  };

  config = lib.mkIf cfg.enable {
    systemd.packages = lib.mkIf hasUnit [ cfg.package ];

    systemd.services.flaresolver = {
      description = "flaresolver HTTP challenge proxy";
      after = [ "network.target" ];
      wantedBy = [ "multi-user.target" ];
      environment = {
        HOST = cfg.host;
        PORT = toString cfg.port;
      }
      // lib.optionalAttrs cfg.profilesOnTmpfs {
        HOME = "/run/flaresolver";
        XDG_RUNTIME_DIR = "/run/flaresolver";
        XDG_CONFIG_HOME = "/run/flaresolver";
        XDG_CACHE_HOME = "/run/flaresolver";
        XDG_DATA_HOME = "/run/flaresolver";
      };
      serviceConfig = {
        Type = "simple";
        # Reset contrib ExecStart=/usr/bin/flaresolver, then use the wrapped package.
        ExecStart = [
          ""
          (lib.getExe cfg.package)
        ];
        Restart = "always";
        RestartSec = "5";
        DynamicUser = true;
        RuntimeDirectory = lib.mkIf cfg.profilesOnTmpfs "flaresolver";
        RuntimeDirectoryMode = lib.mkIf cfg.profilesOnTmpfs "0700";
        WorkingDirectory = lib.mkIf cfg.profilesOnTmpfs "/run/flaresolver";
        PrivateTmp = true;
        ProtectSystem = "strict";
        ProtectHome = true;
        NoNewPrivileges = true;
        # Private /dev includes /dev/shm for Chromium IPC (contrib unit).
        PrivateDevices = true;
        KillMode = "control-group";
        TimeoutStopSec = "30";
        LimitNOFILE = "65536";
        TasksMax = "4096";
        MemoryMax = "4G";
        # Chromium V8 needs executable pages. Do not set MemoryDenyWriteExecute.
        MemoryDenyWriteExecute = false;
        # User namespaces are required for Chromium's own sandbox.
        RestrictNamespaces = false;
        PrivateUsers = false;
      };
    };
  };
}
