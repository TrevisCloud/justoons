// swift-tools-version: 6.0
// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 TrevisCloud

import PackageDescription

// The Rust core as a Swift package. Both targets are filled in by `ios/build-core.sh`:
// the XCFramework holds the static library, and Sources/JustoonsCore holds the Swift API
// that UniFFI generates.
let package = Package(
    name: "JustoonsCore",
    platforms: [.iOS(.v18)],
    products: [
        .library(name: "JustoonsCore", targets: ["JustoonsCore"]),
    ],
    targets: [
        .binaryTarget(name: "JustoonsCoreFFI", path: "JustoonsCoreFFI.xcframework"),
        .target(
            name: "JustoonsCore",
            dependencies: ["JustoonsCoreFFI"],
            // The generated code is written for the Swift 5 language mode.
            swiftSettings: [.swiftLanguageMode(.v5)]
        ),
    ]
)
