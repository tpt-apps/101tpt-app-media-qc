# Changelog

All notable changes to `tpt-app-media-qc-plugin` are documented here, per
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). This project adheres
to [Semantic Versioning](https://semver.org/spec/v2.0.0.html). For the full
product history see the workspace [`CHANGELOG.md`](../../CHANGELOG.md).

## [Unreleased]

### Added

- Initial plugin host (spec §27): discovery of `<dir>/<plugin>/plugin.json`
  manifests, bounded to 256 plugins, with per-plugin failures reported as
  warnings rather than aborting discovery.
- Manifest schema 1 with strict validation: unknown keys rejected, protocol
  version match, id and rule-id rules, reserved-prefix protection, 1–64 rules,
  `timeout_ms` up to 300 000, bounded args, 256 KiB manifest limit.
- Command resolution that confines path-like commands to the plugin folder
  (no `..`, no absolute paths, must be a file inside the folder); bare names
  are resolved through `PATH`.
- `PluginRegistry::build_rules`, which adapts plugin rules to `QcRule` for the
  rules a profile lists under `rules.plugins`, and fails with a list of every
  missing rule.
- Capability routing from the manifest: `decode: none` runs in quick scans,
  `decode: stream` is skipped as `Inconclusive` in quick scans.
- Contained out-of-process execution: cleared environment, plugin folder as
  working directory, kill on timeout, 4 MiB response cap, 2 KiB stderr capture,
  1000-finding cap, 2000-character messages with control characters removed.
- Every plugin failure (crash, non-zero exit, timeout, oversized or malformed
  response, protocol mismatch) becomes an `Inconclusive` finding.

### Security

- Profiles name rule ids only. The executable always comes from the operator's
  plugin directory. Plugins are not sandboxed; the documented trust decision is
  installing them.
