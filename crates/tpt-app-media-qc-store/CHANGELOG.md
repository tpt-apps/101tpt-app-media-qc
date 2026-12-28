# Changelog

All notable changes to `tpt-app-media-qc-store` are documented here, per
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). This project adheres
to [Semantic Versioning](https://semver.org/spec/v2.0.0.html). For the full
product history see the workspace [`CHANGELOG.md`](../../CHANGELOG.md).

## [Unreleased]

### Added

- SQLite store (`Store::open`, `Store::in_memory`) with WAL mode, foreign keys
  and versioned schema migrations (`SCHEMA_VERSION`).
- Tables for projects, assets, fingerprints, profiles, jobs, findings, report
  metadata, rule cache, watch folders and preferences.
- Asset and fingerprint registration and lookup by SHA-256.
- Job lifecycle (`create_job`, `start_job`, `complete_job`, `fail_job`,
  `cancel_job`) with `JobStatus`, and findings per job.
- Profile storage keyed by profile SHA-256, with lookup by name.
- Per-rule analysis cache (spec §19): `cache_get`, `cache_put` and
  `cache_clear_rule`, keyed on fingerprint, application version, ruleset version,
  profile hash and per-rule configuration hash. Retuning one rule invalidates
  only that rule.
- Typed preferences (`set_pref`, `get_pref`, `delete_pref`).
- Original media is never stored; only paths and fingerprints are kept.
