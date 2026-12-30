# flaresolver

Rust rewrite of FlareSolverr. JSON `version` is `3.5.2`. Cargo crate version is `0.1.0`.

## Bind address

`HOST` defaults to `127.0.0.1`. Upstream Python defaulted to `0.0.0.0`. Set `HOST=0.0.0.0` if clients on the LAN must reach the process.

`PORT` defaults to `8191`.

When `PROMETHEUS_ENABLED=true`, the exporter listens on `HOST:PROMETHEUS_PORT` (default port `8192`).

## License

Unlicense (public domain). Upstream Python FlareSolverr remains MIT.
