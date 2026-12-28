# Changelog

All notable changes to `tpt-app-media-qc-rules` are documented here, per
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). This project adheres
to [Semantic Versioning](https://semver.org/spec/v2.0.0.html). For the full
product history see the workspace [`CHANGELOG.md`](../../CHANGELOG.md).

## [Unreleased]

### Added

- Rule framework: the `QcRule` trait, `Capabilities`, `DecodeRequirement`,
  `RuleDescription`, `RuleContext` and `RuleResult`, with panic isolation per rule.
- Container rule family: readability, validity, malformed metadata, duration
  and bitrate consistency, timecode presence and timebase, timestamp continuity,
  unexpected streams and stream presence.
- Video rule family: resolution, frame rate, aspect ratio, luma range,
  colour-space and HDR signalling (`video.hdr`), scan format and field order
  (`video.scan_format`), black, freeze, duplicate and corrupt frames, dead pixels
  (`video.dead_pixels`), photosensitivity screening (`video.photosensitivity`),
  and no-reference perceptual metrics `video.blockiness`, `video.blur` and
  `video.noise`.
- Audio rule family: sample rate, bit depth, channel layout, silence, clipping,
  peak, true peak, loudness (EBU R128, ATSC A/85 and BS.1770), phase and DC offset.
- Subtitle rule family: `subtitle.presence`, `subtitle.language`,
  `subtitle.timing`, `subtitle.content` and `subtitle.duration_match`. These run
  in the metadata pass without decoding picture or samples.
- Custom threshold rules (`custom.*`) built from the profile's `rules.custom`.
- Voice rule family (`voice.*`, with the `voice` feature): speech, silence,
  speakers, speaker changes and transcript, labelled `[probabilistic]`.
- `build_rules` and `known_rule_ids` for building and listing the catalogue.
- `Inconclusive` on missing measurements throughout, including when a video rule
  decodes zero frames.

### Changed

- Subtitle placeholder rules were replaced by the structured `subtitle.*` set.
  This is a breaking change for profiles that used the old keys.
