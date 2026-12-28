# tpt-app-media-qc-pipeline

The analysis pipeline for [TPT Media QC](../../README.md) (spec §10, §11). It is
the seam between probe front-ends and the QC rules. It runs a profile's rules
over an asset's `Inspection`, aggregates the findings into a per-asset `QcRun`,
resolves a verdict from the profile's policy, and provides the local job
scheduler and file-to-file comparison.

```text
Asset ──▶ Inspector (metadata pass) ──▶ Inspector (decode pass) ──▶ QcEngine rules
                                                                          │
                              VerdictPolicy ◀── aggregate ◀── QcRun ◀─────┘
```

## Modules and items

| Module | Items | Role |
|--------|-------|------|
| `inspector` | `Inspector` trait, `InspectionLevel`, `NoopInspector`, `arc` | The probe boundary. `inspect_metadata` is the cheap pass; `inspect_decode` refines it with decoded measurements. |
| `engine` | `QcEngine` | Builds rules from a profile and runs them. `check_metadata_only` and `check(asset, level)`. `with_extra_rules` adds rules such as plugin rules. |
| `job` | `Job` | One unit of scheduled work, with `with_level` to choose the inspection depth. |
| `scheduler` | `Scheduler`, `run_jobs`, `SchedulingResult` | Bounded execution over cost-classified jobs (spec §11). Metadata-cost jobs and decode-cost jobs are limited separately. |
| `aggregate` / `run_rules` | `QcRun`, `RuleStatus`, `run_rules`, `aggregate` | Shared rule runner and per-rule status roll-up (spec §6.5). |
| `verdict` | `VerdictPolicy`, `VerdictResolution`, `resolve` | Maps findings to a pass, warn, fail or inconclusive verdict using the profile's fail-on policy. |
| `compare` | `compare`, `CompareTolerances`, `Comparison`, `Difference`, `DifferenceKind` | File-to-file comparison with minor and major significance (spec §15). |

`PipelineResult<T>` is an alias for the core `Result` type.

## Usage

```rust
use std::sync::Arc;
use tpt_app_media_qc_pipeline::{arc, NoopInspector, QcEngine};
use tpt_app_media_qc_profile::Profile;

let profile = Arc::new(Profile::default());
let engine = QcEngine::new(profile, arc(NoopInspector));
let _ = engine.rules.len();
```

`NoopInspector` returns no measurements. Every rule that needs one therefore
reports `Inconclusive` rather than a false pass. Use it for tests, or as a
placeholder while wiring a new inspector. Real runs use
`tpt-app-media-qc-probe` for metadata and `tpt-app-media-qc-decode` for decoded
measurements.

To run several assets concurrently within the configured limits:

```rust
use tpt_app_media_qc_pipeline::{run_jobs, Job};
use tpt_app_media_qc_core::cost::SchedulerLimits;

// let jobs = vec![Job::new("episode-01", asset, profile.clone())];
// let results = run_jobs(&engine, &jobs, &SchedulerLimits::default());
```

Each job's result is independent. One failing asset yields an `Err` for that job
and does not stop the others (spec §21).

## Design notes

- **Two passes, cheap first.** Metadata rules run on every asset. Decode rules run
  only when the job asks for a full scan, which keeps quick scans fast.
- **Verdicts are derived, never stored as truth.** `VerdictResolution` is computed
  from the findings and the policy each time, so changing the policy changes the
  verdict without changing the measurements.
- **Comparison is metadata-level.** `compare` checks container metadata, stream
  counts, codec, resolution, frame rate, scan order, colour space, audio layout,
  loudness and true peak, and measured defect counts. Visual and waveform
  differences are not compared.

## Related crates

- [`tpt-app-media-qc-rules`](../tpt-app-media-qc-rules/README.md) — the rules the
  engine runs.
- [`tpt-app-media-qc-core`](../tpt-app-media-qc-core/README.md) — the cost classes,
  scheduler limits and error type.
- [`tpt-app-media-qc-report`](../tpt-app-media-qc-report/README.md) — renders a
  `QcRun` as a report.
- [`tpt-app-media-qc-cli`](../tpt-app-media-qc-cli/README.md) and
  [`tpt-app-media-qc-tauri`](../tpt-app-media-qc-tauri/README.md) — the two front-ends
  that drive this crate.

## Spec references

- §6.5 (per-rule status), §10 (analysis pipeline), §11 (scheduler), §15
  (comparison), §16 (verdicts and exit codes), §21 (failure isolation).

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## License

Dual-licensed MIT / Apache-2.0. See `LICENSE-MIT` and `LICENSE-APACHE` at the workspace root.
