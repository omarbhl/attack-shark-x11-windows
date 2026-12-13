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

Valid edits synchronize automatically. Typed values wait briefly for completion; invalid input stays visible and is not sent. Local changes, syncing and confirmed/unconfirmed state are distinct. Startup loads local settings and reads the active mouse slot without programming it. Hover over the sync badge to see the latest message. Click it to open Device diagnostics and inspect recovery counters or read the settings again.

Click the Overview mouse picture to choose white or black artwork; the popup follows the saved preference. The header and rail remain fixed, with editor scrolling where needed.

## Macro Studio

1. Choose **New macro**, then **No repeat**, **Repeat while held**, **Toggle**, or **Sequence**. For a fixed number of runs, use **No repeat** and set **Runs**.
2. Use **Record** for keyboard input or **+** to insert mouse clicks and keys. Select a timeline event to edit its key, direction or delay. A press needs a matching release in the same phase.
3. For a sequence, edit **On press**, **While held** and **On release** separately. A standard delay overrides individual timings without deleting them.
4. Use **Save** to return to the library. Assign the macro from the editor or **Button assignments**. Keep the app running in the tray for Windows playback, including sequences and standard delays.

For a repeating click, choose **Repeat while held**, add one left-click pair and select a click rate. Assign it to **Back** using Windows playback. Release Back to stop.

See the [macro guide](features/buttons-macros.md) for details.

## Tray quick controls

Left- or right-click the tray icon to toggle the popup; clicking it again closes the popup. DPI cycles enabled stages; Polling cycles 125/250/500/1000 Hz; Lighting toggles the main effect and DPI indicator. These actions keep the popup open and use the main window's synchronization path. They are disabled when disconnected, invalid or unconfirmed.

Lighting restores the remembered mode/indicator within the session. If no selection has been remembered, turning on uses mode 1 and indication 2. Other color/brightness preferences are preserved. Macros opens its editor, the gear opens Settings, and Open AttackShark X11 Windows opens Overview. Escape or clicking elsewhere closes the popup. Quit exits the background process; closing/minimizing to tray releases the full settings UI.

## Storage and recovery

Settings: `%LOCALAPPDATA%\attackshark-x11-windows\settings.json`. Rotating logs: `%LOCALAPPDATA%\attackshark-x11-windows\logs`. Keep the executable in its permanent location before enabling Start with Windows, because startup records its path.

For a failed setting, note the transport and diagnostic marker. An unconfirmed write is not success. Wait for automatic recovery. If **Retry sync** appears, wake the mouse and click it once. Device still offers manual read and reconnect. [Known issues](known-issues.md) explains the unresolved ACK and wireless timer behavior. Record physical observations in the [manual checklist](implementation-status.md); software checks are described in [testing](testing.md).
