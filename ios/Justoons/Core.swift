// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 TrevisCloud

import JustoonsCore

/// The app's view of the Rust core.
enum Core {
    /// The version the Rust core reports, such as `"0.1.0"`.
    static let version: String = JustoonsCore.version()
}
