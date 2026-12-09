# Testing and acceptance

Latest full application software verification: **126 passed, 0 failed**, 2026-12-06. The suite uses simulated transport; test builds disable the HID worker. Native UI screenshots use fixture telemetry with HID and settings saving disabled. Neither establishes physical playback or real taskbar/window behavior.

## Software checks

Run these from the repository root on Windows after installing the [build prerequisites](../README.md#build-and-run):

```powershell
cargo fmt --check
cargo test --features ui-tests --bin attackshark-x11-windows
```

The feature enables GPUI headless interaction/layout checks alongside protocol, model, persistence and scripted transport regressions. Omit `--offline` on a fresh checkout so Cargo can obtain dependencies; it can be added once dependencies are cached.

For the backend-focused runner:

```powershell
cargo fetch
.\scripts\test-backend.ps1
```

The runner uses cached dependencies, excludes frontend checks and writes its own result summary under ignored `artifacts/backend-tests/latest/`. Its result count is a subset, not the full-suite total.

Independent reference fixtures live in [tests/reference/](https://github.com/omarbhl/attack-shark-x11-windows/tree/dev/tests/reference); [tests/legacy/](https://github.com/omarbhl/attack-shark-x11-windows/tree/dev/tests/legacy) contains inactive historical fixtures. Protocol encoding follows the pinned source documented in [protocol](protocol.md). Do not treat historical fixtures or older test counts as a current pass.

## Physical acceptance

Use [implementation status](implementation-status.md) to record real observations, transport and relevant log markers. All boxes remain user-owned. Ordinary software tests do not require a connected mouse.

The opt-in diagnostic in `examples/physical_verify.rs` can operate on hardware. Read its mode/guard requirements and the [hardware investigation](history/hardware-investigation.md) before explicitly running it. It is not part of routine software checks. Preserve and verify original settings/mappings before any physical write sequence; do not run speculative short-timer experiments as a routine smoke test.

## Evidence

Selected fixture screenshots are committed under [images/](images). Full captures, build logs, software summaries and physical records remain local under ignored `artifacts/`. Historical findings are preserved in [history/](history); open limitations are summarized in [known issues](known-issues.md). A successful build or matching readback does not establish every physical effect.

## Assignment and macro read/write preparation

The [dedicated guide](testing/assignments-macros.md) covers wired/wireless baseline capture, assignment smoke/full matrices, macro readback cases, explicit recovery and separate playback acceptance. Run `./scripts/test-assignments-macros.ps1` for software checks or add `-Mode plan -AllActions -FullBuffer` to inspect the hardware-free plan. Physical modes require an explicit transport/backup; write modes also require `-AllowWrites`.

Current checks: 126 application tests and 55 tests in the diagnostic example, all passing. The example includes shared backend checks, so these totals overlap. Simulated failures exercise read/write/restore behavior.

The [USB session](history/assignment-macro-session-2026-12-06.md) reproduced intermittent acknowledged mapping writes/restores with mismatched readback. Original core settings were recovered and verified. Macro reads were invalid, so macro writes/playback were not attempted. The complete physical matrices remain unaccepted.
