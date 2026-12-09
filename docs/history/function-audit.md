> Historical evidence. This records the scope and software state at the time of review; it is not current feature acceptance. See [known issues](../known-issues.md) and [the current checklist](../implementation-status.md).

# Function audit and work checklist — OpenShark 1.8.5

Date: 2026-12-05. Scope: **229 first-party Rust function definitions/signatures in 24 runtime/build files**, including Windows/non-Windows alternatives and internal transport interfaces. Reviewed using Graphify relationships, source inspection, independent protocol fixtures and targeted regressions. Test functions and third-party dependency internals are excluded from the per-function inventory; installed GPUI Windows activation/image APIs were inspected where used. There were no changes to the mouse during this audit.

`[x]` below means source review or software work completed, **not hardware acceptance**. No finite audit proves the absence of every bug. Native Windows behavior and firmware ambiguities remain explicitly unchecked. This inventory records the 1.8.5 review; source line numbers may move in later UI releases.

## Confirmed findings and fixes

| Done | ID | Priority | Functions | Finding | Completed work | Verification |
|---|---|---|---|---|---|---|
| [x] | A01 | High | `TrayPopup::shortcut` | Duplicate hover refinement panicked on popup rendering. | Removed the conflicting override; retained the standard button hover. | Popup render regression + native first-frame capture |
| [x] | A02 | High | `TrayPopup::new / render / update_snapshot; show_popup` | Cold popup showed a transparent body while background/photo assets loaded. | Decode popup-only images before activation, paint a fallback immediately, create hidden, and reapply native clipping after the first frame. | First-frame prepared-image assertions; actual native cold capture |
| [x] | A03 | High | `Ui::with_model / edit_macro / sync_sliders; button_controls` | Programmatic macro/color/parameter refreshes could schedule writes and change the selected profile. | Ignore unchanged values; keep refreshes separate from actual edits. | refreshing_macro_and_button_editors_never_schedules_a_write |
| [x] | A04 | Medium | `Ui::sync_fields / sync_button_fields / profile_menu` | Readback/profile changes left stale button parameters and out-of-range macro selection. | Refresh parameter fields, clamp macro selection, reset DPI editing selection, and synchronize macro fields. | readback_refresh_resets_editor_indices_and_updates_button_fields |
| [x] | A05 | High | `Ui::set_editor_error / refresh_validity / edit_macro / discrete` | Macro/parameter errors were not retained alongside other invalid fields; correction could lose pending edits. | Track editor errors independently and restore scheduling only when all drafts are valid. | macro_and_button_errors_block_unrelated_edits_until_they_are_corrected |
| [x] | A06 | High | `Model::initialize_profile; Ui::profiles` | Initialization bypassed in-flight guards, assumed an unacknowledged baseline, and discarded local macros. | Guard concurrent/unconfirmed operations, preserve macro definitions, and wait for ACK before advancing the baseline. | initialization_preserves_macros_and_waits_for_ack_or_recovery |
| [x] | A07 | High | `Controller::read_settings / select / is_reading; Model::request_read / request_profile / request_macro` | Pending reads/writes could overlap; old requests could survive selecting a different device. | Cancel unsent writes for explicit settings reads, discard old-device requests, and serialize bank/macro operations. | Reads/selection and operation-order backend regressions |
| [x] | A08 | High | `device::run; Model::update_status` | Failed settings reads could leave a canceled write marked in flight. | Publish read completion on failure as well as success; clear canceled pending state while preserving local values. | read_and_profile_actions_serialize_with_existing_operations |
| [x] | A09 | High | `device::run; Model::write_unconfirmed / apply; Snapshot::from_model` | Failed bank switches/background lighting restoration did not expose a shared write-blocked state. | Propagate worker quarantine; block followups in the main UI and popup until safe recovery. | unconfirmed_background_or_profile_operations_block_writes_until_readback |
| [x] | A10 | High | `Model::apply` | Invalid in-memory configuration could enter the worker queue and trigger unnecessary quarantine. | Validate before scheduling any write. | invalid_configuration_never_enters_the_write_queue |
| [x] | A11 | Medium | `Config::validate` | Duplicate macro IDs could overwrite one another. | Reject duplicate definitions before persistence or scheduling. | duplicate_macro_ids_are_rejected_instead_of_overwriting_each_other |
| [x] | A12 | Medium | `Store::load_from` | Arbitrary corrupt speed values were silently changed to 5. | Restrict compatibility migration to the documented legacy values 6–8; reject other invalid values. | legacy_speed_migration_does_not_accept_arbitrary_corrupt_values |
| [x] | A13 | Medium | `Ui::profiles` | Replace confirmation did not recheck invalid drafts; save success text could hide persistence failure. | Revalidate on confirmation and preserve the actual save error. | profile_replace_rechecks_invalid_drafts_and_save_failure_stays_visible |
| [x] | A14 | Medium | `Model::update_status; Ui::profile_menu` | Readback could retain an unrelated saved-profile label or previous lighting restore state. | Mark changed readback Custom, reset old lighting restore state, and refresh editors on local profile load. | Backend readback tests + programmatic profile/editor tests |
| [x] | A15 | Medium | `Snapshot::from_model; Ui::sync_badge` | Disconnected local edits could be shown as Syncing. | Give offline/read/unconfirmed states explicit priority and disable popup writes during reads. | disconnected_edits_never_report_syncing + shared state guard tests |
| [x] | A16 | Medium | `platform::activate` | Show always requested restore, losing maximization and not using framework foreground activation. | Use GPUI activation, which queues the Windows work and restores only minimized windows. | Installed Windows backend reviewed; release compile; native foreground acceptance pending |
| [x] | A17 | Low | `icon::tray_icon` | The tray retained a system-font database even though all displayed icon glyphs are paths. | Use default SVG options without loading system fonts. | All logo/numeric percentage and charging assets render; RAM amount not claimed |
| [x] | A18 | Low | `theme::init` | Theme colors were assigned twice with identical values. | Remove duplicate assignments without changing the palette. | Static comparison + UI rendering regressions |
| [x] | A19 | High | `Ui::with_model / macro_controls; Model::request_macro` | The macro read target shared the editable definition ID and could schedule an overwrite. | Use a separate unsubscribed Read ID field; requesting a read never edits or uploads the selected definition. | typing_a_macro_read_target_never_edits_or_uploads_a_definition |
| [x] | A20 | High | `device::send; Link::recover / FeatureIo forwarding` | An identical DPI packet timed out twice but succeeded immediately after manual same-device reconnect. | Reopen the same command and telemetry paths before the existing single absolute-settings retry; still require a real ACK. | Logged packet identity + three new simulated recovery regressions; physical 1.8.3 acceptance pending |
| [x] | A21 | High | `settings_read::get / matches_setting; device::read_with_recovery / verify_after_timeout` | Windows settings reads used maximum descriptor length rather than Haruka logical GET lengths; a lost ACK could quarantine an applied setting. | Use exact GET lengths, bounded read recovery, and validated same-bank readback confirmation for 04/05/06. | Eight new hardware-free regressions plus exact-length assertions; physical acceptance pending |
| [x] | A22 | Medium | `settings_read::get` | A documented unavailable A0 00 response was treated as an immediate terminal error. | Poll only documented A0 status at 250ms, up to eight checks; never read the target before A0 01. Give wake/busy guidance on persistent denial. | Two scripted status regressions, physical awake/wired reads and bounded-denial traces; timer behavior remains unresolved |

## Function-by-function checklist

Each row records a source review. A row without an issue ID means no additional confirmed defect was found in that function during this pass; its evidence column states the practical verification limit. Interface/FFI signatures are reviewed declarations, not claims that an external implementation was audited.

### build.rs

| Reviewed | Function | Work / result | Evidence / limit |
|---|---|---|---|
| [x] | [`main`](../../build.rs#L2) | Reviewed; no additional confirmed defect | Windows resource embedding checked by release build; non-Windows stub reviewed, not executed. |
| [x] | [`main`](../../build.rs#L10) | Reviewed; no additional confirmed defect | Windows resource embedding checked by release build; non-Windows stub reviewed, not executed. |

### src/device.rs

| Reviewed | Function | Work / result | Evidence / limit |
|---|---|---|---|
| [x] | [`Controller::new`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L63) | Reviewed; no additional confirmed defect | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`Controller::status`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L93) | Reviewed; no additional confirmed defect | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`Controller::apply_changes`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L101) | Reviewed; no additional confirmed defect | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`Controller::read_settings`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L136) | Fixed/reviewed: A07 | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`Controller::is_reading`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L142) | Fixed/reviewed: A07 | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`Controller::select_profile`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L146) | Fixed/reviewed: A07 | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`Controller::read_macro`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L152) | Fixed/reviewed: A07 | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`Controller::select`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L157) | Fixed/reviewed: A07 | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`Worker as Drop::drop`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L169) | Reviewed; no additional confirmed defect | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`change`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L177) | Reviewed; no additional confirmed defect | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`message`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L180) | Reviewed; no additional confirmed defect | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`incoming`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L190) | Reviewed; no additional confirmed defect | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`received`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L205) | Reviewed; no additional confirmed defect | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`CommandIo::wired`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L226) | Reviewed; no additional confirmed defect; interface/FFI declaration | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`CommandIo::feature_len`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L227) | Reviewed; no additional confirmed defect; interface/FFI declaration | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`CommandIo::last_ack`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L228) | Reviewed; no additional confirmed defect; interface/FFI declaration | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`CommandIo::set_last_ack`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L229) | Reviewed; no additional confirmed defect; interface/FFI declaration | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`CommandIo::write`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L230) | Reviewed; no additional confirmed defect; interface/FFI declaration | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`CommandIo::read`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L231) | Reviewed; no additional confirmed defect; interface/FFI declaration | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`CommandIo::recover`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L232) | Reviewed; no additional confirmed defect; interface/FFI declaration | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`CommandIo::verify_setting`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L233) | Reviewed; no additional confirmed defect; interface/FFI declaration | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`CommandIo::now`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L234) | Reviewed; no additional confirmed defect | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`CommandIo::pause`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L237) | Reviewed; no additional confirmed defect | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`Link as CommandIo::wired`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L242) | Reviewed; no additional confirmed defect | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`Link as CommandIo::feature_len`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L245) | Reviewed; no additional confirmed defect | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`Link as CommandIo::last_ack`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L248) | Reviewed; no additional confirmed defect | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`Link as CommandIo::set_last_ack`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L251) | Reviewed; no additional confirmed defect | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`Link as CommandIo::write`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L254) | Reviewed; no additional confirmed defect | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`Link as CommandIo::read`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L261) | Reviewed; no additional confirmed defect | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`Link as CommandIo::verify_setting`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L264) | Fixed/reviewed: A21 | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`Link as CommandIo::recover`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L267) | Fixed/reviewed: A20 | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`Link as crate::settings_read::FeatureIo::send`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L299) | Reviewed; no additional confirmed defect | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`Link as crate::settings_read::FeatureIo::get`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L302) | Reviewed; no additional confirmed defect | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`physical_key`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L312) | Reviewed; no additional confirmed defect | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`open_path`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L325) | Reviewed; no additional confirmed defect | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`is_telemetry`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L334) | Reviewed; no additional confirmed defect | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`read_input`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L340) | Reviewed; no additional confirmed defect | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`run`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L364) | Fixed/reviewed: A07, A08, A09 | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`AckTimeout as std::fmt::Display::fmt`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L763) | Reviewed; no additional confirmed defect | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`retry_missing_ack`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L773) | Reviewed; no additional confirmed defect | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`read_with_recovery`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L793) | Fixed/reviewed: A21 | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`send`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L830) | Fixed/reviewed: A20, A21 | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`verify_after_timeout`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L876) | Fixed/reviewed: A21 | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |
| [x] | [`send_once`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/device.rs#L928) | Reviewed; no additional confirmed defect | Scripted command/read sequencing, ACK, retry, collection identity and cancellation tests. Real HID remains manual. |

### src/diagnostics.rs

| Reviewed | Function | Work / result | Evidence / limit |
|---|---|---|---|
| [x] | [`folder`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/diagnostics.rs#L23) | Reviewed; no additional confirmed defect | Static review of bounded local logging and error paths; native file rotation/shell behavior remains manual. |
| [x] | [`init`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/diagnostics.rs#L32) | Reviewed; no additional confirmed defect | Static review of bounded local logging and error paths; native file rotation/shell behavior remains manual. |
| [x] | [`event`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/diagnostics.rs#L82) | Reviewed; no additional confirmed defect | Static review of bounded local logging and error paths; native file rotation/shell behavior remains manual. |
| [x] | [`packet`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/diagnostics.rs#L116) | Reviewed; no additional confirmed defect | Static review of bounded local logging and error paths; native file rotation/shell behavior remains manual. |
| [x] | [`marker`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/diagnostics.rs#L125) | Reviewed; no additional confirmed defect | Static review of bounded local logging and error paths; native file rotation/shell behavior remains manual. |
| [x] | [`open_folder`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/diagnostics.rs#L131) | Reviewed; no additional confirmed defect | Static review of bounded local logging and error paths; native file rotation/shell behavior remains manual. |

### src/icon.rs

| Reviewed | Function | Work / result | Evidence / limit |
|---|---|---|---|
| [x] | [`TrayState::from_status`](../../src/icon.rs#L17) | Reviewed; no additional confirmed defect | All tray artwork states/levels render; taskbar contrast and scaling remain manual. |
| [x] | [`tray_icon`](../../src/icon.rs#L348) | Fixed/reviewed: A17 | All tray artwork states/levels render; taskbar contrast and scaling remain manual. |

### src/main.rs

| Reviewed | Function | Work / result | Evidence / limit |
|---|---|---|---|
| [x] | [`Assets as AssetSource::load`](../../src/main.rs#L21) | Reviewed; no additional confirmed defect | Startup/failure-path review and release compilation; native launch/single-instance acceptance remains manual. |
| [x] | [`Assets as AssetSource::list`](../../src/main.rs#L45) | Reviewed; no additional confirmed defect | Startup/failure-path review and release compilation; native launch/single-instance acceptance remains manual. |
| [x] | [`main`](../../src/main.rs#L49) | Reviewed; no additional confirmed defect | Startup/failure-path review and release compilation; native launch/single-instance acceptance remains manual. |
| [x] | [`run`](../../src/main.rs#L58) | Reviewed; no additional confirmed defect | Startup/failure-path review and release compilation; native launch/single-instance acceptance remains manual. |

### src/model.rs

| Reviewed | Function | Work / result | Evidence / limit |
|---|---|---|---|
| [x] | [`Model::new`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/model.rs#L37) | Reviewed; no additional confirmed defect | Hardware-free model sequencing, validation, recovery, initialization and event tests. |
| [x] | [`Model::persist`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/model.rs#L90) | Reviewed; no additional confirmed defect | Hardware-free model sequencing, validation, recovery, initialization and event tests. |
| [x] | [`Model::edited`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/model.rs#L100) | Reviewed; no additional confirmed defect | Hardware-free model sequencing, validation, recovery, initialization and event tests. |
| [x] | [`Model::apply`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/model.rs#L114) | Fixed/reviewed: A09, A10 | Hardware-free model sequencing, validation, recovery, initialization and event tests. |
| [x] | [`Model::select_stage`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/model.rs#L153) | Reviewed; no additional confirmed defect | Hardware-free model sequencing, validation, recovery, initialization and event tests. |
| [x] | [`Model::request_read`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/model.rs#L164) | Fixed/reviewed: A07 | Hardware-free model sequencing, validation, recovery, initialization and event tests. |
| [x] | [`Model::request_macro`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/model.rs#L169) | Fixed/reviewed: A07 | Hardware-free model sequencing, validation, recovery, initialization and event tests. |
| [x] | [`Model::request_profile`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/model.rs#L181) | Fixed/reviewed: A07, A09 | Hardware-free model sequencing, validation, recovery, initialization and event tests. |
| [x] | [`Model::initialize_profile`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/model.rs#L203) | Fixed/reviewed: A06 | Hardware-free model sequencing, validation, recovery, initialization and event tests. |
| [x] | [`Model::next_stage`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/model.rs#L237) | Reviewed; no additional confirmed defect | Hardware-free model sequencing, validation, recovery, initialization and event tests. |
| [x] | [`Model::set_polling_rate`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/model.rs#L244) | Reviewed; no additional confirmed defect | Hardware-free model sequencing, validation, recovery, initialization and event tests. |
| [x] | [`Model::next_polling_rate`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/model.rs#L252) | Reviewed; no additional confirmed defect | Hardware-free model sequencing, validation, recovery, initialization and event tests. |
| [x] | [`Model::lighting_enabled`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/model.rs#L260) | Reviewed; no additional confirmed defect | Hardware-free model sequencing, validation, recovery, initialization and event tests. |
| [x] | [`Model::write_unconfirmed`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/model.rs#L263) | Fixed/reviewed: A09 | Hardware-free model sequencing, validation, recovery, initialization and event tests. |
| [x] | [`Model::set_lighting_enabled`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/model.rs#L266) | Reviewed; no additional confirmed defect | Hardware-free model sequencing, validation, recovery, initialization and event tests. |
| [x] | [`Model::toggle_lighting`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/model.rs#L280) | Reviewed; no additional confirmed defect | Hardware-free model sequencing, validation, recovery, initialization and event tests. |
| [x] | [`Model::toggle_autorun`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/model.rs#L285) | Reviewed; no additional confirmed defect | Hardware-free model sequencing, validation, recovery, initialization and event tests. |
| [x] | [`Model::poll`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/model.rs#L291) | Reviewed; no additional confirmed defect | Hardware-free model sequencing, validation, recovery, initialization and event tests. |
| [x] | [`Model::update_status`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/model.rs#L302) | Fixed/reviewed: A08, A14 | Hardware-free model sequencing, validation, recovery, initialization and event tests. |
| [x] | [`Model::battery_label`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/model.rs#L429) | Reviewed; no additional confirmed defect | Hardware-free model sequencing, validation, recovery, initialization and event tests. |

### src/platform.rs

| Reviewed | Function | Work / result | Evidence / limit |
|---|---|---|---|
| [x] | [`wide`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/platform.rs#L14) | Reviewed; no additional confirmed defect | Static Windows API/geometry review; native calls and multi-monitor behavior require manual acceptance. |
| [x] | [`Instance as Drop::drop`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/platform.rs#L24) | Reviewed; no additional confirmed defect | Static Windows API/geometry review; native calls and multi-monitor behavior require manual acceptance. |
| [x] | [`Instance::show_requested`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/platform.rs#L33) | Reviewed; no additional confirmed defect | Static Windows API/geometry review; native calls and multi-monitor behavior require manual acceptance. |
| [x] | [`single_instance`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/platform.rs#L40) | Reviewed; no additional confirmed defect | Static Windows API/geometry review; native calls and multi-monitor behavior require manual acceptance. |
| [x] | [`Instance::show_requested`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/platform.rs#L70) | Reviewed; no additional confirmed defect | Static Windows API/geometry review; native calls and multi-monitor behavior require manual acceptance. |
| [x] | [`single_instance`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/platform.rs#L75) | Reviewed; no additional confirmed defect | Static Windows API/geometry review; native calls and multi-monitor behavior require manual acceptance. |
| [x] | [`capabilities`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/platform.rs#L87) | Reviewed; no additional confirmed defect | Static Windows API/geometry review; native calls and multi-monitor behavior require manual acceptance. |
| [x] | [`HidD_GetPreparsedData`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/platform.rs#L99) | Reviewed; no additional confirmed defect; interface/FFI declaration | Static Windows API/geometry review; native calls and multi-monitor behavior require manual acceptance. |
| [x] | [`HidD_FreePreparsedData`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/platform.rs#L103) | Reviewed; no additional confirmed defect; interface/FFI declaration | Static Windows API/geometry review; native calls and multi-monitor behavior require manual acceptance. |
| [x] | [`HidP_GetCaps`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/platform.rs#L104) | Reviewed; no additional confirmed defect; interface/FFI declaration | Static Windows API/geometry review; native calls and multi-monitor behavior require manual acceptance. |
| [x] | [`capabilities`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/platform.rs#L137) | Reviewed; no additional confirmed defect | Static Windows API/geometry review; native calls and multi-monitor behavior require manual acceptance. |
| [x] | [`autorun`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/platform.rs#L140) | Reviewed; no additional confirmed defect | Static Windows API/geometry review; native calls and multi-monitor behavior require manual acceptance. |
| [x] | [`autorun_enabled`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/platform.rs#L148) | Reviewed; no additional confirmed defect | Static Windows API/geometry review; native calls and multi-monitor behavior require manual acceptance. |
| [x] | [`set_autorun`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/platform.rs#L153) | Reviewed; no additional confirmed defect | Static Windows API/geometry review; native calls and multi-monitor behavior require manual acceptance. |
| [x] | [`native_window`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/platform.rs#L165) | Reviewed; no additional confirmed defect | Static Windows API/geometry review; native calls and multi-monitor behavior require manual acceptance. |
| [x] | [`post_window_message`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/platform.rs#L173) | Reviewed; no additional confirmed defect | Static Windows API/geometry review; native calls and multi-monitor behavior require manual acceptance. |
| [x] | [`window_drag`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/platform.rs#L189) | Reviewed; no additional confirmed defect | Static Windows API/geometry review; native calls and multi-monitor behavior require manual acceptance. |
| [x] | [`begin_move`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/platform.rs#L213) | Reviewed; no additional confirmed defect | Static Windows API/geometry review; native calls and multi-monitor behavior require manual acceptance. |
| [x] | [`begin_resize`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/platform.rs#L219) | Reviewed; no additional confirmed defect | Static Windows API/geometry review; native calls and multi-monitor behavior require manual acceptance. |
| [x] | [`toggle_maximize`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/platform.rs#L227) | Reviewed; no additional confirmed defect | Static Windows API/geometry review; native calls and multi-monitor behavior require manual acceptance. |
| [x] | [`minimize`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/platform.rs#L245) | Reviewed; no additional confirmed defect | Static Windows API/geometry review; native calls and multi-monitor behavior require manual acceptance. |
| [x] | [`activate`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/platform.rs#L257) | Fixed/reviewed: A16 | Static Windows API/geometry review; native calls and multi-monitor behavior require manual acceptance. |
| [x] | [`is_minimized`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/platform.rs#L262) | Reviewed; no additional confirmed defect | Static Windows API/geometry review; native calls and multi-monitor behavior require manual acceptance. |
| [x] | [`tray_popup_bounds`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/platform.rs#L276) | Reviewed; no additional confirmed defect | Static Windows API/geometry review; native calls and multi-monitor behavior require manual acceptance. |
| [x] | [`remove_popup_frame`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/platform.rs#L334) | Reviewed; no additional confirmed defect | Static Windows API/geometry review; native calls and multi-monitor behavior require manual acceptance. |
| [x] | [`main_window_bounds`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/platform.rs#L415) | Reviewed; no additional confirmed defect | Static Windows API/geometry review; native calls and multi-monitor behavior require manual acceptance. |
| [x] | [`main_window_min_size`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/platform.rs#L433) | Reviewed; no additional confirmed defect | Static Windows API/geometry review; native calls and multi-monitor behavior require manual acceptance. |

### src/profiles.rs

| Reviewed | Function | Work / result | Evidence / limit |
|---|---|---|---|
| [x] | [`Store as Default::default`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/profiles.rs#L22) | Reviewed; no additional confirmed defect | Isolated storage roundtrip, migration, invalid-data preservation and profile-name tests. |
| [x] | [`path`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/profiles.rs#L35) | Reviewed; no additional confirmed defect | Isolated storage roundtrip, migration, invalid-data preservation and profile-name tests. |
| [x] | [`Store::mouse_artwork`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/profiles.rs#L43) | Reviewed; no additional confirmed defect | Isolated storage roundtrip, migration, invalid-data preservation and profile-name tests. |
| [x] | [`Store::side_artwork`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/profiles.rs#L50) | Reviewed; no additional confirmed defect | Isolated storage roundtrip, migration, invalid-data preservation and profile-name tests. |
| [x] | [`Store::load`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/profiles.rs#L56) | Reviewed; no additional confirmed defect | Isolated storage roundtrip, migration, invalid-data preservation and profile-name tests. |
| [x] | [`Store::load_from`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/profiles.rs#L59) | Fixed/reviewed: A12 | Isolated storage roundtrip, migration, invalid-data preservation and profile-name tests. |
| [x] | [`Store::save`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/profiles.rs#L97) | Reviewed; no additional confirmed defect | Isolated storage roundtrip, migration, invalid-data preservation and profile-name tests. |
| [x] | [`Store::save_to`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/profiles.rs#L100) | Reviewed; no additional confirmed defect | Isolated storage roundtrip, migration, invalid-data preservation and profile-name tests. |
| [x] | [`preset`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/profiles.rs#L142) | Reviewed; no additional confirmed defect | Isolated storage roundtrip, migration, invalid-data preservation and profile-name tests. |
| [x] | [`profile_name`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/profiles.rs#L173) | Reviewed; no additional confirmed defect | Isolated storage roundtrip, migration, invalid-data preservation and profile-name tests. |

### src/protocol.rs

| Reviewed | Function | Work / result | Evidence / limit |
|---|---|---|---|
| [x] | [`read_stages`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/protocol.rs#L29) | Reviewed; no additional confirmed defect | Independent Haruka fixtures plus exhaustive byte/domain/checksum tests. |
| [x] | [`Config as Default::default`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/protocol.rs#L41) | Reviewed; no additional confirmed defect | Independent Haruka fixtures plus exhaustive byte/domain/checksum tests. |
| [x] | [`default_buttons`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/protocol.rs#L83) | Reviewed; no additional confirmed defect | Independent Haruka fixtures plus exhaustive byte/domain/checksum tests. |
| [x] | [`Config::validate`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/protocol.rs#L143) | Fixed/reviewed: A11 | Independent Haruka fixtures plus exhaustive byte/domain/checksum tests. |
| [x] | [`Config::dpi_report`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/protocol.rs#L202) | Reviewed; no additional confirmed defect | Independent Haruka fixtures plus exhaustive byte/domain/checksum tests. |
| [x] | [`Config::lighting_report`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/protocol.rs#L225) | Reviewed; no additional confirmed defect | Independent Haruka fixtures plus exhaustive byte/domain/checksum tests. |
| [x] | [`Config::buttons_report`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/protocol.rs#L247) | Reviewed; no additional confirmed defect | Independent Haruka fixtures plus exhaustive byte/domain/checksum tests. |
| [x] | [`Config::profile_report`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/protocol.rs#L256) | Reviewed; no additional confirmed defect | Independent Haruka fixtures plus exhaustive byte/domain/checksum tests. |
| [x] | [`Config::reports`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/protocol.rs#L270) | Reviewed; no additional confirmed defect | Independent Haruka fixtures plus exhaustive byte/domain/checksum tests. |
| [x] | [`Config::changes`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/protocol.rs#L284) | Reviewed; no additional confirmed defect | Independent Haruka fixtures plus exhaustive byte/domain/checksum tests. |
| [x] | [`checksum`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/protocol.rs#L304) | Reviewed; no additional confirmed defect | Independent Haruka fixtures plus exhaustive byte/domain/checksum tests. |
| [x] | [`encode_dpi`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/protocol.rs#L308) | Reviewed; no additional confirmed defect | Independent Haruka fixtures plus exhaustive byte/domain/checksum tests. |
| [x] | [`decode_dpi`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/protocol.rs#L333) | Reviewed; no additional confirmed defect | Independent Haruka fixtures plus exhaustive byte/domain/checksum tests. |
| [x] | [`Macro as Default::default`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/protocol.rs#L351) | Reviewed; no additional confirmed defect | Independent Haruka fixtures plus exhaustive byte/domain/checksum tests. |
| [x] | [`Macro::reports`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/protocol.rs#L369) | Reviewed; no additional confirmed defect | Independent Haruka fixtures plus exhaustive byte/domain/checksum tests. |
| [x] | [`parse`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/protocol.rs#L425) | Reviewed; no additional confirmed defect | Independent Haruka fixtures plus exhaustive byte/domain/checksum tests. |

### src/settings_read.rs

| Reviewed | Function | Work / result | Evidence / limit |
|---|---|---|---|
| [x] | [`FeatureIo::send`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/settings_read.rs#L9) | Reviewed; no additional confirmed defect; interface/FFI declaration | Scripted A0 authorization, decoding, malformed/corrupt data and transport failure tests. |
| [x] | [`FeatureIo::get`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/settings_read.rs#L10) | Reviewed; no additional confirmed defect; interface/FFI declaration | Scripted A0 authorization, decoding, malformed/corrupt data and transport failure tests. |
| [x] | [`FeatureIo::pause`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/settings_read.rs#L11) | Reviewed; no additional confirmed defect | Scripted A0 authorization, decoding, malformed/corrupt data and transport failure tests. |
| [x] | [`HidDevice as FeatureIo::send`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/settings_read.rs#L16) | Reviewed; no additional confirmed defect | Scripted A0 authorization, decoding, malformed/corrupt data and transport failure tests. |
| [x] | [`HidDevice as FeatureIo::get`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/settings_read.rs#L19) | Reviewed; no additional confirmed defect | Scripted A0 authorization, decoding, malformed/corrupt data and transport failure tests. |
| [x] | [`get`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/settings_read.rs#L23) | Fixed/reviewed: A21, A22 | Scripted A0 authorization, decoding, malformed/corrupt data and transport failure tests. |
| [x] | [`sum`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/settings_read.rs#L82) | Reviewed; no additional confirmed defect | Scripted A0 authorization, decoding, malformed/corrupt data and transport failure tests. |
| [x] | [`read`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/settings_read.rs#L90) | Reviewed; no additional confirmed defect | Scripted A0 authorization, decoding, malformed/corrupt data and transport failure tests. |
| [x] | [`matches_setting`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/settings_read.rs#L103) | Fixed/reviewed: A21 | Scripted A0 authorization, decoding, malformed/corrupt data and transport failure tests. |
| [x] | [`decode_settings`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/settings_read.rs#L115) | Reviewed; no additional confirmed defect | Scripted A0 authorization, decoding, malformed/corrupt data and transport failure tests. |
| [x] | [`read_macro`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/settings_read.rs#L181) | Reviewed; no additional confirmed defect | Scripted A0 authorization, decoding, malformed/corrupt data and transport failure tests. |
| [x] | [`decode_macro`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/settings_read.rs#L185) | Reviewed; no additional confirmed defect | Scripted A0 authorization, decoding, malformed/corrupt data and transport failure tests. |

### src/tray.rs

| Reviewed | Function | Work / result | Evidence / limit |
|---|---|---|---|
| [x] | [`Runtime::active_model`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/tray.rs#L34) | Reviewed; no additional confirmed defect | Static lifetime/action review and shared-state tests; real Explorer/focus/close cycles remain manual. |
| [x] | [`with_model`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/tray.rs#L41) | Reviewed; no additional confirmed defect | Static lifetime/action review and shared-state tests; real Explorer/focus/close cycles remain manual. |
| [x] | [`install`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/tray.rs#L51) | Reviewed; no additional confirmed defect | Static lifetime/action review and shared-state tests; real Explorer/focus/close cycles remain manual. |
| [x] | [`show_window`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/tray.rs#L151) | Reviewed; no additional confirmed defect | Static lifetime/action review and shared-state tests; real Explorer/focus/close cycles remain manual. |
| [x] | [`close_window`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/tray.rs#L208) | Reviewed; no additional confirmed defect | Static lifetime/action review and shared-state tests; real Explorer/focus/close cycles remain manual. |
| [x] | [`minimize_window`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/tray.rs#L216) | Reviewed; no additional confirmed defect | Static lifetime/action review and shared-state tests; real Explorer/focus/close cycles remain manual. |
| [x] | [`detach_ui`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/tray.rs#L223) | Reviewed; no additional confirmed defect | Static lifetime/action review and shared-state tests; real Explorer/focus/close cycles remain manual. |
| [x] | [`unload_window`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/tray.rs#L243) | Reviewed; no additional confirmed defect | Static lifetime/action review and shared-state tests; real Explorer/focus/close cycles remain manual. |
| [x] | [`refresh`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/tray.rs#L258) | Reviewed; no additional confirmed defect | Static lifetime/action review and shared-state tests; real Explorer/focus/close cycles remain manual. |
| [x] | [`release_images`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/tray.rs#L308) | Reviewed; no additional confirmed defect | Static lifetime/action review and shared-state tests; real Explorer/focus/close cycles remain manual. |
| [x] | [`init_ui`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/tray.rs#L331) | Reviewed; no additional confirmed defect | Static lifetime/action review and shared-state tests; real Explorer/focus/close cycles remain manual. |
| [x] | [`show_popup`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/tray.rs#L338) | Fixed/reviewed: A02 | Static lifetime/action review and shared-state tests; real Explorer/focus/close cycles remain manual. |
| [x] | [`dismiss_popup_if`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/tray.rs#L396) | Reviewed; no additional confirmed defect | Static lifetime/action review and shared-state tests; real Explorer/focus/close cycles remain manual. |
| [x] | [`close_popup`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/tray.rs#L405) | Reviewed; no additional confirmed defect | Static lifetime/action review and shared-state tests; real Explorer/focus/close cycles remain manual. |
| [x] | [`refresh_popup`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/tray.rs#L412) | Fixed/reviewed: A02 | Static lifetime/action review and shared-state tests; real Explorer/focus/close cycles remain manual. |
| [x] | [`show_section`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/tray.rs#L421) | Reviewed; no additional confirmed defect | Static lifetime/action review and shared-state tests; real Explorer/focus/close cycles remain manual. |

### src/tray_popup.rs

| Reviewed | Function | Work / result | Evidence / limit |
|---|---|---|---|
| [x] | [`Snapshot::from_model`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/tray_popup.rs#L30) | Fixed/reviewed: A09, A15 | Headless rendering, snapshot tests and inspected native cold first-frame capture. |
| [x] | [`decode_png`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/tray_popup.rs#L106) | Fixed/reviewed: A02 | Headless rendering, snapshot tests and inspected native cold first-frame capture. |
| [x] | [`prepare_artwork`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/tray_popup.rs#L115) | Fixed/reviewed: A02 | Headless rendering, snapshot tests and inspected native cold first-frame capture. |
| [x] | [`TrayPopup::new`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/tray_popup.rs#L125) | Fixed/reviewed: A02 | Headless rendering, snapshot tests and inspected native cold first-frame capture. |
| [x] | [`TrayPopup::update_snapshot`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/tray_popup.rs#L155) | Fixed/reviewed: A02 | Headless rendering, snapshot tests and inspected native cold first-frame capture. |
| [x] | [`TrayPopup::shortcut`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/tray_popup.rs#L164) | Fixed/reviewed: A01 | Headless rendering, snapshot tests and inspected native cold first-frame capture. |
| [x] | [`label`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/tray_popup.rs#L203) | Reviewed; no additional confirmed defect | Headless rendering, snapshot tests and inspected native cold first-frame capture. |
| [x] | [`symbol_icon`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/tray_popup.rs#L206) | Reviewed; no additional confirmed defect | Headless rendering, snapshot tests and inspected native cold first-frame capture. |
| [x] | [`TrayPopup as Render::render`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/tray_popup.rs#L213) | Fixed/reviewed: A02 | Headless rendering, snapshot tests and inspected native cold first-frame capture. |

### src/ui/controls.rs

| Reviewed | Function | Work / result | Evidence / limit |
|---|---|---|---|
| [x] | [`text`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/controls.rs#L4) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`row`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/controls.rs#L7) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`panel`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/controls.rs#L10) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`icon`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/controls.rs#L22) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`heading`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/controls.rs#L28) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::field`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/controls.rs#L54) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::toggle`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/controls.rs#L64) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::dropdown`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/controls.rs#L102) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::profile_menu`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/controls.rs#L140) | Fixed/reviewed: A04, A14 | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::mouse_photo`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/controls.rs#L176) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::polling_rates`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/controls.rs#L203) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |

### src/ui/mod.rs

| Reviewed | Function | Work / result | Evidence / limit |
|---|---|---|---|
| [x] | [`Ui::open_section`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/mod.rs#L71) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |

### Macro editor (formerly src/ui/pages/advanced.rs)

| Reviewed | Function | Work / result | Evidence / limit |
|---|---|---|---|
| [x] | `editor` (`src/ui/pages/advanced.rs`, historical source) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | `Ui::button_controls` (`src/ui/pages/advanced.rs`, historical source) | Fixed/reviewed: A03, A04, A05 | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::sync_macro_fields`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/macro_editor.rs) | Fixed/reviewed: A03, A04 | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::edit_macro`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/macro_editor.rs) | Fixed/reviewed: A03, A05 | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::insert_macro_action`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/macro_editor.rs) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::macro_controls`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/pages/macros.rs) | Fixed/reviewed: A07, A19 | Headless UI/control regressions and source review; real input/window appearance remains manual. |

### src/ui/pages/device.rs

| Reviewed | Function | Work / result | Evidence / limit |
|---|---|---|---|
| [x] | [`Ui::device_page`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/pages/device.rs#L4) | Fixed/reviewed: A07 | Headless UI/control regressions and source review; real input/window appearance remains manual. |

### src/ui/pages/lighting.rs

| Reviewed | Function | Work / result | Evidence / limit |
|---|---|---|---|
| [x] | [`Ui::lighting_controls`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/pages/lighting.rs#L6) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |

### src/ui/pages/overview.rs

| Reviewed | Function | Work / result | Evidence / limit |
|---|---|---|---|
| [x] | [`Ui::mouse_preview`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/pages/overview.rs#L6) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::sensitivity_controls`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/pages/overview.rs#L60) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::response_controls`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/pages/overview.rs#L370) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::power_controls`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/pages/overview.rs#L453) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::battery_summary`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/pages/overview.rs#L517) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::device_rail`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/pages/overview.rs#L572) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::overview`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/pages/overview.rs#L593) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |

### src/ui/pages/profiles.rs

| Reviewed | Function | Work / result | Evidence / limit |
|---|---|---|---|
| [x] | [`Ui::profiles`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/pages/profiles.rs#L4) | Fixed/reviewed: A06, A07, A13 | Headless UI/control regressions and source review; real input/window appearance remains manual. |

### src/ui/pages/settings.rs

| Reviewed | Function | Work / result | Evidence / limit |
|---|---|---|---|
| [x] | [`Ui::appearance_settings`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/pages/settings.rs#L5) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::diagnostic_settings`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/pages/settings.rs#L43) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::settings`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/pages/settings.rs#L76) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |

### src/ui/pages/tray_icon.rs

| Reviewed | Function | Work / result | Evidence / limit |
|---|---|---|---|
| [x] | [`preference`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/pages/tray_icon.rs#L5) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::tray_icon_settings`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/pages/tray_icon.rs#L21) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |

### src/ui/shell.rs

| Reviewed | Function | Work / result | Evidence / limit |
|---|---|---|---|
| [x] | [`Ui::navigation`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/shell.rs#L7) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::nav_button`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/shell.rs#L101) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::window_chrome`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/shell.rs#L143) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::sync_badge`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/shell.rs#L202) | Fixed/reviewed: A09, A15 | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::page_header`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/shell.rs#L231) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::connection_strip`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/shell.rs#L323) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui as Render::render`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/shell.rs#L384) | Fixed/reviewed: A04, A09 | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`resize_grips`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/shell.rs#L510) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |

### src/ui/state.rs

| Reviewed | Function | Work / result | Evidence / limit |
|---|---|---|---|
| [x] | [`Ui::with_model`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/state.rs#L8) | Fixed/reviewed: A03, A05, A19 | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::values`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/state.rs#L240) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::read_field`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/state.rs#L254) | Fixed/reviewed: A05 | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::sync_fields`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/state.rs#L279) | Fixed/reviewed: A04 | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::sync_button_fields`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/state.rs#L296) | Fixed/reviewed: A04 | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::set_editor_error`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/state.rs#L304) | Fixed/reviewed: A05 | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::refresh_validity`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/state.rs#L325) | Fixed/reviewed: A05 | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::discrete`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/state.rs#L332) | Fixed/reviewed: A05 | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::step_selected_dpi`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/state.rs#L338) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::mark_test`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/state.rs#L353) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::battery_color`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/state.rs#L365) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`Ui::sync_sliders`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/state.rs#L385) | Fixed/reviewed: A03 | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`parse_field`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/state.rs#L426) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`stepped_dpi`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/state.rs#L476) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |

### src/ui/theme.rs

| Reviewed | Function | Work / result | Evidence / limit |
|---|---|---|---|
| [x] | [`glass_fill`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/theme.rs#L23) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`silver_fill`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/theme.rs#L30) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`glass_shadows`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/theme.rs#L37) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`init`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/theme.rs#L45) | Fixed/reviewed: A18 | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`asset`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/theme.rs#L109) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |
| [x] | [`rasterize`](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/src/ui/theme.rs#L140) | Reviewed; no additional confirmed defect | Headless UI/control regressions and source review; real input/window appearance remains manual. |

## Tooling reviewed

| Reviewed | Tool / functions | Result |
|---|---|---|
| [x] | `scripts/test-backend.ps1` | Hardware-free runner, failure handling, exact command/counts and fixture hash recorded. |
| [x] | `tests/reference/generate.mjs`: resolver, upstream import, `add`, `dpi`, `lighting` | Pinned clean upstream verification; executes source builders, not a copy of our encoder; no HID import. |
| [x] | Existing backend/UI test helpers | Controller worker and real persistence disabled or isolated under tests. |

## Verification and evidence

- [x] Full suite: **101 passed**, 0 failed, no ignored tests (`cargo test --offline --features ui-tests --bin openshark`).
- [x] Backend-only suite: **75 passed**, 0 failed, no ignored tests; three non-backend tests filtered out.
- [x] The 1,641 settings and 78 macro reference cases remain unchanged; no packet numbers were adjusted to make tests pass.
- [x] Formatting and optimized Windows release compilation.
- [x] Inspected native first-frame popup capture (`artifacts/function-audit-2026-12-05/tray-first-frame.png`, local evidence), with background and chosen mouse image already decoded.
- [x] Updated feature contracts, protocol safety notes, testing docs and Graphify graph.

Current authorization evidence lives in `artifacts/read-authorization-1.8.5/`; see [the latest read report](hardware-investigation.md#wireless-authorization-and-wired-comparison). Earlier read/ACK recovery evidence lives in `artifacts/read-recovery-1.8.4/`; see [the read/ACK investigation](hardware-investigation.md#read-and-ack-recovery). Prior ACK-recovery evidence lives in `artifacts/ack-recovery-1.8.3/`; the earlier function-review and native-capture evidence remains in `artifacts/function-audit-2026-12-05/`. See [the ACK recovery report](hardware-investigation.md#ack-session-recovery). The native capture uses fixture telemetry and an explicitly disabled HID worker, not the real connected mouse. A short hidden-window resize wait establishes client dimensions; it does not warm image assets. Background/artwork readiness is independently asserted before the first headless frame.

## Manual acceptance — deliberately not ticked

| Passed | Function / area | Remaining check |
|---|---|---|
| [ ] | `show_popup`, `TrayPopup::new/render`, `remove_popup_frame` | First actual tray click after a fresh process: no transparent flash, no square border; verify both mouse colors. |
| [ ] | `activate`, `show_window`, `unload_window`, native window helpers | Maximized state, foreground focus, move/resize, multi-monitor DPI, tray close/open cycles and Explorer restart. |
| [ ] | `run`, `send_once`, authorized reads | Native Windows HID transfers and actual firmware ACK/readback, without destructive probes. |
| [ ] | DPI, polling, debounce, tracking, lighting, power, buttons, macros | Physical behavior for each supported feature, separately from software packet conformance. |
| [ ] | Readback/reference ambiguities | Wired DPI low-checksum truncation upstream, quantized high DPI labels, profile response offsets and final macro checksum-byte discrepancy. No guessed protocol changes were made. |
| [ ] | `tray_icon`, popup lifetime and logging/startup | Real taskbar contrast/scaling, RAM after closing views, native notifications/startup and log rotation under real use. |

No automated routine in this audit sends Feature report 0x10, unknown reports, firmware-flashing or bootloader commands. Existing manual acceptance entries remain user-owned.

## Lunar Glass UI change coverage — 1.9.0

The inventory above remains the historical 1.8.5 audit, not a new whole-repository audit. Existing HID/protocol behavior is retained.

| Work | Functions | Evidence |
|---|---|---|
| [x] | Theme/material/asset helpers and shared shell | Native captures of all eight pages and default/compact Overview |
| [x] | `button_controls`, `load_profile`, profile/DPI composition | Interaction regressions, callout selection and default-window bounds tests |
| [x] | `Recording::new/push/stroke/finished_actions`, `hid_key` | Balanced records, valid delays, capacity/release reservation and unsupported-key tests |
| [x] | `Ui::toggle_recording/record_stroke`, macro/navigation handlers | Focused key events remain draft until Stop; leaving the page discards it |
| [ ] | Physical acceptance and Windows scaling | User-owned manual checklist; no hardware writes during redesign |

## ACK responsiveness change coverage - 1.9.2

The historical inventory above is not a fresh whole-repository audit. This change reviews `send`, `send_once`, `send_once_with_deadline`, `verify_after_timeout` and `matches_setting`, retaining existing command allowlists, validation, cancellation, one-replay bounds and unconfirmed-write handling. 111 software tests pass; two-report verification is scripted with exact authorization requests and logical read lengths. No physical mouse writes were performed. Root ACK-loss investigation remains pending in the implementation-plan backlog.

## Macro Studio redesign — 1.9.2

| Check | Functions / work | Evidence |
| --- | --- | --- |
| [x] | `commit_macros`, `edit_macro`, `edit_selected_macro_action` | Encoder validation, duplicate IDs, invalid delay rejection and preservation of valid data; typed edits keep 350 ms pause. |
| [x] | `new_macro`, `delete_local_macro`, `macro_history` | Unique IDs, UTF-8 duplicate names, local removal, undo/redo and external-change boundaries. |
| [x] | `select_macro`, `select_macro_row`, `insert_macro_action`, `mutate_macro_action` | Selection without writes, insertion, ordering, duplication and action validation. |
| [x] | `bind_macro` | Only the requested physical button changes; repeated binding is a no-op. |
| [x] | `macro_controls`, library filtering, Advanced pane | Default/minimum viewport footer/read visibility, independent scrolling, case-insensitive search. |
| [x] | Recording commit integration | Existing focused recording/cancellation regressions pass with history integration. |
| [ ] | Physical recording playback, repeat modes and button binding | User hardware acceptance; not exercised by this UI update. |

Current software suite: 121 passing tests. Protocol encoding and HID transport were not modified. Native visual evidence: Macro Studio (`artifacts/macros-studio-1.9.2`, local evidence).
