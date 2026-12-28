# tpt-app-media-qc-cli

Command-line interface for [TPT Media QC](../../README.md) (spec §13, §14,
§15, §16, §21). The `tpt-media-qc` binary runs quality control against
versioned profiles from a terminal or a script, and its exit codes are a stable
contract for automation.

The library target exposes the argument model and run loop, so the test,
benchmark and fuzz harnesses can drive the CLI in-process without spawning it.

## Commands

| Command | Purpose |
|---------|---------|
| `info` | Print container and stream metadata for a file. An optional profile only affects how deep the inspection goes. |
| `check` | QC one file against a profile. Writes JSON, HTML, PDF and/or CSV reports. |
| `batch` | QC files and folders recursively, writing one JSON report per asset. |
| `compare` | Compare two files on metadata, streams, loudness and defect counts. |
| `correct` | Write a loudness-corrected or DC-free copy of a standalone audio file. |
| `list-rules` | List the rules a profile enables, including installed plugin rules. |
| `watch` | Monitor a folder and route each arrival to pass, warn or fail folders. |

Run `tpt-media-qc <command> --help` for every option.

## Exit codes

These codes are stable (spec §16). Scripts should branch on them, not on
message text.

| Code | Meaning |
|------|---------|
| `0` | Pass. For `compare`: the files match within tolerance. |
| `1` | Warn. Also used when the verdict is `Inconclusive`. For `compare`: minor differences only. |
| `2` | Fail. For `compare`: at least one major difference. |
| `3` | Execution error: unreadable input, unsupported format, probe or I/O failure. |
| `4` | Asset path not found. |
| `5` | Profile missing or invalid, or a profile names a plugin rule that is not installed. |

One corrupt asset never aborts a batch or a watch session (spec §21). Its
failure is recorded and the remaining files still run; the batch exit code is
the most severe result seen.

## Quick start

```sh
# Inspect a file (no profile)
tpt-media-qc info episode-01.mov

# QC with the bundled generic profile; write JSON and a summary HTML report
tpt-media-qc check --profile profiles/generic/generic.yaml \
  --json out.json --html out.html episode-01.mov

# Metadata-only scan, skipping decode-based measurements
tpt-media-qc check --quick --profile profiles/generic/generic.yaml episode-01.mov

# Choose a report layout for HTML, PDF and CSV (detailed, summary, executive, audit)
tpt-media-qc check -p profiles/broadcast/ebu-r128.yaml \
  --pdf out.pdf --report-template executive episode-01.mov

# Batch-analyse a folder, one JSON report per asset
tpt-media-qc batch --profile profiles/generic/generic.yaml \
  --input ./incoming --output ./reports

# Compare two deliveries: exit 0 = match, 1 = minor, 2 = major differences
tpt-media-qc compare master_v1.mov master_v2.mov --json diff.json

# List the rules a profile enables
tpt-media-qc list-rules --profile profiles/generic/generic.yaml

# Load third-party rule plugins from a directory
tpt-media-qc --plugin-dir ./plugins check -p profile-with-plugins.yaml episode-01.mov

# Watch a folder and route arrivals into pass/warn/fail directories
tpt-media-qc watch --input ./incoming --pass ./ok --warn ./review --fail ./reject \
  --report ./reports
```

## Report output

`check` writes any combination of:

- `--json` — the immutable JSON report. It is always complete, whatever the
  template.
- `--html` — a single-page HTML report.
- `--pdf` — a paginated PDF with the integrity header and findings table.
- `--csv` — one row per finding.

`--report-template` (`detailed` by default, or `summary`, `executive`, `audit`)
changes the layout of the HTML, PDF and CSV outputs only. Use `--quiet` to
suppress per-finding terminal output and print the summary and verdict only.

## Plugin directory

`--plugin-dir DIR` (global; also `TPT_MEDIA_QC_PLUGIN_DIR`) names the folder
that holds installed rule plugins. It is read only when the profile uses
`rules.plugins`. See [`docs/plugin-sdk.md`](../../docs/plugin-sdk.md).

## Watch folders

`watch` monitors `--input` recursively. Files already in the folder are scanned
when it starts. A new file is scanned once its copy has stopped growing, then
moved into the `--pass`, `--warn` or `--fail` folder according to its verdict.
With `--report DIR`, each asset also gets a JSON report.

## Example (in-process)

```rust
use clap::Parser;
use tpt_app_media_qc_cli::Cli;

let cli = Cli::try_parse_from(["tpt-media-qc", "list-rules"])?;
let _ = cli.command;
# Ok::<(), clap::Error>(())
```

To run the whole CLI in-process, call `tpt_app_media_qc_cli::run(cli)`, which
returns the process exit code.

## Modules

| Module | Contents |
|--------|----------|
| `cli` | `Cli` and `Command` argument model (clap). |
| `app` | `run` and the per-command implementations. |
| `exit` | Exit-code constants and the verdict-to-exit-code mapping. |
| `probe` | `HybridInspector`, the inspector used for file scans. |
| `watch` | `WatchConfig` and `run_watch` for watch-folder sessions. |

## Features

| Feature | Effect |
|---------|--------|
| `voice` | Enables speech and speaker analysis for `rules.voice` (spec §8.8) by forwarding to the decode crate's `voice` feature. Off by default. |

```sh
cargo build -p tpt-app-media-qc-cli --features voice
```

## Related crates

- [`tpt-app-media-qc-pipeline`](../tpt-app-media-qc-pipeline/README.md) — the QC
  engine, scheduler and comparison that these commands call.
- [`tpt-app-media-qc-profile`](../tpt-app-media-qc-profile/README.md) — profile
  parsing and hashing.
- [`tpt-app-media-qc-report`](../tpt-app-media-qc-report/README.md) — JSON, HTML,
  PDF and CSV output.
- [`tpt-app-media-qc-tauri`](../tpt-app-media-qc-tauri/README.md) — the desktop
  application, which reuses the same engine.

## Spec references

- §13 (watch folders), §14 (reports), §15 (comparison), §16 (CLI and exit codes),
  §21 (failure isolation).

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## License

Dual-licensed MIT / Apache-2.0. See `LICENSE-MIT` and `LICENSE-APACHE` at the workspace root.
