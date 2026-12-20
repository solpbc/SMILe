#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# Copyright (c) 2026 sol pbc
set -eu
cd "$(dirname "$0")/.."
bin="${ANDROID_NDK_HOME:?}/toolchains/llvm/prebuilt/${NDK_HOST:-linux-x86_64}/bin"
build() {
    local out="library/src/main/jniLibs/$1" cc="$bin/$3${API:-30}-clang"
    mkdir -p "$out"
    env "CARGO_TARGET_${4}_LINKER=$cc" cargo build --lib --release --locked --target "$2"
    "$cc" -Wl,--strip-all -shared -O2 -I. wear/native.c "target/$2/release/libsmile.a" -ldl -lm -llog -Wl,-z,max-page-size=16384 -o "$out/libplayer.so"
}
build x86_64 x86_64-linux-android x86_64-linux-android X86_64_LINUX_ANDROID
if [[ -n "${SIM_ONLY:-}" ]]; then
    gradle --console plain :library:assembleRelease
    gradle --console plain :wear:assembleDebug :wear:assembleBenchmark
    exec python3 tools/cases.py wear
fi
build arm64-v8a aarch64-linux-android aarch64-linux-android AARCH64_LINUX_ANDROID
build armeabi-v7a armv7-linux-androideabi armv7a-linux-androideabi ARMV7_LINUX_ANDROIDEABI
gradle --console plain :library:assembleRelease
gradle --console plain :wear:assembleDebug :wear:assembleRelease :wear:assembleBenchmark
python3 tools/cases.py wear
