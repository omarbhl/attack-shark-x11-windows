# Architecture

Current behavior is defined by [feature contracts](features/README.md); framing and exact numbers belong to [protocol](protocol.md).

| Module | Responsibility |
| --- | --- |
| `src/main.rs` | Startup, embedded assets and registration |
| `src/protocol.rs` | Configuration, validation, packet encoding and incoming events |
| `src/device.rs` | Discovery, shared controller, serialized HID work and confirmation |
| `src/settings_read.rs` | Authorized settings and macro readback |
| `src/model.rs` | Background state, edit pause, synchronization and telemetry |
| `src/profiles.rs` | Local schema, named configurations and atomic storage |
| `src/tray.rs` | Tray actions and optional main/popup window lifetime |
| `src/tray_popup.rs` | Lightweight status snapshot and direct quick controls |
| `src/platform.rs` | Windows window/monitor integration and HID capabilities |
| `src/icon.rs`, `src/ui/battery.rs` | Taskbar and frontend battery presentation |
| `src/diagnostics.rs` | Rotating logs and diagnostic markers |
| `src/ui/shell.rs`, `controls.rs`, `state.rs` | GPUI Kit shell, shared controls and form state |
| `src/ui/pages/` | Dedicated page layouts, including mappings and Macro Studio |
| `src/ui/macro_editor.rs`, `recording.rs` | Validated macro operations, bounded history and focused recording |
| `src/ui/theme.rs` | Visual tokens, glass materials and embedded UI asset routing |

## Shared state and hardware work

One HID worker serializes reads and writes. The active settings UI or retained background model owns the configuration; popup actions resolve that same model instead of creating another controller. Discrete changes coalesce for 180 ms and typed fields for 350 ms. Validation, report-group changes and pending/confirmed state are shared across the main window and popup. A failed confirmation remains visible. See [known issues](known-issues.md) for unresolved transport behavior.

DPI cycling visits enabled stages in order and wraps. Polling cycles 125/250/500/1000 Hz. Lighting uses the same lights-off/on model helper as Light settings, preserving the previous mode/indicator within the session. Direct quick controls refresh without closing the popup; navigation opens the corresponding main page.

## Windows and page layout

The default main window is 1360×768 logical pixels, clamped to the monitor work area; minimum size is 960×640. Move/resize use posted Windows commands to avoid reentering an active GPUI borrow. Overview retains a fixed device/battery rail and header, with editor scrolling in smaller windows. Its DPI card spans the editor width; Response & Tracking and Power Saving share the lower row and stack in compact windows.

Eight sidebar pages share the shell: Overview, Light settings, Button assignments, Macros, Tray icon, Profiles, Device and Settings. Macro Studio independently scrolls its library and action list while keeping toolbar and playback controls outside the sequence scroller. Advanced options use the editor's middle pane. Mappings use solid mouse artwork with SVG-derived hit targets and per-row action menus.

Minimizing or closing to tray destroys the full settings UI and releases its large image entries. The model continues telemetry and synchronization. Opening recreates the UI. Memory savings are not quantified. The compact 400×450 popup is disposable, uses embedded/prepared artwork and toggles on either tray mouse button. It closes on Escape, focus loss or navigation.

The vendored `gpui-tray` Windows patch routes right-click activation when no native menu is attached. Retain its license and attribution. Artwork/fonts are embedded and keep their provenance notes. Build outputs, generated Graphify data, full capture sets and machine-specific settings remain ignored; selected documentation screenshots are committed.

## Diagnostic verification worker

`examples/assignments_macros.rs` uses the shared authorized reader and production write worker through `Controller::new_for_verification`. That worker rejects setting reports other than 08/09 and does not schedule background lighting restoration; normal application workers retain their existing behavior. The test plan/restoration workflow lives in `examples/support/assignment_macro_suite.rs` and runs against both real and simulated transports. Physical operation requires explicit CLI modes and an immutable matching backup. See [the procedure](testing/assignments-macros.md).
