# Changelog

All notable changes to `tpt-app-media-qc-model` are documented here, per
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). This project adheres
to [Semantic Versioning](https://semver.org/spec/v2.0.0.html). For the full
product history see the workspace [`CHANGELOG.md`](../../CHANGELOG.md).

## [Unreleased]

### Added

- Initial model: `Asset`, `Stream`, `StreamKind`, `FieldOrder` and content
  fingerprints; `QcFinding`, `RuleId`, `TimeRange` and `FrameRange`; `Evidence`
  payloads; `Severity` and `VerdictDecision`; rational timecode arithmetic
  (`Rational`, `TimeBase`, `Timecode`, `FrameRate`); the immutable `Report` with
  the five integrity fields.
- `Inspection` measurement blocks for container, video, audio and subtitle
  streams.
- HDR and colorimetry signalling (`HdrMetadata`, `MasteringDisplay`,
  `DynamicRange`): transfer, primaries, matrix, range, ST 2086 mastering
  display, MaxCLL/MaxFALL and Dolby Vision presence.
- Video perceptual statistics (`PerceptualStats`) for blockiness, blur and noise.
- Dead-pixel statistics (`DeadPixelStats`, `DeadPixelCluster`, `DeadPixelKind`).
- Photosensitivity measurements (`FlashMeasurements`, general and red flash
  channels).
- Subtitle cue measurements (`SubtitleMeasurements`).
- Optional voice measurements (`VoiceMeasurements`, `SpeakerTurn`) and
  transcript measurements (`TranscriptMeasurements`).
- `Value`, the generic typed value used by custom thresholds and plugin payloads.
