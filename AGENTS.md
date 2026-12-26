# AGENTS.md

## Repo Summary

This repository is a Rust workspace with two browser-facing frontends:

- `wapuku-model`: data/model logic built around Polars.
- `wapuku-resources`: resource loading.
- `wapuku-common-web`: shared WebAssembly/web-worker glue.
- `wapuku-ui`: older WebGPU/winit frontend.
- `wapuku-egui`: egui/eframe frontend.

Each frontend also has its own `www/` folder with an npm/webpack toolchain.

## Polars in the browser

The deployed viewer is `wapuku-egui`. The workspace uses Polars 0.53, Rayon 1.12 and wasm-bindgen 0.2.114 with the matching CLI in `vendor/wbg114`. Keep the patches in the root Cargo manifest. The viewer builds without the neighboring fork checkouts. The older `wapuku-ui` client is outside the Cargo workspace and uses the separate `legacy-ui` worker protocol.

The historical Polars fork called Wapuku's exported `get_pool` through an extern declaration in `polars-core`. Searching only the application misses that call. In Polars 0.53 the browser Wasm implementation of `polars_core::POOL` uses Rayon's global registry for thread counts, scopes and parallel iterators. Verify this integration when upgrading Polars.

- `wapuku-egui/www/index.js` chooses the threaded build on cross-origin isolated pages with shared memory. The HTTPS server in `www/serve.mjs` sends COOP `same-origin` and COEP `require-corp`. Non-isolated pages, including ordinary GitHub Pages deployments, use the inline build.
- `wapuku-common-web/www/wasm-worker-base.js` passes the compiled module and shared memory to a coordinator and up to four Rayon workers. The coordinator calls `init_pool` in `wapuku-common-web/src/pool.rs` before the first Polars call. Building the registry waits for worker startup and must happen off the browser main thread.
- Each worker receives one Rayon thread builder through a channel and runs it. The coordinator verifies readiness with a broadcast, then processes owned requests in order. The UI polls for results. Keep data frames on the coordinator and UI state on the main thread.
- On startup failure the launcher terminates the partial pool and loads a separate inline Wasm instance.

## Build and verification

Use nightly Rust with `rust-src` and `wasm32-unknown-unknown`, clang, and a recent Node.js with ES module support. Run from the workspace root.

```sh
cargo test --locked -p wapuku-model --features parquet
cd wapuku-egui
(cd www && npm ci)
./build.sh --test
./build.sh
```

The test build in `target/smoke` runs the worker protocol under Node, checks Polars thread counts, opens CSV and Parquet data and inspects egui summary and table text. The production webpack build goes to `www/dist`. A browser check should also open files through Load and inspect Data on both an isolated and an ordinary page. Check the console for `Wapuku Rayon pool ready` or `Wapuku inline mode`.

## Historical dependency notes from March 2026

The following audit, toolchain pins and follow-up suggestions describe the previous dependency set. Check the current manifests and lockfiles before using them.

### Rust Security Status

A current `cargo-audit` scan was run with a modern host toolchain via:

- `/tmp/cargo-audit-stable/bin/cargo-audit audit`

Result on the current lockfile:

- `2` remaining Rust vulnerabilities

Remaining vulnerabilities:

1. `fast-float 0.2.0` (`RUSTSEC-2025-0003`)
   - RustSec reports no patched upstream release.
   - This currently comes in through the Polars stack.
   - Fixing it will require either:
     - a newer Polars release that stops depending on `fast-float`, or
     - a deeper patch/fork strategy (for example swapping to `fast-float2` if compatible).

2. `time 0.3.31` (`RUSTSEC-2026-0009`)
   - A fixed release exists (`>= 0.3.47`).
   - That fix line pulls `time-core` requiring newer Rust/Cargo than the pinned project toolchain.
   - Attempting to keep the `time` fix in the lockfile broke builds on `nightly-2023-12-23`.
   - Conclusion: this one is toolchain-blocked, not semver-blocked.

RustSec informational warnings still remain for unmaintained/yanked/unsound crates, mostly via:

- old Polars subdependencies
- GTK3-related crates pulled by `rfd`
- older ecosystem crates in the egui/desktop path

Those are not all immediate vulnerabilities, but they are good upgrade targets for future cleanup.

### Rust Dependency Refresh Applied

The current `Cargo.lock` was refreshed conservatively and now includes newer compatible versions for several fixable crates, including:

- `bytes 1.11.1`
- `futures-util 0.3.32`
- `h2 0.3.27`
- `iana-time-zone 0.1.65`
- `idna 1.1.0`
- `mio 0.8.11`
- `openssl 0.10.76`
- `reqwest 0.11.27`
- `smallvec 1.13.2`
- `tokio 1.38.2`
- `url 2.5.4`

Rayon was pinned back to versions compatible with the pinned nightly:

- `rayon 1.8.0`
- `rayon-core 1.12.0`

### Toolchain Notes

The repository still pins:

- `nightly-2023-12-23-x86_64-unknown-linux-gnu`

That matters because:

- newer security fixes may silently require newer Rust/Cargo;
- the wasm build uses nightly-only `build-std` flow;
- moving the toolchain forward may unlock more security updates, but should be treated as a separate migration.

There is also a newer installed toolchain on this machine:

- `nightly-2025-02-01-x86_64-unknown-linux-gnu`

It was enough for some modern dependency checks, but not enough to accept `time >= 0.3.47`, which needs Rust 1.88+.

### Recommended Next Steps

1. Install or configure `clang` for `wasm32-unknown-unknown` builds.
2. Re-run the wasm frontend builds to regenerate `pkg/` output.
3. Re-test `npm run build:main` and `npm run build:js-worker` in both frontends.
4. Decide whether the remaining `time` advisory justifies a toolchain upgrade.
5. Decide whether the remaining `fast-float` advisory justifies a larger Polars upgrade or a patched dependency strategy.
6. If reducing informational RustSec warnings matters, investigate major upgrades for `rfd` / `eframe` / GTK3-related dependencies.

### High-Signal Commands

Commands that were useful in this pass:

- `cargo check -p wapuku-model`
- `cargo check -p wapuku-common-web`
- `cargo check -p wapuku-ui --target wasm32-unknown-unknown`
- `cargo check -p wapuku-egui --target wasm32-unknown-unknown`
- `npm audit --package-lock-only --json`
- `/tmp/cargo-audit-stable/bin/cargo-audit audit`

5.4 session: codex resume 019d96c4-ef5b-7000-a155-5ca95d6f4a4b
5.5 codex resume 019e1d86-6461-78f3-9e09-ce0cfd4897ea
