# Implementation status and manual acceptance

Current application: **2.0.0**. All manual boxes are user-owned and intentionally unchecked. The latest full software suite passed **126 tests** without physical HID access; that is not all-feature hardware acceptance. Current behavior lives in [feature contracts](features/README.md), with [known issues](known-issues.md) and [testing](testing.md) defining the limits.

**Manual acceptance**  Automated tests cover the captured slot 2 response and Windows macro playback logic. Leave hardware checks open until verified on the target build.

## Automatic synchronization

- [ ] Startup loads local settings without writing them to the mouse.
- [ ] Valid clicks update immediately and coalesce for 180 ms; typed values use a 350 ms pause.
- [ ] Invalid/incomplete input is shown and blocks writes until corrected.
- [ ] Changes send only the affected groups and preserve unrelated settings/mappings.
- [ ] Rapid edits coalesce without losing the latest changes, including edits across groups.
- [ ] Main window and popup share queuing and confirmation behavior; no Apply/Revert footer appears.
- [ ] Offline edits persist locally without blindly replaying ambiguous old writes on reconnect.
- [ ] Local, syncing, confirmed, invalid and unconfirmed states remain distinct; failures do not claim success.
- [ ] Bounded recovery and validated readback confirm only matching bank/report data; persistent failures remain visible.

## Connection and battery

- [ ] VID `1D57`, wired PID `FA55` and receiver PID `FA60` are discovered on interface 2.
- [ ] USB wins automatic selection when cable and receiver coexist; manual selection, reconnect and unplug handling work.
- [ ] Opened transport determines the USB/wireless icon, independently of charging state; Bluetooth is absent.
- [ ] Events `0x40`/`0x41` show real percentages and states: `01` discharge, `02` full, `03` charging.
- [ ] Stale readings after 60 seconds, disconnected and unknown states are not presented as fresh.
- [ ] Supplied frontend segmented icons change at 10/11%, 30/31% and 75/76%, preserving their SVG colors/transparency.
- [ ] Status strip uses green Connected/red disconnected, a colored transport icon and white transport text.
- [ ] Battery labels, icons and progress agree; charging/full/critical/unknown remain distinguishable.
- [ ] Low/critical notifications at 20%/5% suppress repeats until recovery/charging, subject to Windows notification preferences.

## DPI and response

- [ ] Eight DPI stages persist; each enables/disables independently while at least one remains enabled.
- [ ] Selecting an enabled stage changes sensitivity; inactive stages do not become active accidentally.
- [ ] Slider, numeric input and ± controls agree: 50–10,000 in steps of 50; higher values in steps of 100.
- [ ] Compare 12,000, 12,100, 20,100, 22,000, 23,900, 24,000, 24,100 and 25,000 physically before accepting quantized high-range behavior.
- [ ] Every stage's color picker and Blink/Static/Disabled indication mode work.
- [ ] Physical stage changes refresh the editor without a feedback write or reversal of pending unrelated edits.
- [ ] Polling 125/250/500/1000 Hz works in Overview and popup, including quick changes.
- [ ] Even debounce values from 4–50 ms affect clicks; invalid values do not send packets.
- [ ] Angle snapping and ripple control work; unsupported LOD/Motion Sync stay absent.

## Lighting and power

- [ ] Off, Static, Breathing, Neon, Color breathing, Static DPI and Breathing DPI work.
- [ ] RGB picker and manual hex stay synchronized; brightness 1–8 and speed 1–5 apply where supported.
- [ ] All lights off disables the main effect and DPI indicator and restores the prior session selection when turned on.
- [ ] Sleep accepts 0.5–30 minutes in half-minute steps.
- [ ] Deep sleep accepts 1–60 whole minutes; 16/32/48 packing boundaries remain subject to the unresolved timer investigation.
- [ ] Do not treat unavailable authorization after timer changes as a pass; follow recovery guidance and preserve the baseline.
- [ ] Physical DPI cycling restores prior lighting where applicable.

## Button assignments

- [ ] Solid mouse artwork has no halo/hover rectangle; Forward and Back targets align with front/rear side paths.
- [ ] Selecting artwork, callouts or rows changes the editor without reassigning hardware.
- [ ] Each of five row dropdowns changes only its intended slot; parameters and other mappings stay intact.
- [ ] Mouse/Keyboard/Media/DPI/Disabled category menus retain all supported action choices.
- [ ] Advanced retains DPI, wheel-up/down and other exposed firmware-slot selection and Restore defaults.
- [ ] Single/double/rapid clicks, scroll actions and Disabled work.
- [ ] DPI cycle/+/−/sniper, polling/light/LED cycles and profile cycle/+/− work on initialized banks.
- [ ] Keyboard modifier masks/HID usages, media/volume and browser/application shortcuts work through OS input handling.
- [ ] Custom macro assignment runs the intended stored ID; numeric parameters appear where needed.
- [ ] Restore defaults affects only mappings; unused/reserved bytes read from the device survive unrelated edits.

## Macro Studio

- [ ] Search is case-insensitive and does not write settings; library selection remains usable.
- [ ] Create, rename and duplicate keep IDs unique and names within 20 UTF-8 bytes, including multibyte names.
- [ ] Local deletion requires confirmation and resets assigned Windows buttons.
- [ ] Select rows and edit readable keys/buttons, press/release type and delays in place.
- [ ] Insert before/after selection, move up/down, duplicate/delete actions and clear the sequence.
- [ ] Keyboard usages and mouse `F1`–`F5` encode correctly; Advanced raw HID preserves access to other usages.
- [ ] Delays accept 10–50,000 ms in 10 ms steps, including both sides of the 1270 ms boundary.
- [ ] Encoded capacity rejects more than 100 bytes without replacing the last valid sequence.
- [ ] Action count and single-pass duration update correctly.
- [ ] Undo/Redo restore edits within the UI session; reads/profile changes invalidate stale history.
- [ ] Focused keyboard recording commits only on Stop, balances held keys and cancels on navigation/selection changes.
- [ ] Manual edits/history stay blocked during recording; unsupported/overflow recording retains prior data.
- [ ] No repeat, fixed counts, Toggle and Repeat while held work on the assigned button.
- [ ] Sequence runs the press, hold and release phases in order. Standard delay can be switched back to recorded timing.
- [ ] Three `0x09` pages run in order with individual confirmation; a failed page stops later pages.
- [ ] Verify a full 100-byte macro with nonzero final action byte against the documented upstream checksum exclusion.
- [ ] Read by ID reproduces name, mode, loops, RGB and actions without an unintended write.
- [ ] Assign to button changes only the selected mapping; ID edits do not silently rebind existing buttons.
- [ ] Advanced ID/raw HID/color/read controls remain reachable at minimum size; no unsupported Test/speed controls appear.

## Profiles and readback

- [ ] Local presets/load/save/rename/duplicate/replace/delete persist correctly; replacement/deletion can be cancelled.
- [ ] Loading a local configuration syncs changed groups; saving one does not erase an onboard bank.
- [ ] Onboard count 1–5 cannot strand the selected bank.
- [ ] Selecting each initialized bank reads its settings instead of overwriting it with local defaults.
- [ ] Initialize current profile has a clear overwrite warning and changes only the intended bank/settings.
- [ ] Core readback authorizes and validates `0C`, `04`, `05`, `06`, `08`; banks/checksums/complements must agree.
- [ ] Failed readback preserves the existing form; physical bank events refresh without invented contents.
- [ ] Firmware profile-down behavior and mappings across initialized banks are verified physically.

## Windows, tray and persistence

- [ ] Default 1360×768 layout fits normal controls; 960×640 keeps editors/navigation reachable.
- [ ] Move, resize, maximize/restore and minimize remain stable in the release executable, including mixed-DPI monitors.
- [ ] All eight sidebar pages route correctly; Overview excludes lighting/mapping/macro/tray editors.
- [ ] Mouse color preference persists; matching side-view artwork appears in the popup.
- [ ] Logo/name alignment and supplied branding remain clear at normal Windows scaling.
- [ ] Closing/minimizing to tray destroys the full UI; reopening recreates it with current state and one HID worker.
- [ ] Left/right tray clicks toggle the compact popup; repeated clicks close it.
- [ ] Popup has no square framework border or invisible first background; Settings and all targets have usable dimensions.
- [ ] Popup DPI/polling cycles show current values and lighting toggles off/on without closing the popup.
- [ ] Macros/Settings/Open shortcuts route correctly; Escape, focus loss and Quit behave correctly.
- [ ] Logo/ring and numeric tray styles follow battery/state and persist after restart, without a mouse write.
- [ ] Startup and close-to-tray preferences persist; `--minimized`, single-instance behavior and Quit work.
- [ ] Local schema migration/atomic saving preserve prior user values; unreadable settings are not silently overwritten.
- [ ] Rotating diagnostics and test markers produce useful logs without fabricated device success.

## Current visual acceptance

- [ ] Lunar Glass palette, Inter/JetBrains Mono, outline icons and selected-state contrast are consistent.
- [ ] Default Overview has full-width DPI above side-by-side Response/Power cards, with no redundant lower Profile card.
- [ ] Button inspector/categories/list match the supplied component structure and actual mouse geometry.
- [ ] Macro library and sequence scroll independently; toolbar/table headings/playback footer stay accessible.
- [ ] No orbital halo appears on Overview, Profiles or Button assignments; background layers do not show through solid mouse bodies.

Historical confirmed test runs remain in [history](history/); they do not pre-tick these release acceptance items. No battery-runtime estimate, Bluetooth, host macro playback or execution-speed control is claimed.

## v2.0.0 upgrade acceptance

- [ ] UI, tooltip, executable properties and logs show AttackShark X11 Windows v2.0.0.
- [ ] A first v2 launch migrates valid OpenShark settings only when the new destination is absent, preserving the original.
- [ ] Existing new settings take precedence; corrupt legacy/current files are not overwritten.
- [ ] An enabled legacy startup entry moves to the new executable without losing the user's enabled preference.
- [ ] Older/newer builds cannot run competing workers; quit the old tray process before launching v2.

## Assignment and macro read/write verification

- [ ] Capture separate, readable wired/wireless baselines and a known unbound macro ID without settings writes.
- [ ] Assignment smoke and full readback matrices restore every original mapping byte after each case.
- [ ] Macro cases preserve unrelated reports and restore the original decoded fields and raw response.
- [ ] Deliberate full-buffer acceptance remains separate from the normal matrix.
- [ ] Failure/restore journals remain honest; no later test runs after an unconfirmed restore.
- [ ] Manual playback and OS action effects pass independently of stored-byte readback.

Software verification passed 126 application checks plus the 55-check diagnostic example (with shared checks overlapping). These do not tick the physical boxes. The [USB session](history/assignment-macro-session-2026-12-06.md) stopped on mapping ACK/readback disagreement; original core bytes were recovered and verified. No valid macro baseline was obtained, so macro writes remain untested. Commands are in the [test guide](testing/assignments-macros.md).
