# Changelog

All notable changes to `tpt-app-media-qc-cli` are documented here, per
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). This project adheres
to [Semantic Versioning](https://semver.org/spec/v2.0.0.html). For the full
product history see the workspace [`CHANGELOG.md`](../../CHANGELOG.md).

## [Unreleased]

### Added

- Initial `tpt-media-qc` binary with the `info`, `check`, `batch`, `compare`,
  `correct`, `list-rules` and `watch` commands.
- Stable exit-code contract (spec §16): `0` pass, `1` warn or inconclusive,
  `2` fail, `3` execution error, `4` asset path not found, `5` profile invalid.
- `check` report outputs: `--json`, `--html`, `--pdf` and `--csv`, with
  `--report-template` (`detailed`, `summary`, `executive`, `audit`) for the
  HTML, PDF and CSV layouts. The JSON report is always complete.
- `compare` with `--json` output and tolerance options. Exit `0` for a match,
  `1` for minor differences and `2` for major differences.
- `correct` for standalone audio: loudness gain and DC-offset removal written
  to a new WAV and re-measured. Gain that would exceed the true-peak ceiling is
  refused, and the input is never modified.
- `watch` with pass, warn and fail routing, optional per-asset JSON reports
  (`--report`), and move-after-write-stabilisation for copied files.
- Global `--plugin-dir` (and `TPT_MEDIA_QC_PLUGIN_DIR`) for third-party rule
  plugins, read only when a profile uses `rules.plugins`.
- `batch` per-file failure isolation, plus `--fail-fast` to stop at the first
  failing asset (spec §21).
- Optional `voice` feature, forwarding to the decode crate, for speech and
  speaker checks (spec §8.8).
- Library surface (`app`, `cli`, `exit`, `probe`, `watch`) so test, benchmark
  and fuzz harnesses can run the CLI in-process.

### Changed

- The `ffprobe` dependency is gone. Container metadata comes from the in-process
  `tpt-app-media-qc-probe` crate, and files outside the royalty-free allow-list
  are refused with exit code `3`.
- The former exit code `6` ("no usable inspector") was removed together with
  the external-inspector path.
