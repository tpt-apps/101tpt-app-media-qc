# Web demo mode

`demo-bridge.js` lets the desktop UI run in a plain browser, such as the
GitHub Pages site built by `.github/workflows/pages.yml`.

- Inside the Tauri app, `window.__TAURI__` already exists, so the bridge does
  nothing.
- In a browser, it stands in for the Rust commands (`list_profiles`,
  `scan_asset`, `export_report`, dialogs) and serves results from
  `sample-runs.json`. Nothing is analysed in the browser.
- JSON export works in the demo. PDF and HTML export need the desktop app.
- Set `GUMROAD_URL` at the top of `demo-bridge.js` to show the purchase link in
  the banner. It stays hidden while the value is empty.

## sample-runs.json

Each entry is a real `DesktopRun` produced by the engine's `run_qc` and
`desktop_run` code, for every bundled profile, on the royalty-free VP9 clips in
`tests/fixtures/encoded/` (`vp9-clip.mp4`, `vp9-clip.webm`). Local absolute paths
were replaced with `samples/`. The results were generated with a temporary test
that was not committed. To regenerate, repeat that step after changing the
engine or profiles.

The sample clips are very small (64×64, about 0.3 s), so their results are
thin. Replacing them with a larger royalty-free clip gives a more useful demo.
