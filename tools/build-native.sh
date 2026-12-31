#!/usr/bin/env bash
# Bangun libflowpix.so (C: jembatan JNI, C++: blur, Zig: statistik piksel). Jalankan sebelum Gradle.
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd)
SRC=$ROOT/native
OUT=$ROOT/android/app/src/main/jniLibs
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
if command -v zig >/dev/null; then ZIG=(zig); else ZIG=(python3 -m ziglang); fi

build() { # abi zig_target cc cxx [flag...]
  local abi=$1 ztarget=$2 cc=$3 cxx=$4; shift 4
  mkdir -p "$OUT/$abi"
  "${ZIG[@]}" build-obj "$SRC/stats.zig" -target "$ztarget" -O ReleaseFast -fPIC -fstrip -femit-bin="$TMP/stats.o"
  "$cxx" -O3 -Wall -Wextra -fPIC -fno-exceptions -fno-rtti -c "$SRC/blur.cpp" -o "$TMP/blur.o"
  "$cc" -O3 -Wall -Wextra -fPIC -shared "$@" "$SRC/jni.c" "$TMP/blur.o" "$TMP/stats.o" \
    -Wl,--no-undefined -Wl,-z,max-page-size=16384 -s -o "$OUT/$abi/libflowpix.so"
}

if [ -n "${TERMUX_VERSION:-}" ]; then
  case $(uname -m) in
    aarch64) abi=arm64-v8a; zt=aarch64-linux-android ;;
    armv7l|armv8l) abi=armeabi-v7a; zt=arm-linux-android ;;
    x86_64) abi=x86_64; zt=x86_64-linux-android ;;
    *) echo "ABI tidak didukung: $(uname -m)" >&2; exit 1 ;;
  esac
  build "$abi" "$zt" clang clang++ -I"$JAVA_HOME/include" -I"$JAVA_HOME/include/linux"
  exit 0
fi

BIN=${ANDROID_NDK_LATEST_HOME:-${ANDROID_NDK_HOME:?set ANDROID_NDK_HOME}}/toolchains/llvm/prebuilt/linux-x86_64/bin
build arm64-v8a aarch64-linux-android "$BIN/aarch64-linux-android26-clang" "$BIN/aarch64-linux-android26-clang++"
build armeabi-v7a arm-linux-android "$BIN/armv7a-linux-androideabi26-clang" "$BIN/armv7a-linux-androideabi26-clang++"
build x86_64 x86_64-linux-android "$BIN/x86_64-linux-android26-clang" "$BIN/x86_64-linux-android26-clang++"
