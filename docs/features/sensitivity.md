# DPI / PERF — Sensitivity and response

Status: implemented; manual acceptance pending. UI: Overview → DPI & sensitivity / Response & tracking. Implementation: `src/protocol.rs`, `src/ui/pages/overview.rs`, shared stage/polling controls and slider subscriptions in `src/ui/state.rs`.

Eight stage records have independent DPI and RGB values. Enable switches build the eight-bit active mask; zero enabled stages is rejected. Disabling the selected stage selects the first remaining enabled stage. The selection strip shows all eight slots, using Off for disabled slots; tray cycling skips disabled stages. The physical `10` event selects stage 1–8 without feeding a write back to the mouse. Stage colors use GPUI Kit pickers. DPI indication selects Blink `01`, Static `02` or Disabled `03`.

New configurations use the source constructor's six enabled stages `[800,1600,2400,3200,5000,22000]`, stage 2 selected, with slots 7/8 initially zero/disabled. Enabling a zero slot first assigns 50 DPI. Legacy five-stage files retain five enabled slots. Explicit device-profile initialization uses the source constructor defaults, including disabled DPI indication; existing user values are preserved by migration instead of replaced with new defaults.

The slider indexes `DPI_VALUES`: 50–10,000 in steps of 50, then 10,100–25,000 in steps of 100. The encoder follows `DpiBuilder.setDpiValue` and `convertDpiToBytes`: values above 12,000 divide by two; 24,100–25,000 divide by three, then quantize to a base increment before looking up the PAW3311 byte. X and Y bytes and independent double/triple masks are written to their documented offsets. These requested DPI labels do not guarantee every high-range value is represented exactly after firmware quantization.

Upstream edge cases remain explicit: its double-mask predicate is strictly `>12000 && <24000`, so exactly 24,000 differs from the surrounding values. Its X11 read helper ignores triple flags, while its builder permits them. AttackShark X11 Windows preserves the builder's write predicates and decodes reads by matching against that same encoder; double-flag readings prefer the exact table step over a rounded alias. The factory slot 2 pair `81 01` with both masks set decodes to 22,000 DPI. Only the redundant flag and its checksum contribution may differ during write verification. These conflicting high-range behaviors require manual comparison; do not treat the listed range as a hardware-verified guarantee. No alternative repository's high-range table behavior is used as authority.

Report `04` is 56 logical bytes: header/profile at 0–2, angle snap at 3 low nibble, ripple at 4 low nibble, active mask at 5, multiplier masks at 6–7, low codes 8–15, high codes 16–23, active stage at 24, eight RGB triplets 25–48, indication at 49 and big-endian sum of 3–49 at 50–51. LOD/Motion Sync high nibbles stay zero because the driver identifies them as unsupported on X11.

Polling uses `06`: 1000/500/250/125 Hz encode as `01/02/04/08`, followed by the bitwise complement. Angle snapping and ripple share `04`. Debounce is even 4–50 ms, encoded as ms/2 in `05`. Invalid fields never queue a new configuration. Speed, sleep and debounce use the authoritative driver limits rather than the previous reference's broader UI.

Source: [`DpiBuilder.ts`](https://github.com/HarukaYamamoto0/attack-shark-x11-driver/blob/247eda6153bd517e953f7505a133d43f923fe32f/src/protocols/DpiBuilder.ts), [`DPI protocol`](https://github.com/HarukaYamamoto0/attack-shark-x11-driver/blob/247eda6153bd517e953f7505a133d43f923fe32f/docs/protocols/dpi-protocol.md), [`PollingRateBuilder.ts`](https://github.com/HarukaYamamoto0/attack-shark-x11-driver/blob/247eda6153bd517e953f7505a133d43f923fe32f/src/protocols/PollingRateBuilder.ts).

## Stage editor
The Overview DPI panel follows the supplied reference composition: heading/range hint, a circular selected-slot readout at left, and eight numbered stage tiles at right. Below the tiles sit the shared slider, numeric field with vertical step arrows, stage color picker, enable switch and retained indication selector. The dial's tick rim is decorative; its numeric value is the actual selected slot's configured DPI, or Off when that slot is disabled.

Enabled tiles also activate the stage. Disabled tiles select their editor without activation. Slider, numeric input and both pairs of step buttons edit the selected slot consistently. Steps follow DPI_VALUES, including 10,000 → 10,100 and the 50/25,000 bounds; they never invent unsupported increments. A disabled slot may be configured without enabling it. The enable switch retains the at-least-one-enabled rule and existing fallback.

Response & Tracking places polling/debounce on one horizontal row and angle snapping/ripple below. Debounce now offers all valid even 4–50 ms values in a selector, preserving byte 10 = ms/2 and changed-field isolation. There is no new packet encoding or additional hardware write path.

## Overview layout
DPI occupies the full editor width. Response & Tracking and Power Saving share the next row, with 16 px gutters and 20 px card padding. They stack below 1200 px window width. Default 1360×768 geometry and control visibility are verified by headless tests and native captures; settings and automatic synchronization retain their existing handlers.
