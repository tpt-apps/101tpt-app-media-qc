# Changelog

All notable changes to `tpt-app-media-qc-profile` are documented here, per
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). This project adheres
to [Semantic Versioning](https://semver.org/spec/v2.0.0.html). For the full
product history see the workspace [`CHANGELOG.md`](../../CHANGELOG.md).

## [Unreleased]

### Added

- Initial typed profile model with strict YAML parsing (`parse_str`,
  `ProfileError`) and deterministic canonical hashing (`profile_sha256`,
  `per_rule_config_hash`).
- Container, video, audio and subtitle rule configuration.
- Custom threshold rules (`rules.custom`) over a closed metric catalogue, with
  parser rejection of unknown metrics, operators, keys, type mismatches and
  duplicate ids, and a per-rule configuration hash.
- Plugin rule configuration (`rules.plugins`) with reserved-prefix protection.
- `video.hdr` configuration: expected dynamic range, BT.2020 signalling, limited
  range, bit depth, static-metadata presence and MaxCLL/MaxFALL ceilings.
- `video.dead_pixels` and `video.photosensitivity` configuration, and the
  `video.blockiness`, `video.blur` and `video.noise` thresholds.
- Structured `subtitle.*` keys (presence, language, timing, content,
  duration match), replacing the earlier placeholder keys. This is a breaking
  change for profiles that used them.
- `video.scan_format` expectations for scan type and field order.
- Bundled delivery profiles: `broadcast-uk-hd`, `streaming-ott-premium`,
  `streaming-online-upload` and `streaming-podcast-voice`, alongside the
  generic, EBU R128, ATSC A/85, BT.1702 and HDR10 profiles.
