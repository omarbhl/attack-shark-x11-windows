//! Exercise synchronization directly, without GPUI windows or a real HID worker.
use super::*;
fn connected() -> Model {
    let mut m = Model::new();
    m.status.connected = Some(crate::device::DeviceEntry {
        path: "simulation-no-hid".into(),
        name: "Simulated X11".into(),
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
    m
}
fn expire(m: &mut Model) {
    m.dirty_at = Some(Instant::now() - Duration::from_secs(1));
    m.write_ready_at = Instant::now() - Duration::from_secs(1);
}
#[test]
fn recovery_is_bounded_then_wake_or_one_click_can_resume() {
    let mut m = connected();
    let mut failed = m.status.clone();
    failed.write_blocked = true;
    m.update_status(failed.clone(), |_| {});
    assert!(m.recovering());
    assert!(!m.device.is_reading());
    for reopen in [false, true, false] {
        m.recover_sync(Instant::now() + Duration::from_secs(10));
        assert!(m.update_busy());
        assert_eq!(m.device.take_recovery_read(), Some(reopen));
        failed.read_revision += 1;
        m.update_status(failed.clone(), |_| {});
        assert!(m.device.take_test_job().is_none());
    }
    assert!(!m.recovering());
    m.recover_sync(Instant::now() + Duration::from_secs(60));
    assert!(!m.device.is_reading());
    m.retry_sync();
    assert_eq!(m.device.take_recovery_read(), Some(false));
    m.recovery.attempts = 3;
    m.recovery.due = Some(Instant::now());
    failed.battery_seen = Some(Instant::now());
    m.update_status(failed.clone(), |_| {});
    m.update_status(failed, |_| {});
    assert_eq!(m.device.take_recovery_read(), Some(false));
}
#[test]
fn recovery_reconciles_only_newer_safe_edits_on_same_profile() {
    for switch in [false, true] {
        let mut m = connected();
        let original = m.store.config.clone();
        m.set_polling_rate(500);
        m.apply();
        assert!(m.update_busy());
        let (id, sent, _) = m.device.take_test_job().unwrap();
        m.set_polling_rate(125);
        let mut state = m.status.clone();
        state.write_blocked = true;
        state.result = Some((id, sent, false));
        m.update_status(state.clone(), |_| {});
        m.recover_sync(Instant::now() + Duration::from_secs(1));
        assert_eq!(m.device.take_recovery_read(), Some(false));
        let mut actual = original.clone();
        actual.debounce = 14;
        if switch {
            actual.profile_count = 2;
            actual.profile = 2;
        }
        state.result = None;
        state.write_blocked = false;
        state.read_revision = 1;
        state.read_config = Some(actual.clone());
        m.update_status(state, |_| {});
        assert!(!m.write_unconfirmed());
        assert_eq!(m.store.config.debounce, 14);
        assert_eq!(m.confirmed, Some(actual.clone()));
        if switch {
            assert_eq!(m.store.config, actual);
            assert!(m.dirty_at.is_none());
        } else {
            assert_eq!(m.store.config.polling, 125);
            expire(&mut m);
            m.apply();
            let (_, _, reports) = m.device.take_test_job().unwrap();
            assert_eq!(reports.len(), 1);
            assert_eq!(reports[0][0], 6);
        }
    }
}
#[test]
fn recovery_does_not_replay_failed_batch_or_carry_it_to_another_mouse() {
    let mut m = connected();
    let original = m.store.config.clone();
    m.set_polling_rate(500);
    m.apply();
    let (id, sent, _) = m.device.take_test_job().unwrap();
    let mut status = m.status.clone();
    status.result = Some((id, sent, false));
    status.write_blocked = true;
    m.update_status(status.clone(), |_| {});
    m.recover_sync(Instant::now() + Duration::from_secs(2));
    assert_eq!(m.device.take_recovery_read(), Some(false));
    status.read_revision += 1;
    status.read_config = Some(original.clone());
    status.write_blocked = false;
    status.result = None;
    m.update_status(status.clone(), |_| {});
    assert_eq!(m.store.config, original);
    assert!(m.dirty_at.is_none() && m.device.take_test_job().is_none());
    status.write_blocked = true;
    m.update_status(status.clone(), |_| {});
    status.connected = None;
    status.write_blocked = false;
    m.update_status(status, |_| {});
    assert!(m.recovery.due.is_none() && !m.device.is_reading());
}

#[test]
fn held_click_windows_and_onboard_routes_do_not_substitute_fixed_speed_fire() {
    use crate::protocol::{Macro, MacroAction};
    let mut m = connected();
    let click = Macro {
        id: 2,
        mode: 2,
        actions: [false, true]
            .map(|release| MacroAction {
                key: 0xf1,
                release,
                delay: 100,
            })
            .to_vec(),
        ..Default::default()
    };
    m.store.config.macros.push(click.clone());
    m.edited();
    m.apply();
    assert!(m.device.take_test_job().is_none());
    assert_eq!(click.binding(7), [18, 0, 2]);
    m.store.config.buttons[7] = [19, 255, 2];
    m.apply();
    let (_, config, reports) = m.device.take_test_job().unwrap();
    let mut expected = Config::default();
    expected.buttons[7] = [19, 255, 2];
    assert_eq!(config, expected);
    assert_eq!(reports, vec![expected.buttons_report()]);
    assert_eq!(&reports[0][24..27], &[19, 0, 0]);
    let mut onboard = m.store.config.clone();
    onboard.buttons[7] = click.binding(7);
    let packets = onboard.upload_target(&expected).changes(&expected);
    assert_eq!(
        packets.iter().map(|p| p[0]).collect::<Vec<_>>(),
        [9, 9, 9, 8]
    );
    assert_eq!(&packets[3][24..27], &[18, 0, 2]);
    assert!(matches!(
        crate::protocol::parse(&[3, 85, 48, 8, 1]),
        Some(crate::protocol::Input::Button(7, true))
    ));
    assert!(matches!(
        crate::protocol::parse(&[3, 85, 48, 8, 0]),
        Some(crate::protocol::Input::Button(7, false))
    ));
}

#[test]
fn invalid_configuration_never_enters_the_write_queue() {
    let mut m = connected();
    m.store.config.debounce = 3;
    m.edited();
    m.apply();
    assert_eq!(m.sequence, 0);
    assert!(m.device.take_test_job().is_none());
    assert!(m.in_flight.is_none());
    assert!(m.message.contains("Invalid settings"));
}

#[test]
fn unconfirmed_background_or_profile_operations_block_writes_until_readback() {
    let mut m = connected();
    m.store.config.profile_count = 5;
    m.status.write_blocked = true;
    m.set_polling_rate(500);
    m.apply();
    assert!(m.device.take_test_job().is_none());
    assert_eq!(m.sequence, 0);
    m.request_profile(2);
    assert!(!m.device.is_reading());
    assert!(!m.initialize_profile());
    let mut status = m.status.clone();
    status.write_blocked = false;
    status.read_revision = 1;
    status.read_config = Some(m.store.config.clone());
    m.update_status(status, |_| {});
    m.set_polling_rate(250);
    m.apply();
    assert_eq!(m.sequence, 1);
    assert!(m.device.take_test_job().is_some());
}

#[test]
fn initialization_preserves_macros_and_waits_for_ack_or_recovery() {
    let mut m = connected();
    m.store.config.macros = vec![crate::protocol::Macro::default()];
    m.store.config.debounce = 20;
    let previous = m.queued_config.clone();
    assert!(m.initialize_profile());
    assert_eq!(m.store.config.macros.len(), 1);
    assert_eq!(m.store.config.debounce, 8);
    assert_eq!(m.queued_config, previous);
    let first = m.device.take_test_job().unwrap();
    assert_eq!(
        first.2.iter().map(|p| p[0]).collect::<Vec<_>>(),
        vec![12, 4, 5, 6, 8]
    );
    assert!(!m.initialize_profile());
    assert!(m.device.take_test_job().is_none());
    m.in_flight = None;
    m.status.result = Some((1, m.store.config.clone(), false));
    assert!(!m.initialize_profile());
}

#[test]
fn read_and_profile_actions_serialize_with_existing_operations() {
    let mut m = connected();
    m.store.config.profile_count = 5;
    m.set_polling_rate(500);
    m.apply();
    m.request_profile(2);
    assert!(!m.device.is_reading());
    assert_eq!(m.in_flight, Some(1));
    m.request_read();
    assert!(m.device.is_reading());
    assert!(m.device.take_test_job().is_none());
    m.apply();
    assert!(m.device.take_test_job().is_none());
    let mut failed = m.status.clone();
    failed.read_revision = 1;
    failed.read_config = None;
    let before = m.store.config.clone();
    m.update_status(failed, |_| {});
    assert!(m.in_flight.is_none());
    assert!(m.dirty_at.is_none());
    assert_eq!(m.store.config, before);
}

#[test]
fn macro_reads_wait_until_pending_edits_are_finished() {
    let mut m = connected();
    m.set_polling_rate(500);
    m.request_macro(7);
    assert!(!m.device.is_reading());
    m.dirty_at = None;
    m.request_macro(7);
    assert!(m.device.is_reading());
    assert!(m.device.take_test_job().is_none());
}
#[test]
fn sync_keeps_the_latest_edit_and_preserves_unedited_mouse_fields() {
    let mut m = connected();
    m.set_polling_rate(500);
    m.set_polling_rate(125);
    let mut next = m.status.clone();
    next.read_revision = 1;
    next.read_config = Some(Config {
        debounce: 16,
        polling: 1000,
        ..Default::default()
    });
    m.update_status(next, |_| {});
    assert_eq!(m.store.config.debounce, 16);
    assert_eq!(m.store.config.polling, 125);
    assert_eq!(m.queued_config.polling, 1000);
    assert!(m.dirty_at.is_some());
    expire(&mut m);
    m.apply();
    assert!(m.in_flight.is_some());
}
#[test]
fn rapid_edits_wait_for_ack_then_send_only_the_latest_configuration() {
    let mut m = connected();
    m.select_stage(2);
    m.apply();
    let (id, first, packets) = m.device.take_test_job().unwrap();
    assert_eq!(id, 1);
    assert_eq!(packets.len(), 1);
    for stage in [0, 1, 4, 3] {
        m.select_stage(stage);
    }
    for rate in [125, 250, 500] {
        m.set_polling_rate(rate);
    }
    m.store.config.debounce = 4;
    m.edited();
    expire(&mut m);
    m.update_status(m.status.clone(), |_| panic!("unexpected notification"));
    assert_eq!(m.sequence, 1);
    assert!(m.device.take_test_job().is_none());
    let mut status = m.status.clone();
    status.result = Some((1, first.clone(), true));
    m.update_status(status.clone(), |_| {});
    assert_eq!(m.confirmed, Some(first));
    assert_eq!(m.in_flight, None);
    assert_eq!(m.sequence, 1);
    expire(&mut m);
    m.update_status(status, |_| {});
    let (id, snapshot, packets) = m.device.take_test_job().unwrap();
    assert_eq!(id, 2);
    assert_eq!(snapshot, m.store.config);
    assert_eq!(snapshot.stage, 3);
    assert_eq!(snapshot.polling, 500);
    assert_eq!(snapshot.debounce, 4);
    assert_eq!(
        packets.iter().map(|p| p[0]).collect::<Vec<_>>(),
        vec![4, 5, 6]
    );
    assert_eq!(m.in_flight, Some(2));
    assert!(m.dirty_at.is_none());
}
#[test]
fn unconfirmed_write_blocks_followups_until_successful_readback() {
    let mut m = connected();
    m.set_polling_rate(500);
    m.apply();
    let (id, sent, _) = m.device.take_test_job().unwrap();
    m.select_stage(2);
    let mut failed = m.status.clone();
    failed.result = Some((id, sent, false));
    m.update_status(failed, |_| {});
    assert!(m.confirmed.is_none());
    assert!(m.dirty_at.is_none());
    m.set_polling_rate(125);
    m.apply();
    assert_eq!(m.sequence, 1);
    assert!(m.device.take_test_job().is_none());
    let mut read = m.status.clone();
    read.result = None;
    read.read_revision = 1;
    let mut actual = m.store.config.clone();
    actual.polling = 1000;
    read.read_config = Some(actual.clone());
    m.update_status(read, |_| {});
    assert_eq!(m.store.config, actual);
    assert!(m.valid);
    assert!(m.needs_field_sync);
    m.set_polling_rate(250);
    expire(&mut m);
    m.apply();
    assert_eq!(m.sequence, 2);
    assert!(m.device.take_test_job().is_some());
}
#[test]
fn physical_stage_echo_does_not_overwrite_a_newer_pending_selection() {
    let mut m = connected();
    m.select_stage(4);
    let mut echo = m.status.clone();
    echo.stage_revision = 1;
    echo.hardware_stage = Some(0);
    m.update_status(echo.clone(), |_| {});
    assert_eq!(m.store.config.stage, 4);
    m.dirty_at = None;
    echo.stage_revision = 2;
    echo.hardware_stage = Some(2);
    m.update_status(echo, |_| {});
    assert_eq!(m.store.config.stage, 2);
    assert_eq!(m.sequence, 0);
}
#[test]
fn reconnect_and_disconnect_clear_pending_writes_without_applying_saved_values() {
    let mut m = connected();
    m.set_polling_rate(500);
    m.apply();
    m.device.take_test_job();
    m.select_stage(3);
    let mut next = m.status.clone();
    next.connected = None;
    next.connection_revision += 1;
    next.result = None;
    m.update_status(next.clone(), |_| {});
    assert!(m.in_flight.is_none());
    assert!(m.dirty_at.is_none());
    assert!(m.confirmed.is_none());
    next.connected = connected().status.connected;
    next.connection_revision += 1;
    m.update_status(next, |_| {});
    assert_eq!(m.sequence, 1);
    assert!(m.device.take_test_job().is_none());
    assert_eq!(m.store.config.stage, 3);
}
#[test]
fn readback_merges_macros_by_id_and_requests_field_refresh_without_writing() {
    let mut m = connected();
    m.store.config.macros = vec![crate::protocol::Macro::default()];
    let mut status = m.status.clone();
    status.macro_revision = 1;
    status.read_macro = Some(crate::protocol::Macro {
        id: 2,
        name: "read".into(),
        ..Default::default()
    });
    m.update_status(status.clone(), |_| {});
    assert_eq!(m.store.config.macros.len(), 2);
    assert_eq!(m.macro_index, 1);
    status.macro_revision = 2;
    status.read_macro.as_mut().unwrap().name = "updated".into();
    m.update_status(status.clone(), |_| {});
    assert_eq!(m.store.config.macros.len(), 2);
    status.read_revision = 1;
    status.read_config = Some(crate::protocol::Config::default());
    m.update_status(status, |_| {});
    assert_eq!(m.store.config.macros.len(), 2);
    assert!(m.needs_field_sync);
    assert!(m.device.take_test_job().is_none());
}
#[test]
fn prolonged_full_reports_and_stale_telemetry_are_distinct() {
    let mut m = connected();
    m.status.battery = Some(100);
    m.status.battery_state = Some(1);
    m.status.battery_seen = Some(Instant::now());
    m.status.battery_unchanged_since = Some(Instant::now() - Duration::from_secs(3601));
    assert!(m.battery_label().contains("still reports"));
    m.status.battery_seen = Some(Instant::now() - Duration::from_secs(61));
    assert!(m.battery_label().contains("last update"));
}

#[test]
fn confirmed_switch_adopts_the_new_slot_without_another_read() {
    let mut m = connected();
    let mut next = m.status.clone();
    next.hardware_profile = Some(2);
    next.profile_revision = 1;
    next.read_revision = 1;
    next.read_config = Some(Config {
        profile: 2,
        profile_count: 5,
        ..Default::default()
    });
    m.update_status(next, |_| {});
    assert_eq!(m.store.config.profile, 2);
    assert!(!m.device.is_reading());
    m.set_polling_rate(500);
    m.apply();
    assert_eq!(m.queued_config.profile, 2);
}

#[test]
fn battery_notifications_are_deduplicated_and_charging_resets_thresholds() {
    let mut m = connected();
    let mut alerts = vec![];
    for (p, state) in [(21, 1), (20, 1), (19, 1), (5, 1), (4, 1), (4, 3), (5, 1)] {
        let mut status = m.status.clone();
        status.battery = Some(p);
        status.battery_state = Some(state);
        status.battery_seen = Some(Instant::now());
        m.update_status(status, |p| alerts.push(p));
    }
    assert_eq!(alerts, vec![20, 5, 5]);
    assert!(m.device.take_test_job().is_none());
}
