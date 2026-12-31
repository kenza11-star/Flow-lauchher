#!/usr/bin/env bash
# Bangun libflowcore.so ke android/app/src/main/jniLibs. Di Termux: untuk ABI HP itu saja; selain itu: 3 ABI lewat NDK.
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd)
CRATE=$ROOT/rust/flow-core
OUT=$ROOT/android/app/src/main/jniLibs
export RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384"

if [ -n "${TERMUX_VERSION:-}" ]; then
  case $(uname -m) in
    aarch64) abi=arm64-v8a ;;
    armv7l|armv8l) abi=armeabi-v7a ;;
    x86_64) abi=x86_64 ;;
    *) echo "ABI tidak didukung: $(uname -m)" >&2; exit 1 ;;
  esac
  (cd "$CRATE" && cargo build --release --locked)
  mkdir -p "$OUT/$abi"
  cp "$CRATE/target/release/libflowcore.so" "$OUT/$abi/"
  exit 0
fi

BIN=${ANDROID_NDK_LATEST_HOME:-${ANDROID_NDK_HOME:?set ANDROID_NDK_HOME}}/toolchains/llvm/prebuilt/linux-x86_64/bin
for pair in aarch64-linux-android:arm64-v8a:aarch64-linux-android26 \
            armv7-linux-androideabi:armeabi-v7a:armv7a-linux-androideabi26 \
            x86_64-linux-android:x86_64:x86_64-linux-android26; do
  IFS=: read -r target abi clang <<<"$pair"
  var=CARGO_TARGET_$(echo "$target" | tr 'a-z-' 'A-Z_')_LINKER
  rustup target add "$target"
  (cd "$CRATE" && env "$var=$BIN/$clang-clang" cargo build --release --locked --target "$target")
  mkdir -p "$OUT/$abi"
  cp "$CRATE/target/$target/release/libflowcore.so" "$OUT/$abi/"
done
