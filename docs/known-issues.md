# Known issues and verification limits

Current application: **2.0.0**. These are unresolved limitations, not hidden passing acceptance items.

| Area | Current state | Follow-up |
| --- | --- | --- |
| Missing ACKs | DPI `0x04`, lighting `0x05` and polling `0x06` may lose confirmation. Validated matching readback can confirm an absolute write; persistent failures remain visibly unconfirmed. | Determine the underlying firmware/receiver/Windows delivery cause; verify actual cursor interruption separately. |
| Wireless sleep/read authorization | Short deep-sleep/timer experiments reproduced authorization denial. Fixed delays were inconclusive; wired read comparison succeeded. | Use identified-device evidence and bounded recovery; do not treat reconnect success as proof of a timer fix. |
| Mapping ACK/readback disagreement | The USB assignment matrix received positive `08` ACKs with unchanged readback or failed restore verification. Both descriptor-sized and short transfers reproduced failures. Original bytes were recovered. | Investigate stale reads versus persistence before completing the matrix; see the [USB session](history/assignment-macro-session-2026-12-06.md). |
| Macro hardware acceptance | Native macro uploads have timed out on report `09`. Windows playback requires the app or tray. | Use Windows playback for custom timings. Keep a backup before attempting native uploads. |
| Onboard profile selection | Captured slot 2 data now decodes in tests. A mismatched slot stops retries and triggers a fresh read. | Verify switching on the new build before changing slot counts or initializing slots. |
| Device/source differences | The older Linux comparison contains proposed fixes and conflicting assumptions. | Re-evaluate against the pinned Haruka source; it is the sole packet authority. |
| Battery runtime | The receiver can repeatedly report 100% while discharging. The device page flags unchanged full readings after an hour. No time-remaining estimator is implemented. | Deferred in the roadmap. |
| Unsupported features | Bluetooth, other mouse models, LOD, Motion Sync, host macro playback and execution speed are not offered as working controls. | Do not imply support based on reference mockups. |

The latest full software suite passed **126 tests** with no physical mouse access; the diagnostic example passed 55 overlapping/shared checks. This does not establish all-feature hardware acceptance. Historical results include 24 production-worker wireless cases and rapid DPI/Hz queue checks, with a verified restore; later wired reads matched that baseline. Macro writes and the unresolved timer behavior are not covered by those passes.

For exact observations, failed bytes and restoration history, see [hardware investigations](history/hardware-investigation.md). The [manual checklist](implementation-status.md) remains user-owned. Keep genuine failures visible; use Device read/reconnect recovery to inspect the current state before further edits.
