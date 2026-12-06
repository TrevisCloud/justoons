// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 TrevisCloud

package com.treviscloud.justoons

import com.treviscloud.justoons.core.version
import org.junit.Assert.assertEquals
import org.junit.Test

/** Calls the real Rust core through the generated bindings, on this computer. */
class CoreVersionTest {
    @Test
    fun coreReportsTheAppVersion() {
        assertEquals(BuildConfig.VERSION_NAME, version())
    }
}
