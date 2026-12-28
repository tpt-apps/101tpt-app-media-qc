# Changelog

All notable changes to `tpt-app-media-qc-plugin-sdk` are documented here, per
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). This project adheres
to [Semantic Versioning](https://semver.org/spec/v2.0.0.html). For the full
product history see the workspace [`CHANGELOG.md`](../../CHANGELOG.md).

## [Unreleased]

### Added

- Initial SDK for third-party rule plugins (spec §27), wire protocol version 1.
- `PluginRequest`, `PluginResponse`, `PluginFinding` and `PluginStatus`
  (`pass`, `warn`, `fail`, `inconclusive`) with serde JSON shapes.
- `PluginFinding` constructors (`fail`, `warn`, `inconclusive`) and chainable
  `measured`, `expected`, `on_stream` and `at` helpers.
- `serve` and `serve_with` helpers that read a request, run a handler and write
  the response, returning the process exit code.
- Limits exported as constants: `MAX_RESPONSE_BYTES` (4 MiB) and
  `MAX_FINDINGS` (1000).
- Re-exports of `Asset`, `Stream`, `StreamKind`, `Inspection`, `TimeRange` and
  `Value` from the model crate.
