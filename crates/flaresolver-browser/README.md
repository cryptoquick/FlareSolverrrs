# flaresolver-browser

Chromium DevTools Protocol (CDP) client and Cloudflare challenge loop for
[`flaresolver`](https://github.com/cryptoquick/FlareSolverrrs), a Rust rewrite
of FlareSolverr.

The crate launches Chromium (found through `CHROME_PATH`, then `chromium`,
`chromium-browser`, or `google-chrome` on `PATH`), drives pages over CDP,
detects and waits out challenge pages, and manages browser sessions. Chromium's
own sandbox stays enabled by default.

The HTTP JSON `version` of the `flaresolver` contract is `3.5.2`. This
crate's Cargo version is `0.1.0`.

## License

Unlicense (public domain). See `UNLICENSE`.
