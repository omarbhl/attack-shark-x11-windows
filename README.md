<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/attackshark-x11-windows-white.svg">
    <img src="docs/images/shark-logo.svg" width="144" alt="AttackShark X11 Windows shark logo">
  </picture>
</p>

# Attack Shark X11 — Windows Mouse Software & Battery Tray

**AttackShark X11 Windows** is a native Rust desktop app for configuring the **Attack Shark X11** over USB or its 2.4 GHz receiver, with battery monitoring and quick controls in the system tray. The **v2.0.0 development build** on [`dev`](https://github.com/omarbhl/attack-shark-x11-windows/tree/dev) uses GPUI Kit for its full settings interface and lightweight tray popup.

Formerly OpenShark. This is an independent project, not official Attack Shark software.

**[Download latest published build — v0.1.1 ZIP](https://github.com/omarbhl/attack-shark-x11-windows/releases/latest/download/OpenShark-v0.1.1-windows-x64.zip)** · [Release notes](https://github.com/omarbhl/attack-shark-x11-windows/releases/latest)

The current public download is the older **OpenShark v0.1.1 tray app**, not the v2 interface shown below. v2 has not been published as a release; build the `dev` branch to try it.

> **Hardware testing**  Windows macro playback needs the app or tray running. Onboard macro uploads remain experimental. Slot 2 readback is covered by a captured X11 response. Full physical profile verification is still pending.

![AttackShark X11 Windows Overview](docs/images/overview.png)

## Download and get started

1. Open [Releases](https://github.com/omarbhl/attack-shark-x11-windows/releases/latest) for the latest published build. The current v0.1.1 asset is a ZIP; extract it to run its EXE. For the v2 development interface, use [Build from source](#build-from-source).
2. Quit any older instance from its tray popup before running another build. Windows 10/11 **x64** is the supported target.
3. Connect the X11 by USB cable or its **2.4 GHz receiver**. Bluetooth and other mouse models are outside this app's scope.
4. Use **Device → Read current mouse settings** to inspect an existing configuration before editing it.
5. Change settings in the relevant page. Valid changes synchronize automatically; no Apply button is required.

The EXE embeds its UI assets and fonts. Keep it in a permanent folder before enabling Start with Windows. Startup loads local preferences without programming saved values into the mouse. Use `--minimized` to start directly in the tray.

Binaries belong in GitHub Releases, not the source tree. If a release asset is unavailable, use the source-build instructions below.

## v2 development features

The following describes the `dev` branch. Implemented controls are not a claim of complete hardware acceptance.

| Page | Features |
| --- | --- |
| **Overview** | Eight DPI stages, stage colors/indication, polling, debounce, angle snapping, ripple control and sleep preferences |
| **Light settings** | Seven effect modes, RGB picker/hex input, brightness, effect speed and an all-lights-off toggle |
| **Button assignments** | Five programmable buttons, categorized action menus, per-button assignments and Advanced firmware slots |
| **Macros** | Visual timeline, focused recording, adjustable click rate, Windows playback and button assignment |
| **Tray icon** | Logo/ring or numeric battery artwork, Start with Windows and close-to-tray preferences |
| **Profiles** | Save, rename and duplicate PC profiles or switch among up to five onboard slots |
| **Device** | Connection selection, discovery, reconnect and authorized reads |
| **Settings** | Appearance preferences and diagnostics |

DPI labels span **50–25,000** using the reference driver's encoding and quantization. High-range labels are not a guarantee of exact physical resolution; source edge cases remain documented. Polling supports **125 / 250 / 500 / 1000 Hz**. Debounce accepts even **4–50 ms** values. Unsupported LOD and Motion Sync controls are absent.

Assignments include mouse clicks/scroll, DPI actions, keyboard shortcuts, media/browser/application commands, supported profile/light/polling actions and custom macro bindings. Exact limits and packet values are in the [feature contracts](docs/features/README.md) and [protocol reference](docs/protocol.md).

## Macro Studio

1. Choose **New macro**, then **No repeat**, **Repeat while held**, **Toggle**, or **Sequence**. For a fixed number of runs, use **No repeat** and set **Runs**.
2. Use **Record** for keyboard input or **+** to insert mouse clicks and keys. Select a timeline event to edit its key, direction or delay. A press needs a matching release in the same phase.
3. For a sequence, edit **On press**, **While held** and **On release** separately. A standard delay overrides individual timings without deleting them.
4. Use **Save** to return to the library. Assign the macro from the editor or **Button assignments**. Keep the app running in the tray for Windows playback, including sequences and standard delays.

For a repeating click, choose **Repeat while held**, add one left-click pair and select a click rate. Assign it to **Back** using Windows playback. Release Back to stop.

See the [macro guide](docs/features/buttons-macros.md) for timing limits and onboard compatibility.

## Profiles

**Saved profiles** are PC snapshots. Loading one applies its settings to the current slot. Built-in presets preserve buttons and macros. **Onboard profiles** switch the mouse to another slot and read its settings. If the slot differs after reconnecting, the app discards the pending write and reads the active slot. Check the selected slot before making another edit.

## Tray controls and background mode

![Tray popup and battery percentage in the Windows taskbar — illustration](docs/images/tray-popup.png)

*Illustration of the v2 tray popup and Windows taskbar, using example values. Actual Windows rendering and telemetry may differ.*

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
- The slot 2 decoder fix is tested with captured reports. Physical verification of all five slots, count changes and initialization is pending.
- Button-mapping writes/restores can receive a positive ACK without matching readback. Original settings were recovered during the guarded USB session; complete mapping acceptance remains pending.
- Bluetooth, other mouse models, battery-runtime estimation and deferred macro controls are not claimed as working features.

See [known issues](docs/known-issues.md) and the [manual checklist](docs/implementation-status.md). Software checks use simulated transport and do not establish every real mouse/Windows behavior. Report problems with connection type, expected/actual behavior and a log marker; see [usage and recovery](docs/usage.md).

## Build from source

Install Rust's Windows MSVC toolchain, Visual Studio C++ Build Tools with a Windows SDK, and CMake. Clone the v2 development branch:

```powershell
git clone --branch dev https://github.com/omarbhl/attack-shark-x11-windows.git
cd attack-shark-x11-windows
```

Then build and run:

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

Original project code is available under the [MIT License](LICENSE). Third-party code, fonts and artwork retain their respective terms; preserve [third-party notices](THIRD_PARTY_NOTICES.md) and asset provenance. The code license does not grant rights to third-party photographs, whose redistribution permission remains unverified in the asset notices.
