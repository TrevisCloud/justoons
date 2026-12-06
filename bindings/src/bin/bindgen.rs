// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 TrevisCloud

//! Writes the Swift or Kotlin code for the interface in this crate.
//!
//! Usage: `bindgen <kotlin|swift> [out-dir]`
//!
//! Without an output folder the code goes to `bindings/generated/<language>`.
//! The tool builds the library first and reads the interface from it, so the
//! generated code always matches the library the apps load.

use std::env::consts::{DLL_PREFIX, DLL_SUFFIX};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use uniffi::{GenerateOptions, TargetLanguage};

const USAGE: &str = "usage: bindgen <kotlin|swift> [out-dir]";

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let (language, name) = match args.next().as_deref() {
        Some("kotlin") => (TargetLanguage::Kotlin, "kotlin"),
        Some("swift") => (TargetLanguage::Swift, "swift"),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    let out_dir = args.next().map_or_else(
        || {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("generated")
                .join(name)
        },
        PathBuf::from,
    );

    match generate(language, &out_dir) {
        Ok(()) => {
            println!("Wrote the {name} bindings to {}", out_dir.display());
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn generate(language: TargetLanguage, out_dir: &Path) -> Result<(), String> {
    let library = library_path()?;
    let options = GenerateOptions {
        languages: vec![language],
        source: utf8(&library)?.into(),
        out_dir: utf8(out_dir)?.into(),
        // Formatting needs ktlint or swiftformat, which the build must not require.
        format: false,
        ..GenerateOptions::default()
    };
    uniffi::generate(options).map_err(|error| format!("{error:#}"))
}

/// Builds the library and returns its path.
///
/// Cargo does not place a library beside a tool from the same package, so the
/// tool builds it into the target folder it is running from.
fn library_path() -> Result<PathBuf, String> {
    let tool = std::env::current_exe().map_err(|error| error.to_string())?;
    let target_dir = tool
        .parent()
        .and_then(Path::parent)
        .ok_or("the bindgen tool is not inside a Cargo target folder")?;

    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let status = Command::new(cargo)
        .args(["build", "--lib", "--locked", "--manifest-path"])
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
        .arg("--target-dir")
        .arg(target_dir)
        .status()
        .map_err(|error| format!("cargo could not be started: {error}"))?;
    if !status.success() {
        return Err(format!("building the library failed with {status}"));
    }

    let library = target_dir
        .join("debug")
        .join(format!("{DLL_PREFIX}justoons{DLL_SUFFIX}"));
    if library.is_file() {
        Ok(library)
    } else {
        Err(format!(
            "the compiled library was not found at {}",
            library.display()
        ))
    }
}

fn utf8(path: &Path) -> Result<String, String> {
    path.to_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("the path {} is not valid UTF-8", path.display()))
}
