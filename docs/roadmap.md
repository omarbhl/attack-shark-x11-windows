# Roadmap

The [2026-12-06 USB assignment/macro session](history/assignment-macro-session-2026-12-06.md) reproduced acknowledged `08` writes/restores with mismatched readback. Original bytes were recovered. Resolve this and obtain a valid unbound macro baseline before completing the physical matrices; do not treat shorter transfers or positive ACKs as sufficient acceptance.

The current app provides the editors described in [feature contracts](features/README.md). Presence in the UI does not establish physical acceptance; use [implementation status](implementation-status.md) for the manual ledger.

## Remaining work

- [ ] Complete manual acceptance on wired and wireless devices, including real window/tray behavior and macro playback.
- [ ] Investigate the underlying intermittent ACK loss for absolute DPI, lighting and polling reports. Verify the readback mitigation physically and distinguish delayed confirmation from actual cursor interruption.
- [ ] Resolve wireless timer-related authorization failures without guessing undocumented delay requirements or blindly replaying writes.
- [ ] Review outstanding findings in the [historical Linux comparison](history/linux-comparison.md) against the pinned Haruka authority before adopting any change. Linux OS integration is excluded.
- [ ] Verify full-buffer macro checksum behavior on hardware, including a nonzero final byte.
- [ ] Select a project-wide license and resolve outstanding asset redistribution provenance before describing the project as fully licensed for redistribution.

## Deferred

- [ ] Estimate remaining battery runtime from reliable discharging percentage/timestamp observations, with a learning state and approximate label. Reuse received telemetry; do not add mouse commands for estimation.
- [ ] Host macro Test playback, execution-speed transformations, global mouse recording and standalone visual Delay records. These need separate behavior and validation work and are not exposed as functioning controls.

The current same-connection readback path reduces avoidable confirmation latency in software; it does not close the ACK investigation. Keep protocol changes evidence-driven and update contracts, tests and acceptance together. Prefer the shared model and serialized worker over separate settings paths.
