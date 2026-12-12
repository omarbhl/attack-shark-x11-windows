//! Shared physical-test plan and restoration workflow; exercised with simulated devices.
use crate::{
    protocol::{ACTIONS, Config, Macro, MacroAction},
    settings_read,
};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Identity {
    pub path: String,
    pub pid: u16,
    pub wired: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MacroBackup {
    pub value: Macro,
    pub raw: Vec<u8>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Snapshot {
    pub identity: Identity,
    pub config: Config,
    pub raw: BTreeMap<u8, Vec<u8>>,
    pub macro_data: Option<MacroBackup>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Backup {
    pub schema: u8,
    pub application_version: String,
    pub original: Snapshot,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scope {
    Assignments,
    Macros,
}
#[derive(Clone, Debug)]
pub enum Change {
    Assignment(usize, [u8; 3]),
    Macro(Macro),
}
#[derive(Clone, Debug)]
pub struct Case {
    pub name: String,
    pub change: Change,
}
#[derive(Debug, Serialize)]
pub struct Outcome {
    pub passed: usize,
    pub failed: usize,
    pub planned: usize,
    pub completed: bool,
    pub restoration_verified: bool,
    pub failure: Option<String>,
}
pub trait Transport {
    fn snapshot(&mut self, macro_id: Option<u8>) -> Result<Snapshot>;
    fn apply(&mut self, config: &Config, reports: Vec<Vec<u8>>) -> Result<()>;
    fn recover_reads(&mut self) -> Result<()>;
}

impl Snapshot {
    pub fn validate(&self) -> Result<()> {
        ensure!(!self.identity.path.is_empty(), "Missing device path");
        ensure!(
            self.identity.pid == if self.identity.wired { 0xfa55 } else { 0xfa60 },
            "Unsupported device identity"
        );
        ensure!(
            self.raw.len() == 5,
            "Backup must contain exactly the five core reports"
        );
        for (id, length) in [(12, 10), (4, 56), (5, 15), (6, 9), (8, 59)] {
            ensure!(
                self.raw.get(&id).is_some_and(|b| b.len() == length),
                "Missing/invalid report {id:02X}"
            );
        }
        let decoded = settings_read::decode_settings(
            &self.raw[&12],
            &self.raw[&4],
            &self.raw[&5],
            &self.raw[&6],
            &self.raw[&8],
        )?;
        ensure!(
            decoded == self.config,
            "Backup configuration disagrees with its raw reports"
        );
        if let Some(m) = &self.macro_data {
            ensure!(m.raw.len() == 131, "Invalid macro backup length");
            ensure!(
                settings_read::decode_macro(&m.raw)? == m.value,
                "Macro backup disagrees with its raw response"
            );
        }
        Ok(())
    }
    pub fn macro_id(&self) -> Option<u8> {
        self.macro_data.as_ref().map(|m| m.value.id)
    }
    pub fn matches(&self, other: &Self) -> bool {
        self.identity == other.identity
            && self.config == other.config
            && self.raw == other.raw
            && match (&self.macro_data, &other.macro_data) {
                (None, None) => true,
                (Some(a), Some(b)) => a.value == b.value && a.raw == b.raw,
                _ => false,
            }
    }
}
impl Backup {
    pub fn validate(&self) -> Result<()> {
        ensure!(self.schema == 1, "Unsupported backup schema");
        self.original.validate()
    }
    pub fn validate_scope(&self, scope: Scope) -> Result<()> {
        self.validate()?;
        if scope == Scope::Macros {
            let m = &self
                .original
                .macro_data
                .as_ref()
                .context("Read and back up a known macro ID first")?
                .value;
            ensure!(
                !self
                    .original
                    .config
                    .buttons
                    .iter()
                    .any(|slot| slot[0] == 18 && slot[2] == m.id),
                "Chosen macro ID is bound in the active bank; choose a readable unbound ID"
            );
            ensure!(
                encoded_bytes(m) <= 94,
                "Original macro uses page-2 action bytes; choose a simpler known baseline for reliable restoration"
            );
        }
        Ok(())
    }
}
pub fn encoded_bytes(m: &Macro) -> usize {
    m.actions
        .iter()
        .map(|a| if a.delay <= 1270 { 2 } else { 4 })
        .sum()
}

pub fn assignment_cases(original: &Snapshot, all: bool) -> Result<Vec<Case>> {
    assignment_cases_inner(original, all, false)
}
pub fn assignment_cases_without_macro_binding(original: &Snapshot) -> Result<Vec<Case>> {
    assignment_cases_inner(original, true, true)
}
fn assignment_cases_inner(original: &Snapshot, all: bool, skip_macro: bool) -> Result<Vec<Case>> {
    let mut cases = Vec::new();
    for slot in [6, 7] {
        for &(id, name) in ACTIONS {
            if skip_macro && id == 18 {
                continue;
            }
            if !all && ![5, 6].contains(&id) {
                continue;
            }
            let value = match id {
                17 => [id, 0, 4],
                18 => [
                    id,
                    0,
                    original
                        .macro_id()
                        .context("All-action matrix needs a backed-up macro ID for action 18")?,
                ],
                _ => [id, 0, 0],
            };
            if original.config.buttons[slot] != value {
                cases.push(Case {
                    name: format!("slot-{slot}/{name}"),
                    change: Change::Assignment(slot, value),
                });
            }
        }
    }
    Ok(cases)
}
pub fn macro_cases(id: u8, full_buffer: bool) -> Vec<Case> {
    let base = Macro {
        id,
        name: "RW test".into(),
        actions: vec![
            MacroAction {
                key: 4,
                release: false,
                delay: 100,
            },
            MacroAction {
                key: 4,
                release: true,
                delay: 100,
            },
        ],
        ..Default::default()
    };
    let mut cases = vec![Case {
        name: "fixed-once".into(),
        change: Change::Macro(base.clone()),
    }];
    for mode in [1, 2] {
        let mut m = base.clone();
        m.mode = mode;
        cases.push(Case {
            name: format!("mode-{mode}"),
            change: Change::Macro(m),
        });
    }
    for loops in [2, 255] {
        let mut m = base.clone();
        m.loops = loops;
        cases.push(Case {
            name: format!("loops-{loops}"),
            change: Change::Macro(m),
        });
    }
    for name in ["12345678901234567890", "éééééééééé"] {
        let mut m = base.clone();
        m.name = name.into();
        cases.push(Case {
            name: format!(
                "name-{}-bytes-{}",
                name.len(),
                if name.is_ascii() { "ascii" } else { "utf8" }
            ),
            change: Change::Macro(m),
        });
    }
    let mut m = base.clone();
    m.rgb = [12, 34, 56];
    cases.push(Case {
        name: "indicator-rgb".into(),
        change: Change::Macro(m),
    });
    for delay in [10, 1270, 1280, 50000] {
        let mut m = base.clone();
        for a in &mut m.actions {
            a.delay = delay;
        }
        cases.push(Case {
            name: format!("delay-{delay}"),
            change: Change::Macro(m),
        });
    }
    for bytes in [34, 36, 94, 96]
        .into_iter()
        .chain(full_buffer.then_some(100))
    {
        let mut m = base.clone();
        m.actions = (0..bytes / 2)
            .map(|i| MacroAction {
                key: 4,
                release: i % 2 == 1,
                delay: 10,
            })
            .collect();
        cases.push(Case {
            name: format!("capacity-{bytes}"),
            change: Change::Macro(m),
        });
    }
    for (label, keys) in [
        ("mouse", (0xf1..=0xf5).collect::<Vec<_>>()),
        ("modifiers", (0xe0..=0xe7).collect()),
    ] {
        let mut m = base.clone();
        m.actions = keys
            .into_iter()
            .flat_map(|key| {
                [
                    MacroAction {
                        key,
                        release: false,
                        delay: 10,
                    },
                    MacroAction {
                        key,
                        release: true,
                        delay: 10,
                    },
                ]
            })
            .collect();
        cases.push(Case {
            name: format!("{label}-usages"),
            change: Change::Macro(m),
        });
    }
    cases
}

fn desired(backup: &Backup, scope: Scope, case: &Case) -> Result<(Config, Vec<Vec<u8>>)> {
    let mut config = backup.original.config.clone();
    let reports = match &case.change {
        Change::Assignment(slot, value) => {
            ensure!(
                scope == Scope::Assignments && [6, 7].contains(slot),
                "Only side-button assignments are permitted"
            );
            ensure!(
                ACTIONS.iter().any(|(id, _)| *id == value[0]),
                "Unknown assignment action"
            );
            ensure!(
                value[0] != 18 || backup.original.macro_id() == Some(value[2]),
                "Macro binding lacks matching backup"
            );
            config.buttons[*slot] = *value;
            vec![config.buttons_report()]
        }
        Change::Macro(value) => {
            ensure!(
                scope == Scope::Macros && backup.original.macro_id() == Some(value.id),
                "Macro ID differs from backed-up ID"
            );
            let pages = value.reports()?;
            config.macros = vec![value.clone()];
            pages
        }
    };
    config.validate()?;
    Ok((config, reports))
}
fn expected_readback(backup: &Backup, case: &Case, actual: &Snapshot) -> Result<()> {
    actual.validate()?;
    ensure!(
        actual.identity == backup.original.identity,
        "Device identity changed"
    );
    let mut expected_raw = backup.original.raw.clone();
    let expected_macro = match &case.change {
        Change::Assignment(slot, value) => {
            let mut config = backup.original.config.clone();
            config.buttons[*slot] = *value;
            expected_raw.insert(8, config.buttons_report());
            backup.original.macro_data.as_ref().map(|m| &m.value)
        }
        Change::Macro(m) => Some(m),
    };
    ensure!(
        actual.raw == expected_raw,
        "Core readback mismatch or unrelated setting changed"
    );
    ensure!(
        actual.macro_data.as_ref().map(|m| &m.value) == expected_macro,
        "Macro readback mismatch"
    );
    Ok(())
}
pub fn restore(io: &mut impl Transport, backup: &Backup, scope: Scope) -> Result<()> {
    backup.validate_scope(scope)?;
    io.recover_reads()
        .context("Cannot recover reads before restoration")?;
    let current = io.snapshot(None)?;
    current.validate()?;
    ensure!(
        current.identity == backup.original.identity
            && current.config.profile == backup.original.config.profile,
        "Device/profile changed; refusing restoration on another target"
    );
    for id in [4, 5, 6, 8, 12] {
        if scope == Scope::Assignments && id == 8 {
            continue;
        }
        ensure!(
            current.raw.get(&id) == backup.original.raw.get(&id),
            "Unrelated report {id:02X} changed; inspect before restoring"
        );
    }
    let mut config = backup.original.config.clone();
    let reports = if scope == Scope::Assignments {
        vec![backup.original.raw[&8].clone()]
    } else {
        let m = backup.original.macro_data.as_ref().unwrap().value.clone();
        let pages = m.reports()?;
        config.macros = vec![m];
        pages
    };
    io.apply(&config, reports)
        .context("Restoration write was not acknowledged")?;
    let actual = io.snapshot(backup.original.macro_id())?;
    actual.validate()?;
    ensure!(
        backup.original.matches(&actual),
        "Restoration readback differs from the immutable backup"
    );
    Ok(())
}

/// Manual playback can change both groups. Unbind first, then restore the macro.
pub fn restore_all(io: &mut impl Transport, backup: &Backup) -> Result<()> {
    backup.validate_scope(Scope::Macros)?;
    io.recover_reads()?;
    let current = io.snapshot(None)?;
    current.validate()?;
    ensure!(
        current.identity == backup.original.identity
            && current.config.profile == backup.original.config.profile,
        "Device/profile changed"
    );
    for id in [4, 5, 6, 12] {
        ensure!(
            current.raw.get(&id) == backup.original.raw.get(&id),
            "Unrelated report {id:02X} changed"
        );
    }
    io.apply(
        &backup.original.config,
        vec![backup.original.raw[&8].clone()],
    )?;
    let unbound = io.snapshot(None)?;
    unbound.validate()?;
    ensure!(
        unbound.identity == backup.original.identity && unbound.raw == backup.original.raw,
        "Original mappings were not restored; macro restore blocked"
    );
    let mut config = backup.original.config.clone();
    let m = backup.original.macro_data.as_ref().unwrap().value.clone();
    let pages = m.reports()?;
    config.macros = vec![m];
    io.apply(&config, pages)?;
    let final_state = io.snapshot(backup.original.macro_id())?;
    final_state.validate()?;
    ensure!(
        backup.original.matches(&final_state),
        "Combined restoration remains unconfirmed"
    );
    Ok(())
}

pub fn run(
    io: &mut impl Transport,
    backup: &Backup,
    scope: Scope,
    cases: &[Case],
    record: impl FnMut(&str, &str) -> Result<()>,
) -> Result<Outcome> {
    run_inner(io, backup, scope, cases, false, record)
}
pub fn run_continuing_after_verified_restore(
    io: &mut impl Transport,
    backup: &Backup,
    scope: Scope,
    cases: &[Case],
    record: impl FnMut(&str, &str) -> Result<()>,
) -> Result<Outcome> {
    run_inner(io, backup, scope, cases, true, record)
}
fn run_inner(
    io: &mut impl Transport,
    backup: &Backup,
    scope: Scope,
    cases: &[Case],
    continue_restored: bool,
    mut record: impl FnMut(&str, &str) -> Result<()>,
) -> Result<Outcome> {
    backup.validate_scope(scope)?;
    for case in cases {
        desired(backup, scope, case)?;
    }
    let current = io.snapshot(backup.original.macro_id())?;
    current.validate()?;
    ensure!(
        backup.original.matches(&current),
        "Current device data differs from backup; no writes permitted"
    );
    let mut result = Outcome {
        passed: 0,
        failed: 0,
        planned: cases.len(),
        completed: false,
        restoration_verified: true,
        failure: None,
    };
    for case in cases {
        let (config, reports) = desired(backup, scope, case)?;
        record("WRITE_BEGIN", &case.name)?;
        let attempt = io
            .apply(&config, reports)
            .and_then(|_| io.snapshot(backup.original.macro_id()))
            .and_then(|actual| expected_readback(backup, case, &actual));
        // A failed write can have partially reached firmware; restore once even on failure.
        let restored = restore(io, backup, scope);
        if let Err(error) = restored {
            let message = format!("RESTORATION UNCONFIRMED after {}: {error:#}", case.name);
            let _ = record("RESTORATION_UNCONFIRMED", &message);
            result.restoration_verified = false;
            result.failed += 1;
            result.failure = Some(message);
            return Ok(result);
        }
        record("RESTORED_VERIFIED", &case.name)?;
        if let Err(error) = attempt {
            let message = format!("{}: {error:#}", case.name);
            record("FAIL_RESTORED", &message)?;
            result.failed += 1;
            result.failure.get_or_insert(message);
            if continue_restored {
                continue;
            } else {
                return Ok(result);
            }
        }
        result.passed += 1;
        record("PASS", &case.name)?;
    }
    result.completed = true;
    Ok(result)
}
