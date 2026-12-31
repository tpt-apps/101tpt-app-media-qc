# Changelog

All notable changes to `tpt-app-media-qc-report` are documented here, per
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). This project adheres
to [Semantic Versioning](https://semver.org/spec/v2.0.0.html). For the full
product history see the workspace [`CHANGELOG.md`](../../CHANGELOG.md).

## [Unreleased]

### Added

- `build_report` and immutable JSON reports (`write_json_report`, `write_json`)
  carrying the five spec §14.1 integrity fields.
- CSV export (`write_csv`, `WriteCsvOptions`): one row per finding.
- HTML export (`render_html`, `WriteHtmlOptions`): a single readable page.
- PDF export (`render_pdf`, `WritePdfOptions`): built with `lopdf` and base-14
  fonts, with an integrity header, a findings table and automatic pagination.
- `ReportTemplate` with `detailed`, `summary`, `executive` and `audit` layouts
  for HTML, PDF and CSV, and `rule_rollup` for per-rule tables. JSON is always
  complete.
- Staged, atomic output writes using RAII-managed temporary files.

### Changed

- PDF export uses `lopdf` 0.42 (previously 0.36).

### Fixed

- PDF text wrapping measures characters, not bytes, and splits long words only
  on character boundaries. Previously a multi-byte UTF-8 character in a long
  word could panic when split.
