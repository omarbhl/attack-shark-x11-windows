# AttackShark X11 Windows protocol authority

Current: **1.0.0**, 2026-12-12. The sole external authority is [HarukaYamamoto0/attack-shark-x11-driver at 247eda6153bd517e953f7505a133d43f923fe32f](https://github.com/HarukaYamamoto0/attack-shark-x11-driver/tree/247eda6153bd517e953f7505a133d43f923fe32f). Use its source together with its docs. Superseded protocol notes are not current authority. The comparison audit records unresolved differences without overriding this source.

## Transport and framing

VID `1D57`; wired PID `FA55`, receiver PID `FA60`; interface 2. Command collection: usage page `0B`, usage `00`; events: page `0A`, usage `00`; consumer control: page `0C`, usage `01`. Only wired USB and 2.4 GHz are supported. Windows uses collection descriptors for HID buffer padding; this is separate from the report's logical length field.

Writes use Feature SET_REPORT, report ID first. The worker serializes requests. Absolute DPI/lighting/polling writes (04/05/06) wait 250 ms for a matching ACK, then try targeted authorized readback on the same connection. Metadata 0C must identify the expected bank with valid complement bytes; the target report must have a valid checksum/complement, matching bank, and byte-for-byte equality with the validated outgoing report except for the documented mirrored DPI mask and its checksum contribution. Only those checks or a matching accepted ACK confirm success.

If the mouse returns a valid report for the expected slot with different settings, wait 150 ms and retry the identical absolute payload once over the open connection. Both attempts use the same 250 ms ACK window and targeted readback. A transport error during the first verification permits one HID reopen and another read before deciding whether to retry. Invalid data, permission denial, a different slot or cancellation stop replay. Mapping, profile and macro writes retain the 1,000 ms wired and 2,000 ms wireless deadlines and are never automatically replayed. These deadlines are application policy. A valid ACK has event code 50 hex, a matching report ID and success status. Unexpected events are logged and never substituted for an ACK.

## Write reports

| Report | Logical size | Important fields and checksum |
|---|---:|---|
| `04` DPI | 56 | Profile at 2; angle snap/LOD at 3; ripple/Motion Sync at 4; enabled mask 5; independent double/triple masks 6/7; eight low codes 8–15; high codes 16–23; 1-based stage 24; eight RGB triplets 25–48; indication 49; sum 3–49, big endian, at 50–51 |
| `05` Lighting/preferences | 15 | Profile 2; mode high nibble 3; deep-sleep high nibble/speed 4; deep-sleep low nibble/brightness 5; RGB 6–8; half-minute sleep units 9; debounce/2 at 10; sum 3–10, big endian, at 11–12 |
| `06` Polling | 9 | Profile 2; rate code 3 (`01=1000`, `02=500`, `04=250`, `08=125` Hz); complement 4 |
| `08` Button mapping | 59 | Profile 2; eighteen `[action,modifier,usage]` triplets 3–56; sum 3–56, big endian, at 57–58 |
| `09` Macro | 64 × 3 | Macro ID 2; page 3; metadata/actions split over three pages; final checksum at page-2 10–11; details in the macro contract |
| `0C` Profile settings | 10 | Current 2, complement 3, count 4, complement 5; at most five banks |

The source has mode-specific wired truncation (DPI 51, lighting 13, profile settings 6). Its DPI truncation excludes the low checksum byte even though docs place that byte at 51. AttackShark X11 Windows preserves both checksum bytes before Windows descriptor padding; this difference is deliberate and remains a manual acceptance item. No arbitrary USB buffer lengths replace descriptor-derived Windows requirements.

## DPI and limits

`DPI_TABLE` is transcribed from the pinned driver's `DPI_3311` array. Requested UI values are 50–10,000 by 50 and 10,100–25,000 by 100. `encode_dpi` follows its `convertDpiToBytes` rounding and flag predicates. On readback, double takes priority when a factory bank mirrors the double bit in both masks. See [Haruka’s X11 conversion](https://github.com/HarukaYamamoto0/attack-shark-x11-driver/blob/247eda6153bd517e953f7505a133d43f923fe32f/src/utils/dpi.ts). Independent stages, active mask, stage colors and indication are configurable. LOD/Motion Sync high nibbles stay zero because the source identifies them as unsupported on X11. See [sensitivity](features/sensitivity.md) for high-range ambiguities and canonical read labels.

Lighting modes are 0–6. Brightness 1–8; speed 1–5; sleep 0.5–30 minutes by 0.5; deep sleep 1–60 whole minutes; debounce even 4–50 ms. Deep sleep packing uses its actual upper nibble, including 16/32/48-minute boundaries. See [lighting/power](features/lighting-power.md).

## Incoming events

All supported X11 events are `[03,55,event,param1,param2]`. `55` is X11's device ID, not an alternate generic ACK prefix. R1 prefix `10` is not accepted as X11.

| Event | Meaning |
|---|---|
| `40`, `41` | Battery: param1 `01=normal`, `02=fully charged`, `03=charging`; param2 direct 0–100 percent |
| `50` | Command acknowledgment: param1 `00=success`, `01=failure`; param2 associated report ID |
| `10` | Physical DPI change: param1 1–8, converted to zero-based UI stage |
| `80` | Physical profile change: param1 0–4, converted to banks 1–5 |

Unknown events remain diagnostic data, not invented state changes. The consumer-control collection is handled by Windows for mapped media/browser/application usages.

## Authorized reads

For each target: SET `[A0,target,expected_length,00,parameter,00,00,00]`, wait 250 ms, GET A0 with an 8-byte buffer, checking at 250 ms intervals up to eight times. Byte 1=`00` means unavailable; only `01` grants access. Malformed responses/I/O errors stop that transaction; persistent unavailability returns wake/busy guidance. After a grant, GET target with its exact documented logical length. GET buffers are not padded to the descriptor maximum. A fresh authorization is required for every read. All operations run on the one HID worker. Supported target lengths are DPI 56, lighting 15, polling 9, mappings 59, macro 131 and profile settings 10.

The profile query uses parameter 0; per-bank reads use the active profile ID; a macro query uses its macro ID. Core settings responses are validated before the form is replaced. Macro responses use a little-endian checksum at 129–130. Transport failures can reopen the same channels once with fresh authorization. Invalid decoded settings stop the transaction and preserve the form. A profile-switch write is not repeated by read recovery.

Known source inconsistencies are recorded in [profile/readback](features/profiles-readback.md), [sensitivity](features/sensitivity.md) and [mapping/macros](features/buttons-macros.md): profile response offsets, high DPI read/write interpretation, wired DPI truncation and the final macro write checksum byte. These are not silently presented as hardware-verified behavior.

## Exclusions

Unknown reports, bootloader/recovery/flashing, wake-up mode, left-click macros and unsupported sensor settings are not exposed. Report `10` must never be used as a Feature read/write; the source identifies it as bootloader entry. A DPI **event** code `10` inside input report `03` is a different concept. The old hardware-test/readback CLI paths are retired so pre-1.3 assumptions cannot drive current firmware.

## Ownership

Exact builders and event parsing: `src/protocol.rs`. Authorized read handling: `src/settings_read.rs`. Windows grouping/padding/serialization: `src/device.rs` and `src/platform.rs`. Feature behavior and acceptance: [contracts](features/README.md) and [implementation status](implementation-status.md). The reference is MIT-licensed; retain [notices](../THIRD_PARTY_NOTICES.md).

## Backend validation — 2026-12-05

The [backend suite](testing.md) compares complete packets against 1,641 independently generated upstream settings cases and 78 macro cases. Scripted transports execute the production read/command paths without accessing hardware. Readback rejects inconsistent profile IDs, invalid bank/count metadata and overflowing debounce encodings. Private command writes reject unsupported or malformed lengths before transport access; cancellation during ACK waiting is not retried as a timeout. These checks do not resolve the documented firmware ambiguities or establish physical acceptance.

## Function review safety — 1.8.2

No protocol byte numbers changed. Duplicate local macro IDs are rejected; the model validates configurations before queueing. Bank/background-lighting failures now publish a shared write-blocked state, rather than permitting UI followups while only the worker knows it is quarantined. Read completion is published even on failure, and requests tied to a previous physical-device selection are discarded. See [the function checklist](history/function-audit.md) for exact ownership and software/manual verification boundaries.

See [the 1.8.3 log investigation](history/hardware-investigation.md#ack-session-recovery) for the identical failed/successful packets and bounded reconnect-before-retry policy. Unknown events remain unknown; no ACK deadline, report value or allowed report ID changed.

## Physical status — 1.8.5

[The latest report](history/hardware-investigation.md#wireless-authorization-and-wired-comparison) verifies awake wireless and wired reads plus exact restoration across reports 04/05/06/08/0C. Wireless timer changes still sometimes prevent read authorization. No fixed post-write sleep was retained: timing experiments did not reliably resolve it. Packet constants and source-derived encoding are unchanged.
