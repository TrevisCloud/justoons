// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 TrevisCloud

import SwiftUI

/// The app's entry point.
@main
struct JustoonsApp: App {
    var body: some Scene {
        WindowGroup {
            ShellView(coreVersion: Core.version)
        }
    }
}
