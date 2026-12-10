<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/logo_dark.png">
  <img alt="sweepr" src="docs/logo_light.png" width="340">
</picture>

**A lightweight, rule-driven Windows maintenance toolkit, built in Rust.**

Disk cleanup · Registry cleaner · Startup manager · Privacy eraser · Uninstaller · One-click maintenance

![platform](https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-0078D6)
![language](https://img.shields.io/badge/built%20with-Rust-CE422B)
![license](https://img.shields.io/badge/license-MIT-green)

</div>

> **Independent implementation.** sweepr uses a *data-driven* architecture — the
> same general approach common to Windows maintenance suites — but it is an
> original, clean-room rewrite. It contains no third-party product's code, assets,
> icons, trademarks, or rule databases.

---

## Download

Grab the latest build from the [**Releases**](https://github.com/andrecremo/sweepr/releases) page:
download `sweepr-vX.Y.Z-win64.zip`, extract it anywhere, and run `sweepr.exe`.
No installation, no dependencies — a single self-contained executable.

> ⚠️ The binary is **not digitally signed**, so Windows SmartScreen may warn you
> on first run. Click **More info → Run anyway**. Each release ships a `SHA256SUMS.txt`
> so you can verify the download's integrity.

## Screenshots

<p align="center">
  <img src="docs/screenshot-light.png" alt="sweepr — light theme" width="49%">
  &nbsp;
  <img src="docs/screenshot-dark.png" alt="sweepr — dark theme" width="49%">
</p>
<p align="center"><em>One-Click Maintenance (light) &nbsp;·&nbsp; Disk Cleanup (dark)</em></p>

## Features

- 🧹 **One-Click Maintenance** — scans disk + registry + startup health in one pass, then cleans everything behind a single confirmation.
- 💾 **Disk Cleanup** — rule-driven removal of temp files, caches and logs. Behavior lives in editable TOML rule packs, not in code.
- 🗝️ **Registry Cleaner** — finds orphaned references (Run/RunOnce, App Paths, SharedDLLs) and backs up every key to a `.reg` file before deleting.
- 🚀 **Startup Manager** — list, enable, disable or remove logon startup entries.
- 👁️ **Privacy Eraser** — Recent items, Explorer/IE MRUs and browser history. Passwords, cookies and autofill are never touched.
- 📦 **Uninstaller** — installed-programs inventory; launches the vendor's own uninstaller.
- 🖥️ **Modern GUI** — native desktop app (egui/eframe) with light/dark themes and health meters.
- 🌐 **6 languages** — English, Español, Português, 中文, Français, Deutsch (switchable at runtime).

### Safety model — **dry-run by default**

- Deleted files go to the **Recycle Bin** (never a permanent delete).
- Registry changes export a timestamped `.reg` **backup first**, then delete — only within the bounded set of keys scanned.
- Destructive actions always prompt for confirmation.
- HKLM changes require an elevated (Administrator) shell; without it, those deletions are reported as failed and nothing is forced.

## Build from source

Requires the [Rust toolchain](https://rustup.rs/). From the `sweepr/` folder:

```powershell
# GUI (the desktop app)
cargo run  -p sweepr-gui                 # run in debug
cargo build -p sweepr-gui --release      # optimized binary -> target/release/sweepr-gui.exe

# Tests
cargo test
```

<details>
<summary>Command-line interface (<code>sweepr-cli</code>)</summary>

```powershell
# Disk cleaner
cargo run -p sweepr-cli -- disk --list              # list categories in the pack
cargo run -p sweepr-cli -- disk                     # dry-run scan (default pack)
cargo run -p sweepr-cli -- disk --only user_temp    # scan one category
cargo run -p sweepr-cli -- disk --apply             # clean (asks for confirmation)

# Registry cleaner
cargo run -p sweepr-cli -- registry --list          # list supported checks
cargo run -p sweepr-cli -- registry                 # dry-run scan
cargo run -p sweepr-cli -- registry --apply         # backup .reg, then delete

# Startup manager
cargo run -p sweepr-cli -- startup                              # list all entries
cargo run -p sweepr-cli -- startup --name "OneDrive" --disable  # turn off (reversible)
cargo run -p sweepr-cli -- startup --name "OneDrive" --enable   # turn back on

# One-click maintenance — runs disk + registry + startup health
cargo run -p sweepr-cli -- oneclick            # consolidated dry-run report
cargo run -p sweepr-cli -- oneclick --apply    # clean disk + registry (one prompt)

# Uninstaller
cargo run -p sweepr-cli -- uninstall --search edge --sort size
cargo run -p sweepr-cli -- uninstall --name "Foo" --run    # launch its uninstaller

# Privacy eraser
cargo run -p sweepr-cli -- privacy                         # dry-run scan
cargo run -p sweepr-cli -- privacy --apply                 # erase (backup + Recycle Bin)
```

</details>

## Architecture

```
sweepr/
├─ crates/
│  ├─ sweepr-core/   # the engine: rules model, placeholder expansion, scanners
│  ├─ sweepr-cli/    # `sweepr` CLI: scan / report / clean for every module
│  └─ sweepr-gui/    # the desktop app (egui/eframe)
└─ rules/
   └─ windows-default.toml   # the cleanup rule pack (edit me)
```

The **engine is generic**. A rule pack defines *categories*; each category has
root directories (with `{PLACEHOLDER}` tokens), filename `include` globs, and
path `exclude` globs. A `global_exclude` list protects paths unconditionally.

## Troubleshooting builds

If a build fails with `LNK1104: cannot open file ...build_script_build.exe`, or
`could not execute process ... (os error 5 / Access denied)`, a real-time
antivirus (e.g. Kaspersky) is locking or blocking freshly-compiled `.exe` files.
Fixes, in order of preference:

- Add the Rust `target/` directory to your AV's exclusions.
- Point the build output elsewhere: `$env:CARGO_TARGET_DIR="C:\cargo-target"`.
- If cached build-script binaries get blocked, clear them and rebuild:
  `Remove-Item -Recurse -Force target\release\build` then build again.
- As a last resort, pause real-time protection for the duration of the build.

## Support

If sweepr is useful to you, consider supporting development:

[![Ko-fi](https://img.shields.io/badge/Ko--fi-support%20me-FF5E5B?logo=ko-fi&logoColor=white)](https://ko-fi.com/V5O82C63OP)

## License

[MIT](LICENSE) © [andrecremo](https://github.com/andrecremo)
