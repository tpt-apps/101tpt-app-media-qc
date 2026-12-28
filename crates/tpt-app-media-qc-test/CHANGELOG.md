# Changelog

All notable changes to `tpt-app-media-qc-test` are documented here, per
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). This project adheres
to [Semantic Versioning](https://semver.org/spec/v2.0.0.html). For the full
product history see the workspace [`CHANGELOG.md`](../../CHANGELOG.md).

## [Unreleased]

### Added

- `MediaFixture` and `FixtureInspector` for deterministic measurement fixtures
  and replay.
- Golden manifest runner (`GoldenManifest`, `run_fixture`, `statuses_of`) with
  regeneration through `MEDIA_QC_UPDATE_GOLDEN=1`, covering every built-in MVP
  rule (spec §24.2). The fixtures are in `tests/fixtures/` and the manifests in
  `tests/golden/`.
- Integration suites in `tests/`: `golden_media`, `integration_engine` (engine to
  JSON, HTML, CSV and PDF round trip), `plugins` and `property_matrix`.
- `qc-bench` performance harness and committed baseline
  (`tests/performance/baseline.md`), spec §20.
- `qc-example-plugin` and `qc-test-plugin` reference plugin binaries.
- Path helpers (`repo_root`, `repo_tests_dir`, `fixtures_dir`, `golden_dir`) for
  locating the workspace test tree.
