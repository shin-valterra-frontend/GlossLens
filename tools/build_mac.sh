#!/bin/bash
# Builds GlossLens.app from the source, signed only for this kind of use ("ad hoc"): build_mac.sh [folder for the app]
set -euo pipefail; cd "$(dirname "$0")/.."; ROOT="$PWD"; TO="${1:-$ROOT}"
export MACOSX_DEPLOYMENT_TARGET=14.0 CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$ROOT=/glosslens"$'\x1f'"--remap-path-prefix=$HOME=/home"
cargo build --release --locked --target aarch64-apple-darwin -p app
A="$TO/GlossLens.app/Contents"; rm -rf "$TO/GlossLens.app"; mkdir -p "$A/MacOS" "$A/Resources"
cp target/aarch64-apple-darwin/release/glosslens "$A/MacOS/"; cp tools/Info.plist "$A/"
I="$(mktemp -d)/glosslens.iconset"; mkdir "$I"
for s in 16 32 128 256 512; do sips -z $s $s assets/glosslens.png --out "$I/icon_${s}x$s.png" >/dev/null; sips -z $((s*2)) $((s*2)) assets/glosslens.png --out "$I/icon_${s}x$s@2x.png" >/dev/null; done
iconutil -c icns "$I" -o "$A/Resources/glosslens.icns"
codesign --force --sign - --identifier vn.glosslens.app "$TO/GlossLens.app"; codesign --verify --strict "$TO/GlossLens.app"; echo "$TO/GlossLens.app"
