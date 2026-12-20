#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# Copyright (c) 2026 sol pbc
set -eu
cd "$(dirname "$0")/.."
export WATCHOS_DEPLOYMENT_TARGET=10.0
mkdir -p target/{watchsimulator,watchos}
cargo build --release --locked --lib --target aarch64-apple-watchos-sim
cp target/aarch64-apple-watchos-sim/release/libsmile.a target/watchsimulator/
if [[ -z "${SIM_ONLY:-}" ]]; then
    cargo build --release --locked --lib --target aarch64-apple-watchos
    cargo +nightly-2026-11-15 build -Zbuild-std=std,panic_abort --release --locked --lib --target arm64_32-apple-watchos
    lipo -create target/{aarch64,arm64_32}-apple-watchos/release/libsmile.a -output target/watchos/libsmile.a
fi
package=target/SMILe
mkdir -p "$package/Sources/SMILe" target/include
cp apple/Package.swift "$package/"
cp apple/Player.swift "$package/Sources/SMILe/"
cp smile.h apple/module.modulemap target/include/
args=(-library target/watchsimulator/libsmile.a -headers target/include)
if [[ -z "${SIM_ONLY:-}" ]]; then
    args+=(-library target/watchos/libsmile.a -headers target/include)
fi
rm -rf "$package/SmileCore.xcframework"
xcodebuild -create-xcframework "${args[@]}" -output "$package/SmileCore.xcframework"
cd apple
xcodegen generate
xcodebuild -quiet -scheme Demo -configuration Release -destination 'generic/platform=watchOS Simulator' -derivedDataPath ../target/apple ARCHS=arm64 build
(cd .. && python3 tools/cases.py apple)
if [[ -n "${SIM_ONLY:-}" ]]; then exit 0; fi
xcodebuild -quiet -scheme Demo -configuration Release -destination 'generic/platform=watchOS' -derivedDataPath ../target/apple -archivePath ../target/Demo.xcarchive archive
lipo -info ../target/Demo.xcarchive/Products/Applications/Demo.app/Demo
