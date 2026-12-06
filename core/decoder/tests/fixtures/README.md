# Test audio

Every file here was generated for Justoons and holds no recorded or copyrighted material: half a second of a 440 Hz sine wave, mono, at 44.1 kHz.

They were made with [FFmpeg](https://ffmpeg.org), once per format:

```sh
ffmpeg -f lavfi -i "sine=frequency=440:sample_rate=44100:duration=0.5" -ac 1 -map_metadata -1 -fflags +bitexact -c:a pcm_s16le sine-440hz.wav
ffmpeg -f lavfi -i "sine=frequency=440:sample_rate=44100:duration=0.5" -ac 1 -map_metadata -1 -fflags +bitexact sine-440hz.flac
ffmpeg -f lavfi -i "sine=frequency=440:sample_rate=44100:duration=0.5" -ac 1 -map_metadata -1 -fflags +bitexact -b:a 64k sine-440hz.mp3
```

FFmpeg is not needed to build or test Justoons; the files are committed.
