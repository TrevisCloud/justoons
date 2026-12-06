// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 TrevisCloud

//! Runs the `bindgen` tool and checks that both languages get `version()`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Runs the tool for one language and returns the folder it wrote to.
fn generate(language: &str) -> PathBuf {
    let out_dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(language);
    if out_dir.exists() {
        fs::remove_dir_all(&out_dir).expect("the old output folder can be removed");
    }

    let status = Command::new(env!("CARGO_BIN_EXE_bindgen"))
        .arg(language)
        .arg(&out_dir)
        .status()
        .expect("the bindgen tool starts");
    assert!(status.success(), "bindgen {language} failed with {status}");

    out_dir
}

/// Returns the contents of every file under `folder` with the extension.
fn sources(folder: &Path, extension: &str) -> String {
    let mut text = String::new();
    for entry in fs::read_dir(folder).expect("the output folder can be read") {
        let path = entry.expect("the folder entry can be read").path();
        if path.is_dir() {
            text.push_str(&sources(&path, extension));
        } else if path.extension().is_some_and(|found| found == extension) {
            text.push_str(&fs::read_to_string(&path).expect("the file is text"));
        }
    }
    text
}

#[test]
fn kotlin_bindings_expose_version() {
    let kotlin = sources(&generate("kotlin"), "kt");

    assert!(kotlin.contains("package com.treviscloud.justoons.core"));
    assert!(kotlin.contains("fun `version`(): kotlin.String"));
}

#[test]
fn swift_bindings_expose_version() {
    let out_dir = generate("swift");
    let swift = sources(&out_dir, "swift");

    assert!(swift.contains("public func version() -> String"));
    assert!(out_dir.join("JustoonsCoreFFI.h").is_file());
    assert!(out_dir.join("JustoonsCoreFFI.modulemap").is_file());
}

#[test]
fn an_unknown_language_is_rejected() {
    let status = Command::new(env!("CARGO_BIN_EXE_bindgen"))
        .arg("python")
        .status()
        .expect("the bindgen tool starts");

    assert_eq!(status.code(), Some(2));
}
