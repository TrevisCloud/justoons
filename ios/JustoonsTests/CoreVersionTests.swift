// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 TrevisCloud

import XCTest

@testable import Justoons

/// Runs inside the app on a simulator, so it calls the real Rust core.
final class CoreVersionTests: XCTestCase {
    func testCoreReportsTheAppVersion() {
        let appVersion = Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String
        XCTAssertEqual(Core.version, appVersion)
    }
}
