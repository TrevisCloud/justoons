// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 TrevisCloud

//! Shared core of the Justoons music player.
//!
//! Both native apps call into this crate. For now it exposes only its
//! version, which proves the path from Rust to each app.

/// Returns the version of the core, such as `"0.1.0"`.
#[must_use]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}

#[cfg(test)]
mod tests {
    use super::version;

    #[test]
    fn version_matches_the_crate_version() {
        assert_eq!(version(), env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn version_has_three_numeric_parts() {
        let version = version();
        let parts: Vec<&str> = version.split('.').collect();

        assert_eq!(parts.len(), 3, "expected major.minor.patch, got {version}");
        for part in parts {
            assert!(
                part.parse::<u32>().is_ok(),
                "expected a number, got {part} in {version}"
            );
        }
    }
}
