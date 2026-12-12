//! Opt-in read/write/readback/restore checks. `--mode plan` never opens HID.
#[path = "../src/device.rs"]
mod device;
#[path = "../src/platform.rs"]
mod platform;
#[path = "../src/protocol.rs"]
mod protocol;
#[path = "../src/settings_read.rs"]
mod settings_read;
#[path = "support/assignment_macro_suite.rs"]
mod suite;
mod diagnostics {
    use std::{
        collections::BTreeMap,
        sync::{Mutex, OnceLock},
    };
    pub(super) fn raw() -> &'static Mutex<BTreeMap<u8, Vec<u8>>> {
        static RAW: OnceLock<Mutex<BTreeMap<u8, Vec<u8>>>> = OnceLock::new();
        RAW.get_or_init(Mutex::default)
    }
    pub fn clear_raw() {
        raw().lock().unwrap().clear();
    }
    pub fn take_raw() -> BTreeMap<u8, Vec<u8>> {
        std::mem::take(&mut *raw().lock().unwrap())
    }
    pub fn event(kind: &str, value: impl AsRef<str>) {
        println!("[{kind}] {}", value.as_ref());
    }
    pub fn packet(kind: &str, bytes: &[u8]) {
        if kind == "FEATURE_RX"
            && bytes
                .first()
                .is_some_and(|id| [4, 5, 6, 8, 9, 12].contains(id))
        {
            raw().lock().unwrap().insert(bytes[0], bytes.to_vec());
        }
        event(kind, format!("{:02X?}", bytes));
    }
}
use anyhow::{Context, Result, ensure};
use serde_json::json;
use std::{
    collections::BTreeSet,
    fs::{self, OpenOptions},
    io::Write,
    path::PathBuf,
    time::{Duration, Instant},
};
use suite::{Backup, Identity, MacroBackup, Outcome, Scope, Snapshot, Transport};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode {
    Plan,
    Backup,
    Assignments,
    Macros,
    RestoreAssignments,
    RestoreMacro,
    RestoreAll,
}
impl Mode {
    fn writes(self) -> bool {
        matches!(
            self,
            Self::Assignments
                | Self::Macros
                | Self::RestoreAssignments
                | Self::RestoreMacro
                | Self::RestoreAll
        )
    }
    fn scope(self) -> Scope {
        if matches!(self, Self::Macros | Self::RestoreMacro | Self::RestoreAll) {
            Scope::Macros
        } else {
            Scope::Assignments
        }
    }
}
#[derive(Debug)]
struct Options {
    mode: Mode,
    wired: Option<bool>,
    backup: Option<PathBuf>,
    macro_id: Option<u8>,
    all_actions: bool,
    full_buffer: bool,
    logical_writes: bool,
    skip_macro_binding: bool,
    continue_restored: bool,
}
fn options(args: &[String]) -> Result<Options> {
    let mut result = Options {
        mode: Mode::Plan,
        wired: None,
        backup: None,
        macro_id: None,
        all_actions: false,
        full_buffer: false,
        logical_writes: false,
        skip_macro_binding: false,
        continue_restored: false,
    };
    let mut mode = false;
    let mut allow = false;
    let mut seen = BTreeSet::new();
    let mut input = args.iter();
    while let Some(arg) = input.next() {
        ensure!(seen.insert(arg), "Duplicate option: {arg}");
        let mut value = || {
            input
                .next()
                .filter(|s| !s.starts_with("--"))
                .with_context(|| format!("Missing value for {arg}"))
        };
        match arg.as_str() {
            "--mode" => {
                mode = true;
                result.mode = match value()?.as_str() {
                    "plan" => Mode::Plan,
                    "backup" => Mode::Backup,
                    "assignments" => Mode::Assignments,
                    "macros" => Mode::Macros,
                    "restore-assignments" => Mode::RestoreAssignments,
                    "restore-macro" => Mode::RestoreMacro,
                    "restore-all" => Mode::RestoreAll,
                    _ => anyhow::bail!("Unknown mode"),
                };
            }
            "--transport" => {
                result.wired = Some(match value()?.as_str() {
                    "wired" => true,
                    "wireless" => false,
                    _ => anyhow::bail!("Transport must be wired or wireless"),
                })
            }
            "--backup-file" => result.backup = Some(PathBuf::from(value()?)),
            "--macro-id" => {
                result.macro_id = Some(value()?.parse().context("Macro ID must be 0–255")?)
            }
            "--allow-writes" => allow = true,
            "--all-actions" => result.all_actions = true,
            "--full-buffer" => result.full_buffer = true,
            "--logical-feature-writes" => result.logical_writes = true,
            "--skip-macro-binding" => result.skip_macro_binding = true,
            "--continue-after-verified-restore" => result.continue_restored = true,
            _ => anyhow::bail!("Unknown option: {arg}"),
        }
    }
    ensure!(
        mode,
        "Choose an explicit --mode; use --mode plan without hardware access"
    );
    ensure!(
        allow == result.mode.writes(),
        "Write modes require --allow-writes; read-only/plan modes forbid it"
    );
    ensure!(
        !result.logical_writes || (result.mode.writes() && result.wired == Some(true)),
        "Logical feature lengths are an explicit wired-write diagnostic only"
    );
    ensure!(
        !result.all_actions || matches!(result.mode, Mode::Assignments | Mode::Plan),
        "--all-actions applies only to assignments/plan"
    );
    ensure!(
        !result.full_buffer || matches!(result.mode, Mode::Macros | Mode::Plan),
        "--full-buffer applies only to macros/plan"
    );
    ensure!(
        !result.skip_macro_binding
            || (result.all_actions && matches!(result.mode, Mode::Assignments | Mode::Plan)),
        "Skipping the macro binding requires an explicit all-action assignment/plan mode"
    );
    ensure!(
        !result.continue_restored || matches!(result.mode, Mode::Assignments | Mode::Macros),
        "Continuation is only for test cases with verified restoration"
    );
    if result.mode == Mode::Plan {
        ensure!(
            result.wired.is_none() && result.backup.is_none() && result.macro_id.is_none(),
            "Plan mode accepts no device/backup arguments"
        );
    } else {
        ensure!(
            result.wired.is_some() && result.backup.is_some(),
            "Specify --transport and --backup-file"
        );
        ensure!(
            result.mode == Mode::Backup || result.macro_id.is_none(),
            "Macro ID must come from the immutable backup in write/restore modes"
        );
    }
    Ok(result)
}

struct Physical {
    _exclusive: platform::Instance,
    controller: device::Controller,
    macro_id: Option<u8>,
    identity: Identity,
    sequence: u64,
}
fn selection_ready(status: &device::Status, path: &str, previous_revision: u64) -> bool {
    status.connection_revision > previous_revision
        && status.connected.as_ref().is_some_and(|d| d.path == path)
}
fn read_with_one_reopen<T, R>(
    device: &mut T,
    read: impl Fn(&mut T) -> Result<R>,
    reopen: impl Fn(&mut T) -> Result<()>,
) -> Result<R> {
    match read(device) {
        Ok(value) => Ok(value),
        Err(first) => {
            println!("[READ_REOPEN] First read failed: {first:#}");
            reopen(device).context("Read-only channel reopen failed")?;
            read(device).context("Read still unavailable after one read-only reopen")
        }
    }
}
impl Physical {
    fn open(wired: bool, macro_id: Option<u8>) -> Result<Self> {
        let exclusive = platform::single_instance()?
            .context("Quit the tray app before physical verification")?;
        let controller = device::Controller::new_for_verification();
        let start = Instant::now();
        let candidates = loop {
            let list = controller
                .status()
                .devices
                .into_iter()
                .filter(|d| d.wired == wired)
                .collect::<Vec<_>>();
            if !list.is_empty() || start.elapsed() > Duration::from_secs(8) {
                break list;
            }
            std::thread::sleep(Duration::from_millis(50));
        };
        ensure!(
            candidates.len() == 1,
            "Expected exactly one device for this transport; disconnect other matching devices"
        );
        let target = &candidates[0];
        ensure!(
            target.pid == if wired { 0xfa55 } else { 0xfa60 },
            "Unsupported PID"
        );
        ensure!(
            target.caps.page == 0xb
                && target.caps.usage == 0
                && (59..=4096).contains(&target.caps.feature),
            "Unexpected command collection"
        );
        let previous_revision = controller.status().connection_revision;
        controller.select(Some(target.path.clone()));
        let start = Instant::now();
        while !selection_ready(&controller.status(), &target.path, previous_revision) {
            ensure!(
                start.elapsed() < Duration::from_secs(8),
                "Selected device did not open"
            );
            std::thread::sleep(Duration::from_millis(50));
        }
        Ok(Self {
            _exclusive: exclusive,
            controller,
            macro_id,
            identity: Identity {
                path: target.path.clone(),
                pid: target.pid,
                wired,
            },
            sequence: 0,
        })
    }
    fn check_identity(&self) -> Result<()> {
        ensure!(
            self.controller
                .status()
                .connected
                .as_ref()
                .is_some_and(|d| d.path == self.identity.path
                    && d.pid == self.identity.pid
                    && d.wired == self.identity.wired),
            "Selected device disconnected or changed"
        );
        Ok(())
    }
    fn reopen_worker(&mut self) -> Result<()> {
        self.check_identity()?;
        let revision = self.controller.status().connection_revision;
        self.controller.select(Some(self.identity.path.clone()));
        let start = Instant::now();
        while !selection_ready(&self.controller.status(), &self.identity.path, revision) {
            ensure!(
                start.elapsed() < Duration::from_secs(8),
                "Same-device reopen timed out"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
        Ok(())
    }
}
impl Physical {
    fn read_snapshot(&mut self, macro_id: Option<u8>) -> Result<Snapshot> {
        self.check_identity()?;
        ensure!(!self.controller.is_reading(), "Worker is busy reading");
        diagnostics::clear_raw();
        let revision = self.controller.status().read_revision;
        self.controller.read_settings();
        let start = Instant::now();
        let mut config = loop {
            let status = self.controller.status();
            if status.read_revision != revision && !status.reading {
                break status.read_config.with_context(|| status.message)?;
            }
            ensure!(
                start.elapsed() < Duration::from_secs(20),
                "Snapshot read timed out"
            );
            std::thread::sleep(Duration::from_millis(20));
        };
        // Raw core snapshots exclude the worker's retained local macro definitions.
        config.macros.clear();
        let macro_data = if let Some(id) = macro_id {
            ensure!(Some(id) == self.macro_id, "Unauthorized macro ID");
            let revision = self.controller.status().macro_revision;
            self.controller.read_macro(id);
            let start = Instant::now();
            let value = loop {
                let status = self.controller.status();
                if !self.controller.is_reading() {
                    ensure!(status.macro_revision != revision, "{}", status.message);
                    break status.read_macro.context("Missing validated macro")?;
                }
                ensure!(
                    start.elapsed() < Duration::from_secs(20),
                    "Macro read timed out"
                );
                std::thread::sleep(Duration::from_millis(20));
            };
            Some(MacroBackup {
                value,
                raw: diagnostics::raw()
                    .lock()
                    .unwrap()
                    .get(&9)
                    .context("Missing raw macro response")?
                    .clone(),
            })
        } else {
            None
        };
        let mut raw = diagnostics::take_raw();
        raw.remove(&9);
        self.check_identity()?;
        let result = Snapshot {
            identity: self.identity.clone(),
            config,
            raw,
            macro_data,
        };
        result.validate()?;
        Ok(result)
    }
}
impl Transport for Physical {
    fn snapshot(&mut self, macro_id: Option<u8>) -> Result<Snapshot> {
        read_with_one_reopen(self, |s| s.read_snapshot(macro_id), |s| s.reopen_worker())
    }
    fn apply(&mut self, config: &protocol::Config, reports: Vec<Vec<u8>>) -> Result<()> {
        self.check_identity()?;
        config.validate()?;
        ensure!(!reports.is_empty(), "Empty write batch");
        for report in &reports {
            ensure!(
                matches!(report.first(), Some(8 | 9)),
                "Only mapping and macro writes are allowed"
            );
            if report[0] == 8 {
                ensure!(
                    report.len() == 59 && report[2] == config.profile,
                    "Invalid mapping write"
                );
            } else {
                ensure!(
                    report.len() == 64 && Some(report[2]) == self.macro_id && report[3] <= 2,
                    "Invalid macro page/ID"
                );
            }
        }
        self.sequence += 1;
        let sequence = self.sequence;
        self.controller
            .apply_changes(sequence, config.clone(), reports);
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(30) {
            let status = self.controller.status();
            if let Some((id, _, ok)) = status.result {
                if id == sequence {
                    ensure!(ok, "{}", status.message);
                    self.check_identity()?;
                    return Ok(());
                }
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        anyhow::bail!(
            "Production worker write deadline exceeded; restoration must not race a running batch"
        )
    }
    fn recover_reads(&mut self) -> Result<()> {
        self.check_identity()?;
        // A fresh validated worker read clears quarantine without replaying the test payload.
        let revision = self.controller.status().read_revision;
        self.controller.read_settings();
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(20) {
            let status = self.controller.status();
            if status.read_revision != revision && !status.reading {
                ensure!(
                    status.read_config.is_some() && !status.write_blocked,
                    "{}",
                    status.message
                );
                return self.check_identity();
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        anyhow::bail!("Read recovery deadline exceeded")
    }
}

fn write_new(path: &std::path::Path, value: &impl serde::Serialize) -> Result<()> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(&serde_json::to_vec_pretty(value)?)?;
    file.sync_all()?;
    Ok(())
}
fn main() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args == ["--help"] {
        println!(
            "See docs/testing/assignments-macros.md.\nModes: plan, backup, assignments, macros, restore-assignments, restore-macro, restore-all.\nDevice modes require --transport wired|wireless --backup-file PATH.\nBackup optionally takes --macro-id 0..255. Write modes additionally require --allow-writes.\nAssignments: --all-actions [--skip-macro-binding]. Macros: --full-buffer (explicit checksum-boundary case).\nTests may use --continue-after-verified-restore; unconfirmed restoration always stops.\n--logical-feature-writes is a wired diagnostic only. No playback is triggered."
        );
        return Ok(());
    }
    let options = options(&args)?;
    if options.mode == Mode::Plan {
        println!(
            "{}",
            serde_json::to_string_pretty(
                &json!({"hardware_access":false,"assignment_actions":protocol::ACTIONS.iter().filter(|(id,_)|(options.all_actions || [5,6].contains(id)) && (!options.skip_macro_binding || *id!=18)).collect::<Vec<_>>(),"physical_slots":[6,7],"macro_cases":suite::macro_cases(7,options.full_buffer).iter().map(|c|&c.name).collect::<Vec<_>>(),"all_actions":options.all_actions,"playback":"manual only; not triggered"})
            )?
        );
        return Ok(());
    }
    let path = options.backup.as_ref().unwrap();
    if options.mode == Mode::Backup {
        ensure!(
            !path.exists(),
            "Backup already exists; never overwrite the baseline"
        );
        let mut io = Physical::open(options.wired.unwrap(), options.macro_id)?;
        let original = io.snapshot(options.macro_id)?;
        let backup = Backup {
            schema: 1,
            application_version: env!("CARGO_PKG_VERSION").into(),
            original,
        };
        backup.validate()?;
        write_new(path, &backup)?;
        println!("[BACKUP_SAVED] {} — no settings writes", path.display());
        return Ok(());
    }
    let backup: Backup = serde_json::from_slice(&fs::read(path)?)?;
    backup.validate_scope(options.mode.scope())?;
    ensure!(
        backup.original.identity.wired == options.wired.unwrap(),
        "Backup transport differs from requested transport"
    );
    let mut io = Physical::open(options.wired.unwrap(), backup.original.macro_id())?;
    if options.logical_writes {
        io.controller.use_logical_lengths_for_verification()?;
        println!("[WRITE_LENGTH_POLICY] exact logical report length");
    }
    ensure!(
        io.identity == backup.original.identity,
        "Backup belongs to a different physical path/device"
    );
    let stamp = format!(
        "{}-{}",
        chrono::Utc::now().format("%Y%m%dT%H%M%S%3fZ"),
        std::process::id()
    );
    let base = path.with_file_name(format!("run-{stamp}"));
    let mut journal = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(base.with_extension("jsonl"))?;
    let mut record = |event: &str, details: &str| -> Result<()> {
        writeln!(
            journal,
            "{}",
            json!({"at":chrono::Utc::now().to_rfc3339(),"event":event,"details":details})
        )?;
        journal.sync_all()?;
        println!("[{event}] {details}");
        Ok(())
    };
    let result = if matches!(
        options.mode,
        Mode::RestoreAssignments | Mode::RestoreMacro | Mode::RestoreAll
    ) {
        record("EXPLICIT_RESTORE_BEGIN", "immutable backup")?;
        let restoration = if options.mode == Mode::RestoreAll {
            suite::restore_all(&mut io, &backup)
        } else {
            suite::restore(&mut io, &backup, options.mode.scope())
        };
        restoration.map(|_| Outcome {
            passed: 1,
            failed: 0,
            planned: 1,
            completed: true,
            restoration_verified: true,
            failure: None,
        })
    } else {
        let cases = if options.mode == Mode::Assignments {
            if options.skip_macro_binding {
                record(
                    "SKIP",
                    "Custom macro binding: no validated macro baseline; testing all other actions",
                )?;
                suite::assignment_cases_without_macro_binding(&backup.original)?
            } else {
                suite::assignment_cases(&backup.original, options.all_actions)?
            }
        } else {
            suite::macro_cases(
                backup.original.macro_id().context("Missing macro ID")?,
                options.full_buffer,
            )
        };
        if options.continue_restored {
            suite::run_continuing_after_verified_restore(
                &mut io,
                &backup,
                options.mode.scope(),
                &cases,
                &mut record,
            )
        } else {
            suite::run(&mut io, &backup, options.mode.scope(), &cases, &mut record)
        }
    };
    let summary = match &result {
        Ok(outcome) => {
            json!({"mode":format!("{:?}",options.mode),"outcome":outcome,"physical_playback_tested":false,"custom_macro_binding_skipped":options.skip_macro_binding,"logical_feature_length_diagnostic":options.logical_writes})
        }
        Err(error) => {
            json!({"error":format!("{error:#}"),"restoration_verified":false,"physical_playback_tested":false,"custom_macro_binding_skipped":options.skip_macro_binding,"logical_feature_length_diagnostic":options.logical_writes})
        }
    };
    write_new(&base.with_extension("json"), &summary)?;
    let outcome = result?;
    ensure!(
        outcome.completed && outcome.restoration_verified && outcome.failed == 0,
        "Test stopped: {:?}",
        outcome.failure
    );
    println!(
        "[COMPLETE] {} cases; original bytes verified after every case",
        outcome.passed
    );
    Ok(())
}

#[cfg(test)]
#[path = "support/assignment_macro_tests.rs"]
mod tests;
