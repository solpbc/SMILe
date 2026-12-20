// swift-tools-version: 5.9
// SPDX-License-Identifier: MIT
// Copyright (c) 2026 sol pbc
import PackageDescription

let package = Package(
    name: "SMILe",
    platforms: [.watchOS(.v10)],
    products: [.library(name: "SMILe", targets: ["SMILe"])],
    targets: [
        .binaryTarget(name: "SmileCore", path: "SmileCore.xcframework"),
        .target(name: "SMILe", dependencies: ["SmileCore"])
    ]
)
