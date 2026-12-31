# Gumroad launch checklist

Status: **not ready for a paid launch**. The desktop shell and an unsigned
release-artifact workflow are implemented. Private-beta validation, the
Definition of Done audit and the store listing remain open.

Gumroad product page: https://tpt12.gumroad.com/l/tpt-media-qc

The Gumroad listing copy is in [Copy-paste listing](#copy-paste-listing) below.
Each block is ready to paste into the matching Gumroad field. Text in `[square
brackets]` must be replaced before publishing.

## Decided

- **Model:** the source is free and open source under MIT OR Apache-2.0. The
  paid product is a ready-to-run, one-click installer sold for convenience
  (spec §2.1).
- **Price:** one edition at **$150, one-time**, including updates within the
  major version purchased. A new major version is sold separately.
- **Installers are unsigned.** Accepted risk. The listing must explain the
  Windows SmartScreen and macOS Gatekeeper prompts and give the steps to
  proceed for each platform.
- **No licence keys, activation or account.** The product works offline and
  does not check in with any server. Gumroad delivers the download.
- **Pricing basis:** see [`docs/competitive-pricing.md`](./docs/competitive-pricing.md).

## Blocking

- [x] Tauri desktop app implemented (native Tauri 2 shell with dashboard,
      import, local queue, inspector, timeline/evidence and report export).
- [x] Licensing model decided (see above). Revisit only if the decision changes.
- [x] `ffprobe` dependency **removed**. The metadata pass is now an in-process,
      royalty-free-only inspector (`crates/tpt-app-media-qc-probe`), so there is
      no FFmpeg to bundle, document, or license.
- [x] Patent posture: no H.264/HEVC/AAC decoder **or parser** is linked. Files in
      those codecs (and ProRes, MPEG-2, AC-3, MP3, ...) are refused as
      "unsupported". Full-decode video QC covers royalty-free AV1 and VP9
      through `tpt-kinetix-av1` / `tpt-kinetix-vp9`. State this limit plainly on
      the listing: the product does not inspect most broadcast/camera delivery
      formats. Not legal advice — re-check the remaining posture (Kinetix
      `PATENTS.md`, rav1e licence terms) before the first paid release.
- [ ] Private beta with real professional media (todo Phase 1 item 27).

## Build & packaging

- [x] Cross-platform **unsigned** release builds: Windows `.msi`, macOS `.dmg`,
      and Linux `.deb`/`.AppImage` on native runners.
- [x] Versioned **unsigned** release artifacts wired to CI: pushing a `v*` tag
      matching the Tauri configuration version builds Windows/macOS/Linux bundles
      and attaches them to a draft GitHub Release (`.github/workflows/release.yml`).
- [x] Publish SHA-256 checksums for every installer, alongside each release. `release.yml` writes and verifies `SHA256SUMS.txt`; check it on the first real tagged release.
- [ ] Clean-machine install test on Windows 11 and recent macOS, checking the
      exact prompts a buyer will see and that the documented steps get past them.
- [ ] Confirm the git dependencies on `tpt-solutions/tpt-kinetix` and
      `tpt-solutions/tpt-cadence` are reachable by the CI/release runner — if
      those repos are private, the runner needs a deploy key or PAT with
      access, or release builds will fail to fetch them. Kinetix is pinned to
      rev `1a8623c` (AV1/VP9 pixel-exact); the `tpt-kinetix-av1` crate pulls in
      `rav1e`, which adds noticeable compile time to release builds.

## Copy-paste listing

### 1. Product name

```text
TPT Media QC
```

### 2. Summary (one line, shown in search and cards)

```text
Offline media QC: rule-based checks, timestamped findings and auditable reports.
```

### 3. Price

```text
$150
```

Set it as a **one-time** payment. Turn off "pay what you want" and do not
offer a subscription. Keep the product on a single tier.

### 4. Tags

```text
media QC, video QC, audio loudness, EBU R128, post-production, broadcast, digital archive, file validation, offline software, AV1, VP9
```

Gumroad may cap the number of tags. If it does, keep the first ten.

### 5. Description

Paste this into the description field. It is plain text with simple headings.

```text
TPT Media QC checks video and audio files against rules you define, and shows exactly where each problem is.

It runs entirely on your machine. Nothing is uploaded, and no network access is needed.

WHAT IT DOES

- Fingerprints each asset by the SHA-256 of its content, so moved or renamed files are still recognised.
- Inspects container and stream metadata: readability, duration and bitrate consistency, timecode and timebase, timestamp continuity, resolution, frame rate, aspect ratio, colour metadata, sample rate, bit depth and channel layout.
- Decodes AV1 and VP9 video to find black frames, freezes, duplicate frames, corrupt frames and luma range problems.
- Measures audio for silence, clipping, true peak, loudness (EBU R128, ATSC A/85, BS.1770) and phase.
- Applies QC profiles written as human-readable YAML. Profiles are versioned and deterministic: the same file and profile always give the same result.
- Shows each finding at its exact time or frame, with a timeline in the desktop app.
- Exports reports as JSON, HTML, CSV or PDF. Every report records the asset SHA-256, the profile SHA-256, the application version, the ruleset version and the analysis ID.
- Includes a command-line interface with a stable exit-code contract, for scripts and automation. One corrupt file never stops a batch.

WHAT IT DOES NOT DO

- It does not inspect H.264, HEVC, AAC, ProRes, MXF, MPEG-2, AC-3 or MP3 files. These are refused with an "unsupported" message. They are never guessed at.
- It covers royalty-free formats only: AV1 and VP9 video, and Opus, Vorbis, FLAC and PCM audio, in MP4/MOV, Matroska/WebM, MPEG-TS, WAV, AIFF, FLAC or Ogg containers.
- Most broadcast and camera delivery formats are outside its scope. Check the supported-formats list before you buy: https://github.com/tpt-apps/101tpt-app-media-qc/blob/master/docs/supported-formats.md

WHAT YOU GET

- One edition, one price: $150, one-time.
- One-click installers for Windows, macOS and Linux.
- Updates within the major version you buy (all 1.x releases if you buy 1.0). A new major version is sold separately.

THE SOURCE CODE IS FREE

The source is free on GitHub under MIT OR Apache-2.0: https://github.com/tpt-apps/101tpt-app-media-qc
This download is the ready-to-run build, sold for convenience. You can also build it yourself from the source.

INSTALLING AN UNSIGNED APP

The installers are not code-signed. This is deliberate and is not a sign of malware, but your computer will warn you the first time you run them.

Windows (SmartScreen):
1. Run the installer. SmartScreen shows "Windows protected your PC".
2. Click "More info", then "Run anyway".

macOS (Gatekeeper):
1. Open the .dmg and drag the app to Applications.
2. Open the app. macOS blocks it.
3. Open System Settings > Privacy & Security, scroll down to the message about the app, and click "Open Anyway". Confirm with your password.

Linux:
- AppImage: make it executable (chmod +x TPT-Media-QC-*.AppImage), then run it.
- .deb: install with your package manager (sudo apt install ./tpt-media-qc_*.deb).

Verify your download. Every release includes SHA256SUMS.txt. Check the file you downloaded against it before you run it:
- Windows (PowerShell): Get-FileHash .\file.msi -Algorithm SHA256
- macOS / Linux: shasum -a 256 file

UPDATES

There is no automatic update check. When a new 1.x release is published, download it again from this Gumroad page.

SUPPORT

Support covers installation help and bug reports for the installed product. support@tptsolutions.co.nz
Because the source is public, support does not include custom development or changes to the source.

REFUNDS

14 days from purchase, no questions asked, through Gumroad.
```

### 6. Refund policy

Gumroad lets you set this in the product or account settings. Paste:

```text
You can request a refund within 14 days of purchase. Email support@tptsolutions.co.nz with your order number. Refunds are issued through Gumroad.
```

### 7. Terms of sale (short version, for the Terms field or the description footer)

```text
This is a one-time purchase of a pre-built copy of TPT Media QC. It grants a licence to use the software, including updates within the major version purchased. A new major version is sold separately. The source code is licensed separately under MIT OR Apache-2.0 and is not affected by this purchase. The software is provided as is, without warranty, to the extent permitted by law.
```

Have these terms checked before launch. They are not legal advice.

### 8. Files to upload

Upload these to the product, and nothing else:

- The installers from the release: `.msi`, `.dmg`, `.deb`, `.AppImage`
- `SHA256SUMS.txt`, with the SHA-256 for each installer

Give the version as a name, for example `TPT Media QC 1.0.0`.

### 9. Cover image and thumbnail

```text
Dashboard screenshot: docs/screenshots/dashboard-1280x720.png (1280 x 720 px). Captured from the release build (target/release/tpt-media-qc-desktop.exe), not a dev build.
```

Do not publish until a screenshot of the real GUI has been approved.

### 10. Category

Software. If Gumroad offers a sub-category, choose the closest developer or
utility option.

## Before you press Publish

- [ ] Replace every `[bracketed]` placeholder above.
- [ ] Product title, summary and description match what the app does today.
      Recheck the codec list against `docs/supported-formats.md`.
- [ ] Unsigned-install steps in the description were tested on a clean Windows 11
      machine and a recent macOS machine (see Build & packaging).
- [ ] SHA-256 checksums are published with every installer.
- [ ] Screenshots or demo video of the actual GUI are approved.
- [ ] Refund policy, support channel and terms are set in Gumroad.
- [ ] `CHANGELOG.md` has an entry for the release version.
- [ ] Version decision: the app is currently `0.1.0` (`Cargo.toml` and
      `tauri.conf.json`). The listing promises updates within the major version,
      so decide whether the first paid release is `1.0.0`. If it is, bump both
      files and the tag before release.
- [ ] Private beta with real professional media is complete (Blocking above).

## Post-launch

- [ ] Update process: no update check is implemented, so re-download from
      Gumroad is the update path (confirm this in code before launch). The
      listing says so.
- [ ] Crash/error reporting, if any, must be opt-in, consistent with the
      "offline-first, no mandatory network access" positioning in the README.
