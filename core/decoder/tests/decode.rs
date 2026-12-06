// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 TrevisCloud

//! Decodes the fixture files, which each hold half a second of a 440 Hz sine wave in mono
//! at 44.1 kHz. See `tests/fixtures/README.md` for how they were made.

use std::path::PathBuf;

use justoons_decoder::{AudioFormat, DecodeError, Decoder};

const SAMPLE_RATE: u32 = 44_100;
const FRAMES: u64 = 22_050;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

/// Decodes a whole file and returns its format and samples.
fn decode(name: &str) -> (AudioFormat, Vec<f32>) {
    let mut decoder = Decoder::open(&fixture(name)).expect("the fixture opens");
    let format = decoder.format();
    let mut samples = Vec::new();
    while let Some(chunk) = decoder.next_chunk().expect("the fixture decodes") {
        samples.extend_from_slice(chunk);
    }
    (format, samples)
}

/// Counts the times the signal crosses zero going upwards: once per cycle of a sine wave.
fn rising_crossings(samples: &[f32]) -> usize {
    samples
        .windows(2)
        .filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0)
        .count()
}

/// Checks that `samples` is half a second of a 440 Hz tone: about 220 cycles, at an
/// audible level.
fn assert_is_the_tone(samples: &[f32]) {
    let cycles = rising_crossings(samples);
    assert!(
        (218..=222).contains(&cycles),
        "expected about 220 cycles, found {cycles}"
    );
    let peak = samples
        .iter()
        .fold(0.0_f32, |peak, sample| peak.max(sample.abs()));
    assert!((0.05..=1.0).contains(&peak), "unexpected peak level {peak}");
}

#[test]
fn decodes_wav() {
    let (format, samples) = decode("sine-440hz.wav");
    assert_eq!(
        format,
        AudioFormat {
            sample_rate: SAMPLE_RATE,
            channels: 1,
            frames: Some(FRAMES)
        }
    );
    assert_eq!(samples.len() as u64, FRAMES);
    assert_is_the_tone(&samples);
}

#[test]
fn decodes_flac() {
    let (format, samples) = decode("sine-440hz.flac");
    assert_eq!(
        format,
        AudioFormat {
            sample_rate: SAMPLE_RATE,
            channels: 1,
            frames: Some(FRAMES)
        }
    );
    assert_eq!(samples.len() as u64, FRAMES);
    assert_is_the_tone(&samples);
}

#[test]
fn flac_and_wav_decode_to_the_same_samples() {
    // Both are lossless copies of the same 16-bit signal.
    assert_eq!(decode("sine-440hz.flac").1, decode("sine-440hz.wav").1);
}

#[test]
fn decodes_mp3_without_encoder_padding() {
    let (format, samples) = decode("sine-440hz.mp3");
    assert_eq!(format.sample_rate, SAMPLE_RATE);
    assert_eq!(format.channels, 1);
    // Gapless: the silence an MP3 encoder adds at both ends is trimmed, so the length
    // equals the original exactly.
    assert_eq!(samples.len() as u64, FRAMES);
    assert_is_the_tone(&samples);
}

#[test]
fn a_missing_file_is_an_io_error() {
    let err = Decoder::open(&fixture("no-such-file.flac")).unwrap_err();
    assert!(matches!(err, DecodeError::Io(_)), "unexpected error: {err}");
}

#[test]
fn a_file_that_is_not_audio_is_unsupported() {
    let err = Decoder::open(&fixture("README.md")).unwrap_err();
    assert!(
        matches!(err, DecodeError::Unsupported),
        "unexpected error: {err}"
    );
}

/// Writes the first half of a fixture to a temporary file and returns its path.
fn truncated(name: &str) -> PathBuf {
    let bytes = std::fs::read(fixture(name)).unwrap();
    let path = std::env::temp_dir().join(format!("justoons-{}-{name}", std::process::id()));
    std::fs::write(&path, &bytes[..bytes.len() / 2]).unwrap();
    path
}

#[test]
fn a_truncated_file_never_yields_more_than_it_holds() {
    for name in ["sine-440hz.wav", "sine-440hz.flac", "sine-440hz.mp3"] {
        let path = truncated(name);
        let mut frames = 0;
        // Either outcome is acceptable: an error, or the audio that is there.
        if let Ok(mut decoder) = Decoder::open(&path) {
            while let Ok(Some(chunk)) = decoder.next_chunk() {
                frames += chunk.len() as u64;
            }
        }
        std::fs::remove_file(&path).unwrap();
        assert!(
            frames < FRAMES,
            "{name}: decoded {frames} frames from half a file"
        );
    }
}
