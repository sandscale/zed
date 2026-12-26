#!/usr/bin/env bash
# Copyright 2026 Sandscale, Inc.
# SPDX-License-Identifier: Apache-2.0
#
# Builds the extension the way Zed does (wasm32-wasip2, a WebAssembly component) and packs the
# files Zed loads (extension.toml, extension.wasm) into dist/. Publishes nothing.
#   ./package.sh            build, test and pack
#   ./package.sh --wasip1   also build the wasm32-wasip1 core module (older toolchains)
set -euo pipefail
cd "$(dirname "$0")"

version=$(sed -n 's/^version = "\(.*\)"$/\1/p' extension.toml | head -n1)
cargo_version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n1)
if [ "$version" != "$cargo_version" ]; then
  echo "extension.toml version $version differs from Cargo.toml $cargo_version" >&2
  exit 1
fi

rustup target add wasm32-wasip2 >/dev/null 2>&1 || true
cargo test --quiet
cargo build --quiet --release --target wasm32-wasip2
if [ "${1:-}" = "--wasip1" ]; then
  rustup target add wasm32-wasip1 >/dev/null 2>&1 || true
  cargo build --quiet --release --target wasm32-wasip1
fi

wasm=target/wasm32-wasip2/release/sandscale_zed.wasm
# A component starts with \0asm and layer 0x0d 0x00 0x01 0x00; a core module with 0x01 0x00 0x00 0x00.
magic=$(head -c 8 "$wasm" | od -An -tx1 | tr -d ' \n')
if [ "$magic" != "0061736d0d000100" ]; then
  echo "$wasm is not a WebAssembly component (header $magic)" >&2
  exit 1
fi

out=dist/sandscale-$version
rm -rf "$out"
mkdir -p "$out"
cp extension.toml "$out/"
cp "$wasm" "$out/extension.wasm"
tar -C dist -czf "dist/sandscale-zed-$version.tar.gz" "sandscale-$version"
(cd dist && sha256sum "sandscale-zed-$version.tar.gz" > "sandscale-zed-$version.tar.gz.sha256")
tar -tzf "dist/sandscale-zed-$version.tar.gz"
echo "packed dist/sandscale-zed-$version.tar.gz ($(wc -c < "$out/extension.wasm") byte extension.wasm)"
