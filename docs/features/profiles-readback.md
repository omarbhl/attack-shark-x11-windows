# LOCAL / BANK / READ — Profiles and readback

Status: implemented; manual acceptance pending. UI: profile menus, Profiles and Device. Implementation: `src/profiles.rs`, `src/ui/controls.rs`, `src/ui/pages/profiles.rs`, `src/device.rs`, `src/settings_read.rs`.

**Hardware status**  A wireless X11 confirmed the switch to slot 2. Its captured reports exercise the corrected decoder in automated tests. Full live verification of all slots and initialization is pending.

## Local configurations

AttackShark X11 Windows's three existing presets and named saved configurations live on this PC. They are application conveniences, not device-bank readback or upstream driver presets. Loading one updates the form and automatically queues changed groups. Saving/replacing/deleting a local profile writes the local settings file; it is not an onboard profile erase. Replacement/deletion have explicit cancel choices. Existing profile-name validation and atomic storage remain in use.

Saved snapshots support rename and duplication. Loading one keeps the current slot and enabled count. Presets also preserve button assignments and macros.

## Onboard device banks

The worker checks the slot header before switching and before the first settings batch on a new connection. A mismatch stops the write or retry and requests fresh settings. A missing switch ACK leads to a read of the requested slot without sending the switch again. Invalid decoded settings leave the previous form intact and block writes until recovery.

Profiles contains a distinct Onboard profiles panel. Current target and count range from 1 to 5; a count below the selected profile is rejected. Count changes write `0C`. Selecting a different bank sends the profile command, then reads its settings instead of immediately uploading the local form to that bank. These are different operations from loading a local configuration.

Initialize current device profile is an explicit overwrite action: it sends profile selection/count and the standard DPI, lighting, polling and mapping defaults for that bank. It does not use report `10` or invent a reset command. It is useful for a newly enabled/uninitialized bank and replaces that bank's settings/mappings. Macros are separately addressed definitions and are not automatically erased. The UI shows an overwrite warning beside this action.

Profile writes use `[0C,0A,current,~current,count,~count,00,00,00,00]`, bounded to five banks. Firmware `80` events contain a zero-based bank byte; the app converts it to 1–5 and requests a configuration refresh. Unknown event values are ignored. If refresh fails, no fabricated bank contents replace the form.

The upstream prose and `handleProfileSettings.ts` disagree about read offsets. AttackShark X11 Windows follows the executable parser/builder: current at 2, complement at 3, count at 4, complement at 5. This remains a manual firmware-compatibility check. Initialization, cross-bank assignments and profile-down behavior require real-device acceptance.

## Authorized settings reads

Read current mouse settings is available in Profiles and Device. Each of `0C`, `04`, `05`, `06`, `08` gets its own single-use authorization. The request is `[A0,target,expected_length,00,parameter,00,00,00]`; wait 250 ms, get A0, require status byte 1, then get the target. Operations run on the existing worker, serialized with writes. The application also reads the active bank automatically on connection. Reading does not upload local settings. Diagnostic verification workers skip automatic reads.

Profile state uses parameter 0. DPI/lighting/polling/button queries pass the returned active profile ID through the generic authorization mechanism, matching the documentation's profile-specific parameter. The high-level upstream DPI/lighting/polling getters default to parameter 1; AttackShark X11 Windows supplies the active bank explicitly instead of assuming profile 1. Actual firmware behavior and non-profile-1 readback remain manual acceptance items.

Responses are length/report/checksum validated. Current bank/count metadata is range-checked before requesting bank data. DPI/lighting/polling/mapping response profile IDs must all match the current bank. Overflowing debounce encodings return an error rather than panicking or wrapping. Core settings are loaded together only after the full read succeeds. A failed read preserves the existing form and reports the failure. Existing macro definitions remain local; macro readback is a separate ID-based operation. No host-side firmware reset, bootloader control, unknown-report read or firmware flashing is provided.

Windows pads SET_REPORT buffers to the selected collection's descriptor length. GET_REPORT uses the logical length: 8 bytes for A0 and the documented target length. Transport errors during ordinary reads can reopen the same channels once and restart all authorization; profile-switch writes are not replayed. The logical packet header/length remains protocol-specific. Keeping both DPI checksum bytes is intentional: the upstream wired builder slices at 51 even though checksum bytes occupy 50 and 51; AttackShark X11 Windows keeps them before descriptor padding. Other underlying Windows transport behavior needs manual acceptance.

Sources: [`AttackSharkX11.ts`](https://github.com/HarukaYamamoto0/attack-shark-x11-driver/blob/247eda6153bd517e953f7505a133d43f923fe32f/src/core/AttackSharkX11.ts), [`ProfileSettingsBuilder.ts`](https://github.com/HarukaYamamoto0/attack-shark-x11-driver/blob/247eda6153bd517e953f7505a133d43f923fe32f/src/protocols/ProfileSettingsBuilder.ts), [`profile docs`](https://github.com/HarukaYamamoto0/attack-shark-x11-driver/blob/247eda6153bd517e953f7505a133d43f923fe32f/docs/protocols/profile-settings.md), [`read authorization`](https://github.com/HarukaYamamoto0/attack-shark-x11-driver/blob/247eda6153bd517e953f7505a133d43f923fe32f/docs/protocols/report-id-reading.md).

### Serialized operations and initialization
Explicit settings reads cancel unsent writes and publish completion on success or failure. Changing the selected physical device drops requests for the old device. Device-bank changes and macro reads wait for the current operation; macro reads also wait for pending edits. Initialization uses the same model guards, preserves local macro definitions and advances the confirmed baseline only after ACK. Failed bank changes and background lighting restoration publish a shared write-blocked state until reconnect/current-settings readback. Readback refreshes button parameters and editor selection, resets stale saved-profile/lighting restore context, and never automatically uploads the read values.

Only documented legacy speed values 6–8 migrate to 5; other invalid values preserve the original file and fail validation. Macro IDs must be unique. Replacing a saved local profile rechecks draft validity, and persistence errors remain visible.

## Unavailable authorization
A0 status 00 is checked again at the same 250 ms interval, at most eight checks per authorization. No target GET occurs before a valid A0 01. Persistent denial gives move/click and retry guidance; receiver presence alone does not prove read availability. Existing whole-transaction reopening remains bounded. No fixed post-write delay or automatic settings replay was added. Awake wireless and wired reads passed; timer-related denial is still an open physical finding. See [the latest read report](../history/hardware-investigation.md#wireless-authorization-and-wired-comparison).
