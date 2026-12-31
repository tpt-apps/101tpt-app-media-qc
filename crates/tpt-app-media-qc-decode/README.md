# tpt-app-media-qc-decode

Decode-backed measurement adapters for [TPT Media QC](../../README.md)
(spec §8.2–§8.4, §10). This is the "pass 2" layer: it decodes frames and audio
samples, and reduces them to the stable `Inspection` model that the QC rules
read.

- **Video** is decoded by Kinetix: AV1 and VP9 in MP4/ISO-BMFF, Matroska/WebM and
  MPEG-TS, through `tpt-kinetix-demux`, `tpt-kinetix-av1` and `tpt-kinetix-vp9`.
- **Standalone audio** is decoded by Cadence: WAV, AIFF/AIFC and FLAC, through
  `tpt-av-cadence-wav`, `-aiff` and `-flac`.
- **Embedded Opus audio** in MP4/ISO-BMFF, Matroska/WebM and MPEG-TS is demuxed
  by Kinetix and decoded in process by the Cadence Opus decoder. Mono and stereo
  only.

Both pinned foundations come from specific git revisions in the workspace
`Cargo.toml`. That keeps their shared core types identical across crates.

## What is measured

| Adapter | Measurements |
|---------|--------------|
| `KinetixVideoInspector` | Observed frame rate; black, freeze and duplicate-frame ranges; decode-error count; luma statistics; perceptual statistics (blockiness, blur, noise); dead-pixel clusters; general and red flash screening. |
| `CadenceAudioInspector` | Decoded-frame coverage; silence ranges; clipping; sample peak; true peak (BS.1770-4 Annex 2); gated integrated loudness (BS.1770-4); loudness range (EBU Tech 3342); stereo phase; DC offset. |

Opus audio inside MP4, Matroska or MPEG-TS is decoded (mono and stereo) and gets
the same audio measurements as standalone audio. Pre-skip and MPEG-TS trim are
not applied, so a few milliseconds of encoder priming are measured. Other audio
inside those containers (Vorbis, FLAC and PCM elementary streams) is demuxed but
**not decoded**: its silence, clipping and loudness results are `Inconclusive`,
never guessed. Ogg is metadata-only too.

## Design rules

- **Royalty-free codecs only.** H.264 is deliberately not decoded or parsed.
  AVC patent pools license decoders as well as encoders. The metadata inspector
  refuses such files before this layer is reached.
- **Strict decoders.** Both video decoders run in strict mode. A stream that
  cannot be reconstructed faithfully is unmeasurable, so the result is
  `Inconclusive`, never approximated.
- **Bounded memory.** The pinned video demuxers are in-memory, so inputs over
  `DEFAULT_MAX_DECODE_INPUT_BYTES` (512 MiB) are refused. Frames are analysed one
  at a time. Audio is decoded in bounded blocks.
- **Honest scope.** The perceptual, dead-pixel and flash analyses are heuristics
  and do not claim compliance with any published standard. The item-level
  documentation in each module states what is and is not measured.

## Items

| Item | Purpose |
|------|---------|
| `KinetixVideoInspector`, `VideoAnalyzerConfig` | The video decode adapter. |
| `VideoFrameAnalyzer` | Per-frame analysis used by the video adapter. |
| `CadenceAudioInspector`, `AudioAnalyzerConfig` | The standalone audio adapter. |
| `DEFAULT_MAX_DECODE_INPUT_BYTES` | 512 MiB in-memory demux bound. |
| `correct` module | Loudness gain and DC-offset correction for standalone audio: `measure`, `plan`, `apply`, `CorrectionRequest`, `CorrectionPlan`, `CorrectionReport`, `OutputBits`. The input is never modified. Gain is refused when it would exceed the true-peak ceiling. |
| `transcript` module | Word-error-rate comparison of a transcript against expected text: `compare`, `compare_sidecars`, `sidecar_paths`, `words`. Bounded by `MAX_WORDS` and `MAX_SIDECAR_BYTES`. |
| `VoiceAnalyzer`, `VoiceConfig` | Speech and speaker analysis. Only with the `voice` feature. Analysis is capped at `MAX_ANALYSED_SECONDS`. |

## Features

| Feature | Effect |
|---------|--------|
| `voice` | Enables speech detection and speaker clustering through `tpt-av-voice-utils` and `tpt-av-voice-diarize`. Off by default, because voice analysis must never be required for basic QC. |

## Example

```rust
use tpt_app_media_qc_decode::{
    AudioAnalyzerConfig, CadenceAudioInspector, KinetixVideoInspector,
    DEFAULT_MAX_DECODE_INPUT_BYTES,
};

let video = KinetixVideoInspector::new();
let audio = CadenceAudioInspector::with_config(AudioAnalyzerConfig::default());
assert_eq!(DEFAULT_MAX_DECODE_INPUT_BYTES, 512 * 1024 * 1024);
let _ = (video, audio);
```

Both adapters implement the pipeline's `Inspector` trait, so they run in
the same engine as the metadata inspector. The two adapters measure different
inputs: the video adapter is for container files, and the audio adapter for
standalone audio files.

## Examples and benchmarks

The crate ships two examples:

- `decode_bench` — times AV1 decode and analysis on synthetic 1080p and 2160p content, or on a file you supply.
- `frame_diag` — drives the Kinetix decoder directly on an MP4 or Matroska file and prints what each packet produces. Useful when a video rule reports
  `Inconclusive` or an unexpected result.

```sh
cargo run -p tpt-app-media-qc-decode --example frame_diag -- path/to/clip.mp4
```

## Related crates

- [`tpt-app-media-qc-probe`](../tpt-app-media-qc-probe/README.md) — the metadata
  pass. It supplies the stream indices that decode adapters match on.
- [`tpt-app-media-qc-rules`](../tpt-app-media-qc-rules/README.md) — consumes the
  measurements. Rules that need them declare a decode requirement.
- [`tpt-app-media-qc-test`](../tpt-app-media-qc-test/README.md) — golden fixtures
  for the measurements these adapters produce.

## Spec references

- §8.2–§8.4 (decode, perceptual and visual measurements), §8.6 (audio levels),
  §8.8 (voice, optional), §10 (pipeline).

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## License

Dual-licensed MIT / Apache-2.0. See `LICENSE-MIT` and `LICENSE-APACHE` at the workspace root.
