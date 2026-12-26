#!/bin/sh
set -eu

cd "$(dirname "$0")"
toolchain=${WAPUKU_RUST_TOOLCHAIN:-nightly}
bindgen=../vendor/wbg114/cli/target/debug/wasm-bindgen
if [ ! -x "$bindgen" ]; then
    (cd ../vendor/wbg114/cli && cargo +"$toolchain" build --locked --bin wasm-bindgen)
fi

features=getrandom/js
out=./pkg
if [ "${1:-}" = --test ]; then
    features=$features,wasm-smoke
    out=./target/smoke
fi

build_wasm() {
    target_dir=$1
    out_dir=$2
    shift 2
    cargo +"$toolchain" rustc --lib --manifest-path ../Cargo.toml -p wapuku-egui --locked \
        --target-dir "$target_dir" --target wasm32-unknown-unknown --release \
        -Z build-std=std,panic_abort --features "$features" -- "$@"
    "$bindgen" --target web --out-dir "$out_dir" \
        "$target_dir/wasm32-unknown-unknown/release/wapuku_egui.wasm"
}

# The CLI uses these linker symbols to allocate a stack and TLS per worker.
RUSTFLAGS="--cfg=web_sys_unstable_apis -Ctarget-feature=+atomics,+bulk-memory,+mutable-globals \
-Clink-arg=--shared-memory -Clink-arg=--max-memory=4294967296 -Clink-arg=--import-memory \
-Clink-arg=--export=__wasm_init_tls -Clink-arg=--export=__tls_size \
-Clink-arg=--export=__tls_align -Clink-arg=--export=__tls_base" \
    build_wasm ./target "$out/threaded" -Clink-arg=--export=__heap_base

# GitHub Pages and other non-isolated hosts cannot instantiate shared memory.
build_wasm ./target/inline "$out"

if [ "${1:-}" = --test ]; then
    echo '{"type":"module"}' > "$out/package.json"
    node www/test-viewer.mjs
elif [ "${1:-}" != --wasm-only ]; then
    (cd www && npm run build:clean && npm run build:main && npm run build:worker)
fi
