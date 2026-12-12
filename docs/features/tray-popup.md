# TRAY — Quick-control popup

Status: implemented; manual acceptance pending. Implementation: `src/tray.rs`, `src/tray_popup.rs`, `src/platform.rs` and shared model actions in `src/model.rs`.

## Entry and layout

Left- or right-click the tray icon to toggle the popup. A second click closes it. The normal popup is 380×365 logical pixels, positioned within the monitor work area, with compact work-area adjustments. The branded header/Settings button sits above the preference-matched white/black side-view mouse, real device/transport/battery summary, four quick-control tiles, full-width Open action and separate Quit footer. The footer shows sync status when available and omits the Local settings label. The percentage follows the palette in Tray icon. The segmented bar and battery symbol still show the device state. Typography/materials follow [the visual system](../visual-theme.md).

The panel uses a bare GPUI view and native rounded clipping without a square framework border. Background/selected artwork are prepared before first presentation with a painted fallback. Native appearance, taskbar clicks and mixed-DPI behavior still require manual acceptance.

## Controls

| Target | Behavior |
| --- | --- |
| DPI | Cycle enabled stage indices and display the selected DPI |
| Polling | Cycle 125 → 250 → 500 → 1000 Hz → 125 Hz |
| Lighting | Toggle main lighting and DPI indication off/on through the shared model helper |
| Macros | Open the dedicated Macro Studio page |
| Settings | Open Settings |
| Open AttackShark X11 Windows | Open Overview |
| Quit | Exit the background app |

Direct changes keep the popup open and share the main GUI's validation, coalescing and confirmation. They are disabled while disconnected, invalid or write-unconfirmed. The popup reports real local/sync/error state; it does not invent telemetry or estimated runtime. Lighting preserves the previous session selection; its fallback is documented in [usage](../usage.md).

## Lifetime

The popup is disposable. Escape, focus loss and navigation close it. Repeated tray clicks use the same toggle path; delayed focus-loss work checks window identity and pointer release so it cannot close a newly opened popup. Status comes from the active UI/background model, not a second HID worker. Its prepared assets belong to its own view; opening the popup does not load the full settings UI.

Taskbar artwork and preferences are in [Windows integration](windows-storage.md) and [battery presentation](connection-battery.md). Fixture captures establish appearance only; use [manual acceptance](../implementation-status.md) for real behavior.
