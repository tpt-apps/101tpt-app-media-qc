# tpt-app-media-qc-plugin

Plugin host for [TPT Media QC](../../README.md) (spec §27). It discovers
third-party rule plugins in a directory the operator chooses, validates each
plugin's `plugin.json` manifest, adapts the plugin's rules to the QC engine's
`QcRule` trait, and runs them **out of process** with a timeout, a response
size limit and a cleared environment.

Plugins are written against [`tpt-app-media-qc-plugin-sdk`](../tpt-app-media-qc-plugin-sdk/README.md).
The wire protocol and author guide are in [`docs/plugin-sdk.md`](../../docs/plugin-sdk.md).

## Trust model

Installing a plugin is the trust decision. The host is designed so that:

- **A profile cannot choose what runs.** A profile names rule ids only
  (`rules.plugins[].rule`). The program that provides a rule comes from the
  manifest in the operator's plugin directory, so a profile received from
  someone else cannot start an arbitrary executable.
- **Plugins receive measurements, never media bytes** (spec §3.5).
- **Plugins are not sandboxed.** A plugin can use the network and the files
  the user can. Install only plugins you trust.

## What it does

### Discovery

`PluginRegistry::discover(dir)` looks at each immediate subfolder that holds a
`plugin.json` (at most 256 folders, in sorted order). Problems with one plugin
never stop the others:

- an unreadable or invalid manifest is skipped and recorded in
  `PluginRegistry::warnings`;
- a command that cannot be resolved is skipped with a warning;
- a second plugin with an already-installed id is skipped with a warning;
- two plugins providing the **same rule id** is a hard error
  (`PluginError::DuplicateRule`).

### Manifest validation

`PluginManifest::load` rejects a manifest when:

- it is larger than 256 KiB, or is not valid JSON, or has unknown keys;
- `schema` is not `1`, or `protocol` differs from the host's protocol (`1`);
- `id` is empty, contains anything other than lowercase letters, digits, `_`
  or `-`, or is a reserved built-in rule prefix;
- `name` or `version` is blank;
- it provides no rules, or more than 64;
- a rule `id` is not `<plugin id>.<name>`, or a rule's `streams` contains
  anything other than `video`, `audio` or `subtitle`;
- `timeout_ms` is above 300 000 (default 10 000);
- `args` has more than 32 entries, or any entry is longer than 256 characters.

A `command` containing a path separator must be relative to the plugin folder,
may not contain `..`, and must resolve to a file inside that folder. A bare
name such as `python` is looked up on `PATH`.

### Binding to a profile

`PluginRegistry::build_rules(&profile)` returns one `QcRule` adapter per rule a
profile lists under `rules.plugins`. If the profile names a rule that no
installed plugin provides, the call fails with `PluginError::MissingRules`,
listing every missing id. The CLI reports this as profile error (exit code 5)
rather than silently skipping the rule.

Each adapter declares its capabilities from the manifest:

- `decode: none` — runs in the metadata-only (quick) scan too;
- `decode: stream` — needs decoded measurements, so it is skipped and reported
  as `Inconclusive` in quick scans.

### Execution

`run_plugin` starts the program for each rule, writes one JSON request to its
standard input and reads one JSON response from its standard output:

- the working directory is the plugin's folder;
- the environment is cleared. Only `PATH` (plus `SystemRoot` and `windir` on
  Windows) and `TPT_MEDIA_QC_PLUGIN_PROTOCOL` are passed, so tokens in the
  host's environment do not leak to plugins;
- the process is killed when its timeout expires;
- stdout is capped at 4 MiB (an oversized response is discarded); stderr is
  kept only up to 2 KiB, for diagnostics;
- at most 1000 findings are kept from one response;
- messages are truncated to 2000 characters and control characters are removed.

Every failure becomes an `Inconclusive` finding that names the plugin and the
reason: a crash, a non-zero exit, a timeout, an oversized or malformed
response, or a protocol mismatch. A failing plugin never aborts the run or a
batch. The host also owns each finding's rule id and severity; severity comes
from the profile, not from the plugin.

Plugin results are never cached, because a plugin can change without the
profile changing.

## Manifest example

```json
{
  "schema": 1,
  "id": "acme",
  "name": "Acme QC rules",
  "version": "1.0.0",
  "protocol": 1,
  "command": "bin/acme-qc",
  "args": [],
  "timeout_ms": 10000,
  "rules": [
    {
      "id": "acme.min_video_bitrate",
      "description": "Every video stream must reach a minimum bitrate.",
      "decode": "none",
      "streams": ["video"]
    }
  ]
}
```

Installed layout, selected with `--plugin-dir plugins` or
`TPT_MEDIA_QC_PLUGIN_DIR`:

```text
plugins/
  acme/
    plugin.json
    bin/acme-qc.exe
```

A profile then names the rule:

```yaml
rules:
  plugins:
    - rule: acme.min_video_bitrate
      config: { min_bps: 5000000 }
```

## Example (in-process)

```rust
use std::path::Path;
use tpt_app_media_qc_plugin::PluginRegistry;
use tpt_app_media_qc_profile::Profile;

let registry = PluginRegistry::discover(Path::new("plugins"))?;
for warning in &registry.warnings {
    eprintln!("warning: {warning}");
}
for plugin in registry.plugins() {
    println!("{} {} provides {:?}", plugin.id, plugin.version, plugin.rules);
}
let rules = registry.build_rules(&Profile::default())?;
assert!(rules.is_empty());
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Public API

| Item | Purpose |
|------|---------|
| `PluginRegistry` | Discovers plugins, answers `provides`, builds rules for a profile. |
| `PluginInfo` | Id, name, version and rule ids of an installed plugin (for `list-rules`). |
| `PluginManifest`, `ManifestRule` | Parsed and validated `plugin.json`. |
| `PluginDecode` | `none` (quick scan) or `stream` (decode pass). |
| `PluginError` | Directory unreadable, duplicate rule, missing rules. |
| `MAX_TIMEOUT_MS` | Upper bound on a manifest's `timeout_ms` (300 000). |

## Related crates

- [`tpt-app-media-qc-plugin-sdk`](../tpt-app-media-qc-plugin-sdk/README.md) — the
  author-side protocol types and `serve` helper.
- [`tpt-app-media-qc-rules`](../tpt-app-media-qc-rules/README.md) — the `QcRule`
  trait that plugin rules implement.
- [`tpt-app-media-qc-cli`](../tpt-app-media-qc-cli/README.md) — `--plugin-dir`
  and the `list-rules` output.

## Spec references

- §3.5 (measurements, not bytes), §7 (rules), §27 (plugin SDK and third-party rules).

## Changelog and compatibility

Changes are recorded in [CHANGELOG.md](CHANGELOG.md). Manifest `schema` and
wire `protocol` are versioned separately; a host only accepts the versions it
implements.

## License

Dual-licensed MIT / Apache-2.0. See `LICENSE-MIT` and `LICENSE-APACHE` at the workspace root.
