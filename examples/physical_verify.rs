//! Explicit, opt-in physical verification. Never run as part of cargo test.
#[path = "../src/device.rs"]
mod device;
#[path = "../src/platform.rs"]
mod platform;
#[path = "../src/protocol.rs"]
mod protocol;
#[path = "../src/settings_read.rs"]
mod settings_read;
mod diagnostics {
    pub fn packet(kind: &str, bytes: &[u8]) {
        event(kind, format!("len={} {:02X?}", bytes.len(), bytes));
    }
    pub fn event(kind: &str, message: impl AsRef<str>) {
        println!("[{kind}] {}", message.as_ref());
    }
}
use anyhow::{Result, ensure};
use hidapi::{HidApi, HidDevice};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    time::{Duration, Instant},
};
fn artifact_path(name: &str) -> std::path::PathBuf {
    let root = if std::env::args().any(|arg| arg == "--wired") {
        "artifacts/physical-1.8.5-wired"
    } else {
        "artifacts/physical-1.8.5"
    };
    std::path::Path::new(root).join(name)
}
struct Probe(HidDevice, RefCell<BTreeMap<u8, Vec<u8>>>);
impl settings_read::FeatureIo for Probe {
    fn send(&self, bytes: &[u8]) -> Result<()> {
        ensure!(
            bytes.first() == Some(&0xa0),
            "Read-only probe: refusing a settings write"
        );
        ensure!(
            [4, 5, 6, 8, 9, 12].contains(&bytes[1]),
            "Unsupported read target"
        );
        self.0.send_feature_report(bytes)?;
        Ok(())
    }
    fn get(&self, bytes: &mut [u8]) -> Result<usize> {
        ensure!(
            [0xa0, 4, 5, 6, 8, 9, 12].contains(&bytes[0]),
            "Unsupported GET report"
        );
        println!("[GET] id={:02X} length={}", bytes[0], bytes.len());
        let size = self.0.get_feature_report(bytes)?;
        println!("[GET_RX] {:02X?}", &bytes[..size.min(bytes.len())]);
        self.1
            .borrow_mut()
            .insert(bytes[0], bytes[..size.min(bytes.len())].to_vec());
        Ok(size)
    }
}
fn write_setting(probe: &Probe, events: &HidDevice, report: &[u8]) -> Result<bool> {
    ensure!(
        [4, 5, 6, 8, 12].contains(&report[0]),
        "Refusing unknown, macro or bootloader writes"
    );
    let expected = match report[0] {
        4 => 56,
        5 => 15,
        6 => 9,
        8 => 59,
        12 => 10,
        _ => unreachable!(),
    };
    ensure!(
        report.len() == expected && report[1] as usize == expected,
        "Invalid report length"
    );
    let mut drain = [0; 128];
    for _ in 0..64 {
        if events.read_timeout(&mut drain, 0)? == 0 {
            break;
        }
    }
    std::thread::sleep(Duration::from_millis(150));
    let mut padded = report.to_vec();
    padded.resize(134, 0);
    diagnostics::packet("SETTINGS_TX", report);
    probe.0.send_feature_report(&padded)?;
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(2) {
        let mut bytes = [0; 128];
        let n = events.read_timeout(&mut bytes, 20)?;
        if n > 0 {
            diagnostics::packet("EVENT", &bytes[..n]);
        }
        if let Some(protocol::Input::Ack(id, ok)) = protocol::parse(&bytes[..n]) {
            if id == report[0] {
                println!(
                    "[ACK] id={id:02X} accepted={ok} latency_ms={}",
                    start.elapsed().as_millis()
                );
                ensure!(ok, "Explicit rejection");
                return Ok(true);
            }
        }
    }
    println!("[ACK_MISSING] id={:02X}", report[0]);
    Ok(false)
}
fn read_snapshot(probe: &Probe) -> Result<protocol::Config> {
    // Entire transactions only; retain the original transport error in the trace.
    match settings_read::read(probe, 134) {
        Ok(config) => Ok(config),
        Err(error) => {
            println!("[READ_RETRY] {error:#}");
            std::thread::sleep(Duration::from_millis(500));
            settings_read::read(probe, 134)
        }
    }
}
fn controller_read(c: &device::Controller) -> Result<protocol::Config> {
    let revision = c.status().read_revision;
    c.read_settings();
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(15) {
        let status = c.status();
        if status.read_revision != revision && !status.reading {
            return status
                .read_config
                .ok_or_else(|| anyhow::anyhow!("{}", status.message));
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    anyhow::bail!("Controller read deadline exceeded")
}
fn controller_apply(
    c: &device::Controller,
    sequence: u64,
    config: &protocol::Config,
    id: u8,
) -> Result<()> {
    let report = if id == 12 {
        config.profile_report()
    } else {
        config.reports().into_iter().find(|r| r[0] == id).unwrap()
    };
    c.apply_changes(sequence, config.clone(), vec![report]);
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(20) {
        let status = c.status();
        if let Some((n, _, ok)) = status.result {
            if n == sequence {
                ensure!(ok, "{}", status.message);
                return Ok(());
            }
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    anyhow::bail!("Controller apply deadline exceeded")
}
fn production_tests(baseline: &protocol::Config) -> Result<()> {
    let _exclusive =
        platform::single_instance()?.ok_or_else(|| anyhow::anyhow!("OpenShark is running"))?;
    let c = device::Controller::new();
    let start = Instant::now();
    while c.status().connected.is_none() && start.elapsed() < Duration::from_secs(8) {
        std::thread::sleep(Duration::from_millis(50));
    }
    ensure!(
        controller_read(&c)?.reports() == baseline.reports(),
        "Production baseline mismatch"
    );
    let mut cases = vec![];
    for rate in [125, 250, 500, 1000] {
        let mut x = baseline.clone();
        x.polling = rate;
        cases.push((format!("polling-{rate}"), 6, x));
    }
    for dpi in [400, 800, 1600, 10000, 22000, 25000] {
        let mut x = baseline.clone();
        x.dpi[x.stage] = dpi;
        cases.push((format!("dpi-{dpi}"), 4, x));
    }
    for mode in 0..=6 {
        let mut x = baseline.clone();
        x.mode = mode;
        cases.push((format!("lighting-{mode}"), 5, x));
    }
    for debounce in [4, 8, 50] {
        let mut x = baseline.clone();
        x.debounce = debounce;
        cases.push((format!("debounce-{debounce}"), 5, x));
    }
    let tail = std::env::args().any(|arg| arg == "--production-tail");
    if std::env::args().any(|arg| arg == "--production-checksum") {
        cases.clear();
        for low in [1u8, 0] {
            let mut config = baseline.clone();
            let original_low = config.lighting_report()[12];
            let blue = config.rgb[2] as i16 + low as i16 - original_low as i16;
            ensure!(
                (0..=255).contains(&blue),
                "Cannot isolate checksum using this baseline RGB"
            );
            config.rgb[2] = blue as u8;
            ensure!(
                config.lighting_report()[12] == low,
                "Checksum isolation mismatch"
            );
            cases.push((format!("preferences-checksum-low-{low:02X}"), 5, config));
        }
    }
    if tail {
        cases.clear();
        // Physical timer probes denied subsequent reads; do not repeat or expand them.
        let mut mapping = baseline.clone();
        mapping.buttons[6] = [5, 0, 0];
        cases.push(("side-button-mapping".into(), 8, mapping));
        cases.push(("profile-preservation-noop".into(), 12, baseline.clone()));
    }
    let count = cases.len();
    let mut sequence = 1000;
    for (name, id, config) in cases {
        println!("[PRODUCTION_BEGIN] {name}");
        sequence += 1;
        let result = controller_apply(&c, sequence, &config, id).and_then(|_| {
            let current = controller_read(&c)?;
            if id == 12 {
                ensure!(
                    current.profile_report() == config.profile_report(),
                    "Profile state mismatch"
                );
            } else {
                ensure!(
                    current.reports().into_iter().find(|r| r[0] == id)
                        == config.reports().into_iter().find(|r| r[0] == id),
                    "Production readback mismatch"
                );
            }
            Ok(())
        });
        if result.is_err() {
            let old = c.status().connection_revision;
            c.select(None);
            let start = Instant::now();
            while c.status().connection_revision == old && start.elapsed() < Duration::from_secs(8)
            {
                std::thread::sleep(Duration::from_millis(50));
            }
        }
        sequence += 1;
        controller_apply(&c, sequence, baseline, id)?;
        ensure!(
            controller_read(&c)?.reports() == baseline.reports(),
            "RESTORATION UNCONFIRMED: production test {name}"
        );
        println!("[PRODUCTION_RESTORED] {name}");
        result?;
        println!("[PRODUCTION_PASS] {name}");
    }
    if tail {
        println!("[BURST_BEGIN] 20 queued DPI/polling snapshots at 20ms intervals");
        let mut final_config = baseline.clone();
        for n in 0..20 {
            final_config.polling = [125, 250, 500, 1000][n % 4];
            final_config.dpi[final_config.stage] = [400, 800, 1600][n % 3];
            sequence += 1;
            let reports = final_config
                .reports()
                .into_iter()
                .filter(|r| [4, 6].contains(&r[0]))
                .collect();
            c.apply_changes(sequence, final_config.clone(), reports);
            std::thread::sleep(Duration::from_millis(20));
        }
        let result = (|| -> Result<()> {
            let start = Instant::now();
            loop {
                if let Some((n, _, ok)) = c.status().result {
                    if n == sequence {
                        ensure!(ok, "Final burst write was not confirmed");
                        break;
                    }
                }
                ensure!(
                    start.elapsed() < Duration::from_secs(25),
                    "Burst deadline exceeded"
                );
                std::thread::sleep(Duration::from_millis(20));
            }
            ensure!(
                controller_read(&c)?.reports() == final_config.reports(),
                "Burst final settings mismatch"
            );
            Ok(())
        })();
        if result.is_err() {
            let old = c.status().connection_revision;
            c.select(None);
            let start = Instant::now();
            while c.status().connection_revision == old && start.elapsed() < Duration::from_secs(8)
            {
                std::thread::sleep(Duration::from_millis(50));
            }
        }
        for id in [4, 6] {
            sequence += 1;
            controller_apply(&c, sequence, baseline, id)?;
        }
        ensure!(
            controller_read(&c)?.reports() == baseline.reports(),
            "RESTORATION UNCONFIRMED after burst"
        );
        println!("[BURST_RESTORED] Original settings match");
        result?;
        println!("[BURST_PASS] Latest queued DPI and Hz match device readback");
    }
    println!("[PRODUCTION_ALL_PASS] {count} cases; original settings restored");
    Ok(())
}
fn save_backup(probe: &Probe, baseline: &protocol::Config) -> Result<BTreeMap<u8, Vec<u8>>> {
    use std::io::Write;
    let raw = probe.1.borrow().clone();
    for report in baseline
        .reports()
        .into_iter()
        .chain([baseline.profile_report()])
    {
        ensure!(
            raw.get(&report[0]) == Some(&report),
            "Baseline re-encoding differs from raw report {:02X}; refusing writes",
            report[0]
        );
    }
    let backup_path = artifact_path("before-writes.json");
    if backup_path.exists() {
        let saved: BTreeMap<u8, Vec<u8>> = serde_json::from_slice(&std::fs::read(&backup_path)?)?;
        ensure!(
            saved == raw,
            "Original backup differs from current state; refusing new writes"
        );
    } else {
        let mut backup = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&backup_path)?;
        backup.write_all(&serde_json::to_vec_pretty(&raw)?)?;
        backup.sync_all()?;
    }
    Ok(raw)
}
fn reversible_tests(probe: &Probe, events: &HidDevice, baseline: &protocol::Config) -> Result<()> {
    let raw = save_backup(probe, baseline)?;
    let mut cases: Vec<(String, u8, protocol::Config)> = vec![];
    let mut add = |name: &str, id: u8, edit: &dyn Fn(&mut protocol::Config)| {
        let mut c = baseline.clone();
        edit(&mut c);
        cases.push((name.into(), id, c));
    };
    for rate in [125, 250, 500, 1000] {
        add(&format!("polling-{rate}"), 6, &|c| c.polling = rate);
    }
    for dpi in [400, 800, 1600, 10000, 22000, 25000] {
        add(&format!("dpi-{dpi}"), 4, &|c| c.dpi[c.stage] = dpi);
    }
    add("dpi-stage", 4, &|c| {
        c.stage = (0..8)
            .find(|i| *i != c.stage && c.active_stages & (1 << i) != 0)
            .unwrap_or(c.stage)
    });
    add("dpi-enabled-mask", 4, &|c| c.active_stages = 1 << c.stage);
    add("stage-rgb", 4, &|c| {
        c.stage_colors[c.stage] = [40, 120, 200]
    });
    for indicator in [1, 2, 3] {
        add(&format!("indicator-{indicator}"), 4, &|c| {
            c.indicator = indicator
        });
    }
    add("angle-snap", 4, &|c| c.angle_snap = !c.angle_snap);
    add("ripple", 4, &|c| c.ripple = !c.ripple);
    for mode in 0..=6 {
        add(&format!("lighting-mode-{mode}"), 5, &|c| c.mode = mode);
    }
    add("lighting-rgb", 5, &|c| c.rgb = [40, 120, 200]);
    for brightness in [1, 8] {
        add(&format!("brightness-{brightness}"), 5, &|c| {
            c.brightness = brightness
        });
    }
    for speed in [1, 5] {
        add(&format!("speed-{speed}"), 5, &|c| c.speed = speed);
    }
    for debounce in [4, 8, 50] {
        add(&format!("debounce-{debounce}"), 5, &|c| {
            c.debounce = debounce
        });
    }
    for sleep in [0.5, 30.] {
        add(&format!("sleep-{sleep}"), 5, &|c| c.sleep = sleep);
    }
    // Deep-sleep probes caused read denial on this mouse; see the physical verification report.
    add("mapping-side-button", 8, &|c| c.buttons[6] = [5, 0, 0]);
    add("profile-preservation-noop", 12, &|_| {});
    let mut passed = 0;
    let mut failed = 0;
    for (name, id, config) in cases {
        config.validate()?;
        let report = if id == 12 {
            config.profile_report()
        } else {
            config.reports().into_iter().find(|r| r[0] == id).unwrap()
        };
        println!("[CASE_BEGIN] {name}");
        let attempt = (|| -> Result<()> {
            let ack = write_setting(probe, events, &report)?;
            read_snapshot(probe)?;
            ensure!(
                probe.1.borrow().get(&id) == Some(&report),
                "Readback does not match requested setting"
            );
            println!("[CASE_READBACK] {name} matches ack={ack}");
            Ok(())
        })();
        // Restoration is attempted even after missing ACK, transport failure or mismatch.
        let original = &raw[&id];
        println!("[RESTORE_BEGIN] {name}");
        let restore = (|| -> Result<()> {
            write_setting(probe, events, original)?;
            read_snapshot(probe)?;
            for target in [4u8, 5, 6, 8, 12] {
                ensure!(
                    probe.1.borrow().get(&target) == raw.get(&target),
                    "Restoration mismatch for {target:02X}"
                );
            }
            Ok(())
        })();
        if let Err(error) = restore {
            anyhow::bail!("RESTORATION UNCONFIRMED; stopping all writes: {error:#}");
        }
        println!("[RESTORED] {name}");
        match attempt {
            Ok(()) => {
                passed += 1;
                println!("[CASE_PASS] {name}");
            }
            Err(error) => {
                failed += 1;
                println!("[CASE_FAIL_RESTORED] {name} {error:#}");
            }
        }
    }
    println!(
        "[SUMMARY] passed={passed} failed={failed}; original settings restored and raw-byte verified after each"
    );
    Ok(())
}
fn check_mode(args: &[String]) -> Result<()> {
    let writes = [
        "--production",
        "--production-tail",
        "--reversible-settings",
        "--restore-original-preferences",
        "--production-checksum",
    ];
    let count = args
        .iter()
        .filter(|arg| writes.contains(&arg.as_str()))
        .count();
    let read_only = args.iter().any(|arg| arg == "--read-only");
    ensure!(
        (read_only && count == 0) || (!read_only && count == 1),
        "Choose --read-only OR one explicit physical write mode; never combine them"
    );
    ensure!(
        args.iter().all(|arg| writes.contains(&arg.as_str())
            || [
                "--read-only",
                "--known-reports",
                "--verify-baseline",
                "--wired"
            ]
            .contains(&arg.as_str())),
        "Unknown diagnostic argument"
    );
    ensure!(
        read_only
            || !args
                .iter()
                .any(|arg| ["--known-reports", "--verify-baseline"].contains(&arg.as_str())),
        "Read inspection options require --read-only"
    );
    ensure!(
        read_only || !args.iter().any(|arg| arg == "--wired"),
        "Wired diagnostics are read-only"
    );
    Ok(())
}
#[test]
fn diagnostic_modes_never_allow_writes_under_read_only() {
    for (args, valid) in [
        (vec!["--read-only"], true),
        (vec!["--read-only", "--verify-baseline"], true),
        (vec!["--read-only", "--wired"], true),
        (vec!["--production", "--wired"], false),
        (vec!["--production"], true),
        (vec!["--production-checksum"], true),
        (vec!["--restore-original-preferences"], true),
        (vec![], false),
        (vec!["--read-only", "--production"], false),
        (vec!["--production", "--production-tail"], false),
        (vec!["--read-only", "--unknown"], false),
        (vec!["--production-timer-verify"], false),
    ] {
        assert_eq!(
            check_mode(&args.into_iter().map(String::from).collect::<Vec<_>>()).is_ok(),
            valid
        );
    }
}
fn main() -> Result<()> {
    check_mode(&std::env::args().skip(1).collect::<Vec<_>>())?;
    let pid = if std::env::args().any(|arg| arg == "--wired") {
        0xfa55
    } else {
        0xfa60
    };
    let api = HidApi::new()?;
    let devices: Vec<_> = api
        .device_list()
        .filter(|d| d.vendor_id() == 0x1d57 && d.product_id() == pid && d.interface_number() == 2)
        .collect();
    for d in &devices {
        println!(
            "[COLLECTION] pid={:04X} page={:04X} usage={:04X} path={:?}",
            d.product_id(),
            d.usage_page(),
            d.usage(),
            d.path()
        );
    }
    let commands: Vec<_> = devices.iter().filter(|d| d.usage_page() == 0x0b).collect();
    ensure!(
        commands.len() == 1,
        "Expected one command collection; found {}",
        commands.len()
    );
    let device = commands[0].open_device(&api)?;
    let probe = Probe(device, RefCell::new(BTreeMap::new()));
    if std::env::args().any(|arg| arg == "--restore-original-preferences") {
        let saved: BTreeMap<u8, Vec<u8>> =
            serde_json::from_slice(&std::fs::read(artifact_path("before-writes.json"))?)?;
        let original = settings_read::decode_settings(
            &saved[&12],
            &saved[&4],
            &saved[&5],
            &saved[&6],
            &saved[&8],
        )?;
        ensure!(
            original.lighting_report() == saved[&5],
            "Backup preferences do not re-encode exactly"
        );
        let events = devices
            .iter()
            .find(|d| d.usage_page() == 0x0a)
            .ok_or_else(|| anyhow::anyhow!("No event collection"))?
            .open_device(&api)?;
        let result = write_setting(&probe, &events, &saved[&5]);
        println!("[ORIGINAL_RESTORE_ACK] {result:?}");
        read_snapshot(&probe)?;
        for id in [4u8, 5, 6, 8, 12] {
            ensure!(
                probe.1.borrow().get(&id) == saved.get(&id),
                "Restoration mismatch {id:02X}"
            );
        }
        println!("[ORIGINAL_RESTORED] All five settings reports match original backup");
        return Ok(());
    }
    if std::env::args().any(|arg| arg == "--known-reports") {
        use settings_read::FeatureIo;
        for (id, length, parameter) in [
            (4u8, 56u8, 1u8),
            (6, 9, 1),
            (5, 15, 1),
            (8, 59, 1),
            (12, 10, 0),
            (9, 131, 1),
        ] {
            let mut permission = vec![0; 134];
            permission[..8].copy_from_slice(&[0xa0, id, length, 0, parameter, 0, 0, 0]);
            diagnostics::packet("AUTH_TX", &permission[..8]);
            probe.send(&permission)?;
            std::thread::sleep(std::time::Duration::from_millis(250));
            let mut authorization = vec![0; 8];
            authorization[0] = 0xa0;
            match probe.get(&mut authorization) {
                Ok(n) if n >= 2 && authorization[1] == 1 => {
                    let mut report = vec![0; length as usize];
                    report[0] = id;
                    match probe.get(&mut report) {
                        Ok(_) => {}
                        Err(e) => println!("[TARGET_ERROR] id={id:02X} {e:#}"),
                    }
                }
                Ok(_) => println!("[DENIED] target={id:02X}"),
                Err(e) => println!("[AUTH_ERROR] target={id:02X} {e:#}"),
            }
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
        return Ok(());
    }
    let config = read_snapshot(&probe)?;
    if std::env::args().any(|arg| arg == "--verify-baseline") {
        let saved: BTreeMap<u8, Vec<u8>> =
            serde_json::from_slice(&std::fs::read(artifact_path("before-writes.json"))?)?;
        for id in [4u8, 5, 6, 8, 12] {
            ensure!(
                probe.1.borrow().get(&id) == saved.get(&id),
                "Original baseline mismatch for report {id:02X}"
            );
        }
        println!(
            "[BASELINE_VERIFIED] Original DPI, lighting/power/debounce, polling, mappings and profile bytes match the immutable pre-test backup"
        );
        return Ok(());
    }
    std::fs::create_dir_all(artifact_path(""))?;
    std::fs::write(
        artifact_path("baseline.json"),
        serde_json::to_vec_pretty(&config)?,
    )?;
    std::fs::write(
        artifact_path("raw-readonly.json"),
        serde_json::to_vec_pretty(&*probe.1.borrow())?,
    )?;
    println!("[PASS] Validated settings snapshot saved. No settings writes were sent.");
    if std::env::args().any(|arg| {
        arg == "--production" || arg == "--production-tail" || arg == "--production-checksum"
    }) {
        save_backup(&probe, &config)?;
        drop(probe);
        return production_tests(&config);
    }
    if std::env::args().any(|arg| arg == "--reversible-settings") {
        let event = devices
            .iter()
            .find(|d| d.usage_page() == 0x0a)
            .ok_or_else(|| anyhow::anyhow!("No event collection"))?
            .open_device(&api)?;
        reversible_tests(&probe, &event, &config)?;
    }
    Ok(())
}
