# Assignment and macro read/write tests

This suite checks the backend's read/write/readback/restoration path. It does not automatically click mouse buttons, type into other apps or play a macro. Physical effects remain separate manual checks.

The wrapper is [`scripts/test-assignments-macros.ps1`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/scripts/test-assignments-macros.ps1). The dedicated example uses shared production encoding and the same production worker for both authorized reads and writes, capturing the reader's raw responses for strict comparison. It opens no separate feature-read handle. Its verification-only worker blocks every setting-write report except `08` and `09`, and disables automatic background lighting restoration. The older timer diagnostic remains separate and unchanged.

**Current hardware result:** the USB session reproduced acknowledged mapping writes/restores whose readback did not match. Original core settings were recovered and verified; the complete matrix is not accepted. Macro reads were invalid, so no macro writes were attempted. Read the [session report](../history/assignment-macro-session-2026-12-06.md) before further physical runs.

## 1. Software checks and offline plan

From the repository root, with dependencies cached:

```powershell
./scripts/test-assignments-macros.ps1
./scripts/test-assignments-macros.ps1 -Mode plan -AllActions -FullBuffer
```

The first command runs the full application suite and simulated workflow suite. The second prints the plan without opening HID. Run `cargo fetch` first on a fresh checkout. Results are local under `artifacts/assignment-macro-tests/software/`.

| Coverage | Automated software assertions |
| --- | --- |
| Assignment encoding | Independent Haruka fixtures cover every advertised action in all 18 mapping slots; complete packet/checksum and wired-prefix comparisons |
| Assignment workflow | Side-button matrix, untouched primary/other/reserved slots, fresh readback and exact restoration |
| Macro encoding | Independent upstream cases cover IDs 0/1/255, all three modes, names, RGB, press/release, short/extended delays and page boundaries |
| Macro workflow | Mode/count/name/color changes, mouse/modifier usages, delay and capacity boundaries, ordered pages and complete readback/restore |
| Read integrity | Fresh authorization, target/profile/checksum checks, truncation/transport errors and rejection of a valid response for the wrong macro ID |
| Failure recovery | Payload applied with missing ACK, failed readback, failed recovery, failed restore, changed identity/profile and unrelated changes |
| Safeguards | Explicit CLI mode/write consent, no primary-button test mutations, immutable backup, durable pre-write journal and unconditional stop after unconfirmed restoration |
| Combined restoration | Restore button mappings first, verify unbinding, then restore the macro and verify both groups |

The simulated macro-response builder is checked against the independent upstream fixtures, rather than assumed correct. Shared tests also exercise production ACK behavior. Software results do not establish actual HID timing, playback or OS action effects.

## 2. Establish a read-only physical baseline

Quit the app through its tray **Quit** action. Closing the window is insufficient. Move the mouse to wake it. Leave only one X11 for the chosen transport connected; cable and receiver may coexist, but each run selects one transport explicitly.

Choose a **known, readable macro ID** that is unbound in the current bank. The tool cannot enumerate unused IDs or prove an unreadable ID is empty. The ID below is an example, not a recommendation to overwrite ID 7.

```powershell
./scripts/test-assignments-macros.ps1 -Mode backup -Transport wireless `
  -BackupFile artifacts/assignment-macro-tests/wireless/backup.json -MacroId 7
```

This sends read-authorization requests only. It validates the device, active bank, five core reports and selected macro response, then creates an immutable backup. An existing backup is never overwritten. The original macro's decoded fields and its complete 131-byte read response are saved alongside all raw core reports.

For assignment-only smoke testing, `-MacroId` can be omitted. The full assignment matrix needs it for the Custom macro action. Macro writes require an original macro of at most 94 encoded bytes, avoiding uncertainty in the restoration baseline's page-2 action bytes. The chosen ID must not appear in any active-bank custom-macro binding. If the original cannot be backed up, stop before writes.

## 3. Assignment smoke test, then full readback matrix

```powershell
./scripts/test-assignments-macros.ps1 -Mode assignments -Transport wireless `
  -BackupFile artifacts/assignment-macro-tests/wireless/backup.json -AllowWrites

./scripts/test-assignments-macros.ps1 -Mode assignments -Transport wireless `
  -BackupFile artifacts/assignment-macro-tests/wireless/backup.json -AllowWrites -AllActions
```

Smoke cases swap Back/Forward actions on side slots 6/7, skipping existing no-op assignments. Full mode covers all 41 advertised actions on those two slots, supplying a keyboard usage for Keyboard shortcut and the backed-up ID for Custom macro. It does not change left/right/middle, DPI, wheel or reserved slots. Independent software fixtures cover those offsets without physically replacing essential controls.

For every case the tool writes `08`, waits for confirmation, reads the result, compares the complete core reports, restores the original mapping report and verifies the original bytes. **Do not activate the reassigned side buttons, DPI/profile controls or another configurator during a matrix run.** Some assignments launch apps or change banks when activated; matrix mode only checks stored data.

If no macro ID has a valid restorable backup, `-AllActions -SkipMacroBinding` explicitly tests only the other 40 actions. It skips Custom macro rather than binding an unbacked ID. Existing no-op assignments are omitted. A successful subset is not a complete assignment pass.

The normal policy stops after a failed case. `-ContinueAfterVerifiedRestore` is an explicit diagnostic option for assignment/macro matrices: it can proceed to independent cases only when the failed case's original state was fully restored. Failures remain recorded and the command still exits unsuccessfully. An unconfirmed restoration always stops the run.

`-LogicalFeatureWrites` selects exact logical write lengths for a wired verification worker only. It is an investigative option, not a proven fix or a production default; both padded and short mapping transfers produced inconsistent results in the USB session. Never add it to routine commands to assume a pass.

## 4. Macro readback matrix

```powershell
./scripts/test-assignments-macros.ps1 -Mode macros -Transport wireless `
  -BackupFile artifacts/assignment-macro-tests/wireless/backup.json -AllowWrites
```

The 18 normal cases reuse only the backed-up ID. They cover three playback modes, loop counts 1/2/255, ASCII/multibyte names at 20 bytes, RGB, 10/1270/1280/50000 ms delays, 34/36/94/96 encoded bytes, mouse usages and modifiers. Every candidate is encoded/validated before the first write. Its three `09` pages use the production worker's ordering, pacing and ACK rules. Macro pages are not automatically replayed after a missing ACK.

Readback must match ID, name, mode, loops, RGB and every event. Unrelated core reports must stay unchanged. Original macro restoration is verified against both decoded contents **and raw response bytes**. Reserved/padding differences do not silently count as exact restoration.

The 100-byte case with a nonzero final action byte is a separate explicit check because the authoritative builder excludes that byte from its checksum:

```powershell
./scripts/test-assignments-macros.ps1 -Mode macros -Transport wireless `
  -BackupFile artifacts/assignment-macro-tests/wireless/backup.json -AllowWrites -FullBuffer
```

It is included in the offline suite; it is not an established physical pass. No playback is triggered, including for long-delay, high-loop-count or deliberately capacity-filling cases.

## 5. Repeat for wired USB

Connect the cable, quit the app and create a **separate** backup with `-Transport wired` and a path such as `artifacts/assignment-macro-tests/wired/backup.json`. Repeat the write modes against that backup. A wireless backup is not accepted for a wired run. If wired macro readback is unavailable, macro writes stay blocked; do not infer support from software fixtures.

## 6. Manual effects and playback

Stored-byte readback does not prove a button emitted the correct OS event. After automated cases restore successfully, use a blank text editor and the app to test a short, balanced macro: **A down → A up, 100 ms delays, Fixed loop, once**. Use the backed-up ID and a temporary side-button binding. Test one mode at a time; stop held/toggle playback before making more changes. Avoid long-delay/full-buffer diagnostic sequences for playback.

| Manual check | Record |
| --- | --- |
| Side-button location | Front/rear button emits the intended action |
| Keyboard assignment | Expected key/modifier output, with no stuck modifier |
| Fixed loop | Exactly the selected number of repetitions |
| Until key press | Starts/stops according to firmware behavior |
| While held | Stops on release, with no stuck key |
| Mouse-event macro | Expected press/release behavior in a safe target |
| Media/browser/device/profile actions | Correct effect, one action at a time, with relevant bank/settings baselines |

For tests that changed both a macro and its binding, quit the app and explicitly restore both:

```powershell
./scripts/test-assignments-macros.ps1 -Mode restore-all -Transport wireless `
  -BackupFile artifacts/assignment-macro-tests/wireless/backup.json -AllowWrites
```

This restores/validates the original mappings before uploading the original macro. `restore-assignments` and `restore-macro` are also available for one-group recovery. They refuse unrelated changes; the tool does not reset other settings to force a pass. If manual actions changed DPI/profile/lighting, reconcile those changes before attempting restoration.

## Failures and evidence

Every case has a synchronously saved `WRITE_BEGIN` journal entry before its mutation. A failed test stops the matrix after one bounded restoration attempt unless verified-restoration continuation was explicitly selected. An unreadable/wrong-device/wrong-bank or failed restoration stops all further case writes and reports **RESTORATION UNCONFIRMED**. Keep the backup. Wake/reconnect and inspect first; use an explicit restore command only on the original target/bank. Do not overwrite the baseline with the uncertain state. The default matrix's automatic restoration is covered by its case journal; explicit recovery has its own journal/summary.

Each run creates a unique JSONL journal and JSON summary beside the backup. The PowerShell wrapper also saves a timestamped console log containing TX/RX and worker diagnostics. PASS is recorded only after test readback and original-state restoration succeed. Playback remains explicitly untested in automated summaries. Process termination/unplugging can interrupt restoration; the immutable backup and explicit restore modes exist for that case, not as a guarantee of recovery.

Record separate wired/wireless observations in [implementation status](../implementation-status.md). See [known issues](../known-issues.md) for unresolved authorization/ACK behavior. No timer, profile-initialization, firmware, bootloader or undocumented reset commands are part of this suite.
