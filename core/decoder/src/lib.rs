// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 TrevisCloud

//! Opens audio files and decodes them to PCM.
//!
//! [`Decoder::open`] reads a file's header, and [`Decoder::next_chunk`] then returns the
//! audio a piece at a time as interleaved 32-bit float samples. MP3, FLAC and WAV are
//! supported.

use std::fmt;
use std::fs::File;
use std::io;
use std::path::Path;

use symphonia::core::codecs::audio::{AudioDecoder, AudioDecoderOptions};
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, FormatReader, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

/// Why a file could not be opened or decoded.
#[derive(Debug)]
pub enum DecodeError {
    /// The file could not be read.
    Io(io::Error),
    /// The file is not audio in a format this decoder supports.
    Unsupported,
    /// The file is in a supported format but its contents are damaged.
    Corrupt(&'static str),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(err) => write!(f, "the file could not be read: {err}"),
            Self::Unsupported => f.write_str("the file is not in a supported audio format"),
            Self::Corrupt(detail) => write!(f, "the audio file is damaged: {detail}"),
        }
    }
}

impl std::error::Error for DecodeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            Self::Unsupported | Self::Corrupt(_) => None,
        }
    }
}

impl From<SymphoniaError> for DecodeError {
    fn from(err: SymphoniaError) -> Self {
        match err {
            SymphoniaError::IoError(err) => Self::Io(err),
            SymphoniaError::DecodeError(detail) | SymphoniaError::LimitError(detail) => {
                Self::Corrupt(detail)
            }
            _ => Self::Unsupported,
        }
    }
}

/// The shape of the PCM a [`Decoder`] produces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioFormat {
    /// Frames per second, such as 44100.
    pub sample_rate: u32,
    /// Samples in each frame: 1 for mono, 2 for stereo.
    pub channels: u16,
    /// The length of the track in frames, when the file states it.
    pub frames: Option<u64>,
}

/// An open audio file that decodes to interleaved 32-bit float PCM.
pub struct Decoder {
    reader: Box<dyn FormatReader>,
    decoder: Box<dyn AudioDecoder>,
    track_id: u32,
    format: AudioFormat,
    chunk: Vec<f32>,
}

impl Decoder {
    /// Opens the audio file at `path` and reads its header.
    ///
    /// # Errors
    ///
    /// Returns [`DecodeError::Io`] if the file cannot be read, [`DecodeError::Unsupported`]
    /// if it is not audio in a supported format, and [`DecodeError::Corrupt`] if its header
    /// is damaged.
    pub fn open(path: &Path) -> Result<Self, DecodeError> {
        let file = File::open(path).map_err(DecodeError::Io)?;
        let stream = MediaSourceStream::new(Box::new(file), Default::default());

        // The extension is only a hint: the contents decide the format.
        let mut hint = Hint::new();
        if let Some(extension) = path.extension().and_then(|extension| extension.to_str()) {
            hint.with_extension(extension);
        }

        let reader = symphonia::default::get_probe().probe(
            &hint,
            stream,
            FormatOptions::default(),
            MetadataOptions::default(),
        )?;

        let track = reader
            .default_track(TrackType::Audio)
            .ok_or(DecodeError::Unsupported)?;
        let params = track
            .codec_params
            .as_ref()
            .and_then(|params| params.audio())
            .ok_or(DecodeError::Unsupported)?;
        let sample_rate = params.sample_rate.ok_or(DecodeError::Unsupported)?;
        let channels = params
            .channels
            .as_ref()
            .and_then(|channels| u16::try_from(channels.count()).ok())
            .filter(|&count| count > 0)
            .ok_or(DecodeError::Unsupported)?;
        let format = AudioFormat {
            sample_rate,
            channels,
            frames: track.num_frames,
        };
        let track_id = track.id;

        // Gapless decoding is on by default: encoder delay and padding are trimmed.
        let decoder = symphonia::default::get_codecs()
            .make_audio_decoder(params, &AudioDecoderOptions::default())?;

        Ok(Self {
            reader,
            decoder,
            track_id,
            format,
            chunk: Vec::new(),
        })
    }

    /// The sample rate, channel count and length of the track.
    #[must_use]
    pub fn format(&self) -> AudioFormat {
        self.format
    }

    /// Decodes the next piece of audio.
    ///
    /// Returns interleaved samples, `channels` per frame, or `None` at the end of the
    /// track. The slice is valid until the next call. Damaged packets inside the file are
    /// skipped, so one bad packet does not stop playback.
    ///
    /// # Errors
    ///
    /// Returns [`DecodeError::Io`] if reading the file fails, and another [`DecodeError`]
    /// if the rest of the file cannot be decoded.
    pub fn next_chunk(&mut self) -> Result<Option<&[f32]>, DecodeError> {
        loop {
            let packet = match self.reader.next_packet() {
                Ok(Some(packet)) => packet,
                Ok(None) => return Ok(None),
                // Some readers report the end of the file as an I/O error.
                Err(SymphoniaError::IoError(err)) if err.kind() == io::ErrorKind::UnexpectedEof => {
                    return Ok(None);
                }
                // The track list changed mid-file (chained streams). Treat that as the end.
                Err(SymphoniaError::ResetRequired) => return Ok(None),
                Err(err) => return Err(err.into()),
            };
            if packet.track_id != self.track_id {
                continue;
            }
            match self.decoder.decode(&packet) {
                Ok(decoded) => {
                    if decoded.frames() == 0 {
                        continue;
                    }
                    decoded.copy_to_vec_interleaved(&mut self.chunk);
                    return Ok(Some(&self.chunk));
                }
                // A damaged packet: skip it and carry on with the next one.
                Err(SymphoniaError::DecodeError(_) | SymphoniaError::IoError(_)) => {}
                Err(err) => return Err(err.into()),
            }
        }
    }
}

impl fmt::Debug for Decoder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Decoder")
            .field("format", &self.format)
            .finish_non_exhaustive()
    }
}
