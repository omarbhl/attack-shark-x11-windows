# WIN / TRAY / STORE / LOG — Windows integration

Status: implemented; manual acceptance pending. These are application features, not extra hardware protocol capabilities. Implementation: `src/platform.rs`, `src/tray.rs`, `src/tray_popup.rs`, `src/profiles.rs`, `src/diagnostics.rs` and `src/ui/`.

## Window and UI lifetime

The app is movable/resizable, with maximize/restore and minimize integration. Windows move/resize commands are posted to avoid reentering GPUI state. Default size is 1360×768 logical pixels, minimum 960×640, clamped to the work area. Main activation uses GPUI's foreground handling and preserves maximization.

Closing to tray or minimizing removes the main settings view and releases its large images. One retained model/HID worker continues background telemetry and synchronization; reopening recreates the UI from that state. `--minimized` starts without the settings UI. Runtime/font caches may remain; no measured RAM reduction is claimed. The popup has its own disposable view and assets, described in [its contract](tray-popup.md).

## Tray preferences and artwork

The Tray icon page owns Start with Windows, Close window to tray, live status and Battery number icon. These are local preferences and send no HID command. Startup records the current executable path, so keep it in a permanent location before enabling it.

Battery number icon switches between supplied logo/ring artwork (off/default) and numeric artwork (on). Older settings default to the logo. Numeric mode includes normal/charging percentages 0–100; known charging uses the matching underlined number, unavailable telemetry uses unknown and disconnected takes priority. Zero differs from unknown. The shark ring, numeric icon and popup percentage use four configurable colors. Defaults are red at 0–5%, amber at 6–20%, Snow above 20% and lavender while charging. Use **Tray icon → Battery colors** to preview or reset them. Colors are stored locally in `tray_colors` and never sent to the mouse. See the [battery contract](connection-battery.md).

Style participates in the icon cache key, so changes apply even at unchanged percentage. Only the current bitmap is retained. Embedded numeric artwork uses outlined lettering without requiring external fonts. Explorer restart, scaling, notifications and taskbar contrast remain physical Windows acceptance items.

## Persistence

`src/profiles.rs` stores `%LOCALAPPDATA%\attackshark-x11-windows\settings.json` through atomic temporary-file replacement. Schema 2 adds eight-stage settings. Schema 1 migration preserves the first five values and saved profiles, supplies remaining slots, caps legacy speed 6–8 at 5, and enables automatic synchronization. The old auto-apply field remains for migration compatibility, not as a UI preference.

Loaded/saved data is validated. Unsupported/corrupt settings remain preserved; the app uses in-memory defaults with saving disabled for that session rather than replacing unreadable data. Startup does not program saved values into the mouse. Local and onboard profile behavior is defined in [profiles/readback](profiles-readback.md).

## Diagnostics

Rotating session logs live under `%LOCALAPPDATA%\attackshark-x11-windows\logs`. They include TX/RX, collection metadata, edits/queues/batch results, ACK timing, recovery and panic information. Mark test step creates a numbered marker without a device write; Open logs opens the folder. Settings, logs and machine-specific files are not part of the source repository or public screenshots.

For a failed check, record transport, expected/actual behavior and marker in [implementation status](../implementation-status.md). Software tests, fixture captures and actual mouse/Windows observations are separate; see [testing](../testing.md).

## v1.0.0 identity migration

The app/package/executable is now `attackshark-x11-windows`. On startup, valid legacy `OpenShark/settings.json` is loaded and saved to the new settings path only when the destination is absent. The old file is untouched; corrupt legacy or current files remain preserved. A legacy enabled startup entry is enabled under the new product name/path before the old entry is disabled. The legacy single-instance identifiers remain intentionally compatible so legacy and current versions cannot run competing workers. No mouse programming is part of migration.
