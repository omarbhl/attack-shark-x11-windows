> Historical evidence. This records the scope and software state at the time of review; it is not current feature acceptance. See [known issues](../known-issues.md) and [the current checklist](../implementation-status.md).

# Windows feature and logic audit against the Linux reference

What this repo does: OpenShark is a Rust/GPUI Kit Windows configurator for one connected Attack Shark X11, with a serialized HID worker, automatic settings synchronization and disposable settings/tray windows. This review assumes one user, rapid UI edits and cable/receiver transitions; multiple attached mice are considered only where selection can affect the target.

Reviewed 2026-12-03. Linux reference pinned to **7216382660c1999c1ed4fde75a821b8f05fd5637**; OpenShark source reviewed as **1.6.2**. Linux-specific packaging, udev, DBus and desktop integration are excluded from proposed Windows work. A matching feature here means an implemented source path, not hardware acceptance.

## Scope and authority

Read the reference C++ entry point, device implementation/header, main window/controller, settings controller, types/DPI table, profile store, both UI control definitions, README and both protocol/reverse-engineering documents. Reviewed the corresponding OpenShark protocol, worker, model, readback, storage, controls, all four pages, tray/window lifetime, Windows integration, diagnostics and existing test fixtures. No Linux app build, new hardware access, firmware probing, runtime UI test or automatic test suite was run. Vendored framework internals were inspected only where needed to check notification/tray claims.

The existing pinned Haruka driver remains the current packet authority. The Linux project is additional comparative evidence. Its README and prose are not proof of implemented behavior, and source conflicts do not authorize replacing bytes or existing 03 55 telemetry semantics.

**Only production change authorized and made:** popup side-profile selection now follows the saved mouse color: white/fallback -> white side profile; black (stored ID 2) -> black side profile. Assets are embedded, the snapshot refresh notices preference changes, and both caches are released with window lifetime. No mouse communication logic changed.

## Important result

The Linux app does not solve missing ACKs by waiting more reliably: its apply routine treats an accepted OS Feature Report as success and drains incoming events afterward. OpenShark deliberately waits for a matching firmware ACK and reports ambiguity. Do not remove that distinction merely to suppress an error.

Read-only inspection of ten retained local logs found **2,883 received packets with prefix 03 55**, **zero with 03 10**, and **six TIMEOUT records**. These counts describe existing files at review time, not a controlled test or proof of the timeout cause. Adding 03 10 compatibility is warranted for that documented firmware family, but cannot honestly be called the demonstrated fix for this unit’s recorded timeouts.

## Must fix

### A1. Wired FA61 devices are excluded

- **What this is:** Discovery chooses the command collection and matching telemetry collections.
- **Problem:** The Linux implementation supports FA61 as current wired and FA55 as legacy. OpenShark filters only FA55 and FA60, so a wired FA61 unit is never discovered and a connected receiver can be mistaken for the active target.
- **Smallest proposed change:** Add FA61 as a verified wired identity alongside FA55, retain interface/collection matching, and check cable-priority transitions on that unit. Do not replace the Windows collection logic with hidraw assumptions.
- **If skipped:** That wired hardware variant remains unsupported despite the general wired-support claim.
- **Evidence:** [Linux core/types.h:L13](https://github.com/iago-fragnan/attack-shark-x11-linux/blob/7216382660c1999c1ed4fde75a821b8f05fd5637/core/types.h#L13); [Linux device/attackshark_device.cpp:L150](https://github.com/iago-fragnan/attack-shark-x11-linux/blob/7216382660c1999c1ed4fde75a821b8f05fd5637/device/attackshark_device.cpp#L150); [src/device.rs:L304](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs).
- **Confidence:** Confirmed cross-repo compatibility gap; not observed on the current unit. **Not implemented in this review.**
### A2. The 03 10 firmware dialect is not decoded

- **What this is:** The input parser recognizes acknowledgments, physical DPI changes and battery state.
- **Problem:** Our parser rejects every non-55 prefix. The Linux source handles 03 10 ACK/DPI events and ten-step battery levels. It also uses charging=02/full=03, whereas the current 03 55 authority uses full=02/charging=03.
- **Smallest proposed change:** Introduce an explicit evidence-backed dialect decoder, with separate level/state normalization. Preserve 03 55 direct percentages, including 1–10%; never multiply all low percentages by ten or globally swap charging enums.
- **If skipped:** The documented 03 10 family can time out after a real ACK, miss hardware stage events, and show no battery data.
- **Evidence:** [Linux device/attackshark_device.cpp:L325](https://github.com/iago-fragnan/attack-shark-x11-linux/blob/7216382660c1999c1ed4fde75a821b8f05fd5637/device/attackshark_device.cpp#L325); [src/protocol.rs:L422](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/protocol.rs).
- **Confidence:** Confirmed parser incompatibility; the existing local logs do not show this dialect. **Not implemented in this review.**
### A3. 24,000 DPI has the same encoding as 12,000

- **What this is:** The encoder turns the selected DPI label into report-04 bytes and multiplier flags.
- **Problem:** The 24,000 request is halved to 12,000, but the double flag requires value <24,000 and the triple flag starts at 24,100. Thus encode(12000) and encode(24000) are both (8D,01,false,false). Changing only that stage from 12,000 to 24,000 can produce no changed report at all. 20,100 and 20,200 also alias in our quantized encoder.
- **Smallest proposed change:** Resolve upper-range encodings with captured hardware/official authority evidence, then make labels/round-trip behavior reflect representable values. Until resolved, do not advertise those labels as distinct confirmed settings.
- **If skipped:** The UI can display a distinct DPI value while transmitting identical bytes or nothing.
- **Evidence:** [src/protocol.rs:L305](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/protocol.rs); [src/protocol.rs:L281](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/protocol.rs); [Linux core/types.h:L114](https://github.com/iago-fragnan/attack-shark-x11-linux/blob/7216382660c1999c1ed4fde75a821b8f05fd5637/core/types.h#L114).
- **Confidence:** Source-proven. **Not implemented in this review.**
### A4. Pending unrelated edits can reverse a physical DPI change

- **What this is:** Physical DPI events should update software state without programming the mouse back.
- **Problem:** Model.poll discards the event’s stage whenever any edit is dirty or any batch is active, but still advances handled_stage and queued_config.stage. Example: while a polling edit is pending, the mouse moves A -> B physically; the form stays A, the baseline becomes B, and the next diff includes report 04 restoring A.
- **Smallest proposed change:** Distinguish a pending local DPI-stage choice from unrelated pending edits. Reconcile hardware events and in-flight snapshots without consuming a physical update that was never reflected in the model.
- **If skipped:** Fast polling/lighting edits can fight the mouse’s physical DPI button and introduce extra writes.
- **Evidence:** [src/model.rs:L202](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/model.rs); [Linux atsx11.cpp:L170](https://github.com/iago-fragnan/attack-shark-x11-linux/blob/7216382660c1999c1ed4fde75a821b8f05fd5637/atsx11.cpp#L170).
- **Confidence:** Source-proven. **Not implemented in this review.**
### A5. Background lighting failure leaves confirmation state misleading

- **What this is:** The worker restores report 05 after a physical DPI event.
- **Problem:** On a restore timeout it sets quarantine=true and changes the message, but does not publish a failed write result. The model can retain its previous successful result/confirmed config, and the header may still say Synced until another user write fails against quarantine.
- **Smallest proposed change:** Publish one shared explicit unconfirmed/error state for background and foreground transactions; reflect it in model/header/recovery before accepting another batch. Keep the error instead of silently clearing it.
- **If skipped:** An unconfirmed LED state looks confirmed and the next unrelated setting is the first place the blocked state becomes evident.
- **Evidence:** [src/device.rs:L609](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs); [src/ui/shell.rs:L287](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/shell.rs); [src/model.rs:L128](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/model.rs).
- **Confidence:** Source-proven. **Not implemented in this review.**

## Should fix

### A6. Physical lighting restoration has no baseline immediately after launch

- **What this is:** The one-second restore uses the last known configuration in the HID worker.
- **Problem:** last_config starts as None and is set only by successful apply/read. A physical DPI change before either operation schedules no lighting restore. Also, first edits build whole report groups from local/default fields, not a device snapshot. Linux restores its UI configuration, but it also does not read the actual settings at startup.
- **Smallest proposed change:** Choose a clear non-writing startup read/reconciliation policy, or label local-vs-device state and gate restore until a trusted baseline exists. Do not blindly push saved local settings as a startup repair.
- **If skipped:** Behavior depends on whether a write/read happened earlier, and unrelated fields in a first edited report group can overwrite unknown mouse values.
- **Evidence:** [src/device.rs:L272](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs); [src/device.rs:L591](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs); [Linux atsx11.cpp:L389](https://github.com/iago-fragnan/attack-shark-x11-linux/blob/7216382660c1999c1ed4fde75a821b8f05fd5637/atsx11.cpp#L389).
- **Confidence:** Source-proven. **Not implemented in this review.**
### A7. Shared preset names hide different values

- **What this is:** Battery Saver, Balanced and Competitive names exist in both apps.
- **Problem:** Our presets start from different defaults and override only some fields. Balanced/Competitive retain stage index 1 (800 DPI) rather than Linux index 2 (1600); Competitive keeps Off/green/ripple=true rather than Static/red/ripple=false. Battery Saver also inherits ripple=true. Our enable mask still includes a sixth stage.
- **Smallest proposed change:** Define each preset explicitly or document intentional new values under distinct names. Align all fields only if the project wants Linux preset equivalence.
- **If skipped:** Users selecting the same preset name get materially different pointer/lighting behavior.
- **Evidence:** [Linux settings.cpp:L107](https://github.com/iago-fragnan/attack-shark-x11-linux/blob/7216382660c1999c1ed4fde75a821b8f05fd5637/settings.cpp#L107); [src/profiles.rs:L136](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/profiles.rs); [src/protocol.rs:L40](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/protocol.rs).
- **Confidence:** Source-proven. **Not implemented in this review.**
### A8. Manual device choice does not survive restart

- **What this is:** The Device page lets the user pick a specific discovered mouse/collection.
- **Problem:** The chosen path lives only in Controller Shared.selection. Store has no persisted device selection, while Linux saves devicePath. Restart silently returns OpenShark to automatic selection.
- **Smallest proposed change:** Persist a stable selected-device identity with a clear automatic-selection option and safe missing-device handling; validate collection identity on reconnect.
- **If skipped:** A user who selected a particular device can configure a different matching device after restarting.
- **Evidence:** [src/device.rs:L42](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs); [src/profiles.rs:L11](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/profiles.rs); [Linux settings.cpp:L242](https://github.com/iago-fragnan/attack-shark-x11-linux/blob/7216382660c1999c1ed4fde75a821b8f05fd5637/settings.cpp#L242).
- **Confidence:** Confirmed persistence difference; impact depends on having multiple matching devices. **Not implemented in this review.**
### A9. Macro IDs lack a complete lifecycle contract

- **What this is:** OpenShark has onboard macros beyond the Linux implementation.
- **Problem:** Changing an existing macro ID uploads the new ID but neither clears the old device slot nor updates button assignments using it. There is no whole-macro delete action. Global Config validation also does not reject duplicate IDs loaded from settings, although the editor rejects duplicate edits.
- **Smallest proposed change:** Document ID edits as copy-to-new-slot unless a true move is implemented; validate unique IDs on load/save, and define local deletion vs device deletion only using supported protocol operations.
- **If skipped:** Old mapped macros can remain active while the UI shows a different ID, and hand-edited duplicate IDs can collapse uploads into the same pages.
- **Evidence:** [macro editor](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/macro_editor.rs); [src/protocol.rs:L194](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/protocol.rs); [src/device.rs:L113](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs).
- **Confidence:** Source-proven lifecycle/validation gaps; hardware deletion semantics are not established by the Linux repo. **Not implemented in this review.**
### A10. Existing fixtures do not validate the current app

- **What this is:** Tests are present but belong partly to the old protocol/UI.
- **Problem:** The default packet test expects the old Linux five-stage mask/defaults, while Config::default now differs. UI fixtures still click stage-0 although the compact editor uses dpi-slot-0. Passing release compilation does not validate the redesigned synchronization queue.
- **Smallest proposed change:** Rebaseline protocol fixtures, add pure tests for dialect normalization/encoding and rapid-edit state transitions, and update current UI IDs before using the suite as acceptance evidence. No test run was performed here.
- **If skipped:** Future test failures mix stale expectations with real bugs, and unsafe changes can hide behind an apparently substantial suite.
- **Evidence:** [src/tests.rs:L12](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/tests/legacy/software.rs); [src/ui/tests.rs:L71](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/tests/legacy/ui.rs); [src/ui/pages/overview.rs:L46](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/pages/overview.rs).
- **Confidence:** Source-proven. **Not implemented in this review.**
### A11. The popup Settings shortcut can trap the Device details action

- **What this is:** QuickSection selects a focused editor independently of Page.
- **Problem:** Opening Settings from the popup leaves quick_section=Some(Settings). The Settings Device details button sets page=Device but does not clear quick_section, so render still selects Settings. The sidebar works because it clears the override.
- **Smallest proposed change:** Route the Device details action through the same navigation helper or clear the quick-section override when setting Page::Device.
- **If skipped:** The Device details button appears unresponsive specifically after popup navigation.
- **Evidence:** [src/ui/pages/settings.rs:L120](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/pages/settings.rs); [src/ui/shell.rs:L331](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/shell.rs); [src/ui/mod.rs:L82](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/mod.rs).
- **Confidence:** Source-proven. **Not implemented in this review.**
### A12. Deep-sleep boundaries produce different packets

- **What this is:** Both apps pack deep sleep into report-05 nibbles.
- **Problem:** At 16, 32 and 48 minutes, Linux computes the upper bucket with floor((minutes-1)/16), while ours uses minutes & F0. The upper nibble differs exactly at those boundaries even when speed and brightness match.
- **Smallest proposed change:** Verify those boundary packets against firmware/official evidence before choosing one packing rule. Keep current bytes until that review is authorized.
- **If skipped:** Boundary durations may be represented differently from the requested label on one firmware family.
- **Evidence:** [Linux device/attackshark_device.cpp:L507](https://github.com/iago-fragnan/attack-shark-x11-linux/blob/7216382660c1999c1ed4fde75a821b8f05fd5637/device/attackshark_device.cpp#L507); [src/protocol.rs:L228](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/protocol.rs).
- **Confidence:** Confirmed byte disagreement; which implementation is correct is not established by comparison alone. **Not implemented in this review.**

## Nice to have

### A13. Show when RGB controls do not affect the selected effect

- **What this is:** Custom RGB is meaningful for Static/Breathing, while Neon/DPI modes derive their own colors.
- **Problem:** Linux disables/explains its custom-color button outside those two modes. Our lighting picker remains active in Off/Neon/DPI modes, inviting changes that do not visibly change the current effect.
- **Smallest proposed change:** Disable the picker for those modes or label the value as a saved custom color for Static/Breathing. Preserve the chosen value without pretending it controls a rainbow/DPI effect.
- **If skipped:** Users can mistake expected firmware behavior for a broken color picker.
- **Evidence:** [Linux atsx11.cpp:L309](https://github.com/iago-fragnan/attack-shark-x11-linux/blob/7216382660c1999c1ed4fde75a821b8f05fd5637/atsx11.cpp#L309); [src/ui/pages/overview.rs:L295](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/pages/overview.rs).
- **Confidence:** Source-proven. **Not implemented in this review.**

## Feature-by-feature comparison

Every user-facing control/README feature in the Linux app and every current OpenShark mouse/application capability is covered below. Linux-only OS integration is excluded from the work list. **Extra** means our app implements a feature the Linux source cannot validate.

| ID | Feature | Linux implementation | OpenShark implementation | Decision |
|---|---|---|---|---|
| D01 | USB wired identity | FA61 plus FA55 legacy | FA55 only | Gap A1; add verified FA61 identity, not a Linux integration change. |
| D02 | 2.4 GHz receiver identity | VID 1D57 / PID FA60 | Same | Keep. |
| D03 | Configuration interface | USB interface 2 hidraw node | Interface 2 Feature Report collection plus same-device input collections | Keep Windows collection/descriptor handling. |
| D04 | Automatic selection | Wired preferred, scans every 2 s | Wired preferred, scans every 2 s | Equivalent policy for supported IDs; FA61 missing. |
| D05 | Cable/receiver transition | Overrides even a saved receiver path when cable is present | Automatic mode follows wired; explicit path remains pinned | Validate/clarify manual-pin vs cable-override policy; do not silently change it. |
| D06 | Manual target selection | Selectable and persisted devicePath | Selectable only for the running session | Gap A8. |
| D07 | Show-all device list | Can list arbitrary HID devices | Write targets restricted to recognized mouse IDs | Keep restricted writes; an optional diagnostic-only list is not required for parity. |
| D08 | Reconnect/unplug | Hotplug reopens preferred hidraw | Worker reconnect, revision counter, stale state reset | Keep Windows path; manual cable tests remain required. |
| D09 | Feature-report length | Logical ioctl lengths: 56/15/9/59; 64-byte local buffer | Logical reports padded to actual Windows feature length (134 in inspected collection logs) | Keep descriptor-based Windows padding; do not hardcode Linux prose’s 64 bytes. |
| D10 | Multiple mouse isolation | Groups sibling paths by USB parent | Groups Windows collections by physical parent identity | Keep; no new concurrent-writer feature needed. |
| S01 | Click auto-apply | Immediate full configuration | 180 ms coalescing, one normal batch pending at model level | Intentional Windows app policy; keep responsive local feedback. |
| S02 | Typed edit pause | 350 ms | 350 ms | Equivalent. |
| S03 | Changed-report selection | Sends 04,05,06,08 for every full apply | Computes changed groups and orders macro pages before mappings | Keep; Linux full-reset approach loses custom mappings. |
| S04 | Firmware confirmation | Parses ACK signals, but apply does not require one | Matching positive ACK required; timeouts/rejections quarantine | Keep explicit uncertainty. Linux’s success result is weaker evidence. |
| S05 | Report settling | 150 ms between writes in full apply | Shared minimum 150 ms ACK settling, plus foreground/model delay | Keep; do not equate pacing with proof against lost ACKs. |
| S06 | Command timeout | No per-command firmware-ACK wait in apply | 1 s wired / 2 s receiver | No Linux timeout value to copy. Validate our deadlines separately. |
| S07 | Queued edits after failure | No ACK-based quarantine | Pending ambiguity stops writes; reconnect/read recovery | Keep principle; fix background failure-state publication A5. |
| S08 | Local vs hardware initial state | Reads QSettings, not current hardware despite README checkbox | Reads JSON; authorized hardware read is explicit | Neither proves startup hardware state. A6. |
| P01 | Polling rates | 125/250/500/1000 Hz | Same | Equivalent report-06 payload at profile 1. |
| P02 | Polling rate payload | 08/F7,04/FB,02/FD,01/FE | Same | No packet correction needed. |
| P03 | Debounce | Even 4–50 ms; ((ms-4)/2)+2 | Even 4–50 ms; ms/2 | Mathematically equivalent on the validated range. |
| P04 | Angle snapping | Boolean at report-04 byte 3 low value | Same exposed Boolean | Keep known bit meaning; byte-3 high bits need separate authority if added. |
| P05 | Ripple control | Boolean at report-04 byte 4 low value | Same exposed Boolean | Keep. |
| P06 | Motion Sync | No user control | Intentionally absent | No Linux feature to import. |
| I01 | DPI editable stages | Five enabled UI slots; sixth fixed 22,000 bytes; mask 1F | Eight editable slots and enable mask | Existing extension from pinned authority; do not reduce to five automatically. |
| I02 | Active DPI selection | One-based stage byte 24; UI indices 0–4 | One-based byte 24; UI indices 0–7 | Common layout; range differs by exposed capability. |
| I03 | DPI values through 10,000 | 50-step nonlinear table | Same common codes | All 220 shared raw table entries through 12,000 match. |
| I04 | DPI 10,100–12,000 | 100-step table + high flag | Same raw code/high tuple | Common range agrees. |
| I05 | DPI above 12,000 | Duplicated range masks, max 22,000 | Separate double/triple flags, advertised max 25,000 | Firmware/source conflict. Fix proven aliases A3 before claiming distinct upper labels. |
| I06 | 20,100 DPI special case | Code EB + high flag + both masks | Code 76 + high flag + double only; aliases 20,200 | Capture/resolve; source difference is real, firmware winner is unproven. |
| I07 | Per-stage RGB | Eight triplets, fixed built-in colors | Eight editable triplets | Keep extension; common offsets 25–48. |
| I08 | DPI indication vs LOD byte 49 | Hardcoded 02, called LOD in prose; no UI LOD control | 1/2/3 Blink/Static/Disabled indication | Do not add LOD from a comment or overwrite indicator semantics without evidence. |
| I09 | Stage enable/disable | Fixed 1F mask | Editable mask, at least one enabled | Keep extension. |
| I10 | Physical DPI event | 03 10 10, with alternate byte-4 fallback | 03 55 10 with byte-3 one-based stage | Compatibility A2; pending-edit reconciliation bug A4. |
| I11 | DPI slider/editor | Five spinboxes | Compact chips, selected-slot editor and active-stage slider | Implemented; current UI selectors/tests need A10 rebaseline. |
| L01 | Main lighting effects | Off, Static, Breathing, Neon, Color Breathing, Static DPI, Breathing DPI | Same seven modes and 0x00–0x60 opcodes | Equivalent common mode values. |
| L02 | Custom RGB | Picker enabled for Static/Breathing only | Picker plus hex remains active for all modes | UI clarity A13; packet RGB offsets agree. |
| L03 | Brightness | Builder supports 1–8; no dedicated UI/persistence field | Editable 1–8 slider and numeric field | OpenShark extension; do not infer Linux UI supports this. |
| L04 | Effect speed | Builder clamps 1–8, ordinary UI/config collection uses default 1 | Editable 1–5 from pinned authority | Range conflict, not an automatic request to add 6–8. |
| L05 | Main effect Off | Mode 0 and RGB zeroed | Mode 0, preserves saved RGB | Both send Off opcode; preserve user color unless target evidence requires zeroing. |
| L06 | All lights off | Main mode Off; byte 49 remains hardcoded 02 | Main mode 0 and DPI indication 3; session restore option | Keep explicit app feature; unknown hardware feedback LEDs still require acceptance. |
| L07 | Post-DPI lighting restoration | 1 s timer using current UI config unless Static DPI | 1 s worker timer unless Static DPI, only with last_config | Same intention; cold baseline A6 and failure status A5. |
| W01 | Sleep timer | Whole 1–30 min, encoded x2 | 0.5–30 min in half-minute steps, encoded x2 | Keep additional half-minute support from current authority. |
| W02 | Deep sleep | 1–60 min; bucket floor((t-1)/16) | 1–60 min; high nibble t & F0 | A12: disagreement at 16/32/48 only. |
| W03 | Lighting/power checksum | 16-bit BE sum bytes 3–10 at 11/12 | Same | Equivalent; no checksum rewrite needed. |
| B01 | Battery events | 40 event; accepts 10 and 55 prefixes | 40 and 41 events; 55 prefix only | A2; retain current 41 support. |
| B02 | Battery percentage | 10-prefix raw <=10 scaled x10; 55 direct | 55 direct 0–100 | Correct for current logged dialect. Do not apply global x10 heuristic. |
| B03 | Charging/full enums | State 02 charging, 03 full; forces charging when wired | State 03 charging, 02 full; transport independent | Resolve by dialect/evidence; do not copy global enum swap or infer charging solely from cable. |
| B04 | Freshness/unknown | Cached battery with no age expiry; wired can show a charging-filled bar without a percentage | 60 s freshness cutoff, unknown/stale/disconnected states | Keep explicit age/unknown data handling. |
| B05 | Low/critical alerts | 20% and 5%, suppress repeats until recovery/charging | Same thresholds/suppression, native GPUI Windows notifications | Implemented source path; actual Windows delivery still manual acceptance. |
| B06 | Battery state colors | Charging label/lightning and progress | Semantic tray ring, popup/header/rail colors and text | Keep additional Windows UI feature. |
| F01 | Local profile create/save/load/delete | Named INI files, overwrite/delete prompts | Named configurations in atomic JSON, overwrite/delete prompts | Common capability; persistence format intentionally differs. |
| F02 | Built-in presets | Office/Balanced/Competitive explicit five-stage values | Same names but inherited defaults differ | A7; align explicitly or document intentional values. |
| F03 | Local preference persistence | QSettings settings + separate INI profiles | Atomic temp replacement, schema migration, corrupt-file preservation | Keep OpenShark protections. |
| F04 | Read actual current configuration | Not implemented; loads last local settings | Authorized A0 + feature reads for profiles/DPI/LED/polling/mappings | Extra; cannot validate its offsets/semantics from this Linux source. |
| F05 | Onboard bank select/count/init | Always bank/header 01; no bank management UI | Bank 1–5 selection/count/initialization | Extra; keep separate from local profiles, hardware acceptance required. |
| F06 | Hardware profile switch event | No handler | 03 55 80 -> read/reconcile | Extra; test without assuming Linux parity. |
| M01 | Default button slots | Rewrites fixed defaults in every full apply | Defaults plus explicit restore action | Common defaults agree at profile 1. Keep explicit restore, not automatic reset. |
| M02 | Custom button remapping | No editor, default reset only | Eight exposed physical slots mapped into 18 stored slots | Extra; no Linux proof of all actions. |
| M03 | Keyboard/media/system mappings | No custom UI | Action table plus modifier/usage parameters | Extra from pinned authority, needs meaningful parameter validation/acceptance. |
| M04 | DPI/polling/light/profile button actions | Default DPI cycle only | Additional firmware actions including profile and lighting cycles | Extra, retain documented unsupported-command exclusions. |
| M05 | Macro create/select/metadata | README marks macro support unfinished; no command builder/editor | ID/name/loops/indicator color plus editor | Extra; lifecycle gap A9. |
| M06 | Macro press/release/delay actions | Not implemented | Key actions, delay encoding, remove/clear actions | Extra; 100-byte capacity, 10–50,000 ms validated in source. |
| M07 | Macro modes | Not implemented | Fixed loop/until key press/while held | Extra; hardware acceptance pending. |
| M08 | Macro transfer/readback | Not implemented | Three report-09 pages and authorized readback | Extra; retain explicit full-capacity checksum/read-layout caveats. Linux cannot resolve them. |
| M09 | Macro deletion/ID changes | Not implemented | No complete hardware move/delete lifecycle | A9; do not invent delete commands from absent Linux code. |
| M10 | Left-click macro reports 32/33 | Not implemented | Intentionally absent | Not the same as general action-18 button mappings; keep exclusion. |
| A01 | Tray show/quit | Static icon, left Show/right native menu | Battery/state icon, both-button custom popup, Open/Quit | Implemented Windows product behavior. |
| A02 | Close/minimize lifecycle | Hides existing Qt window; minimized startup still constructs it | Disposes settings/popup views; startup can create neither | Keep on-demand lifetime; do not copy retained Qt UI. |
| A03 | Popup preview color | No custom popup | White/black side profile now follows saved preference in 1.6.2 | Only behavior change implemented in this review. |
| A04 | Window navigation/layout | Qt main/settings windows | Sticky header/device rail and right-hand scrolling; move/resize/maximize | Implemented; A11 is a concrete navigation defect. Native geometry remains manually tested. |
| A05 | Startup preference | Platform startup integration | Per-user Windows registration with --minimized | Windows implementation exists; platform plumbing is outside this comparison. |
| A06 | Second launch/single writer | No explicit single-instance guard in main | Named mutex + activation event | Keep additional Windows safety/lifetime behavior. |
| A07 | Diagnostics | Optional TX logging using ATTACKSHARK_DEBUG | Rotating TX/RX/ACK/batch/panic logs, log-folder and marker actions | Keep; inspect observed packets before proposing protocol changes. |
| A08 | Readiness/testing evidence | No test target/suite in inspected build definition | Existing fixtures stale; current acceptance checklist unchecked | A10. Neither source review nor a README checkmark proves runtime correctness. |
| A09 | Firmware flashing/bootloader/wakeup | No implemented feature | Intentionally absent | No requirement to add speculative or unsupported hardware commands. |

Reviewed feature rows: **76**. Related features are split where data encoding and UI behavior have different conclusions.

## Packet and source conflicts — do not copy blindly

| Item | Evidence and result |
|---|---|
| Report 04 length/header | Linux builder sends 04 38 01 and 56 logical bytes; its PROTOCOL.md instead calls it 64 bytes with byte 1 = 09 or 10 and byte 3 = stage count. The builder actually puts angle snapping at byte 3 and enable mask at byte 5. Treat that prose as inconsistent, not a new packet specification. |
| Windows transport padding | Our descriptor reports a 134-byte Feature Report collection in the inspected logs. Linux ioctl logical lengths and 64-byte buffers do not override Windows descriptor requirements. |
| Shared DPI codes | A read-only comparison found all 220 common raw table entries through 12,000 identical. No reason to rewrite the low DPI table. |
| Upper DPI flags | Linux duplicates its range mask into bytes 6 and 7, preloads fixed stage 6, and uses special 20,100 EB. Current authority/our encoder use separate double/triple bits. The distinction must be resolved per firmware, not mixed into one universal packet. |
| 24,000 alias | Our tuple for both 12,000 and 24,000 is (8D,01,0,0). Our 20,100 and 20,200 both become (76,01,1,0). These are static encoding facts; hardware DPI was not measured. |
| Byte 49 | Linux prose calls fixed 02 LOD; our pinned builder calls the byte DPI indication. Linux has no actual LOD selector or setter to port. |
| Deep-sleep upper nibble | At 16: ours 10 / Linux 00; at 32: ours 20 / Linux 10; at 48: ours 30 / Linux 20 (hex before adding speed). Other 1–60 durations agree in that nibble. |
| Debounce | ((ms-4)/2)+2 equals ms/2 for even allowed values. This is a notation difference, not a bug. |
| Button checksum | Linux computes its fixed default low byte; ours computes 16-bit BE for custom mappings. Default profile-1 packets agree, but copying only the low-byte path would discard general custom-map validation. |
| Battery states | Linux treats 02 as charging even for accepted 55-prefix battery data and infers charge from wired mode; current authority uses 03 for charging. Existing local logs support preserving the current 55 parser while separately adding verified compatibility. |
| Startup readback | Linux README checks this feature, but loadSettings reads QSettings only. There is no HIDIOCGFEATURE readback implementation in its device class. Do not cite that checkbox as proof. |
| ACK success | Linux applies four writes and returns true after successful ioctls, without requiring an ACK. Our quarantine is intentional; investigate missing ACKs rather than removing confirmation. |
| Macro/onboard banks | Linux does not implement those features. Our three-page checksum exclusion and read layout remain current-authority caveats, not solved by this comparison. |

Primary evidence: [Linux device source](https://github.com/iago-fragnan/attack-shark-x11-linux/blob/7216382660c1999c1ed4fde75a821b8f05fd5637/device/attackshark_device.cpp), [types/table](https://github.com/iago-fragnan/attack-shark-x11-linux/blob/7216382660c1999c1ed4fde75a821b8f05fd5637/core/types.h), [main UI logic](https://github.com/iago-fragnan/attack-shark-x11-linux/blob/7216382660c1999c1ed4fde75a821b8f05fd5637/atsx11.cpp), [preset/storage logic](https://github.com/iago-fragnan/attack-shark-x11-linux/blob/7216382660c1999c1ed4fde75a821b8f05fd5637/settings.cpp), [protocol document](https://github.com/iago-fragnan/attack-shark-x11-linux/blob/7216382660c1999c1ed4fde75a821b8f05fd5637/docs/PROTOCOL.md), [reverse-engineering narrative](https://github.com/iago-fragnan/attack-shark-x11-linux/blob/7216382660c1999c1ed4fde75a821b8f05fd5637/docs/REVERSE_ENGINEERING.md).

## Proposed Windows work checklist — not implemented

- [ ] A1: Add verified FA61 discovery/classification and exercise cable/receiver priority.
- [ ] A2: Define/test explicit 03 10 dialect handling without changing current 03 55 percentages/state semantics.
- [ ] A3: Resolve distinct upper DPI values, quantization and readback/label consistency.
- [ ] A4: Preserve physical DPI changes during unrelated pending edits.
- [ ] A5: Publish background write failures into the same confirmation/recovery state as foreground failures.
- [ ] A6: Decide and document a trusted non-writing startup/read baseline and lighting-restore policy.
- [ ] A7: Explicitly define all preset values; agree whether matching names promise Linux equivalence.
- [ ] A8: Persist manual target selection with safe fallback if that preference should survive restart.
- [ ] A9: Define macro ID/delete semantics and reject duplicate stored IDs.
- [ ] A10: Rebaseline fixtures/UI IDs and add hardware-free queue/parser/encoding regression checks.
- [ ] A11: Clear focused-editor navigation when Settings opens Device details.
- [ ] A12: Resolve the 16/32/48-minute deep-sleep packet disagreement with evidence.
- [ ] A13: Explain or disable custom RGB controls in effects that do not use them.

No automatic protocol fallback, no weakening of ACK confirmation and no Linux OS integration is proposed. This checklist is review output, not authorization to implement it.

## Coverage and limits

The Linux source snapshot is retained under .reference/linux-feature-audit (ignored workspace reference); public links above are pinned to the reviewed commit. OpenShark runtime code changed only for preference-selected popup artwork, its asset loading/cache and the version stamp. Documentation records findings without changing the project’s current protocol authority.

**Verdict:** the common low-level mouse features broadly match, and OpenShark implements substantially more UI/macro/profile functionality. Compatibility dialects, upper DPI aliases and synchronization edge cases need attention before claiming complete X11 support.

**Not checked:** live hardware behavior, native rendering, firmware identity on an FA61/03 10 unit, packet captures generated for this review, macro execution/deletion semantics and automated test execution. Linux-only OS features were intentionally excluded.

## Post-review repository note — 1.7.0

This review retains its 1.6.2 baseline and 13 findings. Version 1.7.0 adds direct popup controls and reorganizes documentation; it does not implement the proposed protocol/worker fixes. Source links now point to current modules or preserved legacy fixtures; original line references describe the reviewed snapshot. Legacy fixtures are inactive and need rebaselining.
