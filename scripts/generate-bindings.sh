#!/usr/bin/env bash
# Rust 라이브러리를 빌드하고 Kotlin과 Swift 코드를 생성한다. Python은 maturin이 생성한다.
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="$PWD/target"

cargo build --release --package polyhangul-ffi
case "$(uname -s)" in
  Darwin) os=darwin; lib=libpolyhangul_ffi.dylib ;;
  Linux) os=linux; lib=libpolyhangul_ffi.so ;;
  *) echo "지원하지 않는 운영체제: $(uname -s)" >&2; exit 1 ;;
esac
case "$(uname -m)" in
  arm64 | aarch64) arch=aarch64 ;;
  x86_64) arch=x86-64 ;;
  *) echo "지원하지 않는 CPU: $(uname -m)" >&2; exit 1 ;;
esac

generate() {
  cargo run --quiet --release --package polyhangul-ffi --bin uniffi-bindgen -- \
    generate "target/release/$lib" --language "$1" --out-dir "$2" --no-format
}

kotlin=bindings/kotlin/build/generated
rm -rf "$kotlin"
generate kotlin "$kotlin/kotlin"
# JNA는 jar 안의 <os>-<arch>/ 폴더에서 라이브러리를 찾는다.
mkdir -p "$kotlin/resources/$os-$arch"
cp "target/release/$lib" "$kotlin/resources/$os-$arch/"

swift=target/swift
rm -rf "$swift"
generate swift "$swift"
mkdir -p bindings/swift/Sources/PolyhangulInternal
cp "$swift/PolyhangulInternal.swift" bindings/swift/Sources/PolyhangulInternal/Generated.swift
cp "$swift/PolyhangulFFI.h" bindings/swift/Sources/PolyhangulFFI/include/
