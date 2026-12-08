# Usage

Build on Windows using the [README instructions](../README.md#build-and-run), then run the resulting executable. Quit an older AttackShark X11 Windows tray instance before replacing it. Connect by USB cable or 2.4 GHz receiver; Bluetooth is unsupported. Use `--minimized` to start in the tray.

## Main pages

| Page | Controls |
| --- | --- |
| Overview | DPI stages, stage color/indication, polling, debounce, tracking and sleep preferences |
| Light settings | Effects, RGB picker/hex input, brightness/speed and lights-off control |
| Button assignments | Interactive mouse map, action categories, five editable rows and Advanced firmware slots |
| Macros | Search/create/rename/duplicate, record and edit sequences, Undo/Redo, playback settings and button binding |
| Tray icon | Logo/ring or numeric battery style, startup and close-to-tray preferences |
| Profiles | Local configurations and distinct onboard profile-bank controls |
| Device | Discovery, reconnect and authorized settings readback |
| Settings | Appearance preferences and diagnostics |

Valid edits synchronize automatically. Typed values wait briefly for completion; invalid input stays visible and is not sent. Local changes, syncing and confirmed/unconfirmed state are distinct. Startup loads saved local values without programming the mouse. Use Device readback when reconciling the current device configuration.

Click the Overview mouse picture to choose white or black artwork; the popup follows the saved preference. The header and rail remain fixed, with editor scrolling where needed.

## Macro Studio

Create or select a macro in the searchable library. Record captures keyboard input while the editor is focused; Stop validates and commits the draft. Changing page or macro discards an uncommitted recording. Mouse events can be inserted manually using named mouse-button usages.

Select an action to edit its key/button, press/release type and delay. Insert adds before/after selection; with no selection it appends. Row tools move, duplicate, delete or clear actions. The footer exposes the supported playback mode, fixed-loop count and actual encoded byte capacity. Advanced contains macro ID, raw HID code, indicator color and read-by-ID controls.

Undo/Redo apply to macro library/sequence edits during the current UI session. A device read/profile replacement invalidates old history. Delete locally does not erase onboard macro data or rewrite existing bindings. Assign to button explicitly changes one mouse-button mapping to the selected macro. Host Test playback and execution speed are not implemented. See the [macro contract](features/buttons-macros.md) for limits and lifecycle details.

## Tray quick controls

Left- or right-click the tray icon to toggle the popup; clicking it again closes the popup. DPI cycles enabled stages; Polling cycles 125/250/500/1000 Hz; Lighting toggles the main effect and DPI indicator. These actions keep the popup open and use the main window's synchronization path. They are disabled when disconnected, invalid or unconfirmed.

Lighting restores the remembered mode/indicator within the session. If no selection has been remembered, turning on uses mode 1 and indication 2. Other color/brightness preferences are preserved. Macros opens its editor, the gear opens Settings, and Open AttackShark X11 Windows opens Overview. Escape or clicking elsewhere closes the popup. Quit exits the background process; closing/minimizing to tray releases the full settings UI.

## Storage and recovery

Settings: `%LOCALAPPDATA%\attackshark-x11-windows\settings.json`. Rotating logs: `%LOCALAPPDATA%\attackshark-x11-windows\logs`. Keep the executable in its permanent location before enabling Start with Windows, because startup records its path.

For a failed setting, note the transport and diagnostic marker. An unconfirmed write is not success. Use Device read/reconnect recovery to inspect the current state before further edits. [Known issues](known-issues.md) explains the unresolved ACK and wireless timer behavior. Record physical observations in the [manual checklist](implementation-status.md); software checks are described in [testing](testing.md).
