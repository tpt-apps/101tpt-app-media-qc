# Changelog

All notable changes to `tpt-app-media-qc-probe` are documented here, per
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). This project adheres
to [Semantic Versioning](https://semver.org/spec/v2.0.0.html). For the full
product history see the workspace [`CHANGELOG.md`](../../CHANGELOG.md).

## [Unreleased]

### Added

- Initial in-process container inspector, `NativeInspector`, implementing the
  pipeline `Inspector` metadata pass.
- Content-based container detection (`sniff`) for ISO-BMFF (MP4/M4V/MOV),
  Matroska/WebM, MPEG-TS, WAV, AIFF/AIFC, FLAC and Ogg.
- Royalty-free codec allow-list (`codec`): AV1, VP9, Opus, Vorbis, FLAC and
  PCM video/audio, plus WebVTT, SRT, ASS/SSA, `wvtt` and `tx3g` subtitles.
  Any other audio or video codec is refused before its bitstream is read.
- `Stream::index` ordering contract with `native_id` so decode adapters can
  locate the same track.
- HDR and colour signalling read from container metadata (`hdr`): primaries,
  transfer and matrix names, ST 2086 mastering display, MaxCLL/MaxFALL.
- Subtitle cue reading with a 100 000-cue cap per stream.
- Damaged files in supported containers are reported as `Corrupt` container
  validity rather than as errors.
- `dump` example that prints the full `Inspection` for a file as JSON.
- Fragmented MP4 (CMAF/DASH) timing from `moof`/`traf`/`tfhd`/`tfdt`/`trun`
  headers: frame rate, bitrate, duration and timeline gaps for tracks whose
  `moov` sample tables are empty. `mdat` payloads are skipped, oversized `moof`
  boxes are not loaded, and a truncated fragment is `Corrupt`.
- AV1 in MPEG-TS without a registration descriptor (stream type `0x06`): the
  stream is AV1 only when its payload opens with a temporal delimiter and parses
  as AV1. Other private data stays unsupported.
- FLAC truncation checks: SEEKTABLE points must lie inside the file and start a
  frame with a valid CRC-8 header. Ogg truncation checks walk page headers for
  cut-short pages, lost sync, skipped page sequence numbers and a missing
  end-of-stream page.

### Changed

- Replaces the external `ffprobe` as the container-metadata source. No external
  tool is needed for quick or full scans. Frame rate now comes from sample
  timing rather than a declared value.
- Files outside the allow-list are refused with `unsupported: <what was found>`
  (CLI exit code 3) instead of being scanned by an external tool.

### Known gaps

- `ctts` composition offsets and edit lists are not read yet.
- Fragmented MP4 sample data is not read, so fragment decoding depends on the
  demuxer.
