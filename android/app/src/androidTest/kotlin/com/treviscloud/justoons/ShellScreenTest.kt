// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 TrevisCloud

package com.treviscloud.justoons

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.test.ext.junit.runners.AndroidJUnit4
import com.treviscloud.justoons.core.version
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** Runs on a device or emulator: the app starts, loads the core and shows its version. */
@RunWith(AndroidJUnit4::class)
class ShellScreenTest {
    @get:Rule
    val rule = createAndroidComposeRule<MainActivity>()

    @Test
    fun showsTheCoreVersion() {
        rule.onNodeWithText("Core ${version()}").assertIsDisplayed()
    }
}
