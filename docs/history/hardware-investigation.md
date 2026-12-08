# Hardware investigations

Historical observations and mitigation work, ordered by investigation. Current support status is summarized in [known issues](../known-issues.md). Original hardware findings and restore records are preserved below; they do not establish acceptance of later UI releases.

<a id="ack-session-recovery"></a>

## ACK session recovery — 1.8.3

Reviewed 2026-12-05. This fixes the missing recovery step in the bounded retry path; the underlying receiver/driver fault is not established by the available logs. Physical acceptance of this build remains pending.

### Observed evidence

The user's **1.8.2** session beginning at 12:46:58 UTC contains this sequence:

| UTC time | Observation |
|---|---|
| 12:47:25.061 | DPI report 04 sent; Windows accepted the Feature transfer. |
| 12:47:25.093 | Received `03 55 FE FF 00`, an undocumented event, not a report-specific ACK. |
| 12:47:27.069 | First 2,000 ms wireless ACK deadline expired. |
| 12:47:27.219 | Identical report retried through the same open handles. |
| 12:47:27.251 | Received `03 55 00 00 02`, also not an ACK. |
| 12:47:29.227 | Second deadline expired; the app correctly marked the write unconfirmed. |
| 12:47:38.606 | User requested Device/reconnect for the same configuration path. |
| 12:47:41.897 | Identical DPI report sent after reopening. |
| 12:47:41.909 | Received `03 55 50 00 04`: matching successful ACK in 10 ms. |

Both failed attempts and the successful post-reconnect packet are byte-for-byte identical, including all 134 descriptor-padded bytes. SHA256: `6b1b5de3c3bcd871a9616f447c94c874dcd5626f418f74e50e01d1f270bb7250`.

Normal battery reports continued during the timeout. Earlier commands in this session received ACKs in 10–61 ms. This rules out treating every response as an ACK, and provides no basis for changing the packet values or simply increasing the timeout. Reopening helped this observed failure, but logs alone cannot distinguish Windows handle state, receiver state or another transient firmware/transport condition.

### Implementation

`device::send` still permits at most **two transmissions total**, and only for the existing absolute-setting reports 04, 05 and 06:

1. Send and wait for the matching firmware ACK.
2. On ACK timeout, keep the existing 150 ms retry gap.
3. Close the configuration and telemetry handles, then reopen their exact existing paths. Do not select another mouse, send a reset command or change any packet bytes.
4. Allow a 150 ms connection settling gap, then replay the same report once.
5. Require the normal `03 55 50 status report-id` response. A second timeout, rejection or reopening error remains a failure.

Reopening does not mark a configuration confirmed or clear the in-flight batch. The existing model/worker bookkeeping completes only after the retry's ACK. Queued newer edits retain the same serialization path. Stale responses on the reopened reader are drained before the retry and are never accepted as confirmation.

An explicit firmware rejection, transfer/read error, shutdown or changed device selection does not trigger this recovery retry. Button mapping (08), macro pages (09) and profile changes (0C) are not automatically replayed. Reopening failure sends no second packet. There are no added bootloader, firmware, reset or unknown-report commands.

`Link` now owns its HID channels behind a worker-local `RefCell<Option<HidChannels>>` so they can be closed/reopened between attempts. The worker remains single-threaded for I/O. Authorized settings reads delegate through the same live channels; their handshake and packet framing are unchanged.

### Verification

- [x] Missing-ACK/unknown-event simulation for 04/05/06 succeeds only after one recovery and a real matching ACK.
- [x] Both transmissions contain identical bytes.
- [x] A failed reopen produces no second transmission.
- [x] Explicit rejection and reports 08/09/0C never trigger automatic recovery/replay.
- [x] Existing cancellation, transfer failure, stale ACK, timeout and sequencing regressions pass.
- [x] Full suite: **91 passed**, 0 failed, 0 ignored.
- [x] Backend-only suite: **65 passed**, 0 failed, 0 ignored; three rendering/popup tests filtered out.
- [x] Optimized Windows release compiled; formatting passed.
- [ ] Real 1.8.3 mouse session reproduces the original sequence and confirms that automatic recovery eliminates the need for the Device/reconnect button.

Evidence is saved under `artifacts/ack-recovery-1.8.3/`. Testing used simulated HID only. The user's connected mouse was not opened or programmed by the tests, and the existing running application was not stopped or replaced.

<a id="read-and-ack-recovery"></a>

## Windows settings reads and lost ACKs — 1.8.4

### Evidence and authority

The running 1.8.3 log `openshark-20261205T125724.735Z-6184.log` records a settings read at 13:03:03 UTC. SET_REPORT authorization succeeds, but the following GET_REPORT fails with Windows `0x0000001F`, before target data is retrieved. Battery notifications continue. This proves a failed settings transaction, not a disconnected mouse.

The same log shows polling report 06 recovering after channel reopening in several batches, while DPI batch 20 still times out after its retry. Reopening alone is therefore insufficient to guarantee success.

Protocol authority remains [Haruka's driver at 247eda6](https://github.com/HarukaYamamoto0/attack-shark-x11-driver/tree/247eda6153bd517e953f7505a133d43f923fe32f). Its `AttackSharkX11.requestReadPermission` requests **8 bytes** for GET_REPORT A0; `getFeatureReport` requests the documented target length. Its profile-settings query explicitly uses parameter **0**, which is retained. Its transport delegates these lengths to node-hid. The current upstream source and read-authorization documentation were also consulted.

The installed HIDAPI Windows backend passes the caller's GET_REPORT buffer length to DeviceIoControl. OpenShark previously used the collection maximum (134) for both authorization and target reads. This is a concrete source mismatch; it is not physical proof that this difference alone caused every observed failure.

### Implemented behavior

| Complete | Area | Behavior |
|---|---|---|
| [x] | GET_REPORT lengths | A0: 8; DPI: 56; lighting: 15; polling: 9; mappings: 59; macro: 131; profile settings: 10. |
| [x] | SET_REPORT framing | Existing Windows descriptor padding remains; no payload/checksum numbers change. |
| [x] | Settings/profile readback | On failure, reopen the same channels once and restart the complete read/authorization sequence. Do not repeat a profile-switch write. |
| [x] | Macro reads | Use the same bounded read recovery; no macro write/replay occurs. |
| [x] | Missing ACK on 04/05/06 | After recovery, read settings before the existing retry. Confirm only if a fully validated snapshot re-encodes to exactly the requested report, including bank. |
| [x] | Lost retry ACK | Perform one final readback check. A mismatch/read error remains unconfirmed. |
| [x] | Cancellation/failure | Stop recovery on selection changes/shutdown. A failed reopen sends no second command. Persistent errors stop after the bounded attempt. |
| [x] | Other writes | Rejections, I/O errors and reports 08/09/0C are not automatically replayed. |
| [x] | Diagnostics | Authorization response and exact failing GET_REPORT ID/length/parameter are logged; `READ_RECOVERY`, `READBACK_CONFIRMED` and `READBACK_FAILED` distinguish outcomes. |

Successful readback confirms device settings, not receipt of an ACK. The internal last-confirmation time is also updated to preserve inter-command pacing; no synthetic ACK event is produced. Existing form-preservation and quarantine rules remain when recovery fails. No UI changes or dependencies were added.

### Verification

Automated tests use scripted transports, not the connected mouse. They check exact logical GET lengths, fresh per-report authorization, checksum/profile/value mismatches, read recovery limits, cancellation, failed reopening, matching readback without retransmission, and final readback after a lost retry ACK. Existing packet fixtures remain unchanged.

Full suite: **99 passed**; backend: **73 passed**, 0 failures/ignored. Optimized Windows release compiled. Evidence: `artifacts/read-recovery-1.8.4/`.

| User passed | Hardware acceptance |
|---|---|
| [ ] | Read current settings over the receiver without Windows error 0x1F. |
| [ ] | Repeat settings reads and macro reads; check wired reads separately. |
| [ ] | Rapid polling/DPI changes settle at the latest requested value without manual reconnect. |
| [ ] | Simulate an ordinary disconnect; persistent failure remains visible without a retry loop. |

Physical acceptance is pending. The connected mouse was not opened or programmed by this investigation's tests, and the running application was not stopped.

### Subsequent physical verification

[The wireless physical run](hardware-investigation.md#physical-wireless-verification) passed 24 production-worker cases and a rapid DPI/Hz queue scenario, including observed recovery from lost ACKs. Final original raw settings were verified. This narrows the earlier hardware-pending statement: deep-sleep authorization denial is unresolved, wired and macro writes remain untested, and no universal fix is claimed.

<a id="physical-wireless-verification"></a>

## Physical X11 verification — 2026-12-05

**Final state: all five settings reports match the immutable original backup byte for byte.** No macro, bootloader, unknown-report or firmware-flashing commands were sent. The ordinary app release remains 1.8.4; only the opt-in diagnostic and documentation changed in this verification task.

### Scope and authority

Device: VID `1D57`, receiver PID `FA60`, interface 2; command page `0B`, events page `0A`. This is a **wireless** physical verification. Haruka's [pinned source](https://github.com/HarukaYamamoto0/attack-shark-x11-driver/tree/247eda6153bd517e953f7505a133d43f923fe32f), report builders and safety documentation remain the authority. Protocol values were not changed to obtain passes.

The diagnostic in `examples/physical_verify.rs` reuses the production builders/parser. Its production modes also use the actual `device::Controller`, HID worker, ACK loop, channel reopening and readback recovery. The UI and application persistence are not started. Existing app processes were checked before physical tests. Sandbox enumeration cannot see the mouse; physical runs used approved access outside the sandbox.

Before writing, the raw baseline was validated and re-encoded identically, then saved in `artifacts/physical-1.8.4/before-writes.json`. Each test restores baseline settings and checks readback. Primary click mappings and macro storage were preserved.

### Results

| Completed | Check | Result and limit |
|---|---|---|
| [x] | Physical settings reads | Exact logical GET lengths successfully retrieved authorization, DPI, lighting/preferences, polling, mappings and profile state. |
| [x] | Single-attempt failure reproduction | 35 cases completed: 30 passed; 5 failed and were restored/verified. This deliberately bypassed write recovery to expose transport failures. |
| [x] | Production worker: 20 cases | All four polling rates; six DPI values; lighting modes 0–6; debounce 4/8/50. All passed and restored. |
| [x] | Production worker: 2 safe follow-up cases | Side-button assignment and unchanged current-profile/count write passed and restored. No bank switching or primary-click remapping. |
| [x] | Production worker: 2 checksum isolation cases | Valid RGB changes producing checksum low byte 01 and 00 both passed and restored, with original sleep timers retained. |
| [x] | Rapid queue | 20 DPI/polling snapshots submitted 20 ms apart. Latest settings matched readback; original settings restored. |
| [x] | Missing ACK recovery | Physical traces contain missing ACKs handled by reopening/retry or matching validated readback, without manual reconnect in the successful production cases. |
| [x] | Original restoration | Final raw reports 04/05/06/08/0C all match the immutable pre-test backup. |
| [x] | Diagnostic guard | A hardware-free regression rejects conflicting read-only/write modes and multiple write modes. |
| [ ] | Deep-sleep changes | Writes for 1 and 16 minutes were associated with subsequent read authorization denial. Not accepted as stable. 32/60 probes were canceled. |
| [ ] | Macro writes/execution | Preserved: slot 1 read as erased FF data; a verified erase-back procedure was unavailable. Raw read succeeded; this does not establish a valid decoded macro or execution. |
| [ ] | Other profile banks and broad button-action execution | Not tested because contents/actions could alter user control. Current-profile preservation and one side assignment were tested. |
| [ ] | Wired settings writes | Not tested; subsequent wired reads are recorded in the 1.8.5 report. |
| [ ] | Physical performance/visual measurements | USB event frequency, measured sensor DPI, emitted LED appearance and elapsed sleep behavior were not measured. |

Production total: **24 passed cases**, plus the rapid-queue scenario. Do not add overlapping single-attempt cases to this number or describe it as every possible mouse behavior passing.

### Which bytes failed?

A valid 400-DPI packet failed once and passed on the next run. The broader single-attempt failures were DPI 800, DPI 25000, enabled-stage mask, brightness 1 and debounce 50. No single invalid DPI byte or corrupted builder checksum was established. Requested readback did not match after those losses; they were not merely hidden ACK successes. Restorations were verified.

The deep-sleep cases provide a separate, reproducible concern in report 05:

| Requested deep sleep | Byte 4 | Byte 5 | Checksum bytes 11–12 | Observation |
|---|---|---|---|---|
| Original 3 minutes | 01 | 38 | 02 20 | Baseline restored and raw-byte verified. |
| 1 minute | 01 | 18 | 02 00 | Target write/readback succeeded; authorization was denied after the acknowledged restore. |
| 16 minutes | 11 | 08 | 02 00 | Target write acknowledged, then read authorization denied. Original preferences subsequently restored and verified. |

These values follow Haruka's nibble packing with original speed 1 and brightness 8. Both troublesome packets shared checksum 02 00, but a valid RGB-only packet with the same checksum passed. **A zero checksum byte is therefore not sufficient to explain the issue.** This is not permission to alter checksums, guess a timer encoding or probe unknown reports.

Waking the mouse restored reads after the first denial. Sleep was initially suspected, but the longer-timer result means sleep duration alone is not a proven root cause. Receiver connection, firmware authorization state and timer changes must remain distinct in further investigation.

### Restoration history and harness correction

The first matrix stopped when restoration readback was denied, even though the original restore had an ACK. After the user woke the mouse, all original bytes were verified.

The production 16-minute case exposed a cleanup flaw in the diagnostic: a failed recovery read returned before restoration. This was corrected so restoration is attempted before propagating the case error. Only the validated original report 05 was then sent in a dedicated restoration operation; all five raw reports matched the backup afterward. A second final raw comparison after the safe and checksum tests also passed. Timer probes were removed from the reusable diagnostic so the known failure is not repeatedly triggered.

### Evidence and rerunning

Evidence: `artifacts/physical-1.8.4/summary.json`, the immutable backup, baseline reads, initial matrix, production worker, checksum isolation and restoration traces. Production pass names are listed below.

Read-only baseline comparison:

```powershell
cargo run --offline --release --example physical_verify -- --read-only --verify-baseline
```

A write test requires its own explicit mode, with **no** `--read-only`: `--production`, `--production-tail`, `--production-checksum` or `--reversible-settings`. Write modes validate/save the baseline and refuse a different existing backup. They must run with exclusive access while the mouse is awake. `--restore-original-preferences` restores only the original saved report 05. Plain `--read-only` cannot be combined with any write mode. Building or running normal automated tests does not execute physical test modes.

### Production case checklist

| Passed | Case |
|---|---|
| [x] | polling-125 |
| [x] | polling-250 |
| [x] | polling-500 |
| [x] | polling-1000 |
| [x] | dpi-400 |
| [x] | dpi-800 |
| [x] | dpi-1600 |
| [x] | dpi-10000 |
| [x] | dpi-22000 |
| [x] | dpi-25000 |
| [x] | lighting-0 |
| [x] | lighting-1 |
| [x] | lighting-2 |
| [x] | lighting-3 |
| [x] | lighting-4 |
| [x] | lighting-5 |
| [x] | lighting-6 |
| [x] | debounce-4 |
| [x] | debounce-8 |
| [x] | debounce-50 |
| [x] | side-button-mapping |
| [x] | profile-preservation-noop |
| [x] | preferences-checksum-low-01 |
| [x] | preferences-checksum-low-00 |
| [x] | rapid-queue: latest DPI/Hz after 20 requests, followed by restoration |

### Subsequent investigation

[The 1.8.5 report](hardware-investigation.md#wireless-authorization-and-wired-comparison) adds wired read verification, a fresh backup preserving changes the user made in the app, and final cross-transport equality of all five reports. Additional timer/delay experiments were not consistently successful; fixed-delay workarounds were removed. The wireless timer issue remains unresolved. The diagnostic now defaults to `artifacts/physical-1.8.5/`, explicitly selects FA60 or read-only FA55 with `--wired`, and refuses the retired timer experiment modes. Historical traces above correspond to the earlier diagnostic version.

<a id="wireless-authorization-and-wired-comparison"></a>

## Read authorization status and physical comparison — 1.8.5

Date: 2026-12-05. **Settings restoration is verified. The remaining wireless timer/read-denial issue is not fully fixed.**

### Authority and final code

Haruka's [read-authorization documentation](https://github.com/HarukaYamamoto0/attack-shark-x11-driver/blob/247eda6153bd517e953f7505a133d43f923fe32f/docs/protocols/report-id-reading.md) and [driver source](https://github.com/HarukaYamamoto0/attack-shark-x11-driver/tree/247eda6153bd517e953f7505a133d43f923fe32f) remain the protocol authority. Current upstream source, issues and relevant discussions were also consulted. No confirmed upstream solution for this timer-specific behavior was found.

The final change is in `settings_read::get`:

1. Send the same documented A0 permission request once.
2. Keep Haruka's 250 ms interval and exact 8-byte A0 GET length.
3. Treat A0 00 as unavailable, checking A0 again up to eight times. This eight-check cap is application policy, not a newly inferred firmware constant.
4. Perform exactly one target GET only after a valid A0 01. Target lengths, parameters, bytes and checksums are unchanged.
5. Stop on malformed responses or transport errors. If status stays unavailable, explain that the mouse may be asleep/busy and instruct the user to move/click it and retry reading.

Existing same-device whole-read reopening remains bounded. No fixed post-write delay was retained. No unauthorized target GET, invented ACK, unknown report, bootloader command or settings replay was added.

This improves bounded handling and guidance; it is **not evidence that polling fixes every wireless read denial**. In the captured unavailable session all checks stayed at zero. A subsequent awake read passed.

### Physical evidence

| Result | Check | Meaning |
|---|---|---|
| Passed | Earlier 24 production-worker cases plus rapid queue | See [the physical ledger](hardware-investigation.md#physical-wireless-verification); missing ACK recovery was physically observed. |
| Passed | Fresh-session restoration | After waking, raw reports 04/05/06/08/0C matched `artifacts/physical-1.8.5/before-writes.json`. |
| Passed | Read-only wired comparison | Explicit VID 1D57/PID FA55 identity selected. Full settings read succeeded without settings writes. |
| Passed | Cross-transport comparison | All five wired raw reports exactly matched this session's restored wireless backup. |
| Not fixed | Wireless timer-related authorization | Some timer writes were acknowledged but subsequent reads remained unavailable. This also occurred with bounded status polling. |
| Untested | Wired settings writes; macro writes/execution | Wired diagnostic modes refuse writes; erased macro storage was preserved. |

The user changed settings in the app between sessions. The later tests therefore saved a fresh baseline rather than restoring the older session over those changes. Both original-session and fresh-session immutable backups are retained.

### Rejected timing hypothesis

500 ms diagnostic pacing passed individual 4/16-minute cases. A shared 750 ms policy then failed at 32. A longer diagnostic gap passed 32/60 individually, but a 2250 ms shared policy failed a repeated 32-minute case. Those fixed-delay changes were removed, including their tests; neither policy is in the delivered EXE.

These results do not justify changing timer packing or claiming a reliable settling-time fix. Both a checksum-low-00 RGB control and checksum-low-01 control passed earlier, so a zero checksum byte alone was also insufficient to explain the failures. Some successful timer programming checks coexist with failed reads; ACK success and read availability are separate observations.

The unresolved behavior needs a controlled receiver/firmware comparison, ideally with the vendor application's USB capture. Merely having a receiver enumerated does not establish that the wireless mouse can currently grant reads. No speculative wake-up or firmware commands were used to bypass this.

### Software verification and artifacts

- Full application suite: **101 passed**, zero failures/ignored.
- Backend suite: **75 passed**, zero failures/ignored; three rendering tests filtered.
- Diagnostic guard: **1 passed**, including rejection of conflicting modes and wired write requests.
- Optimized Windows EXE compiled; formatting and local documentation links checked.
- Independent protocol fixtures remain unchanged.

Evidence: `artifacts/read-authorization-1.8.5/`. The final physical diagnostic is read-only by default, has explicit opt-in write modes, selects FA60 or read-only FA55, and rejects the retired timer experiment modes. Its mode guard is hardware-free; ordinary app tests do not execute physical modes.

<a id="ack-responsiveness"></a>

## ACK responsiveness - 2026-12-06

### Evidence and diagnosis

The current tray build's log `openshark-20261206T135601.894Z-15500.log` contains missing polling ACKs (batches 3/4, report 06) and a missing DPI ACK (batch 5, report 04). Each original attempt waited about 2000 ms before reopening channels and reading all settings. Readback matched and those batches succeeded after roughly 3.8 seconds. Other ACKs arrived in 10-30 ms. Comparing the logged raw target reports to the corresponding outgoing bytes found exact matches for the observed DPI/polling readbacks.

This demonstrates avoidable confirmation latency, not why an ACK was lost. It does not establish that pointer movement stopped. The Linux app avoids an equivalent wait by trusting successful OS writes, which is not sufficient confirmation for OpenShark.

### Change

The existing immediate UI updates, debounce, one-in-flight worker and latest-value merging are retained. Initial absolute reports 04/05/06 use a 250 ms ACK window, then same-connection targeted verification. Verification authorizes/reads metadata 0C and the target report only, validates bank/metadata/checksum, and requires exact equality with the validated outgoing bytes. Existing read authorization timing and GET lengths are unchanged. A promptly granted read needs two authorization pauses rather than five; physical speed is not claimed before testing.

No reopen or replay occurs when same-connection readback confirms the setting. Failed/mismatched verification retains the existing single reopen and identical retry fallback. Retries retain full original ACK deadlines. Macro/mapping/profile writes, rejections, transfer errors, cancellation, firmware report IDs and packet bytes remain unchanged. No unknown/bootloader commands or device resets are added.

### Verification and limits

111 software tests pass with the HID worker disabled. Checks cover the short first wait, confirmation with zero reopen/replay, fallback confirmation after reopen, final readback after a lost retry ACK, mismatch/rejection/cancellation behavior, checksum and mixed-profile rejection, exact two-report authorization sequence, and existing rapid-edit GUI/popup regressions.

No physical mouse commands were sent to test this change. Pending physical acceptance: real rapid DPI/polling/lighting changes, same-connection readback reliability, actual timings, wake behavior and any cursor interruption. The underlying ACK-loss investigation is explicitly unchecked in IMPLEMENTATION_PLAN.md.

### Reading the new logs

Use the new EXE path in SESSION to confirm the tested build. A fast recovery records TIMEOUT near 250 ms, VERIFY phase=same-connection, then READBACK_CONFIRMED and a successful BATCH end. RECOVERY indicates the fallback was necessary; READBACK_FAILED or READBACK_MISMATCH explains why. BATCH end includes total elapsed_ms. OS accepted Feature Report alone is never confirmation.
