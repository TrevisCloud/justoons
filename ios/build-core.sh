#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 TrevisCloud
#
# Builds the Rust core for iOS and puts it where the JustoonsCore Swift package expects it:
#
#   JustoonsCore/JustoonsCoreFFI.xcframework           the static library and its C header
#   JustoonsCore/Sources/JustoonsCore/JustoonsCore.swift   the generated Swift API
#
# Run it on a Mac before the first build in Xcode, and again whenever `core` or `bindings`
# changes. Neither output is committed.

set -eu

# The oldest iOS version the app runs on. Keep it equal to IPHONEOS_DEPLOYMENT_TARGET
# in the Xcode project and to the platform in JustoonsCore/Package.swift.
export IPHONEOS_DEPLOYMENT_TARGET=18.0

ios_dir=$(cd "$(dirname "$0")" && pwd)
core_dir="$ios_dir/../core"
package_dir="$ios_dir/JustoonsCore"
work_dir="$core_dir/target/ios"

cd "$core_dir"

# A device build, and a simulator build for both Apple silicon and Intel Macs.
for target in aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios; do
    cargo rustc --locked --package justoons-bindings --lib --release \
        --crate-type staticlib --target "$target"
done

rm -rf "$work_dir"
mkdir -p "$work_dir/headers" "$work_dir/simulator"

cargo bindgen swift "$work_dir/swift"

# An XCFramework finds its module map only under the name module.modulemap.
cp "$work_dir/swift/JustoonsCoreFFI.h" "$work_dir/headers/"
cp "$work_dir/swift/JustoonsCoreFFI.modulemap" "$work_dir/headers/module.modulemap"

lipo -create \
    target/aarch64-apple-ios-sim/release/libjustoons.a \
    target/x86_64-apple-ios/release/libjustoons.a \
    -output "$work_dir/simulator/libjustoons.a"

rm -rf "$package_dir/JustoonsCoreFFI.xcframework"
xcodebuild -create-xcframework \
    -library target/aarch64-apple-ios/release/libjustoons.a -headers "$work_dir/headers" \
    -library "$work_dir/simulator/libjustoons.a" -headers "$work_dir/headers" \
    -output "$package_dir/JustoonsCoreFFI.xcframework"

mkdir -p "$package_dir/Sources/JustoonsCore"
cp "$work_dir/swift/JustoonsCore.swift" "$package_dir/Sources/JustoonsCore/"

echo "Core built for iOS. Open ios/Justoons.xcodeproj in Xcode."
