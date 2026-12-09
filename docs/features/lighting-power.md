# LED / POWER — Lighting and sleep

Status: implemented; manual acceptance pending. UI: Light settings sidebar page; Power saving remains on Overview. Implementation: `Config::lighting_report`, `src/ui/pages/lighting.rs` / `overview.rs`, picker/input/slider subscriptions in `src/ui/state.rs`.

Seven modes are available: Off `0`, Static `1`, Breathing `2`, Neon `3`, Color breathing `4`, Static DPI `5`, Breathing DPI `6`. The source marks other modes ineffective on X11, so they are absent. Some modes choose their own colors or do not animate; a stored RGB/speed value need not have a visible effect in every mode.

New configurations and explicit bank initialization use the source's Off/green defaults, brightness 8, speed 3, sleep 0.5 minutes, deep sleep 10 minutes and debounce 8 ms. Startup does not send these defaults to the mouse; loading an existing settings file preserves its valid values.

The GPUI Kit lighting picker provides a palette and HSLA sliders. Its committed RGB selection updates the retained manual `#RRGGBB` field and queues a change automatically. Typing a valid six-digit hex value updates the picker; partial/invalid hex does not change the valid stored configuration. The device has RGB channels, so alpha is discarded. Each DPI stage has its own picker; onboard macro indicator color has another picker in the macro editor.

Brightness is 1–8, with synchronized slider and numeric field. Speed is 1–5. Sleep is 0.5–30 minutes in half-minute steps, stored as `minutes*2`; deep sleep is whole 1–60 minutes. Debounce is even 4–50 ms. These values share report `05`, whose checksum covers bytes 3–10.

Packing: byte 3 is mode shifted left four; byte 4 is `(deep_sleep & F0) | speed`; byte 5 is `((deep_sleep & 0F) << 4) | brightness`; bytes 6–8 are RGB; byte 9 is doubled sleep minutes; byte 10 is half debounce milliseconds; bytes 11–12 hold the big-endian checksum. The corrected high deep-sleep nibble handles 16/32/48-minute boundaries. RGB is retained even when Off, matching the source builder.

After a physical DPI event, the worker restores its last known applied lighting after roughly one second when appropriate. This timing remains an AttackShark X11 Windows behavior, not a newly tested hardware guarantee. A failed restoration remains unconfirmed and does not trigger continuous retries.

Source: [`LightingSettingsBuilder.ts`](https://github.com/HarukaYamamoto0/attack-shark-x11-driver/blob/247eda6153bd517e953f7505a133d43f923fe32f/src/protocols/LightingSettingsBuilder.ts), [`user preferences protocol`](https://github.com/HarukaYamamoto0/attack-shark-x11-driver/blob/247eda6153bd517e953f7505a133d43f923fe32f/docs/protocols/user-preferences-protocol.md).

## All lights off

The Lighting panel provides an All lights off switch. Enabling it sets main effect mode 0 (Off) and DPI indicator 3 (Disabled), using the existing changed-report synchronization. It preserves brightness/RGB/speed values. Disabling it restores the previous effect/indicator in this running session; after restarting with lights already off, the fallback is Static effect and Static DPI indication. The off state itself persists in the existing config. Physical controls/macros and actual LED behavior require manual acceptance; no new undocumented commands are introduced.

## Tray control

The popup Lighting tile uses the same model helper as All lights off, toggling main mode and DPI indication together. It restores the remembered session selection or falls back to mode 1 / indication 2 after restart without remembered state. Color, brightness and remaining preferences are preserved. See [popup contract](tray-popup.md).

Overview Power Saving now uses inline duration selectors: Sleep includes every half-minute value from 0.5–30 minutes and Deep Sleep every whole minute from 1–60. They update the existing validated fields; report 05 encoding remains unchanged.

## Physical verification limit
Wireless production tests passed all seven lighting modes and debounce 4/8/50, with original settings restored. Deep-sleep 1/16-minute writes were acknowledged but associated with subsequent read-authorization denial; 32/60 probes were canceled. The documented encoding is retained, but timer changes are not hardware-accepted. A checksum ending in 00 was ruled out as a sufficient cause using valid RGB-only settings. See [physical evidence and restoration](../history/hardware-investigation.md#physical-wireless-verification).

The subsequent [1.8.5 investigation](../history/hardware-investigation.md#wireless-authorization-and-wired-comparison) found that fixed read delays could pass individual timer cases but did not survive repetition; they were not retained. Timer encoding remains unchanged. Wired readback matched the restored wireless settings. Timer configuration is still not accepted as reliable over the receiver.
