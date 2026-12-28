# tpt-app-media-qc-rules

The QC rule framework and built-in rule catalogue for
[TPT Media QC](../../README.md) (spec §7). A rule is a small component that
reads an asset's measurements and reports the ways in which it fails the
profile's requirements.

## Rule contract

A rule implements the `QcRule` trait:

| Method | Purpose |
|--------|---------|
| `id()` | Stable rule id, such as `video.black_frames`. |
| `description()` | Human-readable summary and the profile keys that configure it. |
| `capabilities()` | Which pass the rule needs (`Capabilities`, `DecodeRequirement`). |
| `execute(ctx)` | Runs the rule against a `RuleContext` (asset plus `Inspection`). Panics are caught so a single rule cannot abort a batch (spec §21). |

Three principles from the spec shape every rule:

- **Findings only for non-pass outcomes.** A pass is the absence of a finding.
  Aggregation and reports stay simple.
- **Inconclusive over guessing (spec §3.4).** A rule with a missing measurement
  reports `Inconclusive`. It never assumes a value.
- **Measurements, not bytes (spec §3.5).** A rule reads the `Inspection`, never
  the media file. That keeps rules testable against fixtures.

`Capabilities` routes each rule to the metadata-only pass, the decode pass, or
both. The quick scan therefore runs only the metadata rules.

`util` provides the helpers rule authors use: `fail`, `inconclusive`, `info`,
`segment_failures` (for ranges of frames or time) and `container_scanned`.

## Built-in rule catalogue

The ids below are the complete built-in set. `list-rules` in the CLI shows which
ones a given profile enables.

**Container** (`container.*`): `readable`, `container_validity`,
`malformed_metadata`, `duration_consistency`, `bitrate`, `timecode_present`,
`timebase`, `timestamp_continuity`, `unexpected_streams`, `stream_presence`.

**Video** (`video.*`):

- technical: `resolution`, `frame_rate`, `aspect_ratio`, `color_space`,
  `luma_range`, `scan_format` (scan type and field order), `hdr` (HDR and colour
  signalling);
- decoded: `black_frames`, `freeze_frames`, `duplicate_frames`, `corrupt_frames`,
  `dead_pixels`;
- perceptual and screening: `blockiness`, `blur`, `noise`, `photosensitivity`
  (general-flash screening only; spatial patterns are not assessed and no
  compliance is claimed).

**Audio** (`audio.*`): `sample_rate`, `bit_depth`, `channel_layout`, `silence`,
`clipping`, `peak`, `true_peak` (BS.1770-4), `loudness` (EBU R128, ATSC A/85 or
BS.1770 targets), `phase`, `dc_offset`.

**Subtitle** (`subtitle.*`): `presence`, `language` (ISO 639, loose matching),
`timing`, `content`, `duration_match`.

**Voice** (`voice.*`, only with the `voice` feature in the decode crate): `speech`,
`silence`, `speakers`, `speaker_changes`, `transcript`. Their findings are labelled
`[probabilistic]`.

**Custom** (`custom.*`): user-defined threshold rules declared in a profile's
`rules.custom` section. The metric catalogue is closed, and the parser rejects
anything outside it. See the profile crate.

**Plugin** rules are not built in. They come from installed plugins through
[`tpt-app-media-qc-plugin`](../tpt-app-media-qc-plugin/README.md).

## Usage

```rust
use tpt_app_media_qc_profile::Profile;
use tpt_app_media_qc_rules::{build_rules, known_rule_ids};

let profile = Profile::default();
let rules = build_rules(&profile);
assert!(!known_rule_ids().is_empty());
let _ = rules.len();
```

`build_rules` returns only the rules a profile enables. `known_rule_ids` returns
every built-in id, for validation and documentation. Each family also has its own
builder (`build_container_rules`, `build_video_rules`, `build_audio_rules`,
`build_subtitle_rules`) and its own `RULE_IDS` constant.

## Decode coverage

Coverage is explicit. A codec or measurement the decoders cannot reach yields an
`Inconclusive` finding, never a guessed pass. For example, H.264 video, which is
not decoded, leaves the frame-decode rules `Inconclusive`. A video rule also
reports `Inconclusive` when no frames were decoded, rather than counting decode
errors against the event limit.

## Related crates

- [`tpt-app-media-qc-profile`](../tpt-app-media-qc-profile/README.md) — the thresholds
  each rule reads.
- [`tpt-app-media-qc-decode`](../tpt-app-media-qc-decode/README.md) — produces the
  decoded measurements that decode-pass rules need.
- [`tpt-app-media-qc-pipeline`](../tpt-app-media-qc-pipeline/README.md) — runs the
  rules in the engine.
- [`tpt-app-media-qc-test`](../tpt-app-media-qc-test/README.md) — golden tests that
  pin every built-in rule's result.

## Spec references

- §3.4 (Inconclusive over guessing), §3.5 (measurements over bytes), §7 (rules),
  §8 (measurements), §9 (profiles), §21 (failure isolation).

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## License

Dual-licensed MIT / Apache-2.0. See `LICENSE-MIT` and `LICENSE-APACHE` at the workspace root.
