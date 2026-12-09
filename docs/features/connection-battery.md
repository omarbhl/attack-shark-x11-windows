# LINK / BAT — Connections, battery and colors

Status: implemented; manual acceptance pending. UI: Overview/header, Device and tray. Implementation: `src/device.rs`, `src/protocol.rs::parse`, `src/ui/state.rs`, `src/ui/shell.rs`, `src/ui/pages/overview.rs`, `src/tray.rs`, `src/icon.rs`, `assets/tray/`, `src/ui/theme.rs`.

Supported devices are VID `1D57`, wired PID `FA55` and receiver PID `FA60`, interface 2. Wired has selection priority. The command collection provides Feature Reports; same-device vendor event collections provide asynchronous input. Windows collection grouping prevents mixing two physical devices. Device exposes automatic selection/reconnect and individual discovered paths. Bluetooth and other models/PIDs are excluded.

The icon is derived from the actual opened path: USB cable in blue (`#91C8E4`) or wireless radio in restrained lavender (`#B9A5F5`), with a text label. Battery charging does not determine whether the connection is wired. Unknown/disconnected transport is gray. There is no Bluetooth icon or option.

Five-byte X11 messages use `[03,55,event,param1,param2]`. Battery events are `40` and `41`; percentage is a direct 0–100 value. Battery states follow the source enum: `01` normal/discharging, `02` fully charged, `03` charging in progress. The older reference's charging/full interpretation is superseded.

Fresh telemetry requires a connected device and a report less than 60 seconds old. Current frontend source uses the supplied segmented SVGs: full at 76-100%, normal at 31-75%, low at 11-30%, critical at 0-10%. Firmware fully-charged state selects full explicitly. Charging labels remain blue; unavailable readings use a dimmed icon and an unknown/dash label. These display bands do not change backend notifications or the taskbar icon sets.

Low/critical notifications use 20% and 5% thresholds, suppress repeats until recovery or charging, and depend on Windows notification settings. The tray renders percentage/low battery and uses the corrected charging state. The current visual theme uses the full-size supplied shark/ring shape with a semantic palette: Snow 21–100%, amber 6–20%, red 0–5%, Frost charging, amber dashed unknown/stale, and gray disconnected. Zero uses a full red track instead of an invisible arc. Charging/disconnected state symbols use the same state color. The exact percentage remains in the tooltip and popup. Original supplied SVG files remain unchanged; recoloring is performed during rendering. Taskbar artwork and backend notifications use their documented thresholds; the supplied segmented frontend icons intentionally use different display bands.

Source: [`types.ts`](https://github.com/HarukaYamamoto0/attack-shark-x11-driver/blob/247eda6153bd517e953f7505a133d43f923fe32f/src/types.ts), [`HID interfaces`](https://github.com/HarukaYamamoto0/attack-shark-x11-driver/blob/247eda6153bd517e953f7505a133d43f923fe32f/docs/interfaces.md), [`battery notes`](https://github.com/HarukaYamamoto0/attack-shark-x11-driver/blob/247eda6153bd517e953f7505a133d43f923fe32f/docs/messages/battery-status.md). Initial 100% reports and charging percentages can be stale/imprecise in firmware; the app does not invent a corrected percentage.

For maximum taskbar readability, the renderer removes the tiny bottom label, expands the symbol to full size and trims transparent margins. The ring fills approximately 98% of the square slot. Windows controls the slot size; rendering a larger source bitmap does not enlarge it. Exact percentage, charging and stale/disconnected text remain in the existing tooltip and app. The popup uses the same freshness/state interpretation; see [popup contract](tray-popup.md).

## Presentation
Connected is green and disconnected red in the status strip. Transport uses color only on the USB/radio icon; its text stays white. Battery uses lavender for normal discharge, blue for charging (`03`), green for fully charged (`02`), amber at 6–20% and red at 0–5%; unavailable/stale values are gray. These are presentation mappings of existing telemetry, not changes to event interpretation or thresholds.

## Segmented artwork
The four user-supplied SVGs are stored unchanged in `assets/ui/battery/`. Shared selection/rendering in `src/ui/battery.rs` is used by the header, Overview/Profiles/Tray icon battery cards, Device page and tray popup. PNG decoding through the existing resvg path preserves the supplied colors and segment opacity; the static navigation and power-setting symbols remain generic icons.

The set has no charging/unknown-specific artwork. Charging uses the percentage-appropriate supplied icon plus existing charging labels; unavailable telemetry dims the normal icon without inventing a percentage. This source change has 109 software tests passing, and is included in the rebuilt `openshark_1_9_2_updated.exe`, retaining version 1.9.2.
