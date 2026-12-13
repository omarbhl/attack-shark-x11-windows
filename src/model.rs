//! Background state; contains no window, view, inputs, pickers or image entities.
use crate::{
    device::{Controller, Status},
    platform,
    profiles::Store,
    protocol::Config,
};
use gpui_kit::{App, SystemNotification};
use std::time::{Duration, Instant};
#[derive(Clone)]
pub struct Model {
    pub store: Store,
    pub device: Controller,
    pub status: Status,
    pub message: String,
    pub autorun: bool,
    pub confirmed: Option<Config>,
    pub dirty_at: Option<Instant>,
    pub edit_delay: Duration,
    pub in_flight: Option<u64>,
    pub write_ready_at: Instant,
    pub lighting_before_off: Option<(usize, u8)>,
    pub valid: bool,
    pub sequence: u64,
    pub handled_result: u64,
    pub handled_stage: u64,
    pub save_enabled: bool,
    save_failed: bool,
    pub alert: u8,
    pub logged_message: String,
    pub queued_config: Config,
    pub read_revision: u64,
    pub macro_revision: u64,
    pub needs_field_sync: bool,
    pub macro_index: usize,
    pub rebind_macro: Option<(usize, u8)>,
    recovery: Recovery,
    pub updates: crate::updates::Updates,
}
#[derive(Clone, Default)]
struct Recovery {
    attempts: usize,
    due: Option<Instant>,
    // Preserve only edits newer than the failed batch. Never replay the batch.
    baseline: Option<Config>,
}
const BACKOFF_MS: [u64; 3] = [450, 1500, 4000];
// Only carry edits made against the same bank. Untouched fields always come
// from the mouse, even when they share a report with a pending change.
fn merge_pending(current: &mut Config, before: &Config, draft: &Config) {
    macro_rules! merge {
        ($($field:ident),*) => { $(if before.$field != draft.$field {
            current.$field=draft.$field;
        })* };
    }
    merge!(
        stage,
        active_stages,
        indicator,
        profile_count,
        polling,
        mode,
        rgb,
        brightness,
        speed,
        angle_snap,
        ripple,
        debounce,
        sleep,
        deep_sleep
    );
    fn merge_array<T: Copy + PartialEq, const N: usize>(
        out: &mut [T; N],
        old: &[T; N],
        new: &[T; N],
    ) {
        for i in 0..N {
            if old[i] != new[i] {
                out[i] = new[i];
            }
        }
    }
    merge_array(&mut current.dpi, &before.dpi, &draft.dpi);
    merge_array(
        &mut current.stage_colors,
        &before.stage_colors,
        &draft.stage_colors,
    );
    merge_array(&mut current.buttons, &before.buttons, &draft.buttons);
}
impl Model {
    pub fn new() -> Self {
        let loaded = if cfg!(test) {
            Ok(Store::default())
        } else {
            Store::load()
        };
        let (mut store, message, save_enabled) = match loaded {
            Ok(store) => (
                store,
                "Local settings loaded · not yet applied".into(),
                true,
            ),
            Err(error) => (
                Store::default(),
                format!("{error}. Settings file preserved; saving disabled for this session."),
                false,
            ),
        };
        store.auto_apply = true;
        let queued_config = store.config.clone();
        crate::diagnostics::event(
            "SETTINGS",
            format!(
                "loaded config={:?} close_to_tray={} saving_enabled={save_enabled}",
                store.config, store.close_to_tray
            ),
        );
        Self {
            store,
            device: Controller::new(),
            status: Status::default(),
            message,
            autorun: platform::autorun_enabled(),
            confirmed: None,
            dirty_at: None,
            edit_delay: Duration::from_millis(350),
            in_flight: None,
            write_ready_at: Instant::now(),
            lighting_before_off: None,
            valid: true,
            sequence: 0,
            handled_result: 0,
            handled_stage: 0,
            save_enabled: save_enabled && !cfg!(test),
            save_failed: false,
            alert: 100,
            logged_message: String::new(),
            queued_config,
            read_revision: 0,
            macro_revision: 0,
            needs_field_sync: false,
            macro_index: 0,
            rebind_macro: None,
            recovery: Recovery::default(),
            updates: Default::default(),
        }
    }
    pub fn persist(&mut self) {
        if self.save_enabled {
            let saved = self.store.save();
            self.save_failed = saved.is_err();
            if let Err(e) = saved {
                self.message = format!("Could not save settings: {e}");
            }
        } else {
            self.message =
                "Settings remain in memory; the unreadable settings file was preserved".into();
        }
    }
    pub fn edited(&mut self) {
        crate::diagnostics::event(
            "EDIT",
            format!(
                "local config={:?} auto_apply={}",
                self.store.config, self.store.auto_apply
            ),
        );
        self.store.selected_profile = "Custom".into();
        self.dirty_at = Some(Instant::now());
        self.edit_delay = Duration::from_millis(350);
        self.message = "Saved · syncing automatically".into();
        self.persist();
    }
    pub fn apply(&mut self) {
        if self.device.is_reading() {
            self.message = "Wait for the mouse read to finish before applying changes".into();
            return;
        }
        if self.in_flight.is_some() || Instant::now() < self.write_ready_at {
            self.dirty_at.get_or_insert_with(Instant::now);
            return;
        }
        if !self.valid {
            self.message = "Correct invalid input before applying".into();
            return;
        }
        if let Err(error) = self.store.config.validate() {
            self.dirty_at = None;
            self.message = format!("Invalid settings: {error}");
            return;
        }
        if self.status.connected.is_none() {
            self.message = "Saved locally · connect the mouse to sync your next edit".into();
            return;
        }
        if self.write_unconfirmed() {
            self.dirty_at = None;
            self.message = "Last write is unconfirmed · reconnect or read settings from Device before retrying".into();
            return;
        }
        let target = self.store.config.upload_target(&self.queued_config);
        let mut baseline = self.queued_config.clone();
        if let Some((slot, id)) = self.rebind_macro.take() {
            // Explicitly assigning the same button is also the user's way to
            // upload a local definition after reconnecting or recovering.
            if self.store.config.macros.iter().any(|m| {
                m.id == id
                    && m.complete()
                    && target
                        .buttons
                        .get(slot)
                        .is_some_and(|b| *b == m.binding(slot) || *b == [19, 255, id])
            }) {
                baseline.buttons[slot] = [0; 3];
            }
        }
        let reports = target.changes(&baseline);
        if reports.is_empty() {
            self.dirty_at = None;
            if self
                .store
                .config
                .buttons
                .iter()
                .any(|b| matches!(b, [19, 255, _]))
            {
                self.message = "Saved locally · Windows playback uses your action delays".into();
            } else if target != self.store.config {
                self.message =
                    "Macro saved locally · assign a complete sequence to a button to sync".into();
            }
            return;
        }
        self.sequence += 1;
        self.in_flight = Some(self.sequence);
        self.device.apply_changes(self.sequence, target, reports);
        self.dirty_at = None;
        self.message = "Applying settings · awaiting mouse confirmation…".into();
    }
    pub fn select_stage(&mut self, stage: usize) {
        if stage >= 8
            || self.store.config.active_stages & (1 << stage) == 0
            || self.store.config.stage == stage
        {
            return;
        }
        self.store.config.stage = stage;
        self.edited();
        self.edit_delay = Duration::from_millis(180);
    }
    pub fn request_read(&mut self) {
        self.recovery = Recovery::default();
        self.dirty_at = None;
        self.device.read_settings();
        self.message = "Reading mouse settings…".into();
    }
    pub fn recovering(&self) -> bool {
        self.write_unconfirmed()
            && (self.recovery.attempts < BACKOFF_MS.len() || self.device.is_reading())
    }
    pub fn retry_sync(&mut self) {
        if self.device.is_reading() {
            return;
        }
        self.recovery.attempts = 0;
        self.recovery.due = Some(Instant::now());
        self.recover_sync(Instant::now());
    }
    fn recover_sync(&mut self, now: Instant) {
        if self.status.connected.is_none() || !self.write_unconfirmed() {
            self.recovery = Recovery::default();
            return;
        }
        if self.status.reading || self.device.is_reading() || self.in_flight.is_some() {
            return;
        }
        let i = self.recovery.attempts;
        let Some(delay) = BACKOFF_MS.get(i) else {
            // A receiver can stay connected while the mouse sleeps. Wait for
            // fresh telemetry rather than continuously probing a sleeping X11.
            let after = *self
                .recovery
                .due
                .get_or_insert(now + Duration::from_secs(30));
            if self.status.battery_seen.is_some_and(|t| t >= after) {
                self.recovery.attempts = 0;
                self.recovery.due = Some(now);
            }
            return;
        };
        let due = self
            .recovery
            .due
            .get_or_insert(now + Duration::from_millis(*delay));
        if now >= *due && self.device.recover_settings(i == 1) {
            self.recovery.attempts += 1;
            self.recovery.due = None;
            self.message = "Recovering · reading the active mouse profile…".into();
            crate::diagnostics::event("SYNC_RECOVERY", format!("read={} reopen={}", i + 1, i == 1));
        }
    }
    pub fn request_macro(&mut self, id: u8) {
        if self.in_flight.is_some() || self.dirty_at.is_some() || self.device.is_reading() {
            self.message = "Finish the current mouse operation before reading a macro".into();
            return;
        }
        if self.status.connected.is_none() {
            self.message = "Connect the mouse before reading a macro".into();
            return;
        }
        self.device.read_macro(id);
        self.message = format!("Reading macro {id}…");
    }
    pub fn request_profile(&mut self, profile: u8) {
        if self.write_unconfirmed() {
            self.message="Read current settings or reconnect before switching profiles after an unconfirmed write".into();
            return;
        }
        if self.in_flight.is_some() || self.device.is_reading() {
            self.message = "Wait for the current mouse operation before switching profiles".into();
            return;
        }
        if !(1..=self.store.config.profile_count).contains(&profile)
            || profile > 5
            || self.status.connected.is_none()
        {
            self.message = "Connect the mouse and select a valid device profile".into();
            return;
        }
        self.dirty_at = None;
        self.confirmed = None;
        self.device
            .select_profile(profile, self.store.config.profile_count);
        self.message = "Switching device profile and reading settings…".into();
    }
    pub fn initialize_profile(&mut self) -> bool {
        if self.in_flight.is_some()
            || self.device.is_reading()
            || self.status.connected.is_none()
            || self.write_unconfirmed()
        {
            self.message="Finish the current operation, or reconnect/read an unconfirmed mouse, before initializing".into();
            return false;
        }
        let config = Config {
            profile: self.store.config.profile,
            tracking_flags: self.store.config.tracking_flags,
            profile_count: self.store.config.profile_count,
            macros: self.store.config.macros.clone(),
            ..Config::default()
        };
        if let Err(error) = config.validate() {
            self.message = error.to_string();
            return false;
        }
        self.store.config = config;
        self.store.selected_profile = "Custom".into();
        self.lighting_before_off = None;
        self.valid = true;
        self.dirty_at = None;
        self.persist();
        self.sequence += 1;
        self.in_flight = Some(self.sequence);
        let mut reports = vec![self.store.config.profile_report()];
        reports.extend(self.store.config.reports());
        self.device
            .apply_changes(self.sequence, self.store.config.clone(), reports);
        self.message = "Initializing the current device profile…".into();
        true
    }
    pub fn next_stage(&mut self) {
        let stage = (1..=8)
            .map(|offset| (self.store.config.stage + offset) % 8)
            .find(|stage| self.store.config.active_stages & (1 << stage) != 0)
            .unwrap_or(0);
        self.select_stage(stage);
    }
    pub fn set_polling_rate(&mut self, rate: u16) {
        if ![125, 250, 500, 1000].contains(&rate) || self.store.config.polling == rate {
            return;
        }
        self.store.config.polling = rate;
        self.edited();
        self.edit_delay = Duration::from_millis(180);
    }
    pub fn next_polling_rate(&mut self) {
        const RATES: [u16; 4] = [125, 250, 500, 1000];
        let index = RATES
            .iter()
            .position(|rate| *rate == self.store.config.polling)
            .unwrap_or(3);
        self.set_polling_rate(RATES[(index + 1) % RATES.len()]);
    }
    pub fn lighting_enabled(&self) -> bool {
        self.store.config.mode != 0 || self.store.config.indicator != 3
    }
    pub fn write_unconfirmed(&self) -> bool {
        self.status.write_blocked || self.status.result.as_ref().is_some_and(|(_, _, ok)| !*ok)
    }
    pub fn set_lighting_enabled(&mut self, enabled: bool) {
        if enabled {
            let (mode, indicator) = self.lighting_before_off.take().unwrap_or((1, 2));
            self.store.config.mode = mode;
            self.store.config.indicator = indicator;
        } else {
            if self.lighting_enabled() {
                self.lighting_before_off =
                    Some((self.store.config.mode, self.store.config.indicator));
            }
            self.store.config.mode = 0;
            self.store.config.indicator = 3;
        }
    }
    pub fn toggle_lighting(&mut self) {
        self.set_lighting_enabled(!self.lighting_enabled());
        self.edited();
        self.edit_delay = Duration::from_millis(180);
    }
    pub fn toggle_autorun(&mut self) {
        match platform::set_autorun(!self.autorun) {
            Ok(()) => self.autorun = !self.autorun,
            Err(e) => self.message = format!("Startup setting failed: {e}"),
        }
    }
    pub fn poll(&mut self, cx: &mut App) {
        if self.updates.poll(
            self.store.check_updates,
            self.store.skipped_version.as_deref(),
        ) {
            cx.show_system_notification(SystemNotification {
                tag: "update".into(),
                title: "AttackShark X11 update available".into(),
                body: "Open Settings to review and install the new version.".into(),
                actions: vec![],
            });
        }
        self.update_status(self.device.status(), |p| {
            cx.show_system_notification(SystemNotification {
                tag: "battery".into(),
                title: format!("Mouse battery at {p}%").into(),
                body: "Connect your Attack Shark X11 to power.".into(),
                actions: vec![],
            });
        });
        cx.defer(|cx| crate::tray::refresh(cx));
    }
    fn update_busy(&self) -> bool {
        !self.valid
            || self.in_flight.is_some()
            || self.dirty_at.is_some()
            || self.device.update_busy()
            || self.status.reading
            || (self.write_unconfirmed() && self.recovering())
    }
    pub fn try_install(&mut self, cx: &mut App) {
        if self.update_busy() || !crate::updates::idle() {
            return;
        }
        let result = (|| -> anyhow::Result<()> {
            anyhow::ensure!(
                self.save_enabled && !self.save_failed,
                "Save your changes before updating. Your settings file was left intact."
            );
            Store::backup_before_update()?;
            self.updates.install()
        })();
        match result {
            Ok(()) => cx.defer(|cx| cx.dispatch_action(&crate::tray::Quit)),
            Err(e) => self.updates.fail(e.to_string()),
        }
    }
    fn update_status(&mut self, next: Status, mut notify_battery: impl FnMut(u8)) {
        if self.status.message != next.message && !next.message.is_empty() {
            self.message = next.message.clone();
        }
        let connection_changed = self.status.connection_revision != next.connection_revision
            || self.status.connected.as_ref().map(|d| &d.path)
                != next.connected.as_ref().map(|d| &d.path);
        if connection_changed {
            self.recovery = Recovery::default();
            self.rebind_macro = None;
            self.handled_result = self.sequence;
            self.in_flight = None;
            self.confirmed = None;
            self.queued_config = self.store.config.clone();
            self.dirty_at = None;
            self.message = next.message.clone();
        }
        if let Some((id, c, ok)) = &next.result {
            if *id != self.handled_result {
                self.handled_result = *id;
                if self.in_flight == Some(*id) {
                    self.in_flight = None;
                    self.write_ready_at = Instant::now() + Duration::from_millis(180);
                }
                if *ok {
                    self.confirmed = Some(c.clone());
                    self.queued_config = c.clone();
                } else {
                    if next.write_blocked && !connection_changed {
                        self.recovery.baseline = Some(c.clone());
                    }
                    self.dirty_at = None;
                    self.confirmed = None;
                }
                if *id == self.sequence {
                    self.message = if *ok && self.dirty_at.is_some() {
                        "Saved · latest changes queued after confirmation".into()
                    } else {
                        next.message.clone()
                    };
                }
            }
        }
        if next.profile_revision != self.status.profile_revision
            && next.read_revision == self.read_revision
            && !next.reading
        {
            if let Some(profile) = next.hardware_profile {
                self.device.read_settings();
                self.message = format!("Device switched to profile {profile}; reading settings…");
            }
        }
        if next.stage_revision != self.handled_stage {
            self.handled_stage = next.stage_revision;
            if let Some(stage) = next.hardware_stage {
                // A stage echo from an older write must not replace a newer local choice.
                if self.in_flight.is_none() && self.dirty_at.is_none() && !next.write_blocked {
                    self.store.config.stage = stage;
                }
                if let Some(c) = self.confirmed.as_mut() {
                    c.stage = stage;
                }
                self.queued_config.stage = stage;
                self.persist();
            }
        }
        if next.battery_state == Some(2)
            || next.battery_state == Some(3)
            || next.battery.is_some_and(|p| p > 20)
        {
            self.alert = 100;
        } else if let Some(p) = next.battery {
            let level = if p <= 5 {
                5
            } else if p <= 20 {
                20
            } else {
                100
            };
            if level < self.alert {
                self.alert = level;
                notify_battery(p);
            }
        }
        if next.macro_revision != self.macro_revision {
            self.macro_revision = next.macro_revision;
            if let Some(m) = next.read_macro.clone() {
                if self.dirty_at.is_some() || self.in_flight.is_some() || !self.valid {
                    self.message = "Macro read discarded because editing resumed".into();
                } else {
                    if !self.store.config.macros.contains(&m) {
                        self.store.selected_profile = "Custom".into();
                    }
                    let library = &mut self.store.config.macros;
                    self.macro_index =
                        if let Some(index) = library.iter().position(|old| old.id == m.id) {
                            library[index] = m.clone();
                            index
                        } else {
                            library.push(m.clone());
                            library.len() - 1
                        };
                    self.queued_config.macros.retain(|old| old.id != m.id);
                    self.queued_config.macros.push(m);
                    self.persist();
                    self.needs_field_sync = true;
                    self.message = "Macro read from mouse".into();
                }
            }
        }
        if next.read_revision != self.read_revision {
            self.read_revision = next.read_revision;
            self.in_flight = None;
            let pending = self.dirty_at.take();
            if next.read_config.is_none() && next.write_blocked {
                self.dirty_at = pending;
            }
            if let Some(mut config) = next.read_config.clone() {
                // Reading the settings reports does not read the macro bank.
                // The worker may carry an older copy from the last upload.
                config.macros = self.store.config.macros.clone();
                if config.profile == self.store.config.profile {
                    for (button, saved) in config.buttons.iter_mut().zip(self.store.config.buttons)
                    {
                        if *button == [19, 0, 0] && matches!(saved, [19, 255, _]) {
                            *button = saved;
                        }
                    }
                }
                let before_read = std::mem::replace(&mut self.queued_config, config.clone());
                if self.recovery.attempts > 0 && !next.write_blocked {
                    self.confirmed = Some(config.clone());
                    let base = self.recovery.baseline.as_ref().unwrap_or(&before_read);
                    if (self.recovery.baseline.is_some() || pending.is_some())
                        && self.valid
                        && config.profile == base.profile
                        && config.profile == self.store.config.profile
                    {
                        let mut draft = config.clone();
                        merge_pending(&mut draft, base, &self.store.config);
                        // Only queue newer absolute controls. A mapping, profile
                        // or partial macro requires another explicit user action.
                        draft.buttons = config.buttons;
                        draft.profile_count = config.profile_count;
                        if draft != config
                            && draft.validate().is_ok()
                            && draft
                                .changes(&config)
                                .iter()
                                .all(|r| matches!(r[0], 4 | 5 | 6))
                        {
                            config = draft;
                            self.dirty_at = Some(Instant::now());
                        }
                    }
                    self.rebind_macro = None;
                    self.message = "Sync recovered · current mouse settings reloaded".into();
                } else if pending.is_some()
                    && !self.write_unconfirmed()
                    && self.valid
                    && config.profile == self.store.config.profile
                    && config.profile == before_read.profile
                {
                    merge_pending(&mut config, &before_read, &self.store.config);
                    self.dirty_at = pending;
                }
                self.store.config = config;
                self.store.selected_profile = "Custom".into();
                self.lighting_before_off = None;
                self.valid = true;
                self.in_flight = None;
                self.persist();
                self.needs_field_sync = true;
            }
        }
        self.status = next;
        self.recover_sync(Instant::now());
        let active = self.status.connected.is_some()
            && !self.status.reading
            && !self.write_unconfirmed()
            && self.in_flight.is_none()
            && self.dirty_at.is_none()
            && self.valid
            && self
                .status
                .hardware_profile
                .is_none_or(|p| p == self.store.config.profile);
        self.device
            .configure_playback(active.then_some(&self.store.config));
        if self
            .dirty_at
            .is_some_and(|at| at.elapsed() >= self.edit_delay)
        {
            if self.valid && self.status.connected.is_some() && !self.write_unconfirmed() {
                self.apply();
            }
        }
        if self.message != self.logged_message {
            crate::diagnostics::event("UI", &self.message);
            self.logged_message = self.message.clone();
        }
    }
    pub fn battery_label(&self) -> String {
        if self.status.connected.is_none() {
            return "Disconnected · no battery data".into();
        }
        let value = self
            .status
            .battery
            .map(|v| format!("{v}%"))
            .unwrap_or_else(|| "—".into());
        let state = match self.status.battery_state {
            Some(1) => "Discharging",
            Some(3) => "Charging",
            Some(2) => "Fully charged",
            _ if self.status.connected.as_ref().is_some_and(|d| d.wired) => {
                "USB · charge state unknown"
            }
            _ => "Connected · waiting for battery report",
        };
        let age = self.status.battery_seen.map(|at| at.elapsed().as_secs());
        if let Some(age) = age.filter(|age| *age >= 60) {
            format!("{value}  {state} · last update {}m ago", age / 60)
        } else if self.status.battery_state == Some(1)
            && self.status.battery == Some(100)
            && self
                .status
                .battery_unchanged_since
                .is_some_and(|at| at.elapsed().as_secs() >= 3600)
        {
            "100%  Discharging · mouse still reports 100% after 1h".into()
        } else {
            format!("{value}  {state}")
        }
    }
}

#[cfg(test)]
#[path = "model_backend_tests.rs"]
mod backend_tests;

#[cfg(test)]
mod tests {
    use super::Model;

    #[test]
    fn blocked_write_clears_scheduled_edit_without_sending() {
        let mut model = Model::new();
        model.status.connected = Some(crate::device::DeviceEntry {
            path: "test-only-no-hid".into(),
            name: "Test mouse".into(),
            wired: false,
            pid: 0xfa60,
            caps: crate::platform::HidCapabilities {
                page: 11,
                usage: 0,
                input: 0,
                output: 0,
                feature: 134,
            },
        });
        model.status.result = Some((1, model.store.config.clone(), false));
        model.next_stage();
        assert!(model.dirty_at.is_some());
        model.apply();
        assert!(model.dirty_at.is_none());
        assert!(model.in_flight.is_none());
        assert!(model.confirmed.is_none());
        assert_eq!(model.sequence, 0);
        assert!(model.message.contains("unconfirmed"));
    }
    #[test]
    fn popup_dpi_cycle_skips_disabled_stages_and_wraps() {
        let mut model = Model::new();
        model.store.config.active_stages = 0b1010_0001;
        model.store.config.stage = 7;
        model.next_stage();
        assert_eq!(model.store.config.stage, 0);
        model.next_stage();
        assert_eq!(model.store.config.stage, 5);
        model.next_stage();
        assert_eq!(model.store.config.stage, 7);
        assert!(model.dirty_at.is_some());
        assert_eq!(model.sequence, 0); // Actions schedule the existing worker, never send directly.
    }

    #[test]
    fn popup_polling_cycle_returns_to_start() {
        let mut model = Model::new();
        model.store.config.polling = 1000;
        for expected in [125, 250, 500, 1000] {
            model.next_polling_rate();
            assert_eq!(model.store.config.polling, expected);
        }
    }

    #[test]
    fn light_toggle_restores_effect_and_indicator_without_changing_other_settings() {
        let mut model = Model::new();
        model.store.config.mode = 6;
        model.store.config.indicator = 1;
        let before = model.store.config.clone();
        model.toggle_lighting();
        assert!(!model.lighting_enabled());
        assert_eq!(
            (model.store.config.mode, model.store.config.indicator),
            (0, 3)
        );
        model.toggle_lighting();
        assert_eq!(model.store.config, before);
    }

    #[test]
    fn light_toggle_counts_dpi_only_lighting_and_has_restart_fallback() {
        let mut model = Model::new();
        model.store.config.mode = 0;
        model.store.config.indicator = 1;
        assert!(model.lighting_enabled());
        model.toggle_lighting();
        model.toggle_lighting();
        assert_eq!(
            (model.store.config.mode, model.store.config.indicator),
            (0, 1)
        );
        model.store.config.indicator = 3;
        model.lighting_before_off = None;
        model.toggle_lighting();
        assert_eq!(
            (model.store.config.mode, model.store.config.indicator),
            (1, 2)
        );
    }
}
