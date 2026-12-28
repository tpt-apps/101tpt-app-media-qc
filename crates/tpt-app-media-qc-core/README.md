# tpt-app-media-qc-core

Shared primitives for [TPT Media QC](../../README.md). Every other crate in the
workspace depends on this one, so it contains only what is genuinely common:
application identity and version constants, the unified error type, content
fingerprinting, scheduler cost classes, and strict path validation at the
import and export boundaries.

It has no media-format knowledge and no QC logic.

## Modules

| Module | Contents |
|--------|----------|
| `config` | `APP_NAME`, `APP_BIN`, `APP_FAMILY`, `APP_VERSION`, `RULESET_VERSION` and `app_display_version()` for the report integrity fields (spec §14.1). `Version` (`new`, `parse`, `Display`) models a semantic version. |
| `error` | `Error` and `Result<T>`, the unified error type. `internal(message)` builds an internal error. |
| `fingerprint` | `Fingerprint` (SHA-256 of the content, independent of path), with `FingerprintConfig` and `FingerprintStrategy` (spec §6.1). |
| `cost` | `CostClass` (cheap metadata work vs. expensive decode work) and `SchedulerLimits` (spec §11). |
| `path` | `validate_existing_file`, `validate_existing_directory`, `validate_media_file` and `validate_output_path` for media, profile and report paths. |

## Features

| Feature | Effect |
|---------|--------|
| `sqlite` | Adds `rusqlite` conversions. Off by default; `tpt-app-media-qc-store` enables it. |

## Example

```rust
use std::io::Cursor;
use tpt_app_media_qc_core::{config, fingerprint::Fingerprint};

let version = config::app_display_version();
assert!(version.starts_with("TPT Media QC"));

let digest = Fingerprint::from_reader(Cursor::new(b"media-bytes"))?;
assert_eq!(digest.to_hex().len(), 64);
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Design notes

- **Identity is content, not path.** The fingerprint is what cache keys and
  report integrity fields are built from, so moving a file does not invalidate
  its results.
- **Paths are checked at the boundary.** Inputs are canonicalised and output
  paths are validated before anything is written. The report exporters then
  stage output in temporary files and replace the target atomically.
- **`unsafe` is forbidden** across the workspace (`unsafe_code = "forbid"`).

## Related crates

- [`tpt-app-media-qc-store`](../tpt-app-media-qc-store/README.md) — enables the
  `sqlite` feature and the fingerprint types for its cache keys.
- [`tpt-app-media-qc-pipeline`](../tpt-app-media-qc-pipeline/README.md) — uses
  `CostClass` and `SchedulerLimits` for scheduling.

## Spec references

- §6.1 (content fingerprinting), §11 (scheduler cost), §14.1 (integrity fields),
  §19 (caching).

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## License

Dual-licensed MIT / Apache-2.0. See `LICENSE-MIT` and `LICENSE-APACHE` at the workspace root.
