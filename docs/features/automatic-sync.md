# SYNC — Automatic synchronization

Status: implemented; manual acceptance pending. Applies to the main editors, tray DPI/polling/lighting controls, local configuration loading and onboard profile operations. Implementation: `src/model.rs`, `src/ui/state.rs`, `src/ui/controls.rs`, `src/device.rs`, `Config::changes` in `src/protocol.rs`.

## Editing and queuing

Discrete choices update the local model immediately and coalesce for 180 ms. Valid typed numeric/hex/name edits use a 350 ms pause. This is not an approval step. There is no Apply/Approve/Revert footer or auto-apply switch; old disabled auto-apply preferences migrate to always-on synchronization. Startup/navigation do not write settings. Offline values are saved locally; reconnect does not blindly replay an ambiguous batch.

Only changed groups are queued: DPI/tracking/indication `04`, lighting/power/debounce `05`, polling `06`, mappings `08`, macros `09`, profile settings `0C`. Ordinary changes do not restore button defaults. One application batch runs at a time; newer valid edits remain local until confirmation/settling, then differences are recomputed against the acknowledged snapshot. Pending work merges by report ID, with macro ID/page as extra keys. Profiles precede their settings, macro pages remain ordered and mappings follow macro uploads. One worker serializes commands, ACKs and authorized reads.

## Confirmation and feedback

Local values, syncing and confirmed hardware state are distinct. Synced requires the confirmed configuration to match the form. Invalid or unconfirmed input stays visible; USB transfer success and unknown responses are not firmware acceptance. Main GUI and popup use the same action/queue path.

DPI, lighting and polling writes wait 250 ms for a matching ACK. If it is missing, the worker reads the slot header and targeted setting. Matching readback confirms success silently. A valid same-slot mismatch allows one identical retry after 150 ms on the existing connection. Only a transport error on the first verification permits reopening HID. Wrong slots, denied reads, malformed reports and explicit rejections stop the write. See the [protocol](../protocol.md) for the exact checks.

On connection the normal worker reads the active slot. Changes made during that read are merged only for the same slot. If verification fails, the worker blocks writes and requests fresh settings after 450 ms, then 1.5 s and 4 s after subsequent failures. The second attempt reopens the same device channels. After three failed reads, use **Retry sync** in the header or wait for fresh telemetry after a 30-second cooldown. A successful read restores the actual hardware state. Only newer valid edits to reports 04, 05 and 06 on the same slot can be queued again. Assignments, profile changes and macro uploads require a new user action. The header sync badge opens Device diagnostics, including session counters for ACK timeouts, readback confirmations, retries, HID reopens, unexpected events and unresolved absolute writes. The log records unexpected packets and the recovery outcome with batch ID and elapsed time.

The edit pauses and recovery bounds are AttackShark X11 Windows policies, not demonstrated firmware timing requirements. The underlying intermittent missing ACK remains open. Historical observations and rejected hypotheses are in [hardware investigations](../history/hardware-investigation.md); current limits are in [known issues](../known-issues.md).

Source: [AttackSharkX11.sendCommand](https://github.com/HarukaYamamoto0/attack-shark-x11-driver/blob/247eda6153bd517e953f7505a133d43f923fe32f/src/core/AttackSharkX11.ts) and [protocol overview](https://github.com/HarukaYamamoto0/attack-shark-x11-driver/blob/247eda6153bd517e953f7505a133d43f923fe32f/docs/protocols/README.md).
