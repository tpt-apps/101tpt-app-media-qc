# tpt-app-media-qc-test

Shared test utilities and the golden-test harness for
[TPT Media QC](../../README.md) (spec §24). This crate is the harness side of the
workspace-root `tests/` suites. It is not published for use in QC pipelines. It
exists to keep the product's behaviour pinned.

## What it provides

| Item | Purpose |
|------|---------|
| `MediaFixture` | An asset plus the `Inspection` a probe would have produced for it. |
| `FixtureInspector` | An `Inspector` that replays a fixture's measurements. |
| `run_fixture` | Runs a profile over a fixture and returns the `QcRun`. |
| `load_profile` | Loads one of the bundled profiles by name. |
| `GoldenManifest` | The expected per-rule statuses for a fixture (spec §24.2). |
| `statuses_of` | Reduces a run to the status map that a manifest records. |
| `golden_manifest_paths` | Lists the committed golden manifests. |
| `repo_root`, `repo_tests_dir`, `fixtures_dir`, `golden_dir` | Paths into the workspace `tests/` tree. |
| `UPDATE_GOLDEN_ENV` | `MEDIA_QC_UPDATE_GOLDEN`, the variable that regenerates manifests. |

Rules consume measurements, not bytes (spec §3.5). Pinning measurements
therefore exercises the whole rule engine without encoded media. Encoded AV1,
VP9 and WAV coverage is generated inside the tests themselves.

## Test suites

The suites run with `cargo test --workspace` and live in `tests/`:

| File | Covers |
|------|--------|
| `golden_media.rs` | Every built-in rule against its golden manifest. |
| `integration_engine.rs` | Engine to report round trips, including JSON, HTML, CSV and PDF output. |
| `plugins.rs` | Plugin discovery, execution and failure containment, using the reference plugins. |
| `property_matrix.rs` | Deterministic property-style checks: rational ordering, SMPTE timecode and frame indexing, range arithmetic, thresholds, profile parsing and result aggregation. |

Fixtures are in `tests/fixtures/` and their expected results are in
`tests/golden/`.

## Golden tests

A golden manifest records the expected status of each rule for one fixture. When
a rule's behaviour changes on purpose, regenerate the manifests and review the
diff before committing:

```sh
MEDIA_QC_UPDATE_GOLDEN=1 cargo test -p tpt-app-media-qc-test --test golden_media
git diff tests/golden/
```

A change that appears in the diff without a deliberate rule change is a
regression, not a fixture update.

## Binaries

| Binary | Purpose |
|--------|---------|
| `qc-bench` | Performance baselines for fingerprinting, profile parsing, rule execution, engine checks, fixture deserialisation and report rendering (spec §20). The committed baseline is `tests/performance/baseline.md`. |
| `qc-example-plugin` | Reference third-party plugin: `example.min_video_bitrate` and `example.max_streams`. Documented in `docs/plugin-sdk.md`. |
| `qc-test-plugin` | Plugin used by the integration tests to exercise failure paths. |

```sh
cargo run -p tpt-app-media-qc-test --release --bin qc-bench
```

## Related crates

- [`tpt-app-media-qc-rules`](../tpt-app-media-qc-rules/README.md) — the rules
  under test.
- [`tpt-app-media-qc-plugin-sdk`](../tpt-app-media-qc-plugin-sdk/README.md) — the
  protocol the reference plugins implement.
- [`tpt-app-media-qc-report`](../tpt-app-media-qc-report/README.md) — rendering
  exercised by the round-trip tests.

## Spec references

- §3.5 (measurements over bytes), §20 (performance), §24 (testing).

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## License

Dual-licensed MIT / Apache-2.0. See `LICENSE-MIT` and `LICENSE-APACHE` at the workspace root.
