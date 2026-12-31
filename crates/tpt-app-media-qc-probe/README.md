# tpt-app-media-qc-probe

In-process container inspector for [TPT Media QC](../../README.md). It reads
the file's container and track headers, classifies every codec against a
royalty-free allow-list, and builds the `Inspection` model the rules consume.
It replaces the external `ffprobe` used by earlier releases.

- **No external program.** Nothing is bundled and nothing is spawned. There is
  no dependency on FFmpeg, ffprobe or any other tool.
- **Royalty-free formats only.** A file that carries any other audio or video
  codec is refused, and none of its bitstreams are parsed.
- **Content, not extension.** The container is identified from its first bytes.

The full supported-format matrix and the refusal rationale are in
[`docs/supported-formats.md`](../../docs/supported-formats.md).

## Supported formats

| Kind | Inspected |
|------|-----------|
| Containers | ISO-BMFF (MP4/M4V/MOV), Matroska/WebM, MPEG-TS, WAV, AIFF/AIFC, FLAC, Ogg |
| Video | AV1, VP9 |
| Audio | Opus, Vorbis, FLAC, PCM (integer and float) |
| Subtitles | WebVTT, SRT, ASS/SSA (Matroska); `wvtt`, `tx3g` (MP4) |
| Timecode | MOV/MP4 `tmcd` tracks, read as metadata |

For each stream the probe records codec and profile, dimensions, pixel format,
frame rate (from sample timing), time base, bitrate, duration, language, channel
layout and sample rate, bit depth, tags, colour signalling, HDR static
metadata and field order. It also records container-level facts: format,
duration, bitrate, timecode presence, timestamp gaps and malformed-metadata
notes.

## Refusal and damage

| Situation | Result |
|-----------|--------|
| Any audio or video track whose codec is not on the allow-list (H.264, HEVC, AAC, ProRes, MPEG-2, AC-3, MP3, ...) | `unsupported: <what was found>` error. The CLI exits with code 3; batch and watch continue. |
| A container the probe does not recognise (MXF, AVI, raw ADTS, ...) | Same `unsupported` error. |
| A recognised, damaged container (truncated, missing index, bad sizes) | Not an error. Reported as `ContainerValidity::Corrupt`, so `container.readable` and `container.container_validity` can fail with an explanation. |

Classification happens per track through the `codec` module before the reader
looks inside a track, so a refused track is never parsed.

Truncation is also found without decoding. FLAC files are checked against their
SEEKTABLE (every point must lie inside the file and start a frame whose header
CRC-8 is valid). Ogg files are checked page by page (cut-short pages, lost sync,
skipped page sequence numbers, and streams that never reach end-of-stream).
Fragmented MP4 is checked for truncated `moof` fragments. Each case yields
`Corrupt`, not an error.

## Usage

```rust
use std::fs::File;
use tpt_app_media_qc_probe::{build_inspection, probe};

let mut file = File::open("episode-01.mov")?;
let len = file.metadata()?.len();
let probed = probe(&mut file, len)?;
let inspection = build_inspection(probed, len);
println!("{} stream(s)", inspection.streams.len());
# Ok::<(), Box<dyn std::error::Error>>(())
```

`NativeInspector` implements the pipeline's `Inspector` trait by calling
`inspect_metadata`, so it plugs straight into `QcEngine`. Decoding (AV1/VP9
frames and audio samples) is separate and lives in
[`tpt-app-media-qc-decode`](../tpt-app-media-qc-decode/README.md).

To see exactly what the rules will receive for a file, run the dump example. It
prints the full `Inspection` as JSON:

```sh
cargo run -p tpt-app-media-qc-probe --example dump -- path/to/file.mp4
```

## Stream-index contract

`Stream::index` is the track's position in the reader's output, in the
container's natural order:

- MP4/MOV: `trak` order;
- Matroska: `TrackEntry` order;
- MPEG-TS: ascending PID order;
- single-stream audio files: `0`.

`ProbedStream::native_id` keeps the container's own identifier, so decode
adapters find the same track even when indices are reordered.

## Limits

| Limit | Value | Why |
|-------|-------|-----|
| `MAX_BUFFERED_BYTES` | 16 MiB | Largest box or chunk the readers will load into memory. Larger ones are not read. |
| `MAX_CUES` | 100 000 | Cue cap per subtitle stream; a capped stream is flagged on the probed container. |

## Public API

| Item | Purpose |
|------|---------|
| `probe(source, len)` | Sniff the container and read it into a `ProbedContainer`. |
| `build_inspection(probed, file_len)` | Turn a `ProbedContainer` into the stable `Inspection` model. |
| `NativeInspector` | `Inspector` implementation for the pipeline (metadata pass). |
| `sniff::Container`, `sniff::sniff` | Content-based format detection. |
| `codec::classify_iso`, `classify_matroska`, `classify_ts` | The royalty-free allow-list. |
| `hdr` | Colour primaries, transfer and matrix names; mastering-display parsing. |
| `subtitles` | Subtitle-codec classification and cue measurement. |
| `audio_files::{probe_wav, probe_aiff, probe_flac, probe_ogg}` | Standalone audio readers. |

The ISO-BMFF, Matroska and MPEG-TS readers are in the `iso_bmff`, `matroska`
and `mpegts` modules.

## Known gaps

- Fragmented MP4 sample data (`mdat`) is never read. Timing, bitrate, duration
  and gaps come from `moof` headers. Decoding fragments depends on the demuxer.
- `ctts` composition offsets and edit lists are not read yet.

## Related crates

- [`tpt-app-media-qc-decode`](../tpt-app-media-qc-decode/README.md) — decoded
  measurements that build on these track indices.
- [`tpt-app-media-qc-pipeline`](../tpt-app-media-qc-pipeline/README.md) — the
  `Inspector` boundary this crate implements.
- [`tpt-app-media-qc-model`](../tpt-app-media-qc-model/README.md) — the
  `Inspection` and `Stream` types it produces.

## Spec references

- §3.5 (measurements, not bytes), §8.1 (container checks), §8.2 (codec checks).

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## License

Dual-licensed MIT / Apache-2.0. See `LICENSE-MIT` and `LICENSE-APACHE` at the workspace root.
