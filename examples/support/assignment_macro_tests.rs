use super::{Mode, options, suite};
use crate::{
    protocol::{Config, Macro, MacroAction},
    settings_read,
};
use anyhow::{Result, ensure};
use std::collections::{BTreeMap, BTreeSet};
use suite::{Backup, Case, Change, Identity, MacroBackup, Scope, Snapshot, Transport};

fn macro_response(m: &Macro) -> Vec<u8> {
    let pages = m.reports().unwrap();
    let mut bytes = vec![0; 131];
    bytes[..8].copy_from_slice(&[9, 131, m.id, m.mode, m.rgb[0], m.rgb[1], m.rgb[2], m.loops]);
    bytes[8..8 + m.name.len()].copy_from_slice(m.name.as_bytes());
    bytes[28] = pages[0][29];
    let actions = pages[0][30..]
        .iter()
        .chain(&pages[1][4..])
        .chain(&pages[2][4..10])
        .copied()
        .collect::<Vec<_>>();
    bytes[29..129].copy_from_slice(&actions);
    let sum: u16 = bytes[3..129].iter().map(|v| *v as u16).sum();
    bytes[129..].copy_from_slice(&sum.to_le_bytes());
    bytes
}
fn backup() -> Backup {
    let mut c = Config::default();
    c.buttons[3] = [0x32, 0xab, 0xcd];
    let mut raw = c
        .reports()
        .into_iter()
        .filter(|p| [4, 5, 6, 8].contains(&p[0]))
        .map(|p| (p[0], p))
        .collect::<BTreeMap<_, _>>();
    raw.insert(12, c.profile_report());
    let config =
        settings_read::decode_settings(&raw[&12], &raw[&4], &raw[&5], &raw[&6], &raw[&8]).unwrap();
    let value = Macro {
        id: 7,
        name: "Original".into(),
        rgb: [4, 5, 6],
        actions: vec![
            MacroAction {
                key: 5,
                release: false,
                delay: 100,
            },
            MacroAction {
                key: 5,
                release: true,
                delay: 100,
            },
        ],
        ..Default::default()
    };
    Backup {
        schema: 1,
        application_version: "test".into(),
        original: Snapshot {
            identity: Identity {
                path: "simulated-device".into(),
                pid: 0xfa60,
                wired: false,
            },
            config,
            raw,
            macro_data: Some(MacroBackup {
                raw: macro_response(&value),
                value,
            }),
        },
    }
}
struct Fake {
    state: Snapshot,
    writes: Vec<Vec<Vec<u8>>>,
    snapshots: usize,
    recoveries: usize,
    fail_apply: BTreeSet<usize>,
    fail_snapshot: BTreeSet<usize>,
    fail_recovery: bool,
    corrupt_restore: bool,
}
impl Fake {
    fn new(b: &Backup) -> Self {
        Self {
            state: b.original.clone(),
            writes: vec![],
            snapshots: 0,
            recoveries: 0,
            fail_apply: BTreeSet::new(),
            fail_snapshot: BTreeSet::new(),
            fail_recovery: false,
            corrupt_restore: false,
        }
    }
}
impl Transport for Fake {
    fn snapshot(&mut self, id: Option<u8>) -> Result<Snapshot> {
        self.snapshots += 1;
        ensure!(
            !self.fail_snapshot.contains(&self.snapshots),
            "Read unavailable"
        );
        let mut value = self.state.clone();
        if id.is_none() {
            value.macro_data = None;
        } else {
            ensure!(value.macro_id() == id, "Wrong macro ID");
        }
        Ok(value)
    }
    fn apply(&mut self, c: &Config, reports: Vec<Vec<u8>>) -> Result<()> {
        for p in &reports {
            ensure!([8, 9].contains(&p[0]), "Unexpected write");
        }
        if reports[0][0] == 8 {
            ensure!(reports.len() == 1, "Unexpected mapping batch");
            self.state.raw.insert(8, reports[0].clone());
            self.state.config.buttons = c.buttons;
        } else {
            ensure!(
                reports.len() == 3
                    && reports
                        .iter()
                        .enumerate()
                        .all(|(i, p)| p[0] == 9 && p[3] == i as u8),
                "Macro pages out of order"
            );
            let value = c.macros[0].clone();
            self.state.macro_data = Some(MacroBackup {
                raw: macro_response(&value),
                value,
            });
        }
        self.writes.push(reports);
        if self.corrupt_restore && self.writes.len() == 2 {
            self.state.raw.get_mut(&8).unwrap()[3] ^= 1;
        }
        ensure!(
            !self.fail_apply.contains(&self.writes.len()),
            "Lost ACK after payload reached device"
        );
        Ok(())
    }
    fn recover_reads(&mut self) -> Result<()> {
        self.recoveries += 1;
        ensure!(!self.fail_recovery, "Recovery denied");
        Ok(())
    }
}
fn args(values: &[&str]) -> Vec<String> {
    values.iter().map(|s| s.to_string()).collect()
}

#[test]
fn command_guards_reject_implicit_writes_and_ambiguous_arguments() {
    for input in [
        vec![],
        vec!["--mode", "macros"],
        vec![
            "--mode",
            "backup",
            "--transport",
            "wireless",
            "--backup-file",
            "x",
            "--allow-writes",
        ],
        vec![
            "--mode",
            "assignments",
            "--transport",
            "wireless",
            "--backup-file",
            "x",
        ],
        vec!["--mode", "plan", "--transport", "wired"],
        vec!["--mode", "plan", "--allow-writes"],
        vec!["--mode", "plan", "--unknown"],
        vec!["--mode", "plan", "--mode", "plan"],
        vec![
            "--mode",
            "backup",
            "--transport",
            "wired",
            "--backup-file",
            "x",
            "--macro-id",
            "256",
        ],
        vec![
            "--mode",
            "macros",
            "--transport",
            "wired",
            "--backup-file",
            "x",
            "--macro-id",
            "7",
            "--allow-writes",
        ],
        vec![
            "--mode",
            "assignments",
            "--transport",
            "wired",
            "--backup-file",
            "x",
            "--full-buffer",
            "--allow-writes",
        ],
    ] {
        assert!(
            options(&args(&input)).is_err(),
            "Accepted invalid options: {input:?}"
        );
    }
    assert_eq!(
        options(&args(&["--mode", "plan"])).unwrap().mode,
        Mode::Plan
    );
    for mode in [
        "assignments",
        "macros",
        "restore-assignments",
        "restore-macro",
        "restore-all",
    ] {
        assert!(
            options(&args(&[
                "--mode",
                mode,
                "--transport",
                "wired",
                "--backup-file",
                "x",
                "--allow-writes"
            ]))
            .is_ok()
        );
    }
    assert!(
        options(&args(&[
            "--mode",
            "backup",
            "--transport",
            "wireless",
            "--backup-file",
            "x",
            "--macro-id",
            "7"
        ]))
        .is_ok()
    );
}
#[test]
fn simulated_macro_responses_match_independent_upstream_fixtures() {
    let reference: serde_json::Value =
        serde_json::from_str(include_str!("../../tests/reference/haruka-247eda6.json")).unwrap();
    for case in reference["macros"].as_array().unwrap() {
        let value: Macro = serde_json::from_value(case["macro"].clone()).unwrap();
        let expected: Vec<u8> = serde_json::from_value(case["response"].clone()).unwrap();
        assert_eq!(macro_response(&value), expected);
    }
}
#[test]
fn all_assignment_actions_roundtrip_and_restore_all_eighteen_slots() {
    let b = backup();
    b.validate().unwrap();
    let cases = suite::assignment_cases(&b.original, true).unwrap();
    for slot in [6, 7] {
        for &(id, _) in crate::protocol::ACTIONS {
            assert!(
                cases
                    .iter()
                    .any(|c| matches!(c.change,Change::Assignment(s,v) if s==slot && v[0]==id))
                    || b.original.config.buttons[slot] == [id, 0, 0]
            );
        }
    }
    let mut io = Fake::new(&b);
    let result = suite::run(&mut io, &b, Scope::Assignments, &cases, |_, _| Ok(())).unwrap();
    assert!(result.completed && result.restoration_verified);
    assert_eq!(result.passed, cases.len());
    assert_eq!(io.writes.len(), cases.len() * 2);
    assert!(b.original.matches(&io.state));
    for batch in &io.writes {
        assert_eq!(batch[0][3 + 3 * 3..6 + 3 * 3], [0x32, 0xab, 0xcd]);
    }
}
#[test]
fn all_macro_cases_roundtrip_and_restore_name_events_and_raw_bytes() {
    for wired in [false, true] {
        let mut b = backup();
        b.original.identity.wired = wired;
        b.original.identity.pid = if wired { 0xfa55 } else { 0xfa60 };
        let cases = suite::macro_cases(7, true);
        let mut io = Fake::new(&b);
        let result = suite::run(&mut io, &b, Scope::Macros, &cases, |_, _| Ok(())).unwrap();
        assert!(result.completed && result.restoration_verified);
        assert_eq!(result.passed, cases.len());
        assert!(b.original.matches(&io.state));
        assert!(io.writes.iter().flatten().all(|p| p[0] == 9 && p[2] == 7));
    }
}
#[test]
fn lost_ack_or_read_failure_stops_after_restoring_the_original() {
    for scope in [Scope::Assignments, Scope::Macros] {
        for read_failure in [false, true] {
            let b = backup();
            let cases = if scope == Scope::Macros {
                suite::macro_cases(7, false)
            } else {
                suite::assignment_cases(&b.original, false).unwrap()
            };
            let mut io = Fake::new(&b);
            if read_failure {
                io.fail_snapshot.insert(2);
            } else {
                io.fail_apply.insert(1);
            }
            let result = suite::run(&mut io, &b, scope, &cases, |_, _| Ok(())).unwrap();
            assert!(!result.completed && result.restoration_verified && result.failure.is_some());
            assert_eq!(io.writes.len(), 2);
            assert!(b.original.matches(&io.state));
        }
    }
}
#[test]
fn failed_restore_never_continues_to_later_cases_or_claims_success() {
    for variant in 0..3 {
        let b = backup();
        let mut io = Fake::new(&b);
        let cases = suite::assignment_cases(&b.original, false).unwrap();
        match variant {
            0 => io.fail_recovery = true,
            1 => {
                io.fail_apply.insert(2);
            }
            _ => io.corrupt_restore = true,
        }
        let result = suite::run(&mut io, &b, Scope::Assignments, &cases, |_, _| Ok(())).unwrap();
        assert!(
            !result.completed
                && !result.restoration_verified
                && result.failure.unwrap().contains("UNCONFIRMED")
        );
        assert!(io.writes.len() <= 2);
    }
}
#[test]
fn mismatched_identity_changed_baseline_and_invalid_backup_never_write() {
    for variant in 0..4 {
        let b = backup();
        let mut io = Fake::new(&b);
        match variant {
            0 => io.state.identity.path = "other-device".into(),
            1 => io.state.raw.get_mut(&8).unwrap()[3] ^= 1,
            2 => {
                io.state.config.profile = 2;
            }
            _ => {
                io.fail_snapshot.insert(1);
            }
        }
        let cases = suite::assignment_cases(&b.original, false).unwrap();
        assert!(suite::run(&mut io, &b, Scope::Assignments, &cases, |_, _| Ok(())).is_err());
        assert!(io.writes.is_empty());
    }
    let mut b = backup();
    b.schema = 2;
    assert!(b.validate().is_err());
    let mut b = backup();
    b.original.raw.remove(&8);
    assert!(b.validate().is_err());
    let mut b = backup();
    b.original.macro_data.as_mut().unwrap().raw[2] ^= 1;
    assert!(b.validate().is_err());
}
#[test]
fn unsafe_macro_baselines_ids_primary_buttons_and_failed_journal_are_blocked() {
    let b = backup();
    let mut bound = b.clone();
    bound.original.config.buttons[6] = [18, 0, 7];
    bound
        .original
        .raw
        .insert(8, bound.original.config.buttons_report());
    assert!(bound.validate_scope(Scope::Macros).is_err());
    let mut full = b.clone();
    let m = match suite::macro_cases(7, true)
        .into_iter()
        .find(|c| c.name == "capacity-100")
        .unwrap()
        .change
    {
        Change::Macro(m) => m,
        _ => unreachable!(),
    };
    full.original.macro_data = Some(MacroBackup {
        raw: macro_response(&m),
        value: m,
    });
    assert!(full.validate_scope(Scope::Macros).is_err());
    for case in [
        Case {
            name: "primary".into(),
            change: Change::Assignment(0, [5, 0, 0]),
        },
        Case {
            name: "wrong-id".into(),
            change: Change::Macro(Macro {
                id: 8,
                ..Default::default()
            }),
        },
    ] {
        let mut io = Fake::new(&b);
        assert!(
            suite::run(
                &mut io,
                &b,
                if matches!(case.change, Change::Macro(_)) {
                    Scope::Macros
                } else {
                    Scope::Assignments
                },
                &[case],
                |_, _| Ok(())
            )
            .is_err()
        );
        assert!(io.writes.is_empty());
    }
    let mut io = Fake::new(&b);
    let cases = suite::assignment_cases(&b.original, false).unwrap();
    assert!(
        suite::run(
            &mut io,
            &b,
            Scope::Assignments,
            &cases,
            |_, _| anyhow::bail!("Journal disk full")
        )
        .is_err()
    );
    assert!(io.writes.is_empty());
}
#[test]
fn explicit_restore_checks_the_same_device_profile_and_unrelated_reports() {
    let b = backup();
    let mut io = Fake::new(&b);
    io.state.identity.path = "replacement".into();
    assert!(suite::restore(&mut io, &b, Scope::Assignments).is_err());
    assert!(io.writes.is_empty());
    let mut io = Fake::new(&b);
    io.state.raw.get_mut(&5).unwrap()[4] ^= 1;
    assert!(suite::restore(&mut io, &b, Scope::Assignments).is_err());
    assert!(io.writes.is_empty());
}

#[test]
fn combined_restore_unbinds_before_macro_pages_and_verifies_both_groups() {
    let b = backup();
    let mut io = Fake::new(&b);
    io.state.config.buttons[7] = [18, 0, 7];
    io.state.raw.insert(8, io.state.config.buttons_report());
    let changed = match suite::macro_cases(7, false)[0].change.clone() {
        Change::Macro(m) => m,
        _ => unreachable!(),
    };
    io.state.macro_data = Some(MacroBackup {
        raw: macro_response(&changed),
        value: changed,
    });
    suite::restore_all(&mut io, &b).unwrap();
    assert_eq!(io.writes[0][0][0], 8);
    assert_eq!(
        io.writes[1].iter().map(|p| p[0]).collect::<Vec<_>>(),
        [9, 9, 9]
    );
    assert!(b.original.matches(&io.state));
    let mut io = Fake::new(&b);
    io.fail_apply.insert(1);
    assert!(suite::restore_all(&mut io, &b).is_err());
    assert_eq!(io.writes.len(), 1);
}

#[test]
fn immutable_backup_writer_never_overwrites_an_existing_baseline() {
    let dir = std::env::temp_dir().join(format!("assignment-macro-backup-{}", std::process::id()));
    let path = dir.join("backup.json");
    super::write_new(&path, &serde_json::json!({"original":true})).unwrap();
    let before = std::fs::read(&path).unwrap();
    assert!(super::write_new(&path, &serde_json::json!({"original":false})).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), before);
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[test]
fn selecting_an_already_connected_path_waits_for_the_new_connection_revision() {
    let mut status = crate::device::Status::default();
    status.connection_revision = 10;
    status.connected = Some(crate::device::DeviceEntry {
        path: "target".into(),
        name: "fixture".into(),
        wired: true,
        pid: 0xfa55,
        caps: crate::platform::HidCapabilities {
            page: 11,
            usage: 0,
            input: 0,
            output: 0,
            feature: 262,
        },
    });
    assert!(!super::selection_ready(&status, "target", 10));
    status.connection_revision = 11;
    status.connected = None;
    assert!(!super::selection_ready(&status, "target", 10));
    status.connection_revision = 12;
    status.connected = Some(crate::device::DeviceEntry {
        path: "target".into(),
        name: "fixture".into(),
        wired: true,
        pid: 0xfa55,
        caps: crate::platform::HidCapabilities {
            page: 11,
            usage: 0,
            input: 0,
            output: 0,
            feature: 262,
        },
    });
    assert!(super::selection_ready(&status, "target", 10));
    assert!(!super::selection_ready(&status, "different", 10));
}

#[test]
fn read_only_retry_is_bounded_and_never_retries_after_a_failed_reopen() {
    struct State {
        reads: usize,
        reopens: usize,
    }
    let mut s = State {
        reads: 0,
        reopens: 0,
    };
    let got = super::read_with_one_reopen(
        &mut s,
        |s| {
            s.reads += 1;
            if s.reads == 1 {
                anyhow::bail!("short read")
            };
            Ok(42)
        },
        |s| {
            s.reopens += 1;
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(got, 42);
    assert_eq!((s.reads, s.reopens), (2, 1));
    let mut s = State {
        reads: 0,
        reopens: 0,
    };
    let failed: Result<()> = super::read_with_one_reopen(
        &mut s,
        |s| {
            s.reads += 1;
            anyhow::bail!("read unavailable")
        },
        |s| {
            s.reopens += 1;
            Ok(())
        },
    );
    assert!(failed.is_err());
    assert_eq!((s.reads, s.reopens), (2, 1));
    let mut s = State {
        reads: 0,
        reopens: 0,
    };
    let failed: Result<()> = super::read_with_one_reopen(
        &mut s,
        |s| {
            s.reads += 1;
            anyhow::bail!("read unavailable")
        },
        |s| {
            s.reopens += 1;
            anyhow::bail!("cannot reopen")
        },
    );
    assert!(failed.is_err());
    assert_eq!((s.reads, s.reopens), (1, 1));
}

#[test]
fn explicit_nonmacro_matrix_omits_only_the_unbacked_macro_binding() {
    let mut b = backup();
    b.original.macro_data = None;
    assert!(suite::assignment_cases(&b.original, true).is_err());
    let cases = suite::assignment_cases_without_macro_binding(&b.original).unwrap();
    assert!(
        cases
            .iter()
            .all(|c| matches!(c.change,Change::Assignment(_,v) if v[0]!=18))
    );
    for &(id, _) in crate::protocol::ACTIONS {
        if id == 18 {
            continue;
        }
        for slot in [6, 7] {
            assert!(
                cases
                    .iter()
                    .any(|c| matches!(c.change,Change::Assignment(s,v) if s==slot && v[0]==id))
                    || b.original.config.buttons[slot] == [id, 0, 0]
            );
        }
    }
    let mut io = Fake::new(&b);
    let result = suite::run(&mut io, &b, Scope::Assignments, &cases, |_, _| Ok(())).unwrap();
    assert!(result.completed && result.restoration_verified && b.original.matches(&io.state));
    assert!(options(&args(&["--mode", "plan", "--skip-macro-binding"])).is_err());
}

#[test]
fn explicit_continuation_preserves_failures_and_still_stops_if_restore_is_unconfirmed() {
    let b = backup();
    let cases = suite::assignment_cases(&b.original, false).unwrap();
    let mut io = Fake::new(&b);
    io.fail_apply.insert(1);
    let result = suite::run_continuing_after_verified_restore(
        &mut io,
        &b,
        Scope::Assignments,
        &cases,
        |_, _| Ok(()),
    )
    .unwrap();
    assert!(result.completed && result.restoration_verified && result.failure.is_some());
    assert_eq!(result.failed, 1);
    assert_eq!(result.passed, cases.len() - 1);
    assert!(b.original.matches(&io.state));
    let mut io = Fake::new(&b);
    io.fail_apply.insert(2);
    let result = suite::run_continuing_after_verified_restore(
        &mut io,
        &b,
        Scope::Assignments,
        &cases,
        |_, _| Ok(()),
    )
    .unwrap();
    assert!(!result.completed && !result.restoration_verified);
    assert_eq!(io.writes.len(), 2);
}
