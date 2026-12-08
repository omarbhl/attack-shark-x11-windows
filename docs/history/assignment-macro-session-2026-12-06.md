# USB assignment and macro verification — 2026-12-06

Application: AttackShark X11 Windows 2.0.0. Protocol authority: [Haruka driver, pinned commit 247eda6](https://github.com/HarukaYamamoto0/attack-shark-x11-driver/tree/247eda6153bd517e953f7505a133d43f923fe32f).

## Outcome

The complete physical assignment/macro suite did **not** pass. Some report `08` writes received a positive ACK but did not appear in readback; some original-state restores had the same problem. The guarded runner stopped rather than continuing with uncertain state. The original five core reports were subsequently recovered and verified byte for byte. No report `09` macro writes or playback occurred.

The user connected USB and quit the tray application. Device identity was `1D57:FA55`, interface 2, command collection page `000B`/usage `0000`, firmware release `0107`, maximum feature capacity 262 bytes. Wireless was not tested in this session.

## Observations

| Check | Result | Meaning |
| --- | --- | --- |
| Read-only core baseline | Passed | Captured and validated `0C`, `04`, `05`, `06`, `08` before mutations |
| Exact 59-byte side-button Back/Forward smoke | Two cases passed once, with verified original-state restoration | An intermittent pass, not reliable hardware acceptance |
| Expanded non-macro assignment matrix | Stopped early | Disabled could be ACKed without appearing; another side-button action could apply but its restore remain stale/different |
| Descriptor-sized 262-byte mapping transfers | Both successes and failures observed | Padding alone does not explain or fix the issue |
| Exact 59-byte mapping transfers | Both successes and failures observed | Shortening alone does not explain or fix the issue |
| Same production worker for reads and writes | Reproduced failed restoration in the Back smoke case | The earlier separate probe handle was not the sole cause |
| Independent native one-handle recovery | Original bytes verified | Original mapping restored without resetting or altering unrelated reports |
| Macro reads | IDs 0–5, 7 and 255 failed validation; configured ID 1 also failed through the production worker | FF-filled/invalid-checksum responses cannot serve as restorable backups; this does not prove every ID is empty |
| Macro upload, binding, playback | Not attempted | No valid restorable macro baseline; no undocumented erase or initialization used |
| Software checks | 126 application tests and 55 diagnostic tests passed | Counts overlap through shared tests; no physical HID in those tests |

Core reports other than `08` matched the baseline during recovery inspections. Sleep remained **1 minute**, deep sleep **3 minutes**. Neither timer was changed: the source documents no off value. Primary buttons, profile initialization, firmware and bootloader reports were not test targets. Side-button test bindings were not activated to generate OS actions.

## Recovery evidence

The immutable baseline is local at `artifacts/assignment-macro-tests/wired-session-20261206/backup-core.json`. Original forward/front side slot 6 (zero-based) was `[06,00,00]`, rear slot 7 `[05,00,00]`. Failed runs temporarily left slot 6 as a click/Back action. Recovery restored the original report `08` checksum `003E` and all other original bytes.

Native verification log: `.reference/wired-native-restoration-final-2.log`. Both snapshots in that run matched the original core reports, so it sent no further setting write. A final independent production-worker backup, `final-core.json`, also matched the immutable baseline across all five core reports (`.reference/wired-final-core.log`). Earlier run summaries intentionally retain `restoration_verified: false`; later recovery does not retroactively turn those failed cases into passes. Timestamped JSON/JSONL evidence remains beside the baseline; detailed transfer logs remain under ignored `.reference/`.

## Changes supported by this work

- The macro reader rejects a valid-checksum response for the wrong requested ID.
- The diagnostic worker permits only mapping/macro writes and suppresses background lighting writes.
- Selection waits for a new connection revision, avoiding a same-path reconnect race in the harness.
- Physical snapshots now use the production worker's authorized reader and preserve its raw responses.
- CLI/runner modes keep backups immutable, journal case mutations and stop on unconfirmed restoration. Optional continuation requires verified restoration and never hides failures.
- Feature-read diagnostics include target ID, requested/returned length and returned ID, making stale responses visible.

## Remaining work

- [ ] Reproduce and explain acknowledged-but-unreflected `08` writes/restores with controlled Windows HID traces, separating stale reads from failed persistence.
- [ ] Validate authorization framing/timing against the pinned driver's 8-byte A0 request; do not infer causality from one successful transfer.
- [ ] Verify mapping read/write slot semantics on this firmware before adopting the source author's reported slot permutation.
- [ ] Obtain a valid readable, unbound macro baseline before any reversible `09` matrix.
- [ ] Complete wired/wireless assignment and macro readback/restoration matrices only after recovery is reliable.
- [ ] Verify real button output and macro playback independently; stored-byte tests cannot establish those effects.

No global ACK fix or all-feature hardware pass is claimed.
