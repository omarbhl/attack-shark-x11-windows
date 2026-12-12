//! Bounded, local-only diagnostic logs. No telemetry or global input capture.
use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    path::PathBuf,
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicU64, Ordering},
    },
    time::Instant,
};

const MAX_BYTES: u64 = 8 * 1024 * 1024;
static LOG: OnceLock<Mutex<Log>> = OnceLock::new();
static MARKER: AtomicU64 = AtomicU64::new(0);
struct Log {
    file: Option<File>,
    path: PathBuf,
    bytes: u64,
    started: Instant,
}

pub fn folder() -> anyhow::Result<PathBuf> {
    Ok(PathBuf::from(
        std::env::var_os("LOCALAPPDATA")
            .ok_or_else(|| anyhow::anyhow!("LOCALAPPDATA is unavailable"))?,
    )
    .join("attackshark-x11-windows")
    .join("logs"))
}

pub fn init() -> anyhow::Result<()> {
    let dir = folder()?;
    fs::create_dir_all(&dir)?;
    // Only prune our own log files; preserve settings and all other directory contents.
    let mut old: Vec<_> = fs::read_dir(&dir)?
        .filter_map(Result::ok)
        .filter(|e| {
            e.file_type().is_ok_and(|t| t.is_file())
                && e.file_name()
                    .to_string_lossy()
                    .starts_with("attackshark-x11-windows-")
                && e.path().extension().is_some_and(|s| s == "log")
        })
        .collect();
    old.sort_by_key(|e| e.file_name());
    let remove = old.len().saturating_sub(9);
    for entry in old.into_iter().take(remove) {
        let _ = fs::remove_file(entry.path());
    }
    let path = dir.join(format!(
        "attackshark-x11-windows-{}-{}.log",
        chrono::Utc::now().format("%Y%m%dT%H%M%S%.3fZ"),
        std::process::id()
    ));
    let file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&path)?;
    let _ = LOG.set(Mutex::new(Log {
        file: Some(file),
        path,
        bytes: 0,
        started: Instant::now(),
    }));
    event(
        "SESSION",
        format!(
            "AttackShark X11 Windows {} target={}-{} exe={:?}",
            env!("CARGO_PKG_VERSION"),
            std::env::consts::OS,
            std::env::consts::ARCH,
            std::env::current_exe().ok()
        ),
    );
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        event("PANIC", info.to_string());
        previous(info);
    }));
    Ok(())
}

pub fn event(kind: &str, message: impl AsRef<str>) {
    let Some(log) = LOG.get() else {
        return;
    };
    let mut log = log.lock().unwrap_or_else(|e| e.into_inner());
    let line = format!(
        "{} +{:>8}ms [{kind}] {}\n",
        chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
        log.started.elapsed().as_millis(),
        message.as_ref().replace(['\r', '\n'], " ")
    );
    let result = (|| -> std::io::Result<()> {
        if log.bytes + line.len() as u64 > MAX_BYTES {
            log.file.take();
            let previous = log.path.with_extension("previous.log");
            if previous.exists() {
                fs::remove_file(&previous)?;
            }
            fs::rename(&log.path, previous)?;
            log.file = Some(File::create(&log.path)?);
            log.bytes = 0;
        }
        if let Some(file) = log.file.as_mut() {
            file.write_all(line.as_bytes())?;
            file.flush()?;
        }
        log.bytes += line.len() as u64;
        Ok(())
    })();
    if let Err(error) = result {
        eprintln!("Diagnostic log write failed: {error}");
    }
}

pub fn packet(direction: &str, bytes: &[u8]) {
    let hex = bytes
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ");
    event(direction, format!("len={} {hex}", bytes.len()));
}

pub fn marker(context: impl AsRef<str>) -> u64 {
    let id = MARKER.fetch_add(1, Ordering::Relaxed) + 1;
    event("TEST", format!("marker={id} {}", context.as_ref()));
    id
}

pub fn open_folder() -> anyhow::Result<()> {
    let dir = folder()?;
    fs::create_dir_all(&dir)?;
    event("APP", "Opening logs folder");
    std::process::Command::new("explorer.exe")
        .arg(dir)
        .spawn()?;
    Ok(())
}
