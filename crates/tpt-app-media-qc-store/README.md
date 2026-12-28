# tpt-app-media-qc-store

SQLite persistence for [TPT Media QC](../../README.md) local state (spec §18
and §19). It stores projects, assets, fingerprints, QC jobs, profiles, results,
findings, report metadata, watch folders and preferences in one local database,
and implements the per-rule analysis cache.

**Original media is never stored.** The database holds paths, content
fingerprints and results. The media itself stays where it is.

## Database

- Single SQLite file, or an in-memory database for tests.
- WAL journal mode and foreign keys enabled.
- Versioned schema, migrated on open by `schema::migrate`. The current version is
  `SCHEMA_VERSION`.

| Table | Holds |
|-------|-------|
| `meta` | Schema and store metadata. |
| `projects` | Named groupings of assets and jobs. |
| `assets` | Asset path, size, modified time and fingerprint link. |
| `fingerprints` | Content fingerprints by SHA-256, with their strategy. |
| `profiles` | Stored profiles keyed by their SHA-256. |
| `jobs` | QC jobs and their status (`JobStatus`). |
| `findings` | Findings produced by a job. |
| `report_metadata` | Report paths and integrity fields for generated reports. |
| `rule_cache` | Cached per-rule results (spec §19). |
| `preferences` | Typed user preferences. |
| `watch_folders` | Watch-folder configurations. |

## Analysis cache

Results are cached per rule. A cache key combines:

- the asset fingerprint,
- the application version,
- the ruleset version,
- the profile hash,
- the **per-rule** configuration hash.

Changing one rule's threshold therefore invalidates only that rule's entries. A
rule with no configuration hash (`per_rule_config_hash` returns `None`) is never
cached. `cache_clear_rule` removes one rule's entries on demand.

## Usage

```rust
let store = tpt_app_media_qc_store::Store::in_memory()?;
assert_eq!(store.schema_version(), tpt_app_media_qc_store::schema::SCHEMA_VERSION);
# Ok::<(), tpt_app_media_qc_store::error::Error>(())
```

To open a file-backed store, use `Store::open(path)`. Jobs are tracked through
`create_job`, `start_job`, `complete_job`, `fail_job` and `cancel_job`. Their
findings are read with `findings_for_job`.

## API overview

| Area | Methods |
|------|---------|
| Store | `open`, `in_memory`, `conn`, `schema_version` |
| Assets | `register_asset`, `asset_by_fingerprint`, `register_fingerprint`, `asset_count` |
| Projects | `create_project`, `project`, `projects`, `project_job_count` |
| Jobs | `create_job`, `start_job`, `complete_job`, `fail_job`, `cancel_job`, `job`, `jobs`, `findings_for_job` |
| Profiles | `put_profile`, `profile_by_sha256`, `profile_by_name`, `profiles` |
| Cache | `cache_get`, `cache_put`, `cache_clear_rule` |
| Preferences | `set_pref`, `get_pref`, `delete_pref` |

`StoredAsset`, `StoredProfile`, `Project`, `JobRecord`, `JobStatus` and `CacheKey`
are the row and key types. `error::Error` wraps store failures.

## Design notes

- **Local only.** The store opens files on the user's machine. Nothing is sent
  anywhere.
- **Schema changes go through versioned migrations only,** in `schema.rs`.
- **Caching is an optimisation, not a source of truth.** A cache miss always
  falls back to a full run, and a cached result is never trusted without a
  matching key.

## Related crates

- [`tpt-app-media-qc-profile`](../tpt-app-media-qc-profile/README.md) — the profile
  and per-rule hashes used in cache keys.
- [`tpt-app-media-qc-core`](../tpt-app-media-qc-core/README.md) — fingerprint types
  and the `sqlite` feature this crate enables.
- [`tpt-app-media-qc-tauri`](../tpt-app-media-qc-tauri/README.md) — the desktop app
  that stores its projects, jobs and preferences here.

## Spec references

- §18 (local state), §19 (analysis cache).

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## License

Dual-licensed MIT / Apache-2.0. See `LICENSE-MIT` and `LICENSE-APACHE` at the workspace root.
