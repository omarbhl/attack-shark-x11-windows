# Contributing

Read [the README](README.md), [documentation map](docs/README.md) and [known issues](docs/known-issues.md) first. The supported target is Windows 10/11 x64 using Rust MSVC and GPUI Kit 0.12.0.

## Development

Development targets the `dev` branch. The default branch also carries repository presentation and documentation; its older application code is not the v2 implementation described in these docs. Use `git switch dev` before following the v2 build/test instructions.

Install Rust MSVC, Visual Studio C++ Build Tools with a Windows SDK, and CMake. Then run:

```powershell
cargo build
cargo fmt --check
cargo test --features ui-tests --bin attackshark-x11-windows
```

Use `cargo build --release` for a local optimized executable. Keep Cargo.lock and the local `vendor/gpui-tray` patch: its manifest path and Windows tray behavior are intentional. See [testing](docs/testing.md) for backend-only checks and physical-test boundaries.

## Changes

Keep protocol numbers tied to the pinned Haruka source. Linux comparison notes are evidence, not a second authority. Reuse the shared model/serialized worker; update the feature contract, relevant tests and manual acceptance items with each behavior change. Do not tick physical acceptance boxes from software tests. Update the Graphify graph after code changes when the tool is installed; generated graph files remain local.

Use the existing Lunar Glass tokens and user-requested overrides in [visual-theme.md](docs/visual-theme.md). Native GPUI screenshots establish visual appearance; browser screenshots do not validate the desktop app. The [macro](docs/images/macros.png) and [Overview](docs/images/overview.png) screenshots use simulated data.

## Repository files

Commit source, tests/reference fixtures, required assets/fonts, provenance/license notices, design references and current docs. Keep compiled executables, ZIPs, debug symbols, local logs, personal agent/editor settings and generated evidence out of Git. Do not commit user settings, machine paths or credentials.

`./scripts/cleanup-local.ps1` removes obsolete local builds and UI scratch files. Its default retains `target/release/attackshark-x11-windows.exe` and debug symbols; pass `-CurrentExecutable` to keep a different local build. Source, screenshots, hardware evidence and dependency caches are preserved. The removal record is local at `artifacts/cleanup-latest.json`.

Original code is licensed under [MIT](LICENSE). Preserve [third-party notices](THIRD_PARTY_NOTICES.md), upstream licenses and asset provenance. Use the bug-report form with connection type, version, reproduction steps and a relevant log excerpt; remove personal information from logs before posting them.
