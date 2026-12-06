// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 TrevisCloud

//! The interface the native apps see.
//!
//! Every function exported here is generated into Swift and Kotlin by UniFFI.
//! The logic itself lives in `justoons-core`; this crate only exposes it.

uniffi::setup_scaffolding!();

/// Returns the version of the core, such as `"0.1.0"`.
#[uniffi::export]
#[must_use]
pub fn version() -> String {
    justoons_core::version()
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_the_core_version() {
        assert_eq!(super::version(), justoons_core::version());
    }
}
