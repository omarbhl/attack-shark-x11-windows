# attackshark-x11-windows

**AttackShark X11 Windows v2.0.0** is a native Rust desktop app for configuring the **Attack Shark X11** over USB or its 2.4 GHz receiver. Built with GPUI Kit, with a full settings interface and a lightweight tray popup.

Formerly OpenShark. This is an independent project, not official Attack Shark software.

**[Download the Windows EXE from GitHub Releases](https://github.com/omarbhl/OpenShark/releases)**

![AttackShark X11 Windows Overview](docs/images/overview.png)

## Download and get started

1. Open [Releases](https://github.com/omarbhl/OpenShark/releases) and download `attackshark-x11-windows.exe` from the release assets.
2. Quit any older instance from its tray popup, then run the downloaded EXE. Windows 10/11 **x64** is the supported target.
3. Connect the X11 by USB cable or its **2.4 GHz receiver**. Bluetooth and other mouse models are outside this app's scope.
4. Use **Device → Read current mouse settings** to inspect an existing configuration before editing it.
5. Change settings in the relevant page. Valid changes synchronize automatically; no Apply button is required.

The EXE embeds its UI assets and fonts. Keep it in a permanent folder before enabling Start with Windows. Startup loads local preferences without programming saved values into the mouse. Use `--minimized` to start directly in the tray.

Binaries belong in GitHub Releases, not the source tree. If a release asset is unavailable, use the source-build instructions below.

## What you can configure

| Page | Features |
| --- | --- |
| **Overview** | Eight DPI stages, stage colors/indication, polling, debounce, angle snapping, ripple control and sleep preferences |
| **Light settings** | Seven effect modes, RGB picker/hex input, brightness, effect speed and an all-lights-off toggle |
| **Button assignments** | Five programmable buttons, categorized action menus, per-button assignments and Advanced firmware slots |
| **Macros** | Searchable library, focused recording, editable sequences, Undo/Redo, onboard playback settings and button binding |
| **Tray icon** | Logo/ring or numeric battery artwork, Start with Windows and close-to-tray preferences |
| **Profiles** | Local presets/saved configurations, up to five onboard profile slots and settings readback |
| **Device** | Connection selection, discovery, reconnect and authorized reads |
| **Settings** | Appearance preferences and diagnostics |

DPI labels span **50–25,000** using the reference driver's encoding and quantization. High-range labels are not a guarantee of exact physical resolution; source edge cases remain documented. Polling supports **125 / 250 / 500 / 1000 Hz**. Debounce accepts even **4–50 ms** values. Unsupported LOD and Motion Sync controls are absent.

Assignments include mouse clicks/scroll, DPI actions, keyboard shortcuts, media/browser/application commands, supported profile/light/polling actions and custom macro bindings. Exact limits and packet values are in the [feature contracts](docs/features/README.md) and [protocol reference](docs/protocol.md).

## Macro Studio

![Macro Studio](docs/images/macros.png)

Create, rename, duplicate and search local definitions. Record keyboard input while the editor is focused, then Stop to validate and keep the draft. Mouse press/release events can be inserted manually. Select rows to edit their key/button, event direction and delay; insert before/after, reorder, duplicate or remove actions. Undo/Redo covers macro edits in the current UI session.

Playback modes are **Fixed loop**, **Until key press** and **While held**. Fixed loops accept 1–255 repetitions. The editor shows action count, single-pass duration and actual encoded byte usage:

- Names: up to **20 UTF-8 bytes**.
- Event delays: **10–50,000 ms**, in **10 ms** steps.
- Capacity: **100 encoded bytes**, with event size depending on delay.
- Advanced: macro ID, raw HID usage, indicator color and read-by-ID controls.

Assign to button explicitly binds the selected macro to one mouse button. Local deletion does not erase onboard data or rewrite existing bindings; changing an ID does not rebind buttons automatically. Host Test playback, execution-speed controls and global mouse recording are not implemented. See the [macro contract](docs/features/buttons-macros.md).

## Tray controls and background mode

Left- **or** right-click the tray icon to open the popup; click again to close it.

| Quick control | Action |
| --- | --- |
| DPI | Cycle enabled stages and show the current DPI |
| Polling | Cycle supported rates and show the current Hz |
| Lighting | Toggle the main effect and DPI indicator off/on |
| Macros | Open Macro Studio |
| Settings / Open | Open the corresponding main interface |
| Quit | Exit the app completely |

The popup shows real connection/battery state and follows the saved artwork preference. Quick controls share the main UI's validation and synchronization. Closing/minimizing to tray releases the main settings view; telemetry and the shared worker remain active. Opening the app recreates its UI. No measured memory reduction or battery time-remaining estimate is claimed.

## Upgrading from OpenShark

Quit the old tray app before starting v2.0.0. If the new settings file is absent, valid settings from `%LOCALAPPDATA%\OpenShark\settings.json` are copied into the new location. The original remains untouched. Existing or corrupt destination data is not silently overwritten. Settings schema version 2 is separate from the app's v2.0.0 release number.

| Data | Location |
| --- | --- |
| Settings and saved local profiles | `%LOCALAPPDATA%\attackshark-x11-windows\settings.json` |
| Rotating diagnostic logs | `%LOCALAPPDATA%\attackshark-x11-windows\logs` |

An enabled legacy Windows startup entry is replaced with one pointing to the renamed EXE when the new app launches. Migration failures are logged. Legacy logs remain in their old folder. Keep the EXE at its permanent path before enabling startup.

## Status and known limitations

Local persistence, a completed USB transfer, firmware ACK, validated readback and physical effect are distinct. Invalid/unconfirmed changes stay visible rather than reporting false success.

- Intermittent missing ACKs for DPI, lighting and polling remain under investigation. Targeted readback can confirm matching absolute writes; it is a mitigation, not a proven root-cause fix.
- Wireless sleep/timer-related read authorization remains unresolved. Receiver presence alone does not establish that the mouse is awake and readable.
- Complete physical macro playback, repeat-mode behavior and full-buffer checksum acceptance remain pending.
- Bluetooth, other mouse models, battery-runtime estimation and deferred macro controls are not claimed as working features.

See [known issues](docs/known-issues.md) and the [manual checklist](docs/implementation-status.md). Software checks use simulated transport and do not establish every real mouse/Windows behavior. Report problems with connection type, expected/actual behavior and a log marker; see [usage and recovery](docs/usage.md).

## Build from source

Install Rust's Windows MSVC toolchain, Visual Studio C++ Build Tools with a Windows SDK, and CMake. From the repository root:

```powershell
cargo build --release
.\target\release\attackshark-x11-windows.exe
```

Software checks run without opening the physical mouse:

```powershell
cargo fmt --check
cargo test --features ui-tests --bin attackshark-x11-windows
```

For prepared assignment/macro checks, run `./scripts/test-assignments-macros.ps1` and follow the [read/write test guide](docs/testing/assignments-macros.md). Its default is software-only; physical writes require a verified backup and explicit flags.

Keep Cargo.lock and the vendored Windows tray patch. See [Contributing](CONTRIBUTING.md) and [testing](docs/testing.md) for backend checks and opt-in physical-test boundaries.

## Documentation and credits

[Documentation map](docs/README.md) · [Architecture](docs/architecture.md) · [Feature contracts](docs/features/README.md) · [Protocol](docs/protocol.md) · [Roadmap](docs/roadmap.md)

The sole external packet authority is [HarukaYamamoto0's X11 driver at commit 247eda6](https://github.com/HarukaYamamoto0/attack-shark-x11-driver/tree/247eda6153bd517e953f7505a133d43f923fe32f). The Linux implementation is historical comparison evidence. Dependencies, artwork and fonts retain their documented credits.

Preserve [third-party notices](THIRD_PARTY_NOTICES.md) and asset provenance. A project-wide license for original code has not been selected; third-party licenses do not establish one. Photograph redistribution permission remains unverified as documented in the asset notices.
