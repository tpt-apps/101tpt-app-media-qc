# Changelog

All notable changes to `tpt-app-media-qc-decode` are documented here, per
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). This project adheres
to [Semantic Versioning](https://semver.org/spec/v2.0.0.html). For the full
product history see the workspace [`CHANGELOG.md`](../../CHANGELOG.md).

## [Unreleased]

### Added

- Kinetix AV1 and VP9 video adapter (`KinetixVideoInspector`) over MP4/ISO-BMFF,
  Matroska/WebM and MPEG-TS, with black, freeze and duplicate-frame ranges,
  decode-error counting, luma statistics, dead-pixel clusters and flash
  screening.
- Perceptual video measurements: blockiness, blur and noise. Frames too flat to
  carry evidence are excluded, so flat content reports `Inconclusive`.
- MPEG-TS video decode for broadcast and HLS segments, with codec identity taken
  from the PMT registration descriptor. H.264 elementary streams stay unsupported.
- Cadence WAV, AIFF/AIFC and FLAC audio adapter (`CadenceAudioInspector`) with
  silence, clipping, sample peak, stereo phase and DC-offset measurements.
- BS.1770-4 true peak (4× oversampling) and gated integrated loudness, plus EBU
  Tech 3342 loudness range. Audio shorter than 3 s reports loudness range as
  unmeasured.
- `correct` module for loudness gain and DC-offset removal on standalone audio,
  with the true-peak ceiling enforced.
- `transcript` module for word-error-rate comparison against sidecar transcripts.
- Optional `voice` feature for speech detection and speaker clustering, capped at
  one hour of audio.
- Strict-mode contract: undecodable or unsupported coverage reports
  `Inconclusive`, never a guessed result.
- 512 MiB in-memory demux bound (`DEFAULT_MAX_DECODE_INPUT_BYTES`).
- In-process Opus decode for audio embedded in MP4/MOV, Matroska/WebM and
  MPEG-TS (mono and stereo, Kinetix demux plus Cadence Opus decode), so embedded
  Opus gets silence, clipping, peak and loudness measurements. Other channel
  counts are reported as unsupported. MPEG-TS control headers and trim fields are
  stripped before decoding; pre-skip and trim are not applied.

### Removed

- H.264 video decoding (`tpt-kinetix-h264`), to avoid AVC patent-licensing
  exposure. Undecoded video reports `Inconclusive` for its frame-decode rules.
