# tpt-app-media-qc-plugin-sdk

SDK for writing third-party rules for [TPT Media QC](../../README.md)
(spec §27). It provides the wire-protocol types and a `serve` helper that turns
a Rust function into a complete plugin program.

A plugin is a **separate program**. For each rule use, the host starts it,
writes one JSON request to its standard input, and reads one JSON response from
its standard output. Running out of process keeps a faulty or hostile plugin
from corrupting the host, lets plugins be written in any language, and needs no
`unsafe` code or dynamic loading.

The full author guide (manifest, installation, security model, worked example)
is [`docs/plugin-sdk.md`](../../docs/plugin-sdk.md). The host side is
[`tpt-app-media-qc-plugin`](../tpt-app-media-qc-plugin/README.md).

## Quick start

```rust
use tpt_app_media_qc_plugin_sdk::{serve, PluginFinding, PluginRequest};

fn main() {
    std::process::exit(serve(|request: &PluginRequest| {
        let min = request.config["min_bps"].as_u64().unwrap_or(0);
        request
            .asset
            .streams
            .iter()
            .filter(|s| s.bitrate.is_some_and(|b| b < min))
            .map(|s| PluginFinding::fail(format!("stream {} is below {min} b/s", s.index)))
            .collect()
    }));
}
```

The reference plugins in `crates/tpt-app-media-qc-test/src/bin/` (`qc-example-plugin`
and `qc-test-plugin`) use the same API and are exercised by the integration tests.

## Protocol contract

- **Request** (`PluginRequest`): `protocol`, the `rule` being run (one plugin may
  provide several), the profile's `config` for that rule (`null` when none was
  given), the `asset` and its `inspection`. Plugins see measurements, never
  media bytes.
- **Response** (`PluginResponse`): the `protocol` and a list of
  `PluginFinding`s. Each finding has a `status` (`pass`, `warn`, `fail` or
  `inconclusive`), a `message`, and optional `measured`/`expected` values, the
  `stream` index and a `time_range`.
- Return **no findings for a pass**. Report `Inconclusive` when a measurement
  you need is missing. Never guess.
- The host decides the rule id and severity (from the profile). A plugin only
  reports status, message and evidence.
- Exit with status `0` and valid JSON. Anything else is reported by the host as
  an `Inconclusive` finding that names the failure.
- The host enforces a timeout and the response limit `MAX_RESPONSE_BYTES`
  (4 MiB). At most `MAX_FINDINGS` (1000) findings are kept.

## Building findings

`PluginFinding` has constructors for each status and chainable helpers:

```rust
use tpt_app_media_qc_plugin_sdk::{PluginFinding, TimeRange, Value};

let finding = PluginFinding::warn("bitrate dips below target")
    .measured(Value::from(4_200_000.0))
    .expected(Value::from(5_000_000.0))
    .on_stream(1)
    .at(TimeRange { start_ms: 0, end_ms: 1_000 });
```

| Constructor / helper | Effect |
|----------------------|--------|
| `PluginFinding::fail(msg)` / `warn(msg)` / `inconclusive(msg)` | Sets the status and message. |
| `.measured(value)` / `.expected(value)` | Attaches the observed and required values. |
| `.on_stream(index)` | Names the stream the finding is about. |
| `.at(range)` | Names the time range the finding covers. |

`serve(handler)` reads the request from standard input and writes the response
to standard output, returning the process exit code. `serve_with(input, output,
handler)` does the same with any reader and writer, which is useful for tests.
The exit code is `0` on success and `2` when the request cannot be read.

## Re-exported model types

To keep plugins on the same model as the host, the crate re-exports `Asset`,
`Stream`, `StreamKind`, `Inspection`, `TimeRange` and `Value` from
`tpt-app-media-qc-model`.

## Writing a plugin in another language

The protocol is plain JSON, so a plugin does not need this crate. Read one
request from standard input, write one response to standard output, and ship a
`plugin.json` manifest beside the program. The JSON shapes are defined by
`PluginRequest`, `PluginResponse` and `PluginFinding` in `src/lib.rs`.

## Constants

| Constant | Value | Meaning |
|----------|-------|---------|
| `PROTOCOL_VERSION` | `1` | Wire protocol this SDK speaks; must match the manifest's `protocol`. |
| `MAX_RESPONSE_BYTES` | 4 MiB | Largest accepted response. |
| `MAX_FINDINGS` | 1000 | Most findings kept from one response. |

## Stability

The protocol version is independent of the crate version. Changes that alter
the JSON shapes will bump `PROTOCOL_VERSION`, and the host refuses plugins that
speak a different version rather than guessing at their output.

## Related crates

- [`tpt-app-media-qc-plugin`](../tpt-app-media-qc-plugin/README.md) — discovery,
  validation and contained execution on the host side.
- [`tpt-app-media-qc-model`](../tpt-app-media-qc-model/README.md) — the `Asset`,
  `Inspection` and `Value` types used on the wire.

## Spec references

- §3.5 (measurements, not bytes), §3.4 (Inconclusive over guessing), §27 (plugin SDK).

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## License

Dual-licensed MIT / Apache-2.0. See `LICENSE-MIT` and `LICENSE-APACHE` at the workspace root.
