# FlareSolver crate inventory

SPDX-License-Identifier: Unlicense

This file is the human-readable crate inventory. `deny.toml` is the machine
policy. `Cargo.lock` is the version and checksum source of truth for locked
crates.

## How this file was filled

`just lock` and `just fetch` already ran on surmount-1 (`nixbuilder`). Horizon
has `Cargo.lock` and `flake.lock`. This slice does not re-run lock, fetch,
test, deny, or check.

Quoted on horizon:

```
grep -c '^\[\[package\]\]' Cargo.lock
169
```

That count is 166 crates.io packages plus the three workspace members
(`flaresolver`, `flaresolver-browser`, `flaresolver-protocol`). `cargo generate-lockfile`
on surmount-1 printed `Locking 166 packages to highest compatible versions`,
which is the crates.io set only.

Every `[[package]]` in `Cargo.lock` has one row in the lockfile table below.
Versions and sha256 checksums are copied from `Cargo.lock`. They are not
invented.

### cargo-deny on surmount-1

Builder report `/home/hunter/.agents/reports/flaresolver-surmount-1.md`:

- advisories: ok
- bans: ok (with warnings: multiple versions of `getrandom`, `r-efi`, `syn`,
  `thiserror`, `thiserror-impl`, `webpki-roots`, `windows-sys`; skip tree
  `windows-sys 0.61.2` duplicated)
- licenses: `webpki-roots` 0.26.11 and 1.0.12 use `CDLA-Permissive-2.0`.
  `deny.toml` allows that license for rustls Mozilla CA roots. See
  [CDLA Permissive 2.0](https://cdla.dev/permissive-2-0/) (accessed: 2026-12-12).
- sources: ok

This file does not re-run cargo-deny.

RUSTSEC column: `none` on every row because the advisories check was ok.
`webpki-roots` using CDLA-Permissive-2.0 is not a RUSTSEC advisory.

### Sampling (surmount-1 registry)

Unpacked crate sources were sampled on `nixbuilder@surmount-1` under
`/home/nixbuilder/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/`.
All 166 registry packages from `Cargo.lock` had a directory. None were
`MISSING`.

| Column | How it was sampled |
| --- | --- |
| build.rs | `test -f build.rs`, plus `Cargo.toml` `build = "path"` (not `build = false`) |
| proc-macro | `grep` for `proc-macro = true` in that crate's `Cargo.toml` |
| unsafe | `grep -R --include='*.rs'` for `\bunsafe\b` over the unpacked crate (includes tests) |
| network | production `src/` sockets or HTTP connect (`TcpStream`, `UdpSocket`, `TcpListener`, `tokio::net::`, `reqwest::`, `hyper::client`). Doc-comment and test-only hits were inspected and recorded as `no` when they were not runtime connect. Build scripts that only mention `https://` in comments are `no`. |
| provenance | `Cargo.lock` `checksum` (crates.io sha256) or workspace path |

Workspace members were sampled from `crates/` on horizon (this tree).

`aws-lc-sys` 0.48.0 uses `build = "builder/main.rs"`, not `build.rs`.
`rustversion` 1.0.23 uses `build = "build/build.rs"`. Both count as `yes`
for the build.rs column.

### `bytes` first-wave correction

Reviewer finding: `bytes` 1.10.1 was listed as a `flaresolver` direct crate.
Horizon `crates/flaresolver/Cargo.toml` has no `bytes` dependency. Remote
`crates/flaresolver/Cargo.toml` on surmount-1 also has no `bytes` line.
`Cargo.lock` pins `bytes` **1.12.2** (not 1.10.1) as a transitive crate of
`axum`, `axum-core`, `http`, `http-body`, `http-body-util`, `hyper`,
`hyper-util`, `tokio`, and `tungstenite`. The stale first-wave `bytes` row
is removed.

### Horizon vs lockfile `serde` on `flaresolver`

Horizon `crates/flaresolver/Cargo.toml` has no `serde` line (it has
`serde_json` only). `Cargo.lock` still lists `serde` under package
`flaresolver` 0.1.0. The lock was generated from a tree whose flaresolver
manifest listed `serde = { workspace = true }`; that line is still present
in `/home/nixbuilder/Projects/cryptoquick/FlareSolverrrs/crates/flaresolver/Cargo.toml`
on surmount-1. First-wave tables follow horizon `Cargo.toml`. Lockfile rows
follow `Cargo.lock` (so `serde` pulled-by includes `flaresolver` 0.1.0).

### rustls backend (lock)

`crates/flaresolver/Cargo.toml` requests `rustls` 0.23.25 with
`default-features = false` and features `std`, `tls12`, `aws_lc_rs`.
`Cargo.lock` pins `rustls` **0.23.49** and `aws-lc-rs` 1.20.0 /
`aws-lc-sys` 0.48.0. `ring` 0.17.14 remains in the graph because
`rustls-webpki` 0.103.17 depends on both `aws-lc-rs` and `ring`.

---

## First wave (declared in workspace / crate Cargo.toml)

Requirement versions below are from horizon `Cargo.toml` files, not from
the lockfile pin. Locked versions are in the lockfile table.

### Direct (binary `flaresolver`)

Horizon `crates/flaresolver/Cargo.toml`. No `bytes`. No `serde`.

| name | req (Cargo.toml) | pulled-by | purpose | build.rs | proc-macro | unsafe | network | provenance | RUSTSEC |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| axum | 0.8.4 (`http1`, `json`, `tokio`; default features off) | flaresolver | HTTP server | no | no | no | yes | crates.io (see lock 0.8.9) | none |
| prometheus | 0.13.4 (default features off) | flaresolver | `/metrics` | yes | no | yes | no | crates.io (see lock 0.13.4) | none |
| rustls | 0.23.25 (`std`, `tls12`, `aws_lc_rs`; default features off) | flaresolver | TLS types for the server stack | yes | no | yes | no | crates.io (see lock 0.23.49) | none |
| serde_json | workspace 1.0.140 | flaresolver | JSON bodies | yes | no | yes | no | crates.io (see lock 1.0.157) | none |
| tokio | 1.44.2 (`macros`, `rt-multi-thread`, `net`, `time`, `sync`, `io-util`, `signal`) | flaresolver | runtime | no | no | yes | yes | crates.io (see lock 1.54.2) | none |
| tracing | 0.1.41 | flaresolver | logs | no | no | yes | no | crates.io (see lock 0.1.44) | none |
| tracing-subscriber | 0.3.19 (`env-filter`) | flaresolver | log subscriber | no | no | yes | no | crates.io (see lock 0.3.23) | none |
| uuid | 1.16.0 (`v4`) | flaresolver | request ids | no | no | yes | no | crates.io (see lock 1.29.3) | none |
| http-body-util | 0.1.3 (dev) | flaresolver (dev) | test bodies | no | no | yes | no | crates.io (see lock 0.1.5) | none |
| tower | 0.5.2 (`util`, dev) | flaresolver (dev) | `ServiceExt` in tests | no | no | no | no | crates.io (see lock 0.5.3) | none |

### Direct (`flaresolver-protocol`)

Horizon `crates/flaresolver-protocol/Cargo.toml`.

| name | req (Cargo.toml) | pulled-by | purpose | build.rs | proc-macro | unsafe | network | provenance | RUSTSEC |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| serde | workspace 1.0.219 (`derive`) | flaresolver-protocol | JSON DTOs | yes | no | yes | no | crates.io (see lock 1.0.230) | none |
| serde_json | workspace 1.0.140 | flaresolver-protocol | JSON DTOs | yes | no | yes | no | crates.io (see lock 1.0.157) | none |

### Direct (`flaresolver-browser`)

Horizon `crates/flaresolver-browser/Cargo.toml`.

| name | req (Cargo.toml) | pulled-by | purpose | build.rs | proc-macro | unsafe | network | provenance | RUSTSEC |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| futures-util | 0.3 (`sink`; default features off) | flaresolver-browser | WS sink | no | no | yes | no | crates.io (see lock 0.3.34) | none |
| serde | 1 (`derive`) | flaresolver-browser | CDP JSON | yes | no | yes | no | crates.io (see lock 1.0.230) | none |
| serde_json | 1 | flaresolver-browser | CDP JSON | yes | no | yes | no | crates.io (see lock 1.0.157) | none |
| tokio | 1 (`rt-multi-thread`, `macros`, `net`, `time`, `process`, `io-util`, `sync`, `fs`; default features off) | flaresolver-browser | runtime | no | no | yes | yes | crates.io (see lock 1.54.2) | none |
| tokio-tungstenite | 0.26 (`connect`, `rustls-tls-webpki-roots`; default features off) | flaresolver-browser | CDP WebSocket | no | no | no | yes | crates.io (see lock 0.26.2) | none |
| url | 2 | flaresolver-browser | WS URL | no | no | yes | no | crates.io (see lock 2.5.9) | none |
| uuid | 1 (`v4`) | flaresolver-browser | session ids | no | no | yes | no | crates.io (see lock 1.29.3) | none |
| libc | 0.2 (unix) | flaresolver-browser | process-group signals | yes | no | yes | no | crates.io (see lock 0.2.191) | none |

Workspace members also appear in the lockfile table.

Chromium / Chrome for Testing is not a Cargo crate. It stays a separate
runtime fetch under `/var/lib/flaresolver` with pinned platform URLs (see
`docs/chromium.md`).

---

## Lockfile table (every `[[package]]`)

Columns: name, version, pulled-by, purpose, build.rs, proc-macro, unsafe,
network, provenance (checksum), RUSTSEC.

`pulled-by` is the reverse of `Cargo.lock` `dependencies` lists (who names
this package). Workspace binary `flaresolver` has no parent package.

| name | version | pulled-by | purpose | build.rs | proc-macro | unsafe | network | provenance | RUSTSEC |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| aho-corasick | 1.1.5 | regex-automata 0.4.19 | Aho-Corasick automaton | no | no | yes | no | crates.io sha256 `c982642fa9e8606056828ee9a8505737230110bb1099153c79efe865c59d12ba` | none |
| atomic-waker | 1.1.2 | hyper 1.13.1 | atomic task waker | no | no | yes | no | crates.io sha256 `1505bd5d3d116872e7271a6d4e16d81d0c8570876c8de68093a09ac269d8aac0` | none |
| aws-lc-rs | 1.20.0 | rustls 0.23.49; rustls-webpki 0.103.17 | AWS-LC Rust crypto (rustls `aws_lc_rs`) | yes | no | yes | no | crates.io sha256 `2dbbdc8722ddc7f6da71858a981715a41419aec33c97fee383567cece1b67ba8` | none |
| aws-lc-sys | 0.48.0 | aws-lc-rs 1.20.0 | vendored AWS-LC C (`builder/main.rs`; cmake/cc; no download in builder) | yes (`builder/main.rs`) | no | yes | no | crates.io sha256 `82ec955e13eec806cd038e664fd67b891ed5df90d973b525ce6b61464f0e2563` | none |
| axum | 0.8.9 | flaresolver 0.1.0 | HTTP server (`TcpListener` in `src/serve`) | no | no | no | yes | crates.io sha256 `31b698c5f9a010f6573133b09e0de5408834d0c82f8d7475a89fc1867a71cd90` | none |
| axum-core | 0.5.6 | axum 0.8.9 | axum extractors/response | no | no | no | no | crates.io sha256 `08c78f31d7b1291f7ee735c1c6780ccde7785daae9a9206026862dab7d8792d1` | none |
| bitflags | 2.13.2 | redox_syscall 0.5.18 | bitflag structs | no | no | yes | no | crates.io sha256 `3ded4057c258ba199e2d26386d3af3780957ecaee6c4ef4041c6b4b8b97c0b06` | none |
| block-buffer | 0.10.4 | digest 0.10.7 | digest block buffer | no | no | yes | no | crates.io sha256 `3078c7629b62d3f0439517fa394996acacc5cbc91c5a20d8c658e77abd503a71` | none |
| bumpalo | 3.20.4 | wasm-bindgen-macro-support 0.2.130 | bump allocator (wasm) | no | no | yes | no | crates.io sha256 `87a0cf66fd1eb2fb7b822cb78370d82303750809bc6ba855f3f58e517d3238db` | none |
| bytes | 1.12.2 | axum 0.8.9; axum-core 0.5.6; http 1.6.0; http-body 1.1.0; http-body-util 0.1.5; hyper 1.13.1; hyper-util 0.1.22; tokio 1.54.2; tungstenite 0.26.2 | byte buffers (not a flaresolver direct dep) | no | no | yes | no | crates.io sha256 `776dfebd015e2d8732c684a2c71003674ccb49457b539b9e82151ba38e96dd7c` | none |
| cc | 1.14.0 | aws-lc-sys 0.48.0; cmake 0.1.58; ring 0.17.14 | C/C++ build helper (used by others' build scripts) | no | no | yes | no | crates.io sha256 `e2c83b047f9bcb5587644e37662f4d130495e397921920a78a9f7508bb9f9fc9` | none |
| cfg-if | 1.0.5 | getrandom 0.2.17; getrandom 0.3.4; getrandom 0.4.4; js-sys 0.3.107; parking_lot_core 0.9.12; prometheus 0.13.4; ring 0.17.14; sha1 0.10.7; thread_local 1.1.10; wasm-bindgen 0.2.130 | cfg branching | no | no | no | no | crates.io sha256 `4e7648175b45a9a48536d676f68d918270699102aa8dab5496df06904c914600` | none |
| cmake | 0.1.58 | aws-lc-sys 0.48.0 | cmake build helper | no | no | yes | no | crates.io sha256 `c0f78a02292a74a88ac736019ab962ece0bc380e3f977bf72e376c5d78ff0678` | none |
| cpufeatures | 0.2.17 | sha1 0.10.7 | CPU feature detect | no | no | yes | no | crates.io sha256 `59ed5838eebb26a2bb2e58f6d5b5316989ae9d08bab10e0e6d103e656d1b0280` | none |
| crypto-common | 0.1.7 | digest 0.10.7 | digest traits | no | no | no | no | crates.io sha256 `78c8292055d1c1df0cce5d180393dc8cce0abec0a7102adb6c7b1eef6016d60a` | none |
| data-encoding | 2.11.1 | tungstenite 0.26.2 | base64/hex | no | no | yes | no | crates.io sha256 `4583a4551df46e2792f82ceeac45e850d2e2d5debba0b91f102385cda5b11f06` | none |
| digest | 0.10.7 | sha1 0.10.7 | hash traits | no | no | no | no | crates.io sha256 `9ed9a281f7bc9b7576e61468ba615a66a5c8cfdff42420a70aa82701a3b1e292` | none |
| displaydoc | 0.2.7 | icu_collections 2.4.0; icu_locale_core 2.4.0; icu_properties 2.4.0; icu_provider 2.4.0; tinystr 0.8.5; zerotrie 0.2.5 | Display derive | no | yes | no | no | crates.io sha256 `c6232dd377dcc64799954cbd3a9bb882e9cdc1308ccd87b1c098f1fb2eaf82a8` | none |
| dunce | 1.0.5 | aws-lc-sys 0.48.0 | canonicalize Windows paths | no | no | no | no | crates.io sha256 `92773504d58c093f6de2459af4af33faa518c13451eb8f2b5698ed3d36e7c813` | none |
| errno | 0.3.15 | signal-hook-registry 1.4.9 | errno wrapper | no | no | yes | no | crates.io sha256 `e35d6e78f4cebb90e51d543db8fe41528851d6deeef6ef21ebd4bfdc1e784776` | none |
| find-msvc-tools | 0.1.18 | cc 1.14.0 | find MSVC tools | no | no | yes | no | crates.io sha256 `4bdf85a5bc8b49a7a104626cda0d7687a65acf630529b5486b88f92a0d1160c1` | none |
| flaresolver | 0.1.0 | (workspace binary; no parent package) | FlareSolverr-compatible HTTP proxy | no | no | no | yes | workspace `crates/flaresolver` (no crates.io checksum) | none |
| flaresolver-browser | 0.1.0 | flaresolver 0.1.0 | Chromium CDP client and challenge loop | no | no | yes | yes | workspace `crates/flaresolver-browser` (no crates.io checksum) | none |
| flaresolver-protocol | 0.1.0 | flaresolver 0.1.0 | v1 JSON request/response types | no | no | no | no | workspace `crates/flaresolver-protocol` (no crates.io checksum) | none |
| fnv | 1.0.7 | prometheus 0.13.4 | Fowler-Noll-Vo hash | no | no | no | no | crates.io sha256 `3f9eec918d3f24069decb9af1554cad7c880e2da24a9afd88aca000531ab82c1` | none |
| form_urlencoded | 1.2.3 | url 2.5.9 | application/x-www-form-urlencoded | no | no | yes | no | crates.io sha256 `afa489199eaffb1211795df1c6236ce1ad0d41a6fa45250add73e3b02420f06e` | none |
| futures-core | 0.3.34 | axum-core 0.5.6; futures-util 0.3.34; http-body-util 0.1.5; hyper 1.13.1; tower 0.5.3 | futures core traits | no | no | yes | no | crates.io sha256 `92d699e522242e69e3003b94ecc1f960f3a5e015aa7c5d7486e65ad01dd94f5e` | none |
| futures-sink | 0.3.34 | futures-util 0.3.34 | Sink trait | no | no | yes | no | crates.io sha256 `1944426bf7d03f1d14f708785e4b33efd750b36d48a157b836b3efc15ede8e1d` | none |
| futures-task | 0.3.34 | futures-util 0.3.34 | task utilities | no | no | yes | no | crates.io sha256 `cd417de3d1d015fc3bfd2b1ea46dfc7bab72ef86f1cc7cc9c78e728b34a6d1fd` | none |
| futures-util | 0.3.34 | axum 0.8.9; flaresolver-browser 0.1.0; js-sys 0.3.107; tokio-tungstenite 0.26.2; tower 0.5.3 | futures combinators | no | no | yes | no | crates.io sha256 `0d50a92467f8ba5dd6e3ee5d4bd04d73ab2e4e1c44474a0674821dfce14b79bc` | none |
| generic-array | 0.14.7 | block-buffer 0.10.4; crypto-common 0.1.7 | generic-length arrays | yes | no | yes | no | crates.io sha256 `85649ca51fd72272d7821adaf274ad91c288277713d9c18820d8499a7ff69e9a` | none |
| getrandom | 0.2.17 | ring 0.17.14 | OS CSPRNG (ring) | no | no | yes | no | crates.io sha256 `ff2abc00be7fca6ebc474524697ae276ad847ad0a6b3faa4bcb027e9a4614ad0` | none |
| getrandom | 0.3.4 | rand_core 0.9.5 | OS CSPRNG (rand) | yes | no | yes | no | crates.io sha256 `899def5c37c4fd7b2664648c28120ecec138e4d395b459e5ca34f9cce2dd77fd` | none |
| getrandom | 0.4.4 | jobserver 0.1.35; uuid 1.29.3 | OS CSPRNG (uuid/jobserver) | yes | no | yes | no | crates.io sha256 `5f75376cdd048a779756122d303fbc591883b726d51683b0d6f681990d188f3f` | none |
| http | 1.6.0 | axum 0.8.9; axum-core 0.5.6; http-body 1.1.0; http-body-util 0.1.5; hyper 1.13.1; hyper-util 0.1.22; tungstenite 0.26.2 | HTTP types | no | no | yes | no | crates.io sha256 `a07dc2d082802d1782faa5b3c8ac252f3a4fc89f51e76c3f37dc2d1a5b857c05` | none |
| http-body | 1.1.0 | axum 0.8.9; axum-core 0.5.6; http-body-util 0.1.5; hyper 1.13.1; hyper-util 0.1.22 | HTTP body trait | no | no | yes | no | crates.io sha256 `ca2a8f2913ee65f60facd6a5905613afaa448497a0230cc41ce022d93290bc2c` | none |
| http-body-util | 0.1.5 | axum 0.8.9; axum-core 0.5.6; flaresolver 0.1.0 | HTTP body helpers | no | no | yes | no | crates.io sha256 `23169fe34a5fbcdd3f3862e78fb9b6fccd5f02a6dc6f732547005d45631ce71c` | none |
| httparse | 1.10.1 | hyper 1.13.1; tungstenite 0.26.2 | HTTP header parser | yes | no | yes | no | crates.io sha256 `6dbf3de79e51f3d586ab4cb9d5c3e2c14aa28ed23d180cf89b4df0454a69cc87` | none |
| httpdate | 1.0.3 | hyper 1.13.1 | HTTP date | no | no | no | no | crates.io sha256 `df3b46402a9d5adb4c86a0cf463f42e19994e3ee891101b1841f30a545cb49a9` | none |
| hyper | 1.13.1 | axum 0.8.9; hyper-util 0.1.22 | HTTP implementation (IO-generic; no TcpStream in crate src) | no | no | yes | no | crates.io sha256 `0b4103e2402359816f712c8d94e2258d6a1af36030e67bdec27448b22526eb0c` | none |
| hyper-util | 0.1.22 | axum 0.8.9 | hyper runtime utils (`HttpConnector` uses `TcpStream`) | no | no | yes | yes | crates.io sha256 `94af64f0498600fb68aac31ebe9a148489f3f12b989fc22072be2b82368e268a` | none |
| icu_collections | 2.4.0 | icu_normalizer 2.4.0; icu_properties 2.4.0 | ICU collections | no | no | yes | no | crates.io sha256 `fe090a42a0d3140fed8c63263ed1fecc02422cb2f4bfe55cd8de2de1b8e105dd` | none |
| icu_locale_core | 2.4.0 | icu_properties 2.4.0; icu_provider 2.4.0 | ICU locale types | no | no | yes | no | crates.io sha256 `25d29b57c17c6528d0dc4c2141cfa2d08200465acb537a3909c8b9b8a4a984c0` | none |
| icu_normalizer | 2.4.0 | idna_adapter 1.2.2 | Unicode normalization | no | no | yes | no | crates.io sha256 `404a3b8c486f205c87fe7f23ab6894d84a4ad76d6e4671ae1981ba7def87c599` | none |
| icu_normalizer_data | 2.4.0 | icu_normalizer 2.4.0 | ICU normalizer data (build.rs; https in comments only) | yes | no | no | no | crates.io sha256 `20f0088bfb7441f7a37fa0c9e20cb1e9cba1cac6b9ce8cd2a6dc44294f8e8cbc` | none |
| icu_properties | 2.4.0 | icu_normalizer 2.4.0; idna_adapter 1.2.2 | Unicode properties | no | no | no | no | crates.io sha256 `2ea83d991c56158f7cf898bf86436c1dfe7c07ee82fe88951f2695c9f37a379f` | none |
| icu_properties_data | 2.4.0 | icu_properties 2.4.0 | ICU properties data (build.rs; https in comments only) | yes | no | no | no | crates.io sha256 `b98f29af82d02b163fe50161388350e743bb3107cc8e8c2f7314cb505faddfcf` | none |
| icu_provider | 2.4.0 | icu_normalizer 2.4.0; icu_properties 2.4.0 | ICU data provider | no | no | yes | no | crates.io sha256 `413099315636c588ee8f011190b329b971a09a8fae9d157e01dcae8379468514` | none |
| idna | 1.1.0 | url 2.5.9 | IDNA / domain names | no | no | yes | no | crates.io sha256 `3b0875f23caa03898994f6ddc501886a45c7d3d62d04d2d90788d47be1b1e4de` | none |
| idna_adapter | 1.2.2 | idna 1.1.0 | idna ICU adapter | no | no | no | no | crates.io sha256 `cb68373c0d6620ef8105e855e7745e18b0d00d3bdb07fb532e434244cdb9a714` | none |
| itoa | 1.0.19 | axum 0.8.9; http 1.6.0; hyper 1.13.1; serde_json 1.0.157; serde_path_to_error 0.1.20 | integer to string | no | no | yes | no | crates.io sha256 `3bd1574e617a9a6c1f8f8181bd7e841e1f20e4277607ef28945765188d6284d4` | none |
| jobserver | 0.1.35 | cc 1.14.0 | GNU make jobserver | no | no | yes | no | crates.io sha256 `1c00acbd29eabad4a2392fa0e921c874934dbbf4194312ad20f04a0ed67a3cb3` | none |
| js-sys | 0.3.107 | uuid 1.29.3 | JS bindings (wasm) | no | no | yes | no | crates.io sha256 `8dc09d2154098bbf4ef54eab6b117a3c24cbbffe94046b16ee6d6d4510584d3a` | none |
| lazy_static | 1.5.1 | prometheus 0.13.4; sharded-slab 0.1.7 | lazy statics | no | no | yes | no | crates.io sha256 `20870f649af7073d53e38067b2a84312175d56ea15217e1b15bc83506ec50afb` | none |
| libc | 0.2.191 | cc 1.14.0; cpufeatures 0.2.17; errno 0.3.15; flaresolver-browser 0.1.0; getrandom 0.2.17; getrandom 0.3.4; getrandom 0.4.4; jobserver 0.1.35; mio 1.2.6; parking_lot_core 0.9.12; ring 0.17.14; signal-hook-registry 1.4.9; socket2 0.6.7; tokio 1.54.2 | libc bindings | yes | no | yes | no | crates.io sha256 `65cd87c9a6d60536580b316ad985726104730a5151c99845f2490428ef91240a` | none |
| litemap | 0.8.3 | icu_locale_core 2.4.0 | lite map | no | no | yes | no | crates.io sha256 `47d9d19d1d6efa0109d2f65ff4c85cddd50bd572e5a00127ab10987290bcefae` | none |
| lock_api | 0.4.14 | parking_lot 0.12.5 | lock traits | no | no | yes | no | crates.io sha256 `224399e74b87b5f3557511d98dff8b14089b3dadafcab6bb93eab67d3aace965` | none |
| log | 0.4.35 | tokio-tungstenite 0.26.2; tracing-log 0.2.0; tungstenite 0.26.2 | logging facade | no | no | yes | no | crates.io sha256 `5d15f86d12da44cd8d4ec3c73984537eb7f4cadcb9776a575a0a8a05ca11005c` | none |
| matchers | 0.2.0 | tracing-subscriber 0.3.23 | glob matchers | no | no | yes | no | crates.io sha256 `d1525a2a28c7f4fa0fc98bb91ae755d1e2d1505079e05539e35bc876b5d65ae9` | none |
| matchit | 0.8.4 | axum 0.8.9 | URL router | no | no | yes | no | crates.io sha256 `47e1ffaa40ddd1f3ed91f717a33c8c0ee23fff369e3aa8772b9605cc1d22f4c3` | none |
| memchr | 2.8.4 | aho-corasick 1.1.5; axum 0.8.9; prometheus 0.13.4; regex-automata 0.4.19; serde_json 1.0.157 | fast memchr | no | no | yes | no | crates.io sha256 `4566d79b1fa17cb1520b5ec00f8d8865b2121b8e2e27a6ebbac504f45d86eb36` | none |
| mime | 0.3.18 | axum 0.8.9; axum-core 0.5.6 | MIME types | no | no | yes | no | crates.io sha256 `d5848f5a9e8117cf94f2f90faac24a87ff81600ff8628c1e3deaab572e76bfa1` | none |
| mio | 1.2.6 | tokio 1.54.2 | OS event queue / sockets | no | no | yes | yes | crates.io sha256 `2cdc282e00476816b4c0672d24e3cbf09caf9fef4916d8910fd9ffcefaebdc0b` | none |
| nu-ansi-term | 0.50.3 | tracing-subscriber 0.3.23 | ANSI colors | no | no | yes | no | crates.io sha256 `7957b9740744892f114936ab4a57b3f487491bbeafaf8083688b16841a4240e5` | none |
| once_cell | 1.21.4 | rustls 0.23.49; tracing-log 0.2.0; tracing-subscriber 0.3.23 | lazy init | no | no | yes | no | crates.io sha256 `9f7c3e4beb33f85d45ae3e3a1792185706c8e16d043238c593331cc7cd313b50` | none |
| parking_lot | 0.12.5 | prometheus 0.13.4 | mutex/rwlock | no | no | yes | no | crates.io sha256 `93857453250e3077bd71ff98b6a65ea6621a19bb0f559a85248955ac12c45a1a` | none |
| parking_lot_core | 0.9.12 | parking_lot 0.12.5 | parking_lot internals | yes | no | yes | no | crates.io sha256 `2621685985a2ebf1c516881c026032ac7deafcda1a2c9b7850dc81e3dfcb64c1` | none |
| percent-encoding | 2.3.2 | axum 0.8.9; form_urlencoded 1.2.3; url 2.5.9 | percent-encoding | no | no | yes | no | crates.io sha256 `9b4f627cb1b25917193a259e49bdad08f671f8d9708acfd5fe0a8c1455d87220` | none |
| pin-project-lite | 0.2.19 | axum 0.8.9; axum-core 0.5.6; futures-util 0.3.34; http-body-util 0.1.5; hyper 1.13.1; hyper-util 0.1.22; tokio 1.54.2; tower 0.5.3; tracing 0.1.44 | pin projections | no | no | yes | no | crates.io sha256 `f120c8d5021b34abd2f2ffd7ee96687cbcd6c54a3e68d86b6169f4a5cd480ffe` | none |
| pkg-config | 0.3.34 | aws-lc-sys 0.48.0 | pkg-config probe | no | no | no | no | crates.io sha256 `f6b464fbc74e149a392436b17d523f769e057cb6877f6a5c4618bc6f11800548` | none |
| potential_utf | 0.1.6 | icu_collections 2.4.0 | potential UTF-8/16 types | no | no | yes | no | crates.io sha256 `d83eb9bc6d8e5cf568e7a1101d60ee05e81ed50ea106026f3d18deeb046d7661` | none |
| ppv-lite86 | 0.2.21 | rand_chacha 0.9.0 | ChaCha SIMD | no | no | yes | no | crates.io sha256 `85eae3c4ed2f50dcfe72643da4befc30deadb458a9b590d720cde2f2b1e97da9` | none |
| proc-macro2 | 1.0.107 | displaydoc 0.2.7; quote 1.0.47; serde_derive 1.0.230; syn 2.0.119; syn 3.0.10; synstructure 0.14.0; thiserror-impl 1.0.69; thiserror-impl 2.0.21; tokio-macros 2.7.2; tracing-attributes 0.1.32; wasm-bindgen-macro-support 0.2.130; yoke-derive 0.8.4; zerocopy-derive 0.8.66; zerofrom-derive 0.1.8; zerovec-derive 0.11.7 | proc-macro tokens | yes | no | yes | no | crates.io sha256 `985e7ec9bb745e6ce6535b544d84d6cd6f7ad8bd711c398938ae983b91a766d9` | none |
| prometheus | 0.13.4 | flaresolver 0.1.0 | Prometheus metrics (optional push.rs uses reqwest; default is local) | yes | no | yes | no | crates.io sha256 `3d33c28a30771f7f96db69893f78b857f7450d7e0237e9c8fc6427a81bae7ed1` | none |
| quote | 1.0.47 | displaydoc 0.2.7; serde_derive 1.0.230; syn 2.0.119; syn 3.0.10; synstructure 0.14.0; thiserror-impl 1.0.69; thiserror-impl 2.0.21; tokio-macros 2.7.2; tracing-attributes 0.1.32; wasm-bindgen-macro 0.2.130; wasm-bindgen-macro-support 0.2.130; yoke-derive 0.8.4; zerocopy-derive 0.8.66; zerofrom-derive 0.1.8; zerovec-derive 0.11.7 | proc-macro quoting | yes | no | no | no | crates.io sha256 `1fbf4db142a473a8d80c26bbf18454ed458bf8d26c8219c331daecfdbd079001` | none |
| r-efi | 5.3.0 | getrandom 0.3.4 | UEFI types (getrandom) | no | no | yes | no | crates.io sha256 `69cdb34c158ceb288df11e18b4bd39de994f6657d83847bdffdbd7f346754b0f` | none |
| r-efi | 7.2.0 | getrandom 0.4.4 | UEFI types (getrandom) | no | no | yes | no | crates.io sha256 `985ede7b27e96936c369ba18787c9178af0ef38d130792fc88e936242a7071c4` | none |
| rand | 0.9.5 | tungstenite 0.26.2 | RNGs | no | no | yes | no | crates.io sha256 `b9ef1d0d795eb7d84685bca4f72f3649f064e6641543d3a8c415898726a57b41` | none |
| rand_chacha | 0.9.0 | rand 0.9.5 | ChaCha RNG | no | no | no | no | crates.io sha256 `d3022b5f1df60f26e1ffddd6c66e8aa15de382ae63b3a0c1bfc0e4d3e3f325cb` | none |
| rand_core | 0.9.5 | rand 0.9.5; rand_chacha 0.9.0 | RNG traits | no | no | no | no | crates.io sha256 `76afc826de14238e6e8c374ddcc1fa19e374fd8dd986b0d2af0d02377261d83c` | none |
| redox_syscall | 0.5.18 | parking_lot_core 0.9.12 | Redox syscalls | no | no | yes | no | crates.io sha256 `ed2bf2547551a7053d6fdfafda3f938979645c44812fbfcda098faae3f1a362d` | none |
| regex-automata | 0.4.19 | matchers 0.2.0; tracing-subscriber 0.3.23 | regex engines | no | no | yes | no | crates.io sha256 `41d60ef07df457506a0a1a2073112eb4aae5733dbd2813c3da77d1b0fd441158` | none |
| regex-syntax | 0.8.12 | regex-automata 0.4.19 | regex parser | no | no | no | no | crates.io sha256 `d902046e6a28a1e4c3cab97258a0ce11e994903f01c2d97a9447a0b3df85f4f6` | none |
| ring | 0.17.14 | rustls-webpki 0.103.17 | crypto (also pulled by rustls-webpki) | yes | no | yes | no | crates.io sha256 `a4689e6c2294d81e88dc6261c768b63bc4fcdb852be6d1352498b114f61383b7` | none |
| rustls | 0.23.49 | flaresolver 0.1.0; tokio-rustls 0.26.6; tokio-tungstenite 0.26.2; tungstenite 0.26.2 | TLS (aws_lc_rs) | yes | no | yes | no | crates.io sha256 `4f50569e424c72a5b49c9f321ca3ecde65f8eb362d4e4c97d651575eb6bec11f` | none |
| rustls-pki-types | 1.16.0 | rustls 0.23.49; rustls-webpki 0.103.17; tokio-tungstenite 0.26.2; tungstenite 0.26.2; webpki-roots 1.0.12 | PKI types | no | no | yes | no | crates.io sha256 `102f35f7de7b06d8c61f1cff6592f5253e0dea431c74867aad5dfd70f44663fb` | none |
| rustls-webpki | 0.103.17 | rustls 0.23.49 | certificate verify | no | no | no | no | crates.io sha256 `e3a0760a887c14823fca5a1c970b01d47c328c696c0c64829d1df50e8f853fd5` | none |
| rustversion | 1.0.23 | wasm-bindgen 0.2.130 | rustc version cfg | yes (`build/build.rs`) | yes | yes | no | crates.io sha256 `cf54715a573b99ac80df0bc206da022bcd442c974952c7b9720069370852e21f` | none |
| scopeguard | 1.2.0 | lock_api 0.4.14 | scope guards | no | no | yes | no | crates.io sha256 `94143f37725109f92c262ed2cf5e59bce7498c01bcc1502d7b9afe439a4e9f49` | none |
| serde | 1.0.230 | flaresolver 0.1.0; flaresolver-browser 0.1.0; flaresolver-protocol 0.1.0; serde_json 1.0.157; serde_path_to_error 0.1.20; url 2.5.9 | serialization | yes | no | yes | no | crates.io sha256 `8437a8b4601ee770ce0c773480d21c760ee62f8fd64acfa662c4ab70a984f7a9` | none |
| serde_core | 1.0.230 | axum 0.8.9; serde 1.0.230; serde_json 1.0.157; serde_path_to_error 0.1.20 | serde core traits | yes | no | yes | no | crates.io sha256 `10d1b8f4d9b0d838d1d99669695e4f1624eee663c864b8082bf19e9ee97d9d28` | none |
| serde_derive | 1.0.230 | serde 1.0.230; serde_core 1.0.230 | serde derive | no | yes | no | no | crates.io sha256 `b0ae7ca74a3d1f19b1f0505dd53c9be96d8f4b54175516764124da7422cfb85e` | none |
| serde_json | 1.0.157 | axum 0.8.9; flaresolver 0.1.0; flaresolver-browser 0.1.0; flaresolver-protocol 0.1.0 | JSON | yes | no | yes | no | crates.io sha256 `debc07d7854b58dfc9e9b75c1ed833dbc8fa7e5a1458fc0c7e33d217567eb9cc` | none |
| serde_path_to_error | 0.1.20 | axum 0.8.9 | serde path errors | no | no | no | no | crates.io sha256 `10a9ff822e371bb5403e391ecd83e182e0e77ba7f6fe0160b795797109d1b457` | none |
| sha1 | 0.10.7 | tungstenite 0.26.2 | SHA-1 (WebSocket) | no | no | yes | no | crates.io sha256 `a978451301f4db1d02937a4ab3ccce137717b81826e79b7d49ffe3244a13c3b8` | none |
| sharded-slab | 0.1.7 | tracing-subscriber 0.3.23 | sharded slab | no | no | yes | no | crates.io sha256 `f40ca3c46823713e0d4209592e8d6e826aa57e928f09752619fc696c499637f6` | none |
| shlex | 2.0.1 | cc 1.14.0 | shell-like split | no | no | yes | no | crates.io sha256 `f8fadd59c855ef2080decdef8ff161eb6661b86933c9d82e5ba29dc602a55aba` | none |
| signal-hook-registry | 1.4.9 | tokio 1.54.2 | signal hooks | no | no | yes | no | crates.io sha256 `e8688983a5d291cd2220e0f2823aa7b29a2c221ae7066b5815408ea3a3808a34` | none |
| slab | 0.4.12 | futures-util 0.3.34 | slab allocator | no | no | yes | no | crates.io sha256 `0c790de23124f9ab44544d7ac05d60440adc586479ce501c1d6d7da3cd8c9cf5` | none |
| smallvec | 1.16.6 | hyper 1.13.1; icu_normalizer 2.4.0; idna 1.1.0; parking_lot_core 0.9.12; tracing-subscriber 0.3.23 | small vectors | no | no | yes | no | crates.io sha256 `3244542535d5de959d90ec55d1b5ff0fd2bb7b1310223907d5f11932847f7b59` | none |
| socket2 | 0.6.7 | tokio 1.54.2 | sockets | no | no | yes | yes | crates.io sha256 `6c82ecb6d3ec0fdcb95f7888314ae961077031c05fb6977ed0f27dab5433f17b` | none |
| stable_deref_trait | 1.2.1 | yoke 0.8.4 | stable deref | no | no | yes | no | crates.io sha256 `6ce2be8dc25455e1f91df71bfa12ad37d7af1092ae736f3a6cd0e37bc7810596` | none |
| subtle | 2.6.1 | rustls 0.23.49 | constant-time ops | no | no | yes | no | crates.io sha256 `13c2bddecc57b384dee18652358fb23172facb8a2c51ccc10d74c157bdea3292` | none |
| syn | 2.0.119 | thiserror-impl 1.0.69; zerocopy-derive 0.8.66 | parse Rust | no | no | yes | no | crates.io sha256 `872831b642d1a07999a962a351ed35b955ea2cfc8f3862091e2a240a84f17297` | none |
| syn | 3.0.10 | displaydoc 0.2.7; serde_derive 1.0.230; synstructure 0.14.0; thiserror-impl 2.0.21; tokio-macros 2.7.2; tracing-attributes 0.1.32; wasm-bindgen-macro-support 0.2.130; yoke-derive 0.8.4; zerofrom-derive 0.1.8; zerovec-derive 0.11.7 | parse Rust | no | no | yes | no | crates.io sha256 `4ae9ccbea3a7b0b09443036490c8f34a8b1b760fd345e5c0dae0aac718faea79` | none |
| sync_wrapper | 1.0.3 | axum 0.8.9; axum-core 0.5.6; tower 0.5.3 | Sync wrapper | no | no | yes | no | crates.io sha256 `38e2e59f9899319b8392d162b49e5c1aa92bea310f46378de43eba6e47f5aebb` | none |
| synstructure | 0.14.0 | yoke-derive 0.8.4; zerofrom-derive 0.1.8 | syn structure helper | no | no | yes | no | crates.io sha256 `901704edd0dfe137f1987838ee4f259e4e063c31371bdb423f7ae38ec6f77f02` | none |
| thiserror | 1.0.69 | prometheus 0.13.4 | error derive | yes | no | no | no | crates.io sha256 `b6aaf5339b578ea85b50e080feb250a3e8ae8cfcdff9a461c9ec2904bc923f52` | none |
| thiserror | 2.0.21 | tungstenite 0.26.2 | error derive | yes | no | no | no | crates.io sha256 `09e52cb86a36cede5cb101bf8908837b3e4c6e5e59fe7fd85c23fb56200d189e` | none |
| thiserror-impl | 1.0.69 | thiserror 1.0.69 | thiserror impl | no | yes | yes | no | crates.io sha256 `4fee6c4efc90059e10f81e6d42c60a18f76588c3d74cb83a0b242a2b6c7504c1` | none |
| thiserror-impl | 2.0.21 | thiserror 2.0.21 | thiserror impl | no | yes | yes | no | crates.io sha256 `fe5197923287db20a58125f0bc85c062f7f2c892de97b18c356f9efb14b28524` | none |
| thread_local | 1.1.10 | tracing-subscriber 0.3.23 | thread-local storage | no | no | yes | no | crates.io sha256 `1ad99c4c6d32803332c548b1af0540b357b3f5fc0be8f6c6bfe8b2e6ae784070` | none |
| tinystr | 0.8.5 | icu_locale_core 2.4.0 | tiny strings | no | no | yes | no | crates.io sha256 `abc840c238154d58f9e86b2792261edfde565a17696e1cda1a449de27979801a` | none |
| tokio | 1.54.2 | axum 0.8.9; flaresolver 0.1.0; flaresolver-browser 0.1.0; hyper 1.13.1; hyper-util 0.1.22; tokio-rustls 0.26.6; tokio-tungstenite 0.26.2; tower 0.5.3 | async runtime | no | no | yes | yes | crates.io sha256 `f7702d3d4e86c25d85d951165f46c3ca888d603a63ed730268bec62f60d67312` | none |
| tokio-macros | 2.7.2 | tokio 1.54.2 | tokio macros | no | yes | no | no | crates.io sha256 `78773a2a397f451582ce068015985c33193cf6dea8b74d2a639fe457b2f07b0e` | none |
| tokio-rustls | 0.26.6 | tokio-tungstenite 0.26.2 | rustls over tokio IO | no | no | no | no | crates.io sha256 `c9cc2678c2cdd569ef8215e2afd7954ada2ae20b4fdd2c5fe6139a3b02d105db` | none |
| tokio-tungstenite | 0.26.2 | flaresolver-browser 0.1.0 | CDP WebSocket | no | no | no | yes | crates.io sha256 `7a9daff607c6d2bf6c16fd681ccb7eecc83e4e2cdc1ca067ffaadfca5de7f084` | none |
| tower | 0.5.3 | axum 0.8.9; flaresolver 0.1.0 | service tower | no | no | no | no | crates.io sha256 `ebe5ef63511595f1344e2d5cfa636d973292adc0eec1f0ad45fae9f0851ab1d4` | none |
| tower-layer | 0.3.3 | axum 0.8.9; axum-core 0.5.6; tower 0.5.3 | tower Layer | no | no | no | no | crates.io sha256 `121c2a6cda46980bb0fcd1647ffaf6cd3fc79a013de288782836f6df9c48780e` | none |
| tower-service | 0.3.3 | axum 0.8.9; axum-core 0.5.6; hyper-util 0.1.22; tower 0.5.3 | tower Service | no | no | no | no | crates.io sha256 `8df9b6e13f2d32c91b9bd719c00d1958837bc7dec474d94952798cc8e69eeec3` | none |
| tracing | 0.1.44 | flaresolver 0.1.0; tracing-subscriber 0.3.23 | logs | no | no | yes | no | crates.io sha256 `63e71662fa4b2a2c3a26f570f037eb95bb1f85397f3cd8076caed2f026a6d100` | none |
| tracing-attributes | 0.1.32 | tracing 0.1.44 | tracing macros | no | yes | yes | no | crates.io sha256 `a1bf18edb3c3149ac77584ae2b04ad490ff938f9acf35a61296cf105509fef64` | none |
| tracing-core | 0.1.37 | tracing 0.1.44; tracing-log 0.2.0; tracing-subscriber 0.3.23 | tracing core | no | no | yes | no | crates.io sha256 `35ce68ad442924d0ecb5b35745e9f6c4acff2825ebb76cfccafacef9eed5315f` | none |
| tracing-log | 0.2.0 | tracing-subscriber 0.3.23 | log/tracing bridge | no | no | yes | no | crates.io sha256 `ee855f1f400bd0e5c02d150ae5de3840039a3f54b025156404e34c23c03f47c3` | none |
| tracing-subscriber | 0.3.23 | flaresolver 0.1.0 | log subscriber | no | no | yes | no | crates.io sha256 `cb7f578e5945fb242538965c2d0b04418d38ec25c79d160cd279bf0731c8d319` | none |
| tungstenite | 0.26.2 | tokio-tungstenite 0.26.2 | WebSocket protocol | no | no | yes | yes | crates.io sha256 `4793cb5e56680ecbb1d843515b23b6de9a75eb04b66643e256a396d43be33c13` | none |
| typenum | 1.20.1 | crypto-common 0.1.7; generic-array 0.14.7 | type-level numbers | no | no | no | no | crates.io sha256 `b6f5e870be6c3b371b77fe0ee0bafb859fa4964b4404c27de1d380043c4dda20` | none |
| unicode-ident | 1.0.27 | proc-macro2 1.0.107; syn 2.0.119; syn 3.0.10; wasm-bindgen-shared 0.2.130 | Unicode identifiers | no | no | yes | no | crates.io sha256 `a2c754d6c33795a1c324727428e5a7dedb5b06195f9890bdbcba760d3e246563` | none |
| untrusted | 0.9.0 | ring 0.17.14; rustls-webpki 0.103.17 | untrusted input | no | no | no | no | crates.io sha256 `8ecb6da28b8a351d773b68d5825ac39017e680750f980f3a1a85cd8dd28a47c1` | none |
| url | 2.5.9 | flaresolver-browser 0.1.0 | URL parser | no | no | yes | no | crates.io sha256 `f00cd2407bb42c0ef17be88d4cf020f5cceffd121665bac9b8b9493a369b3b1a` | none |
| utf-8 | 0.7.6 | tungstenite 0.26.2 | incremental UTF-8 | no | no | yes | no | crates.io sha256 `09cc8ee72d2a9becf2f2febe0205bbed8fc6615b7cb429ad062dc7b7ddd036a9` | none |
| utf8_iter | 1.1.0 | icu_collections 2.4.0; idna 1.1.0 | UTF-8 iteration | no | no | yes | no | crates.io sha256 `af3bd9d3e571c26fcce9d033b87ea5ab061b8d2ffe9b7a5675d810d68f03edf0` | none |
| utf_types | 1.0.0 | utf8_iter 1.1.0 | UTF types | no | no | yes | no | crates.io sha256 `3a3b425286980a367278453f3b6d28cdcb134b574e5a35824a6ff5eebad50bb6` | none |
| uuid | 1.29.3 | flaresolver 0.1.0; flaresolver-browser 0.1.0 | UUIDs | no | no | yes | no | crates.io sha256 `3c14b15dffa2f4bd712103e857140aa04a4f2ff6e955c77d7eb8e53ee02a3b64` | none |
| valuable | 0.1.1 | tracing-core 0.1.37 | valuable trait | yes | no | yes | no | crates.io sha256 `ba73ea9cf16a25df0c8caa16c51acb937d5712a8429db78a3ee29d5dcacd3a65` | none |
| version_check | 0.9.5 | generic-array 0.14.7 | rustc version check | no | no | no | no | crates.io sha256 `0b928f33d975fc6ad9f86c8f283853ad26bdd5b10b7f1542aa2fa15e2289105a` | none |
| wasi | 0.11.1+wasi-snapshot-preview1 | getrandom 0.2.17; mio 1.2.6 | WASI preview1 | no | no | yes | no | crates.io sha256 `ccf3ec651a847eb01de73ccad15eb7d99f80485de043efb2f370cd654f4ea44b` | none |
| wasip2 | 1.0.4+wasi-0.2.12 | getrandom 0.3.4 | WASI 0.2 | no | no | yes | no | crates.io sha256 `b67efb37e106e55ce722a510d6b5f9c17f083e5fc79afc2badeb12cc313d9487` | none |
| wasm-bindgen | 0.2.130 | js-sys 0.3.107; uuid 1.29.3 | wasm-bindgen | yes | no | yes | no | crates.io sha256 `a0181c14ddd6c7b8b0b0132a5f1ea2f32be0d893cd3ea97b6e3b28886b8a3d1c` | none |
| wasm-bindgen-macro | 0.2.130 | wasm-bindgen 0.2.130 | wasm-bindgen macros | no | yes | no | no | crates.io sha256 `6e931a02a39abdbf66966fc35902b5ed58344750a70885bed4ebb3d8eaf28ed9` | none |
| wasm-bindgen-macro-support | 0.2.130 | wasm-bindgen-macro 0.2.130 | wasm-bindgen macro support | no | no | yes | no | crates.io sha256 `2ca4b54280e455bd831e33a6b8e734baf432fe63fbc35c42ac14ce67a043a53a` | none |
| wasm-bindgen-shared | 0.2.130 | wasm-bindgen 0.2.130; wasm-bindgen-macro-support 0.2.130 | wasm-bindgen shared | yes | no | no | no | crates.io sha256 `3b1f9c3798725016c6ee5f2f57869ec0831e8bbc0ab0310a86e787e97f41389e` | none |
| webpki-roots | 0.26.11 | tokio-tungstenite 0.26.2 | Mozilla CA roots ([CDLA Permissive 2.0](https://cdla.dev/permissive-2-0/) (accessed: 2026-12-12)) | no | no | no | no | crates.io sha256 `521bc38abb08001b01866da9f51eb7c5d647a19260e00054a8c7fd5f9e57f7a9` | none |
| webpki-roots | 1.0.12 | webpki-roots 0.26.11 | Mozilla CA roots ([CDLA Permissive 2.0](https://cdla.dev/permissive-2-0/) (accessed: 2026-12-12)) | no | no | no | no | crates.io sha256 `7265c9301c16a8711c992c2d8da90ee77ef54b1ed51482d6dfeb00dc756b1297` | none |
| windows-link | 0.2.1 | parking_lot_core 0.9.12; windows-sys 0.61.2 | Windows linker | no | no | no | no | crates.io sha256 `f0805222e57f7521d6a62e36fa9163bc891acd422f971defe97d64e70d0a4fe5` | none |
| windows-sys | 0.52.0 | ring 0.17.14 | Windows sys | no | no | yes | no | crates.io sha256 `282be5f36a8ce781fad8c8ae18fa3f9beff57ec1b52cb3de0789201425d9a33d` | none |
| windows-sys | 0.61.2 | errno 0.3.15; mio 1.2.6; nu-ansi-term 0.50.3; socket2 0.6.7; tokio 1.54.2 | Windows sys | no | no | yes | no | crates.io sha256 `ae137229bcbd6cdf0f7b80a31df61766145077ddf49416a728b02cb3921ff3fc` | none |
| windows-targets | 0.52.6 | windows-sys 0.52.0 | Windows targets | no | no | no | no | crates.io sha256 `9b724f72796e036ab90c1021d4780d4d3d648aca59e491e6b98e725b84e99973` | none |
| windows_aarch64_gnullvm | 0.52.6 | windows-targets 0.52.6 | Windows aarch64 gnu LLVM | yes | no | no | no | crates.io sha256 `32a4622180e7a0ec044bb555404c800bc9fd9ec262ec147edd5989ccd0c02cd3` | none |
| windows_aarch64_msvc | 0.52.6 | windows-targets 0.52.6 | Windows aarch64 MSVC | yes | no | no | no | crates.io sha256 `09ec2a7bb152e2252b53fa7803150007879548bc709c039df7627cabbd05d469` | none |
| windows_i686_gnu | 0.52.6 | windows-targets 0.52.6 | Windows i686 gnu | yes | no | no | no | crates.io sha256 `8e9b5ad5ab802e97eb8e295ac6720e509ee4c243f69d781394014ebfe8bbfa0b` | none |
| windows_i686_gnullvm | 0.52.6 | windows-targets 0.52.6 | Windows i686 gnu LLVM | yes | no | no | no | crates.io sha256 `0eee52d38c090b3caa76c563b86c3a4bd71ef1a819287c19d586d7334ae8ed66` | none |
| windows_i686_msvc | 0.52.6 | windows-targets 0.52.6 | Windows i686 MSVC | yes | no | no | no | crates.io sha256 `240948bc05c5e7c6dabba28bf89d89ffce3e303022809e73deaefe4f6ec56c66` | none |
| windows_x86_64_gnu | 0.52.6 | windows-targets 0.52.6 | Windows x86_64 gnu | yes | no | no | no | crates.io sha256 `147a5c80aabfbf0c7d901cb5895d1de30ef2907eb21fbbab29ca94c5b08b1a78` | none |
| windows_x86_64_gnullvm | 0.52.6 | windows-targets 0.52.6 | Windows x86_64 gnu LLVM | yes | no | no | no | crates.io sha256 `24d5b23dc417412679681396f2b49f3de8c1473deb516bd34410872eff51ed0d` | none |
| windows_x86_64_msvc | 0.52.6 | windows-targets 0.52.6 | Windows x86_64 MSVC | yes | no | no | no | crates.io sha256 `589f6da84c646204747d1270a2a5661ea66ed1cced2631d546fdfb155959f9ec` | none |
| wit-bindgen | 0.57.1 | wasip2 1.0.4+wasi-0.2.12 | WIT bindgen | yes | no | yes | no | crates.io sha256 `1ebf944e87a7c253233ad6766e082e3cd714b5d03812acc24c318f549614536e` | none |
| writeable | 0.6.4 | icu_locale_core 2.4.0; icu_provider 2.4.0 | writeable trait | no | no | yes | no | crates.io sha256 `3ad82d2a33cdc9674dc7465672f271e096168fcdbe0f799d9e6db8c5892679dc` | none |
| yoke | 0.8.4 | icu_collections 2.4.0; icu_provider 2.4.0; zerotrie 0.2.5; zerovec 0.11.9 | zero-copy yoke | no | no | yes | no | crates.io sha256 `417ef3fcf6c300b7dbd25c85531a746931c02ad536f3cf4786ed1e88223340b3` | none |
| yoke-derive | 0.8.4 | yoke 0.8.4 | yoke derive | no | yes | yes | no | crates.io sha256 `ec8ebde2db3681e8c9980cc27822030e68752690ddfa9473e739aeb4dbde6d71` | none |
| zerocopy | 0.8.66 | ppv-lite86 0.2.21 | zerocopy | yes | no | yes | no | crates.io sha256 `cba8a86aee14fc8cc6c208af60854b3d4ab7185a9a369a12c648faa2716ff42a` | none |
| zerocopy-derive | 0.8.66 | zerocopy 0.8.66 | zerocopy derive | no | yes | yes | no | crates.io sha256 `f89bca3b96ceb3cfcb4572790402f977442270d252b9a8504ebc258760c55f94` | none |
| zerofrom | 0.1.8 | icu_collections 2.4.0; icu_provider 2.4.0; yoke 0.8.4; zerotrie 0.2.5; zerovec 0.11.9 | From impls | no | no | no | no | crates.io sha256 `0ec05a11813ea801ff6d75110ad09cd0824ddba17dfe17128ea0d5f68e6c5272` | none |
| zerofrom-derive | 0.1.8 | zerofrom 0.1.8 | zerofrom derive | no | yes | no | no | crates.io sha256 `f75b4683f6c7f45248d4d64056a24298c6281e0993356d7d1b4a1a962ef10d4a` | none |
| zeroize | 1.9.2 | aws-lc-rs 1.20.0; rustls 0.23.49; rustls-pki-types 1.16.0 | zeroize secrets | no | no | yes | no | crates.io sha256 `85ccff8a4805aba1eaa4cd4afcd49f7557dd2cf5fd79ffc37f8959466effc5aa` | none |
| zerotrie | 0.2.5 | icu_properties 2.4.0; icu_provider 2.4.0 | zero-copy trie | no | no | yes | no | crates.io sha256 `4ea269c3bd32f0a32c321907a2ae912ba6f4649bb0fc764a15627e99a7095a3f` | none |
| zerovec | 0.11.9 | icu_collections 2.4.0; icu_locale_core 2.4.0; icu_normalizer 2.4.0; icu_properties 2.4.0; icu_provider 2.4.0; potential_utf 0.1.6; tinystr 0.8.5 | zero-copy vectors | no | no | yes | no | crates.io sha256 `f58a2799cfe9a1670c7ea8edbd52ef8edb93cb37a7f83bf31ba9e35d9dae6a40` | none |
| zerovec-derive | 0.11.7 | zerovec 0.11.9 | zerovec derive | no | yes | yes | no | crates.io sha256 `c3743ddbf47738d929cd1ae2e199d40d0162979dfe31aef8ae646d2bf00bf97a` | none |
| zmij | 1.0.23 | serde_json 1.0.157 | JSON parser helper (serde_json) | yes | no | yes | no | crates.io sha256 `29666d0abbfad1e3dc4dcf6144730dd3a3ab225bbbdac83319345b1b44ccfc1b` | none |
