# Changelog

All notable changes to `tpt-app-media-qc-pipeline` are documented here, per
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). This project adheres
to [Semantic Versioning](https://semver.org/spec/v2.0.0.html). For the full
product history see the workspace [`CHANGELOG.md`](../../CHANGELOG.md).

## [Unreleased]

### Added

- `Inspector` boundary with metadata and decode passes, `InspectionLevel`,
  `NoopInspector` and the `arc` helper.
- `QcEngine` with `check_metadata_only`, `check` and `with_extra_rules`.
- `QcRun`, `RuleStatus`, `run_rules` and `aggregate` for finding normalisation,
  per-rule status and status counts.
- `VerdictPolicy` and `VerdictResolution` for fail-on severity mapping and QC
  verdict resolution.
- Bounded `Scheduler`, `run_jobs` and `Job`, with cost-class concurrency for
  metadata and decode-based work.
- `compare` module for file-to-file delivery comparison with tolerances and
  minor and major significance, used by the CLI `compare` command.
- Per-job failure isolation: a corrupt asset fails its own job without ending
  the batch.
