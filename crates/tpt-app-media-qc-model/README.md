# tpt-app-media-qc-model

The QC domain model for [TPT Media QC](../../README.md) (spec §6). It is the
vocabulary that every other layer speaks: assets and streams, measurements,
findings and evidence, timecodes, severities, verdicts and the immutable
report.

The crate is pure data. It has no I/O, no rule logic and no format parsing.
Every type is `serde`-serialisable, which is what makes reports, plugin
requests and the store's cache deterministic.

## Modules

| Module | Key types | Spec |
|--------|-----------|------|
| `asset` | `Asset`, `AssetId`, `AssetFingerprint`, `Stream`, `StreamId`, `StreamKind`, `FieldOrder` | §6.1–§6.2 |
| `inspection` | `Inspection` and its measurement blocks: `ContainerInspection`, `VideoMeasurements`, `PerceptualStats`, `DeadPixelStats`, `HdrMetadata`, `AudioMeasurements`, `SubtitleMeasurements`, `FlashMeasurements`, `VoiceMeasurements`, `TranscriptMeasurements` | §6, §8 |
| `finding` | `QcFinding`, `RuleId`, `TimeRange`, `FrameRange` | §6 |
| `evidence` | `Evidence`, `EvidenceKind`, `EvidencePayload`: structured data attached to a finding | §6 |
| `severity` | `Severity`, `VerdictDecision` (`Pass`, `Warn`, `Fail`, `Inconclusive`) | §6.5 |
| `time` | `Rational`, `TimeBase`, `Timecode`, `FrameRate`, `DurationSeconds` | §6 |
| `value` | `Value`: a generic typed value for thresholds, measured values and plugin payloads | §6 |
| `report` | `Report`, `ReportIntegrity`, `AppInfo`, `HostInfo`, `ProfileRef`, `AnalysisId`, `StatusCounts` | §14.1 |

## Design rules

- **Measurements, not bytes.** Rules read an `Inspection`. Pinning measurements
  lets a golden test run the full engine without encoded media.
- **Absence is explicit.** Missing measurements are `Option`s, so a rule can
  report `Inconclusive` instead of guessing (spec §3.4).
- **Findings only for non-pass outcomes.** The model has no "pass" finding; a
  pass is the absence of one.
- **Serialisable.** The data types derive serde, so reports, plugin requests and
  cache keys can be built from the same data each time.

## Example

```rust
use tpt_app_media_qc_model::severity::VerdictDecision;
use tpt_app_media_qc_model::time::Rational;

let rate = Rational::new(30000, 1001).expect("valid rate");
assert!((rate.value() - 29.97).abs() < 0.01);
assert!(VerdictDecision::Pass < VerdictDecision::Fail);
```

## Related crates

- [`tpt-app-media-qc-pipeline`](../tpt-app-media-qc-pipeline/README.md) — builds
  `Inspection`s through its `Inspector` boundary and aggregates findings.
- [`tpt-app-media-qc-rules`](../tpt-app-media-qc-rules/README.md) — reads
  measurements and emits `QcFinding`s.
- [`tpt-app-media-qc-report`](../tpt-app-media-qc-report/README.md) — renders the
  `Report` type.
- [`tpt-app-media-qc-plugin-sdk`](../tpt-app-media-qc-plugin-sdk/README.md) —
  re-exports the asset and inspection types for plugin authors.

## Spec references

- §3.4 (Inconclusive over guessing), §3.5 (measurements over bytes), §6 (QC
  model), §6.5 (status per rule), §14.1 (report integrity).

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## License

Dual-licensed MIT / Apache-2.0. See `LICENSE-MIT` and `LICENSE-APACHE` at the workspace root.
