# flaresolver systemd unit

This directory is new work dedicated to the public domain under The Unlicense.
See [unlicense.org](https://unlicense.org/). The repository-root `UNLICENSE`
file is the same dedication for other new paths. Upstream
`flaresolverr.service` at the repository root is MIT. Do not edit that file.
Do not enable that unit for this binary.

This is free and unencumbered software released into the public domain.

Anyone is free to copy, modify, publish, use, compile, sell, or
distribute this software, either in source code form or as a compiled
binary, for any purpose, commercial or non-commercial, and by any
means.

In jurisdictions that recognize copyright laws, the author or authors
of this software dedicate any and all copyright interest in the
software to the public domain. We make this dedication for the benefit
of the public at large and to the detriment of our heirs and
successors. We intend this dedication to be an overt act of
relinquishment in perpetuity of all present and future rights to this
software under copyright law.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
IN NO EVENT SHALL THE AUTHORS BE LIABLE FOR ANY CLAIM, DAMAGES OR
OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE,
ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
OTHER DEALINGS IN THE SOFTWARE.

For more information, please refer to <https://unlicense.org>

## Names

- Unit file: `flaresolver.service`
- Binary: `flaresolver` (not `flaresolverr`)
- Runtime directory: `/run/flaresolver` (`RuntimeDirectory=flaresolver`, mode 0700)
- Default bind: `127.0.0.1:8191` via `HOST` and `PORT`

## Chromium sandbox

Keep Chromium's own sandbox on. This unit does not pass `--no-sandbox`.

Chromium needs all of the following, and the unit is written for that:

- **User namespaces.** Chromium creates a user namespace (and pid, net, and
  mount namespaces inside it) for its process sandbox. This unit does not set
  `RestrictNamespaces=yes` and does not set `PrivateUsers=yes`. Those
  directives would block or nest that sandbox. `NoNewPrivileges=yes` stays on;
  the user-namespace sandbox does not need SUID helpers.
- **`/dev/shm`.** Chromium IPC needs a writable tmpfs at `/dev/shm`.
  `PrivateDevices=yes` gives the service a private `/dev` that includes
  `/dev/shm`. Do not hide `/dev/shm`.
- **No `MemoryDenyWriteExecute`.** V8 needs writable executable pages (JIT).
  Setting `MemoryDenyWriteExecute=yes` crashes Chromium. The unit leaves that
  directive unset on purpose.

If the kernel has unprivileged user namespaces disabled, Chromium's sandbox
fails at startup. That is a kernel or sysctl problem on the host. Do not
"fix" it by shipping `--no-sandbox` in this unit. A product env escape hatch
such as `CHROME_NO_SANDBOX=true` may exist on the binary; this unit does not
set it.

Do not add `IPAddressDeny=` that would block outbound fetches. The service
loads remote challenge pages.

## Override HOST

Default `HOST` is `127.0.0.1`. `PORT` is `8191`. Docker or LAN access is an
explicit override, not the default.

Create a drop-in:

```
systemctl edit flaresolver.service
```

```
[Service]
Environment=HOST=0.0.0.0
```

Reload and restart after the drop-in exists. Agents do not run those
commands. The same drop-in can replace `ExecStart=` when the binary is not
`/usr/bin/flaresolver` (for example a Nix store path).

## Ephemeral profiles and teardown

`/run` is tmpfs. `RuntimeDirectory=flaresolver` is mode 0700 and is removed
when the unit stops. `HOME` and the XDG directories point at
`/run/flaresolver`. The binary should put Chromium `--user-data-dir` under
`$RUNTIME_DIRECTORY` so profiles die with the unit.

`KillMode=control-group` kills leftover Chromium processes in the cgroup.
`TimeoutStopSec=30` matches upstream stop timing.

## Resource caps

The unit sets `LimitNOFILE=65536`, `TasksMax=4096`, and `MemoryMax=4G`. Raise
`MemoryMax` in a drop-in if you keep several browser sessions.

## Operator residual

Agents do not run `sudo`, `useradd`, `systemctl enable`, `systemctl start`,
`systemctl daemon-reload`, or `systemd-analyze`. Agents do not write under
`/etc/systemd/system/` or otherwise install this unit as root.

Copy `flaresolver.service` into place, enable it, and check it yourself.
Suggested Operator checks after enable:

- `systemd-analyze security flaresolver.service` (record the score if you
  want it; this directory does not ship a score)
- `curl -sS http://127.0.0.1:8191/health`
- listen address is localhost (`ss -ltnp` or equivalent)
- after `systemctl stop flaresolver.service`, no Chromium remains
  (`pgrep -a chrom`)
