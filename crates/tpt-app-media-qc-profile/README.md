# tpt-app-media-qc-profile

Human-readable, versioned, deterministic QC profiles for
[TPT Media QC](../../README.md) (spec §9). A profile selects which rules run,
sets their thresholds, and defines the verdict policy. The same YAML always
produces the same typed model and the same hash.

- **`parse_str`** validates the YAML and returns a typed `Profile`. It rejects
  unknown keys, unknown metrics and duplicate ids, so a typo fails loudly.
- **The canonical form** of the typed model is what gets hashed. Comments,
  key order and whitespace in the YAML do not change the hash.
- **`profile_sha256`** and **`per_rule_config_hash`** feed the report integrity
  fields and the per-rule analysis cache (spec §14.1, §19). Changing one rule's
  threshold invalidates only that rule's cached results.

For the file format, see [`docs/profile-format.md`](../../docs/profile-format.md).

## Model

A `Profile` has a `name`, a `version`, a `rules` section and a `policy`.

| Section | Typed configuration |
|---------|---------------------|
| `rules.container` | `ContainerRules`: readability, validity, duration, bitrate, timecode, timebase, timestamp continuity, stream presence and unexpected streams. |
| `rules.video` | `VideoRules`: resolution, frame rate, aspect ratio, luma range, colour space, scan format, HDR (`HdrRule`), photosensitivity, dead pixels, and the perceptual `BlockinessRule`, `BlurRule` and `NoiseRule`. |
| `rules.audio` | `AudioRules`: sample rate, bit depth, channel layout, loudness (`LoudnessStandard`, `LoudnessRule`), dB thresholds, and the silence, clipping, peak and phase thresholds. |
| `rules.subtitle` | Presence, language, timing, content and duration-match settings. |
| `rules.custom` | `CustomRule`s: user threshold rules over a closed metric catalogue (`MetricKind`). |
| `rules.plugins` | `PluginRuleConfig`s: rule ids provided by installed plugins, with their `config`. |
| `policy` | `Policy`: the severity at which a verdict fails (`VerdictPolicy` in the pipeline). |

Plugin rule ids must follow `<plugin>.<name>`. The ids in `RESERVED_RULE_PREFIXES`
belong to the built-in families, so no plugin can shadow them (`valid_plugin_rule_id`).

## Custom rules

A custom rule compares one measured metric with a value, without writing code:

```yaml
rules:
  custom:
    - id: custom.min_video_bitrate
      scope: video
      metric: bitrate
      op: ">="
      value: 10000000
      severity: error
      message: "Video must be at least 10 Mb/s"
```

The parser checks `scope`, `metric`, `op` and `value` against the catalogue.
Operators include comparisons and `in`/`not_in` over lists. A metric that is
missing for an asset gives `Inconclusive`, not a pass. See
[`profiles/examples/custom-rules.yaml`](../../profiles/examples/custom-rules.yaml).

## Usage

```rust
use tpt_app_media_qc_profile::{parse_str, profile_sha256};

let yaml = std::fs::read_to_string("profiles/generic/generic.yaml")?;
let profile = parse_str(&yaml)?;
println!("{} v{}: {}", profile.name, profile.version, profile_sha256(&profile));
# Ok::<(), Box<dyn std::error::Error>>(())
```

`Profile::default()` gives an empty profile, which
is useful for tests.

## Bundled profiles

Profiles ship in the workspace `profiles/` folder, and the desktop app bundles
them:

| Folder | Profiles |
|--------|----------|
| `generic/` | `generic.yaml` — general-purpose metadata and technical checks. |
| `broadcast/` | `ebu-r128.yaml`, `atsc-a85.yaml`, `bt-1702.yaml` (576i SDTV), `uk-hd-file-delivery.yaml`. |
| `streaming/` | `vod.yaml`, `hdr10.yaml`, `ott-premium.yaml`, `online-video-upload.yaml`, `podcast-voice.yaml`. |
| `examples/` | `client-delivery.yaml`, `custom-rules.yaml`. |

Bundled values are indicative. They are not a conformance claim for any
broadcaster or platform. Copy one and set the values your delivery specification
requires.

## Design rules

- **Strict parsing.** Unknown keys and out-of-range values are errors, not warnings.
- **Hashes cover meaning, not formatting.** The canonical YAML is hashed.
- **Profiles name rules, not programs.** A profile can reference a plugin rule,
  but the executable comes from the operator's plugin directory.

## Related crates

- [`tpt-app-media-qc-rules`](../tpt-app-media-qc-rules/README.md) — builds the rules
  this model configures.
- [`tpt-app-media-qc-store`](../tpt-app-media-qc-store/README.md) — caches results
  keyed on the hashes produced here.
- [`tpt-app-media-qc-plugin`](../tpt-app-media-qc-plugin/README.md) — resolves the
  plugin rule ids named in `rules.plugins`.

## Spec references

- §9 (profiles), §14.1 (integrity), §19 (cache keys).

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## License

Dual-licensed MIT / Apache-2.0. See `LICENSE-MIT` and `LICENSE-APACHE` at the workspace root.
