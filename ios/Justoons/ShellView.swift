// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 TrevisCloud

import SwiftUI

/// The only screen of the milestone 0 shell: the app name and the core's version.
struct ShellView: View {
    let coreVersion: String

    var body: some View {
        VStack(spacing: 8) {
            Text(verbatim: "Justoons")
                .font(.title)
            Text("Core \(coreVersion)")
                .accessibilityIdentifier("core-version")
        }
    }
}

#Preview {
    ShellView(coreVersion: "0.1.0")
}
