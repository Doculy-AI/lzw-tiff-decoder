#!/bin/sh
# Builds the WebAssembly module and its wasm-bindgen glue. Runs inside the Rust
# image (see in-rust-image.sh). Outputs:
#   dist/web/   ES module glue and module (--target web)
#   dist/node/  CommonJS glue that loads the module synchronously (--target nodejs)
#   dist/index_bg.wasm.sha256
set -eu
export PATH="$CARGO_HOME/bin:$PATH"
rustup target add wasm32-unknown-unknown

# The wasm-bindgen CLI must match the wasm-bindgen crate in Cargo.lock exactly.
BINDGEN=$(sed -n '/^name = "wasm-bindgen"$/{n;s/^version = "\(.*\)"$/\1/p;}' Cargo.lock)
if ! wasm-bindgen --version 2>/dev/null | grep -q " $BINDGEN\$"; then
  cargo install --locked --force wasm-bindgen-cli --version "$BINDGEN"
fi

# cdylib only, as @wasm-tool/rollup-plugin-rust builds it: with the rlib alongside, LTO does not apply.
cargo rustc --locked --release --lib --target wasm32-unknown-unknown --crate-type cdylib
WASM="$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/lzw_tiff_decoder.wasm"

rm -rf dist/web dist/node
wasm-bindgen --target web --omit-default-module-path --no-typescript --out-dir dist/web --out-name index "$WASM"
wasm-bindgen --target nodejs --no-typescript --out-dir dist/node --out-name index "$WASM"
# The package is "type": "module", so the CommonJS glue needs the .cjs extension.
mv dist/node/index.js dist/node/index.cjs
cmp dist/web/index_bg.wasm dist/node/index_bg.wasm

sha256sum dist/node/index_bg.wasm | cut -d ' ' -f 1 > dist/index_bg.wasm.sha256
echo "index_bg.wasm sha256: $(cat dist/index_bg.wasm.sha256)"
rustc -V
cargo -V
wasm-bindgen --version
