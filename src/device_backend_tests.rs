//! Scripted device responses drive the actual production command loop; no HID opens.
use super::*;
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
};

#[test]
fn reads_cancel_unsent_writes_and_device_selection_discards_old_requests() {
    let c = Controller::new();
    let config = Config::default();
    c.apply_changes(1, config.clone(), vec![config.dpi_report()]);
    c.read_settings();
    assert!(c.is_reading());
    assert!(c.take_test_job().is_none());
    c.read_macro(7);
    c.select(Some("second-device".into()));
    assert!(!c.is_reading());
    let s = c.worker.shared.lock().unwrap();
    assert!(s.read.is_none());
    assert!(s.read_macro.is_none());
    assert!(s.job.is_none());
}
struct Fake {
    wired: bool,
    capacity: usize,
    clock: Cell<Instant>,
    ack: Cell<Option<Instant>>,
    stale: RefCell<VecDeque<Vec<u8>>>,
    responses: RefCell<VecDeque<Vec<u8>>>,
    writes: RefCell<Vec<Vec<u8>>>,
    short: bool,
    fail: bool,
    read_error: bool,
    cancel: Option<Arc<AtomicBool>>,
    recoveries: Cell<usize>,
    recovery_error: bool,
    ack_after_recovery: bool,
    verified: Cell<bool>,
    verifications: Cell<usize>,
    verify_on: usize,
    wrong_slot: bool,
    offline_first: bool,
}

#[test]
fn verification_worker_blocks_unrelated_writes_and_allows_only_mapping_macro_reports() {
    let controller = Controller::new_for_verification();
    let stop = AtomicBool::new(false);
    let mut reports = Config::default().reports();
    reports.push(Config::default().profile_report());
    reports.extend(crate::protocol::Macro::default().reports().unwrap());
    for report in reports {
        let io = Fake::new();
        io.respond(&[3, 0x55, 0x50, 0, report[0]]);
        let result = send(&io, &report, &controller.worker.shared, &stop, 1);
        if [8, 9].contains(&report[0]) {
            result.unwrap();
            assert_eq!(io.writes.borrow().len(), 1);
        } else {
            assert!(result.is_err());
            assert!(io.writes.borrow().is_empty());
        }
    }
}

#[test]
fn logical_length_diagnostic_is_opt_in_and_verification_only() {
    assert!(
        Controller::new()
            .use_logical_lengths_for_verification()
            .is_err()
    );
    let controller = Controller::new_for_verification();
    controller.use_logical_lengths_for_verification().unwrap();
    let io = Fake::new();
    let report = Config::default().buttons_report();
    io.respond(&[3, 0x55, 0x50, 0, 8]);
    send(
        &io,
        &report,
        &controller.worker.shared,
        &AtomicBool::new(false),
        1,
    )
    .unwrap();
    assert_eq!(io.writes.borrow().as_slice(), &[report]);
}

#[test]
fn lost_ack_session_recovers_before_the_single_identical_settings_retry() {
    let controller = Controller::new();
    let stop = AtomicBool::new(false);
    for p in Config::default()
        .reports()
        .into_iter()
        .filter(|p| [4, 5, 6].contains(&p[0]))
    {
        let mut io = Fake::new();
        io.offline_first = true;
        io.ack_after_recovery = true;
        for event in [
            [3, 0x55, 0xfe, 0xff, 0],
            [3, 0x55, 0, 0, 2],
            [3, 0x55, 0x40, 1, 74],
        ] {
            io.respond(&event);
        }
        send(&io, &p, &controller.worker.shared, &stop, 10).unwrap();
        assert_eq!(io.recoveries.get(), 1);
        assert_eq!(io.writes.borrow().len(), 2);
        assert_eq!(io.writes.borrow()[0], io.writes.borrow()[1]);
        assert!(io.last_ack().is_some());
        assert_eq!(controller.status().battery, Some(74));
    }
}

#[test]
fn failed_channel_reopen_never_sends_another_packet() {
    let controller = Controller::new();
    let stop = AtomicBool::new(false);
    let mut io = Fake::new();
    io.offline_first = true;
    io.recovery_error = true;
    let error = send(
        &io,
        &Config::default().dpi_report(),
        &controller.worker.shared,
        &stop,
        10,
    )
    .unwrap_err();
    assert!(error.to_string().contains("reopen failure"));
    assert_eq!(io.recoveries.get(), 1);
    assert_eq!(io.writes.borrow().len(), 1);
    assert!(io.last_ack().is_none());
}

#[test]
fn explicit_rejection_and_non_idempotent_commands_never_trigger_auto_recovery() {
    let controller = Controller::new();
    let stop = AtomicBool::new(false);
    let io = Fake::new();
    io.respond(&[3, 0x55, 0x50, 1, 4]);
    assert!(
        send(
            &io,
            &Config::default().dpi_report(),
            &controller.worker.shared,
            &stop,
            10
        )
        .is_err()
    );
    assert_eq!(io.recoveries.get(), 0);
    let c = Config::default();
    let packets = [
        c.buttons_report(),
        c.profile_report(),
        crate::protocol::Macro::default().reports().unwrap()[0].clone(),
    ];
    for p in packets {
        let io = Fake::new();
        assert!(send(&io, &p, &controller.worker.shared, &stop, 10).is_err());
        assert_eq!(io.recoveries.get(), 0);
        assert_eq!(io.writes.borrow().len(), 1);
    }
}
impl Fake {
    fn new() -> Self {
        Self {
            wired: false,
            capacity: 134,
            clock: Cell::new(Instant::now()),
            ack: Cell::new(None),
            stale: RefCell::new(VecDeque::new()),
            responses: RefCell::new(VecDeque::new()),
            writes: RefCell::new(Vec::new()),
            short: false,
            fail: false,
            read_error: false,
            cancel: None,
            recoveries: Cell::new(0),
            recovery_error: false,
            ack_after_recovery: false,
            verified: Cell::new(false),
            verifications: Cell::new(0),
            verify_on: 0,
            wrong_slot: false,
            offline_first: false,
        }
    }
    fn respond(&self, p: &[u8]) {
        self.responses.borrow_mut().push_back(p.to_vec());
    }
}
#[test]
fn connect_queues_only_a_read_excluding_diagnostics() {
    for diagnostic in [false, true] {
        let controller = if diagnostic {
            Controller::new_for_verification()
        } else {
            Controller::new()
        };
        let mut shared = controller.worker.shared.lock().unwrap();
        sync_on_connect(&mut shared);
        assert_eq!(shared.read, (!diagnostic).then_some((0, 0)));
        assert_eq!(shared.status.reading, !diagnostic);
        assert!(shared.job.is_none());
    }
}

#[test]
fn unexpected_wireless_events_are_counted_but_never_accepted_as_ack() {
    let controller = Controller::new();
    let previous = controller.status().message;
    let io = Fake::new();
    for packet in [
        [3, 85, 5, 0, 4],
        [3, 85, 254, 255, 1],
        [3, 85, 241, 255, 242],
        [3, 85, 80, 0, 6],
    ] {
        io.respond(&packet);
    }
    io.verified.set(true);
    send(
        &io,
        &Config::default().dpi_report(),
        &controller.worker.shared,
        &AtomicBool::new(false),
        4,
    )
    .unwrap();
    let s = controller.status();
    assert_eq!(
        (
            s.recovery.unexpected,
            s.recovery.timeouts,
            s.recovery.verified
        ),
        (4, 1, 1)
    );
    assert_eq!((s.recovery.retries, s.recovery.reopens), (0, 0));
    assert_eq!(s.message, previous);
}

#[test]
fn missing_ack_is_confirmed_by_matching_readback_without_replaying_the_write() {
    let controller = Controller::new();
    let stop = AtomicBool::new(false);
    for report in Config::default()
        .reports()
        .into_iter()
        .filter(|p| [4, 5, 6].contains(&p[0]))
    {
        let io = Fake::new();
        io.verified.set(true);
        let started = io.now();
        send(&io, &report, &controller.worker.shared, &stop, 1).unwrap();
        assert_eq!(io.writes.borrow().len(), 1);
        assert_eq!(io.recoveries.get(), 0);
        assert_eq!(io.verifications.get(), 1);
        assert!(io.now().duration_since(started) < Duration::from_millis(300));
    }
}
#[test]
fn responsive_mismatch_retries_once_without_reopening_for_all_absolute_settings() {
    for report in Config::default()
        .reports()
        .into_iter()
        .filter(|r| matches!(r[0], 4 | 5 | 6))
    {
        let controller = Controller::new();
        let io = Fake::new();
        let start = io.now();
        let result = send(
            &io,
            &report,
            &controller.worker.shared,
            &AtomicBool::new(false),
            13,
        );
        assert!(result.unwrap_err().is::<AckTimeout>());
        let stats = controller.status().recovery;
        assert_eq!((stats.timeouts, stats.retries, stats.unresolved), (2, 1, 1));
        assert_eq!(io.recoveries.get(), 0);
        assert_eq!(io.writes.borrow()[0], io.writes.borrow()[1]);
        // The simulated clock counts the two ACK windows, excluding real HID I/O.
        assert!(io.now().duration_since(start) <= Duration::from_millis(520));
    }
}
#[test]
fn mismatched_readback_cannot_confirm_a_missing_ack() {
    let controller = Controller::new();
    let io = Fake::new();
    assert!(
        send(
            &io,
            &Config::default().reports()[2],
            &controller.worker.shared,
            &AtomicBool::new(false),
            1
        )
        .is_err()
    );
    assert_eq!(io.writes.borrow().len(), 2);
    assert_eq!(io.recoveries.get(), 0);
    assert_eq!(io.verifications.get(), 2);
    assert!(io.last_ack().is_none());
}
#[test]
fn a_lost_retry_ack_can_still_be_confirmed_by_final_readback() {
    let controller = Controller::new();
    let mut io = Fake::new();
    io.verify_on = 2;
    send(
        &io,
        &Config::default().reports()[2],
        &controller.worker.shared,
        &AtomicBool::new(false),
        1,
    )
    .unwrap();
    assert_eq!(io.writes.borrow().len(), 2);
    assert_eq!(io.recoveries.get(), 0);
    assert_eq!(io.verifications.get(), 2);
}

#[test]
fn readback_after_reopen_can_confirm_without_replaying() {
    let controller = Controller::new();
    let mut io = Fake::new();
    io.offline_first = true;
    io.verify_on = 2;
    send(
        &io,
        &Config::default().dpi_report(),
        &controller.worker.shared,
        &AtomicBool::new(false),
        1,
    )
    .unwrap();
    assert_eq!(io.writes.borrow().len(), 1);
    assert_eq!(io.recoveries.get(), 1);
    assert_eq!(io.verifications.get(), 2);
}
#[test]
fn failed_read_reopen_stops_without_a_second_read() {
    let controller = Controller::new();
    let mut io = Fake::new();
    io.recovery_error = true;
    let attempts = Cell::new(0);
    assert!(
        read_with_recovery(
            &io,
            &controller.worker.shared,
            &AtomicBool::new(false),
            || -> anyhow::Result<()> {
                attempts.set(attempts.get() + 1);
                Err(std::io::Error::other("read failure").into())
            }
        )
        .is_err()
    );
    assert_eq!(attempts.get(), 1);
    assert_eq!(io.recoveries.get(), 1);
    assert!(io.writes.borrow().is_empty());
}
#[test]
fn failed_reads_restart_once_after_recovery_and_never_send_settings() {
    let controller = Controller::new();
    let io = Fake::new();
    let attempts = Cell::new(0);
    let value = read_with_recovery(
        &io,
        &controller.worker.shared,
        &AtomicBool::new(false),
        || {
            attempts.set(attempts.get() + 1);
            if io.recoveries.get() == 0 {
                return Err(std::io::Error::from_raw_os_error(31).into());
            }
            Ok(42)
        },
    )
    .unwrap();
    assert_eq!(value, 42);
    assert_eq!(attempts.get(), 2);
    assert_eq!(io.recoveries.get(), 1);
    assert!(io.writes.borrow().is_empty());
}
#[test]
fn persistent_read_errors_stop_after_one_recovery() {
    let controller = Controller::new();
    let io = Fake::new();
    let attempts = Cell::new(0);
    assert!(
        read_with_recovery(
            &io,
            &controller.worker.shared,
            &AtomicBool::new(false),
            || -> anyhow::Result<()> {
                attempts.set(attempts.get() + 1);
                Err(std::io::Error::other("persistent read failure").into())
            }
        )
        .is_err()
    );
    assert_eq!(attempts.get(), 2);
    assert_eq!(io.recoveries.get(), 1);
}
#[test]
fn read_cancellation_does_not_reopen_or_retry() {
    let controller = Controller::new();
    let io = Fake::new();
    let stop = AtomicBool::new(false);
    assert!(
        read_with_recovery(
            &io,
            &controller.worker.shared,
            &stop,
            || -> anyhow::Result<()> {
                stop.store(true, Ordering::Relaxed);
                anyhow::bail!("read interrupted")
            }
        )
        .is_err()
    );
    assert_eq!(io.recoveries.get(), 0);
    assert!(io.writes.borrow().is_empty());
}
#[test]
fn wrong_slot_stops_replay_and_rejects_stale_batches() {
    let controller = Controller::new();
    let shared = &controller.worker.shared;
    let mut io = Fake::new();
    io.wrong_slot = true;
    let stop = AtomicBool::new(false);
    let report = Config::default().dpi_report();
    assert!(
        send(&io, &report, shared, &stop, 13)
            .unwrap_err()
            .is::<crate::settings_read::WrongSlot>()
    );
    assert_eq!(io.recoveries.get(), 0);
    assert_eq!(io.writes.borrow().len(), 1);
    incoming(shared, Input::Profile(2));
    assert!(send(&io, &report, shared, &stop, 14).is_err());
    assert_eq!(io.writes.borrow().len(), 1);
}
#[test]
fn decoding_errors_do_not_restart_the_transport() {
    let controller = Controller::new();
    let io = Fake::new();
    let result = read_with_recovery(
        &io,
        &controller.worker.shared,
        &AtomicBool::new(false),
        || {
            Err::<(), _>(
                anyhow::anyhow!("bad encoding").context(crate::settings_read::InvalidSettings),
            )
        },
    );
    assert!(result.is_err());
    assert_eq!(io.recoveries.get(), 0);
}
impl CommandIo for Fake {
    fn verify_setting(&self, _: &[u8]) -> anyhow::Result<bool> {
        self.verifications.set(self.verifications.get() + 1);
        if self.offline_first && self.verifications.get() == 1 {
            return Err(std::io::Error::other("channel unavailable").into());
        }
        if self.wrong_slot {
            return Err(crate::settings_read::WrongSlot(2, 1).into());
        }
        Ok(self.verified.get() || self.verifications.get() == self.verify_on)
    }
    fn recover(&self) -> anyhow::Result<()> {
        self.recoveries.set(self.recoveries.get() + 1);
        anyhow::ensure!(!self.recovery_error, "simulated reopen failure");
        Ok(())
    }
    fn wired(&self) -> bool {
        self.wired
    }
    fn feature_len(&self) -> usize {
        self.capacity
    }
    fn last_ack(&self) -> Option<Instant> {
        self.ack.get()
    }
    fn set_last_ack(&self, at: Instant) {
        self.ack.set(Some(at));
    }
    fn now(&self) -> Instant {
        self.clock.get()
    }
    fn pause(&self, d: Duration) {
        self.clock.set(self.clock.get() + d);
    }
    fn write(&self, p: &[u8]) -> anyhow::Result<()> {
        self.writes.borrow_mut().push(p.to_vec());
        anyhow::ensure!(!self.fail, "simulated unplug on write");
        anyhow::ensure!(!self.short, "simulated short write error");
        if self.ack_after_recovery && self.recoveries.get() > 0 {
            self.respond(&[3, 0x55, 0x50, 0, p[0]]);
        }
        Ok(())
    }
    fn read(&self, b: &mut [u8], wait: bool) -> anyhow::Result<usize> {
        anyhow::ensure!(!self.read_error, "simulated unplug on read");
        if wait {
            self.pause(Duration::from_millis(10));
            if let Some(stop) = &self.cancel {
                stop.store(true, Ordering::Relaxed);
            }
        }
        let packet = if wait {
            self.responses.borrow_mut().pop_front()
        } else {
            self.stale.borrow_mut().pop_front()
        };
        if let Some(p) = packet {
            b[..p.len()].copy_from_slice(&p);
            Ok(p.len())
        } else {
            Ok(0)
        }
    }
}
#[test]
fn every_write_report_waits_for_matching_ack_and_honors_transport_lengths() {
    let controller = Controller::new();
    let s = &controller.worker.shared;
    let stop = AtomicBool::new(false);
    let c = Config::default();
    let mut packets = c.reports();
    packets.push(c.profile_report());
    packets.extend(crate::protocol::Macro::default().reports().unwrap());
    for wired in [false, true] {
        let mut io = Fake::new();
        io.wired = wired;
        for p in &packets {
            io.respond(&[3, 0x55, 0x50, 0, p[0]]);
            let before = io.now();
            send_once(&io, p, s, &stop, 1).unwrap();
            if io.writes.borrow().len() > 1 {
                assert!(io.now().duration_since(before) >= Duration::from_millis(150));
            }
            let writes = io.writes.borrow();
            let written = writes.last().unwrap();
            assert_eq!(written.len(), 134);
            assert_eq!(written[..p.len()], *p);
            assert!(written[p.len()..].iter().all(|b| *b == 0));
        }
    }
}

#[test]
fn normal_wired_mapping_preserves_the_descriptor_length() {
    let controller = Controller::new();
    let mut io = Fake::new();
    io.wired = true;
    io.capacity = 262;
    let report = Config::default().buttons_report();
    io.respond(&[3, 0x55, 0x50, 0, 8]);
    send(
        &io,
        &report,
        &controller.worker.shared,
        &AtomicBool::new(false),
        1,
    )
    .unwrap();
    let writes = io.writes.borrow();
    assert_eq!(writes[0].len(), 262);
    assert_eq!(writes[0][..report.len()], report);
    assert!(writes[0][report.len()..].iter().all(|b| *b == 0));
}
#[test]
fn stale_wrong_and_unknown_acks_cannot_confirm_but_interleaved_events_are_retained() {
    let controller = Controller::new();
    let io = Fake::new();
    let stop = AtomicBool::new(false);
    io.stale.borrow_mut().push_back(vec![3, 0x55, 0x50, 0, 4]);
    for p in [
        [3, 0x55, 0x50, 0, 6],
        [3, 0x55, 0x50, 1, 6],
        [3, 0x55, 1, 0, 0],
        [3, 0x55, 0x40, 3, 87],
        [3, 0x55, 0x10, 3, 0],
        [3, 0x55, 0x80, 4, 0],
        [3, 0x55, 0x50, 0, 4],
    ] {
        io.respond(&p);
    }
    send_once(
        &io,
        &Config::default().dpi_report(),
        &controller.worker.shared,
        &stop,
        1,
    )
    .unwrap();
    let status = controller.status();
    assert_eq!(status.battery, Some(87));
    assert_eq!(status.battery_state, Some(3));
    assert!(status.battery_seen.is_some());
    assert_eq!(status.hardware_stage, Some(2));
    assert_eq!(status.hardware_profile, Some(5));
    assert!(status.result.is_none());
    assert!(status.write_blocked);
    let controller = Controller::new();
    let io = Fake::new();
    io.stale.borrow_mut().push_back(vec![3, 0x55, 0x50, 0, 4]);
    io.respond(&[3, 0x55, 0x50, 0, 6]);
    assert!(
        send_once(
            &io,
            &Config::default().dpi_report(),
            &controller.worker.shared,
            &stop,
            1
        )
        .unwrap_err()
        .is::<AckTimeout>()
    );
}
#[test]
fn missing_firmware_ack_never_counts_as_os_write_success_for_either_transport() {
    let controller = Controller::new();
    let stop = AtomicBool::new(false);
    for wired in [false, true] {
        let mut io = Fake::new();
        io.wired = wired;
        let start = io.now();
        assert!(
            send_once(
                &io,
                &Config::default().dpi_report(),
                &controller.worker.shared,
                &stop,
                1
            )
            .unwrap_err()
            .is::<AckTimeout>()
        );
        assert_eq!(
            io.now().duration_since(start),
            Duration::from_millis(if wired { 1000 } else { 2000 })
        );
        assert!(io.last_ack().is_none());
        assert_eq!(io.writes.borrow().len(), 1);
    }
}
#[test]
fn retry_reuses_identical_absolute_report_and_never_replays_a_rejected_write() {
    let controller = Controller::new();
    let stop = AtomicBool::new(false);
    let io = Fake::new();
    assert!(
        send(
            &io,
            &Config::default().dpi_report(),
            &controller.worker.shared,
            &stop,
            1
        )
        .is_err()
    );
    assert_eq!(io.writes.borrow().len(), 2);
    assert_eq!(io.writes.borrow()[0], io.writes.borrow()[1]);
    let io = Fake::new();
    io.respond(&[3, 0x55, 0x50, 1, 4]);
    let e = send(
        &io,
        &Config::default().dpi_report(),
        &controller.worker.shared,
        &stop,
        1,
    )
    .unwrap_err();
    assert!(e.to_string().contains("rejected"));
    assert_eq!(io.writes.borrow().len(), 1);
}
#[test]
fn short_transfers_unplug_and_shutdown_are_errors_without_timeout_retry() {
    let controller = Controller::new();
    for mode in 0..4 {
        let stop = Arc::new(AtomicBool::new(false));
        let mut io = Fake::new();
        match mode {
            0 => io.short = true,
            1 => io.fail = true,
            2 => io.read_error = true,
            _ => io.cancel = Some(stop.clone()),
        }
        let e = send(
            &io,
            &Config::default().dpi_report(),
            &controller.worker.shared,
            &stop,
            1,
        )
        .unwrap_err();
        assert!(!e.is::<AckTimeout>());
        assert!(io.writes.borrow().len() <= 1);
        assert!(io.last_ack().is_none());
    }
}
#[test]
fn invalid_bootloader_and_truncated_reports_never_reach_the_transport() {
    let controller = Controller::new();
    let io = Fake::new();
    let stop = AtomicBool::new(false);
    for id in 0..=255u8 {
        if [4, 5, 6, 8, 9, 12].contains(&id) {
            continue;
        }
        assert!(send(&io, &[id, 2], &controller.worker.shared, &stop, 1).is_err());
    }
    for p in [vec![], vec![4], vec![4, 56], vec![6, 9, 1], vec![0x10, 2]] {
        assert!(send(&io, &p, &controller.worker.shared, &stop, 1).is_err());
    }
    assert!(io.writes.borrow().is_empty());
    let mut io = Fake::new();
    io.capacity = 8;
    assert!(
        send(
            &io,
            &Config::default().dpi_report(),
            &controller.worker.shared,
            &stop,
            1
        )
        .is_err()
    );
    assert!(io.writes.borrow().is_empty());
}
#[test]
fn selection_change_and_shutdown_cancel_before_writing() {
    let controller = Controller::new();
    let io = Fake::new();
    let stop = AtomicBool::new(true);
    assert!(
        send(
            &io,
            &Config::default().dpi_report(),
            &controller.worker.shared,
            &stop,
            1
        )
        .is_err()
    );
    stop.store(false, Ordering::Relaxed);
    controller.select(Some("different-mouse".into()));
    assert!(
        send(
            &io,
            &Config::default().dpi_report(),
            &controller.worker.shared,
            &stop,
            1
        )
        .is_err()
    );
    assert!(io.writes.borrow().is_empty());
}
