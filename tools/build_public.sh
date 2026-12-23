#!/bin/bash
# Builds bin/glosslens.exe, the copy that is shared, without the names of this PC's folders inside.
cd "$(dirname "$0")/.." || exit 1; s=$'\x1f'
export CARGO_ENCODED_RUSTFLAGS="-C${s}target-feature=+crt-static${s}--remap-path-prefix=$(cygpath -w "$HOME")=~${s}--remap-path-prefix=$(cygpath -w "$PWD")=."
cargo build --release -p app --target-dir target/public && mkdir -p bin && cp target/public/release/glosslens.exe bin/ && ! grep -qaF "$(cygpath -w "$HOME")" bin/glosslens.exe && echo "bin/glosslens.exe ready"
