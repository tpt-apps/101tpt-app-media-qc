# Changelog

All notable changes to `tpt-app-media-qc-tauri` are documented here, per
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). This project adheres
to [Semantic Versioning](https://semver.org/spec/v2.0.0.html). For the full
product history see the workspace [`CHANGELOG.md`](../../CHANGELOG.md).

## [Unreleased]

### Added

- Tauri 2 desktop shell (`tpt-media-qc-desktop`) sharing the CLI's inspection
  and QC engine.
- Dashboard, file, folder and drag-and-drop import, bounded job queue controls
  (pause, resume, cancel, retry, report), asset inspector, finding evidence and
  timeline markers.
- Report export to JSON, HTML, PDF and CSV, with the same templates as the CLI.
- Ten bundled delivery profiles, compiled in with `include_str!`: generic,
  EBU R128, ATSC A/85, BT.1702 (576i SDTV), UK HD file delivery, VOD, HDR10,
  premium OTT, online video upload and podcast voice. Custom YAML profiles can
  be loaded from disk.
- Frontend commands: `list_profiles`, `scan_asset`, `expand_media_paths`,
  `export_report` and `open_path`.
- Optional loopback-only local API (`TPT_MEDIA_QC_API=1`), disabled by default,
  with health, profile, job and result endpoints and cooperative cancellation.
- Tag-triggered unsigned release workflow for Windows, macOS and Linux bundles.
