# tpt-app-media-qc-report

Report generation for [TPT Media QC](../../README.md) (spec §14). It turns a
pipeline `QcRun` into an immutable `Report` and renders it as JSON, CSV, HTML
and PDF.

Every report carries the five integrity fields (spec §14.1): the asset SHA-256,
the profile SHA-256, the application version, the ruleset version and an
analysis ID. A reader can therefore tell exactly which file, profile and rules
produced a verdict. Output is written to a temporary file and then renamed into
place, so a failed export never leaves a half-written report.

## Outputs

| Function | Format | Layout | Notes |
|----------|--------|--------|-------|
| `build_report` | `Report` struct | Always complete | Builds the immutable report from a `QcRun`. |
| `write_json_report` / `write_json` | JSON | Always complete | Canonical output. Used by the CLI `--json` flag and the watch-folder reports. |
| `write_csv` | CSV | Template-dependent | One row per finding (`WriteCsvOptions`). |
| `render_html` | HTML | Template-dependent | Single self-contained page (`WriteHtmlOptions`). |
| `render_pdf` | PDF | Template-dependent | Paginated, with the integrity header and a findings table, using `lopdf` (0.42) and the base-14 fonts (`WritePdfOptions`). Text that is not Latin-1 is shown as `?`; wrapping works on characters, so multi-byte text cannot panic. |

## Templates

`ReportTemplate` selects the layout for the human-readable outputs:

| Template | Intended reader |
|----------|-----------------|
| `detailed` (default) | The header and every finding. The historical layout. |
| `summary` | The header and only the findings that need attention (anything that is not a pass). |
| `executive` | The verdict and a per-rule roll-up for non-technical readers. No per-finding table. |
| `audit` | Everything in `detailed`, plus the per-rule roll-up and the full integrity and host block, for archiving and dispute resolution. |

`rule_rollup` groups findings by rule for the per-rule tables. A template chooses
which parts of the report a human-facing rendering shows. The report, its verdict
and its integrity fields never change, and the JSON export is always complete.

## Usage

```rust
use tpt_app_media_qc_report::{build_report, write_json_report, ReportTemplate};

let template = ReportTemplate::parse("summary");
assert!(template.is_some());

// let report = build_report(&run, analysis_id, &profile);
// write_json_report(Path::new("out.json"), &report)?;
```

Parsing an unknown template name returns `None`, so front-ends can list the valid
choices and reject anything else.

## Writing safely

- Output paths are validated before anything is written (`tpt-app-media-qc-core`).
- Writes are staged in RAII-managed temporary files and then replaced atomically.
- `report_host_info` records the host the report was produced on, for the audit block.

## Related crates

- [`tpt-app-media-qc-pipeline`](../tpt-app-media-qc-pipeline/README.md) — produces the
  `QcRun` a report is built from.
- [`tpt-app-media-qc-model`](../tpt-app-media-qc-model/README.md) — defines the
  `Report`, `ReportIntegrity` and related types.
- [`tpt-app-media-qc-cli`](../tpt-app-media-qc-cli/README.md) — the `--json`,
  `--html`, `--pdf`, `--csv` and `--report-template` flags.

## Format reference

The JSON schema and template semantics are documented in
[`docs/report-format.md`](../../docs/report-format.md).

## Spec references

- §14 (reports), §14.1 (integrity fields).

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## License

Dual-licensed MIT / Apache-2.0. See `LICENSE-MIT` and `LICENSE-APACHE` at the workspace root.
