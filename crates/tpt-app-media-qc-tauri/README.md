# tpt-app-media-qc-tauri

The native desktop application for [TPT Media QC](../../README.md) (spec §12),
built with Tauri 2. It is a thin shell: the QC engine, rules, profiles and
reports all come from the same crates the CLI uses, so the two front-ends cannot
disagree about a verdict.

## Features

- **Dashboard** of recent projects, jobs and verdicts.
- **Import** by file picker, folder picker or drag and drop. Folders are expanded
  recursively to the supported media types.
- **Bounded job queue** with pause, resume, cancel, retry and report actions.
- **Asset inspector** showing the metadata and measurements for one file.
- **Finding evidence and timeline markers**, so a failure can be located in time.
- **Report export** to JSON, HTML, PDF and CSV, with the same layout templates as
  the CLI.
- **Bundled profiles**, plus custom YAML profiles loaded from disk.

Media scanning runs on Tauri's blocking worker pool, so the interface stays
responsive during a long analysis. Paths are validated and report writes are
staged and replaced atomically, exactly as in the CLI.

## Bundled profiles

Ten profiles are compiled into the binary with `include_str!`, so the app runs
without any files beside it:

| Profile file | Purpose |
|--------------|---------|
| `profiles/generic/generic.yaml` | General-purpose checks. The default. |
| `profiles/broadcast/ebu-r128.yaml` | EBU R128 loudness delivery. |
| `profiles/broadcast/atsc-a85.yaml` | ATSC A/85 loudness delivery. |
| `profiles/broadcast/bt-1702.yaml` | 576i25 SDTV, interlaced, with EBU R128 audio. |
| `profiles/broadcast/uk-hd-file-delivery.yaml` | UK HD file delivery. |
| `profiles/streaming/vod.yaml` | Video-on-demand delivery. |
| `profiles/streaming/hdr10.yaml` | HDR10 delivery. |
| `profiles/streaming/ott-premium.yaml` | Premium OTT delivery. |
| `profiles/streaming/online-video-upload.yaml` | Online video upload. |
| `profiles/streaming/podcast-voice.yaml` | Voice and podcast audio. |

Bundled values are indicative and make no conformance claim. Load a custom
profile for a specific client delivery.

## Development and bundling

```sh
# Run the native shell
cargo run --manifest-path crates/tpt-app-media-qc-tauri/Cargo.toml --bin tpt-media-qc-desktop

# Build a local release bundle
cargo tauri build --config crates/tpt-app-media-qc-tauri/tauri.conf.json
```

Release bundles for Windows, macOS and Linux are produced by the tag-triggered
workflow in `.github/workflows/release.yml`. The workflow creates an unsigned
draft GitHub Release.

## Commands exposed to the frontend

| Command | Purpose |
|---------|---------|
| `list_profiles` | Lists the bundled profiles. |
| `scan_asset` | Runs QC on one asset against a profile, with optional quick mode. |
| `expand_media_paths` | Expands files and folders to supported media paths. |
| `export_report` | Writes a report in the chosen format and template. |
| `open_path` | Opens a file or folder in the system shell. |

The frontend holds no analysis logic. It calls these commands and renders the
results.

## Optional local API

Setting `TPT_MEDIA_QC_API=1` starts a loopback-only HTTP API. It is disabled by
default. It provides health, profile, job and result endpoints with cooperative
cancellation, and it refuses non-loopback addresses. Requests are size-limited.
The server binds to an ephemeral loopback port chosen by the operating system.

## Source layout

| Path | Contents |
|------|----------|
| `src/lib.rs` | Commands, `ProfileInfo`, `DesktopRun` and the `run` entry point. |
| `src/local_api.rs` | `LocalApi` (`from_env`, `bind`, `serve`) and `ApiServer`. |
| `src/main.rs` | Binary entry point for `tpt-media-qc-desktop`. |
| `ui/` | Frontend assets, including the browser demo in `ui/demo/`. |
| `capabilities/` | Tauri capability permissions for the webview. |
| `tauri.conf.json` | Window, bundle and build configuration. |

## Related crates

- [`tpt-app-media-qc-cli`](../tpt-app-media-qc-cli/README.md) — the command-line
  front-end over the same engine.
- [`tpt-app-media-qc-pipeline`](../tpt-app-media-qc-pipeline/README.md) — the engine
  and job scheduler this shell drives.
- [`tpt-app-media-qc-store`](../tpt-app-media-qc-store/README.md) — projects, jobs and
  preferences.
- [`tpt-app-media-qc-report`](../tpt-app-media-qc-report/README.md) — report formats.

## Spec references

- §12 (desktop app), §13 (watch and queue), §14 (reports), §17 (local API), §18
  (local state).

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## License

Dual-licensed MIT / Apache-2.0. See `LICENSE-MIT` and `LICENSE-APACHE` at the workspace root.
