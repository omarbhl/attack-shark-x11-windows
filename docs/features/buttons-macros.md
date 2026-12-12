# MAP / MACRO — Button assignments and onboard macros

Status: implemented; manual acceptance pending. UI: dedicated Button assignments and Macros sidebar pages. Implementation: `src/ui/pages/buttons.rs` (mapping), `src/ui/pages/macros.rs` and `src/ui/macro_editor.rs` (macros), `Config::buttons_report`, `Macro::reports`, `src/settings_read.rs`, serialized jobs in `src/device.rs`.

**Hardware status**  Windows playback runs in the app. Native macro uploads have timed out on X11 hardware and remain experimental.

## Button assignments

The interactive diagram and primary list expose the five programmable left, right, middle, forward and back buttons. The additional firmware-slot selector retains DPI and scroll up/down alongside these buttons. Their zero-based storage slots are `0,1,2,5,6,7,16,17`. Report `08` contains all 18 three-byte slots, including the remaining unknown/reserved slots. Slot offsets are `3+3*index`; bytes 57–58 hold the big-endian sum of bytes 3–56. Report length is 59. Ordinary DPI/lighting/polling edits do not send this report.

The action menu implements the source's mouse clicks/disabled/double/rapid fire/scroll actions; DPI cycle/+/−/sniper; keyboard/custom macro; media/volume; browser/application shortcuts; polling/light/LED cycles; and profile cycle/+/−. The numeric modifier mask and usage/parameter fields accept byte values 0–255. For keyboard action `11`, use standard HID usages with Ctrl=1, Shift=2, Alt=4, Win=8, combined by addition. For custom macro action `12`, modifiers normally remain zero and the usage/parameter is the macro ID. Other actions normally use zero parameters.

Selecting a slot only changes the editor. Changing its action queues its mapping group immediately. Numeric parameter edits use the common edit pause. Restore default button assignments writes the source's eight physical defaults while disabling the other slots. It is an explicit mapping operation; other controls preserve the stored mappings. OS multimedia/browser/application events are handled by the normal HID consumer-control path, not by a second application event loop.

Profile-cycle assignments must exist in each initialized device bank that the user cycles through; switching banks switches their assignments too. The driver documents unusual profile-down behavior, so manual acceptance must check actual bank transitions. Host program launching (`13`), mode-switch/BT action (`3C`) and unimplemented left-click macro actions are omitted.

Source: [`ButtonMappingBuilder.ts`](https://github.com/HarukaYamamoto0/attack-shark-x11-driver/blob/247eda6153bd517e953f7505a133d43f923fe32f/src/protocols/ButtonMappingBuilder.ts), [`firmware actions`](https://github.com/HarukaYamamoto0/attack-shark-x11-driver/blob/247eda6153bd517e953f7505a133d43f923fe32f/src/core/keyboard-keypad-page.ts), [`button mapping docs`](https://github.com/HarukaYamamoto0/attack-shark-x11-driver/blob/247eda6153bd517e953f7505a133d43f923fe32f/docs/protocols/button-mapping.md).

## Onboard macros

New macro creates an unused local ID 1–255; the editable/readable ID range is 0–255. Select existing local definitions, edit the name (maximum 20 UTF-8 bytes), loop count 1–255, playback mode and RGB indicator color. Modes are Fixed loop `00`, Until key press `01` and While held `02`. Name/ID/loop edits use the common pause; discrete changes and action edits queue automatically. Duplicate local IDs are rejected. Changing an ID writes the definition at the new ID; it does not erase an older onboard ID or rewrite its button bindings automatically.

The visual action list supports adding press/release records, removing individual records and clearing all actions. The editor offers readable key/button choices; Advanced accepts a hexadecimal HID usage, where `04` means A, and mouse codes `F1`–`F5` mean left/right/middle/back/forward. Delay is 10–50,000 ms in 10 ms steps. Actions consume two bytes up to 1270 ms, four beyond it. The total encoded action buffer is limited to 100 bytes; invalid edits leave the prior definition intact. Clear actions writes an empty sequence; the driver has no separate erase-all-macro command or automatic macro enumeration.

Writes use three 64-byte `09` pages, individually acknowledged. Page 0 carries ID, mode, RGB, loops, name, encoded-record count and 34 action bytes; page 1 carries 60 action bytes; page 2 carries the final six action bytes and checksum at 10–11. The source builder sums page-0/page-1 bytes 4–63 and page-2 bytes 4–8, excluding byte 9. AttackShark X11 Windows reproduces that exclusion and records it as a full-buffer hardware acceptance concern rather than silently substituting a different checksum.

Press is bit 7 clear, release sets `80`; low seven bits encode delay/10. Extended records encode the delay remainder modulo 200 ms and append `[delay/200,03]`. The count field is encoded two-byte units, so extended records count twice.

Read macro ID from mouse performs a fresh A0 authorization for `09`, expected length 131, parameter=macro ID. The response checksum at 129–130 is **little endian**, unlike the write checksum. A successful read merges that definition into the local list without changing unrelated configuration or queuing a write. Uploading a definition alone does not bind it: use Custom macro in Button assignments with the same ID to run it. The editor also supports focused keyboard recording as described below. Playback runs onboard through a bound mouse button; host playback is not implemented.

Source: [`MacroBuilder.ts`](https://github.com/HarukaYamamoto0/attack-shark-x11-driver/blob/247eda6153bd517e953f7505a133d43f923fe32f/src/protocols/MacroBuilder.ts), [`MacroAction.ts`](https://github.com/HarukaYamamoto0/attack-shark-x11-driver/blob/247eda6153bd517e953f7505a133d43f923fe32f/src/structures/MacroAction.ts), [`macro documentation`](https://github.com/HarukaYamamoto0/attack-shark-x11-driver/blob/247eda6153bd517e953f7505a133d43f923fe32f/docs/protocols/custom-macro-protocol.md).

### Editor safety — 1.8.2

The macro query has a separate **Read ID** input with no write subscription. Typing a read target cannot edit or upload a macro definition. The editable macro ID remains part of its definition. Macro/parameter errors participate in independent form validity; correcting an unrelated field does not clear them. Programmatic field/color refreshes ignore unchanged values and do not schedule writes. Readback/profile changes synchronize parameter fields and clamp macro selection; pending operations block macro queries to avoid stale read/write overlap.

## Focused keyboard recording
Implementation: `src/ui/recording.rs`, with controls in `src/ui/pages/macros.rs`. Record keys focuses a dedicated capture area. Common letters, digits, F1–F12, navigation, punctuation and Ctrl/Shift/Alt/Win map to USB keyboard usages. This is editor-local capture, not a global hook. Delays round to 10 ms and retain the existing 50-second/100-byte limits; space for releasing held keys is reserved.

The draft reaches configuration only when Stop validates the existing macro encoder. Stop appends releases for held keys and queues normal automatic synchronization. Unsupported keys or overflow cancel the draft and retain the prior macro. Changing page, macro, profile or initiating a macro read discards the draft. Manual action mutation is disabled during capture. Bind Custom macro with the definition's ID for onboard playback; no software playback or extra firmware feature is introduced.

## Button editor
The mapping page follows the supplied two-card reference: a selected-button inspector with physical name, button number, Assigned action dropdown and Mouse / Keyboard / Media / DPI / Disabled category menus; then a five-row Button Assignment List with one action dropdown per row. The active mouse region, callout and row share the lavender selection. Category menus open choices without changing mappings merely by opening them. Every supported action remains available in the full dropdowns.

Forward is the front side button (storage slot 6, standard button 5), above Back (slot 7, standard button 4). Click targets and callout centers derive from the solid mouse SVG's viewBox and side-button paths. The wheel target sits above the main click targets. No halo or hover rectangle is drawn.

The list's ellipsis opens Advanced button options: numeric parameter editors, additional firmware-slot selection and Restore default assignments. Keyboard shortcut/custom macro actions expose their byte parameters automatically. Action changes preserve the existing parameter bytes and other mappings, and use the unchanged automatic synchronization path. Selecting a row or the same action does not schedule a hardware write.

Native previews: default window (`artifacts/button-assignments-1.9.2/buttons-default.png`, local evidence) and small window (`artifacts/button-assignments-1.9.2/buttons-small.png`, local evidence), rendered with simulated telemetry, HID and persistence disabled. Smaller windows retain the existing editor scrolling. Physical acceptance remains manual.

## Macro Studio

1. Choose **New macro**, then **No repeat**, **Repeat while held**, **Toggle**, or **Sequence**. For a fixed number of runs, use **No repeat** and set **Runs**.
2. Use **Record** for keyboard input or **+** to insert mouse clicks and keys. Select a timeline event to edit its key, direction or delay. A press needs a matching release in the same phase.
3. For a sequence, edit **On press**, **While held** and **On release** separately. A standard delay overrides individual timings without deleting them.
4. Use **Save** to return to the library. Assign the macro from the editor or **Button assignments**. Keep the app running in the tray for Windows playback, including sequences and standard delays.

For a repeating click, choose **Repeat while held**, add one left-click pair and select a click rate. Assign it to **Back** using Windows playback. Release Back to stop.

The PC stores Windows assignments with a local macro ID. The mouse receives the button notification mapping. A sequence has a separate 100-byte limit for each phase. The Windows player stops on disconnect, cancellation or the five-minute safety limit. Native uploads require an individually acknowledged page sequence and matching readback before binding.

## Read/write verification

The shared macro reader rejects a checksum-valid response for an ID other than the requested ID. The [prepared test guide](../testing/assignments-macros.md) covers immutable raw backups, verified restoration of all mapping slots, macro field/raw readback and guarded wired/wireless workflows. The dedicated verification worker permits only mapping/macro setting writes and suppresses background lighting restoration. Automated tests never trigger playback. Actual mouse and OS effects remain manual acceptance.

The [USB session](../history/assignment-macro-session-2026-12-06.md) reproduced acknowledged mapping writes/restores with mismatched readback; original bytes were recovered. Invalid macro readbacks prevented a restorable baseline, so that session skipped uploads. Later attempts timed out on the first page. Software coverage does not close these limitations.
