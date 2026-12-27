#!/bin/sh
# Makes a page that runs in a browser: sh build.sh cave (or sea) <folder>.
# It is then seen by any small web server over that folder, for instance
#   python3 -m http.server --directory <folder>
set -e
here=$(cd "$(dirname "$0")" && pwd)
page=$1
out=$2
cd "$here/../.."
RUSTFLAGS="-C linker=rust-lld -C strip=debuginfo -C opt-level=3 -C target-feature=+simd128" \
  cargo build --release -p tc-worldgen --example "$page" --target wasm32-unknown-unknown
mkdir -p "$out/data"
cp "$here/$page.html" "$out/index.html"
node "$here/bake.js" "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/examples/$page.wasm" "$out/data"
