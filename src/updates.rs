//! All network and staging work runs off the GPUI and HID threads.
mod install;
#[cfg(test)]
mod tests;
use anyhow::{Context, Result, ensure};
use ring::{digest, signature};
use semver::Version;
use serde::Deserialize;
use std::{
    fs,
    io::Read,
    os::windows::process::CommandExt,
    path::Path,
    process::{Command, Stdio},
    sync::{Arc, Mutex, mpsc},
    time::{Duration, Instant},
};
use tempfile::TempDir;

const REPO: &str = "omarbhl/attack-shark-x11-windows";
const EXE: &str = "attackshark-x11-windows.exe";
const SIG: &str = "attackshark-x11-windows.exe.sig";
const VERSION: &str = env!("CARGO_PKG_VERSION");
const MAX_BYTES: u64 = 160 * 1024 * 1024;
const HIDDEN: u32 = 0x08000000;
const PUBLIC: &str = "040014D2269A39A538079D978036FE5B75F56E43C92773D8BA2A96F63240C0050F2FC45AC6BE5BAA2FBE5B2F89E00F75DC0B9D157FA24682FD5B0BF5F17C2E2D7D";
pub use install::{run_helper, startup_ready};
pub fn idle() -> bool {
    use windows::Win32::{
        System::SystemInformation::GetTickCount,
        UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO},
    };
    let mut info = LASTINPUTINFO {
        cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
        ..Default::default()
    };
    unsafe {
        GetLastInputInfo(&mut info).as_bool() && GetTickCount().wrapping_sub(info.dwTime) >= 2000
    }
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    size: u64,
    digest: Option<String>,
}
#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
    body: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Offer {
    pub version: String,
    pub summary: String,
    size: u64,
    sha: String,
}
#[cfg(all(test, feature = "ui-tests"))]
pub fn preview() -> Offer {
    Offer {
        version: "1.1.1".into(),
        summary: "Faster wireless recovery and tray improvements.".into(),
        size: 0,
        sha: String::new(),
    }
}
impl Offer {
    pub fn notes(&self) -> String {
        format!("https://github.com/{REPO}/releases/tag/v{}", self.version)
    }
    fn asset(&self, name: &str) -> String {
        format!(
            "https://github.com/{REPO}/releases/download/v{}/{name}",
            self.version
        )
    }
}

fn newer(v: &str) -> Result<bool> {
    let parsed = Version::parse(v)?;
    ensure!(
        parsed.pre.is_empty() && parsed.build.is_empty() && v.len() <= 32,
        "Expected a stable release"
    );
    Ok(parsed > Version::parse(VERSION)?)
}
fn parse(bytes: &[u8]) -> Result<Option<Offer>> {
    let release: Release = serde_json::from_slice(bytes)?;
    ensure!(
        !release.draft && !release.prerelease,
        "Expected a published stable release"
    );
    let version = release.tag_name.strip_prefix('v').context("Invalid tag")?;
    if !newer(version)? {
        return Ok(None);
    }
    let asset = |name: &str| {
        release
            .assets
            .iter()
            .find(|a| a.name == name)
            .context("Missing signed Windows release files")
    };
    let exe = asset(EXE)?;
    ensure!(
        (1..=MAX_BYTES).contains(&exe.size) && asset(SIG)?.size == 64,
        "Invalid update size"
    );
    let sha = exe
        .digest
        .as_deref()
        .and_then(|s| s.strip_prefix("sha256:"))
        .context("Missing SHA-256")?;
    ensure!(
        sha.len() == 64 && sha.bytes().all(|c| c.is_ascii_hexdigit()),
        "Invalid SHA-256"
    );
    let body = release.body.unwrap_or_default();
    let summary = body
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with('#'))
        .unwrap_or("A new stable version is available.")
        .trim_start_matches("- ")
        .chars()
        .take(100)
        .collect();
    Ok(Some(Offer {
        version: version.into(),
        summary,
        size: exe.size,
        sha: sha.into(),
    }))
}

fn hash(bytes: &[u8]) -> String {
    digest::digest(&digest::SHA256, bytes)
        .as_ref()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn signed_message(version: &str, sha: &str) -> String {
    format!("{EXE} v{version} {sha}")
}
fn verify(key: &[u8], offer: &Offer, bytes: &[u8], sig: &[u8]) -> Result<()> {
    ensure!(
        newer(&offer.version)? && bytes.len() as u64 == offer.size && hash(bytes) == offer.sha,
        "Update checksum mismatch"
    );
    signature::UnparsedPublicKey::new(&signature::ECDSA_P256_SHA256_FIXED, key)
        .verify(signed_message(&offer.version, &offer.sha).as_bytes(), sig)
        .map_err(|_| anyhow::anyhow!("Update signature rejected"))
}
fn public_key() -> Vec<u8> {
    (0..PUBLIC.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&PUBLIC[i..i + 2], 16).unwrap())
        .collect()
}

// Use Windows' own curl with its config disabled. Only fixed GitHub endpoints
// and validated stable version numbers can enter this request.
fn fetch(url: &str, limit: u64, mut progress: impl FnMut(u8)) -> Result<Vec<u8>> {
    let mut child = Command::new(install::system_curl()?)
        .creation_flags(HIDDEN)
        .args([
            "-q",
            "--fail",
            "--silent",
            "--location",
            "--max-redirs",
            "4",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--connect-timeout",
            "8",
            "--max-time",
            "120",
            "--user-agent",
            "AttackShark-X11-Updater",
            "--url",
            url,
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .context("Could not start Windows curl")?;
    let mut stream = child.stdout.take().unwrap();
    let mut bytes = Vec::new();
    let mut chunk = [0; 65536];
    let mut last = 0;
    let result = (|| -> Result<()> {
        loop {
            let n = stream.read(&mut chunk)?;
            if n == 0 {
                break;
            }
            ensure!(
                (bytes.len() + n) as u64 <= limit,
                "Oversized update response"
            );
            bytes.extend_from_slice(&chunk[..n]);
            let pct = (bytes.len() as u64 * 100 / limit) as u8;
            if pct != last {
                last = pct;
                progress(pct)
            }
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = child.kill();
    }
    let status = child.wait()?;
    result?;
    ensure!(
        status.success(),
        "Could not reach GitHub Releases. Try again later."
    );
    Ok(bytes)
}
fn download(offer: Offer, tx: &mpsc::Sender<Event>) -> Result<Event> {
    let sig = fetch(&offer.asset(SIG), 64, |_| {})?;
    let bytes = fetch(&offer.asset(EXE), offer.size, |pct| {
        let _ = tx.send(Event::Progress(pct));
    })?;
    verify(&public_key(), &offer, &bytes, &sig)?;
    let exe = std::env::current_exe()?;
    let dir = tempfile::Builder::new()
        .prefix(".x11-update-")
        .tempdir_in(exe.parent().unwrap())
        .context("Move the app to a writable folder before updating")?;
    fs::write(dir.path().join(EXE), bytes)?;
    fs::write(dir.path().join(SIG), sig)?;
    Ok(Event::Ready(dir))
}
enum Event {
    Checked(Option<Offer>),
    Progress(u8),
    Ready(TempDir),
    Error(String),
}
#[derive(Default, Clone)]
pub struct Updates {
    pub offer: Option<Offer>,
    pub progress: Option<u8>,
    pub checking: bool,
    pub error: Option<String>,
    pub last: Option<Instant>,
    next: Option<Instant>,
    manual: bool,
    rx: Option<Arc<Mutex<mpsc::Receiver<Event>>>>,
    stage: Option<Arc<Mutex<Option<TempDir>>>>,
}
impl Updates {
    pub fn busy(&self) -> bool {
        self.checking || self.progress.is_some()
    }
    fn start(&mut self, task: impl FnOnce(&mpsc::Sender<Event>) -> Result<Event> + Send + 'static) {
        let (tx, rx) = mpsc::channel();
        self.rx = Some(Arc::new(Mutex::new(rx)));
        self.error = None;
        std::thread::spawn(move || {
            let event = task(&tx).unwrap_or_else(|e| Event::Error(e.to_string()));
            let _ = tx.send(event);
        });
    }
    pub fn check(&mut self, manual: bool) {
        if self.busy() {
            return;
        }
        self.manual = manual;
        self.checking = true;
        self.next = Some(Instant::now() + Duration::from_secs(86400));
        self.start(|_| {
            let data = fetch(
                &format!("https://api.github.com/repos/{REPO}/releases/latest"),
                2_000_000,
                |_| {},
            )?;
            Ok(Event::Checked(parse(&data)?))
        });
    }
    pub fn skip(&mut self) -> Option<String> {
        if self.busy() {
            return None;
        }
        self.error = None;
        self.offer.take().map(|o| o.version)
    }
    pub fn cancel(&mut self) {
        // Dropping the receiver discards any late result, including its TempDir.
        self.rx = None;
        self.stage = None;
        self.progress = None;
    }
    pub fn download(&mut self) {
        if self.busy() {
            return;
        }
        if let Some(offer) = self.offer.clone() {
            self.progress = Some(0);
            self.start(move |tx| download(offer, tx));
        }
    }
    pub fn ready(&self) -> bool {
        self.stage.is_some()
    }
    pub fn fail(&mut self, reason: String) {
        self.stage = None;
        self.progress = None;
        self.error = Some(reason);
    }
    pub fn install(&mut self) -> Result<()> {
        let slot = self.stage.take().context("No verified update")?;
        let stage = slot
            .lock()
            .unwrap()
            .take()
            .context("Missing staged files")?;
        self.progress = None;
        install::launch(
            stage.path(),
            self.offer.as_ref().context("Missing release")?,
        )?;
        // The helper owns the staging directory after the process exits.
        let _ = stage.keep();
        Ok(())
    }
    fn due(&self, enabled: bool, now: Instant) -> bool {
        enabled && self.next.is_none_or(|t| now >= t) && !self.busy()
    }
    pub fn poll(&mut self, enabled: bool, skip: Option<&str>) -> bool {
        if !cfg!(test) && self.due(enabled, Instant::now()) {
            self.check(false)
        }
        let mut notify = false;
        while let Some(rx) = self.rx.clone() {
            let event = match rx.lock().unwrap().try_recv() {
                Ok(e) => e,
                Err(mpsc::TryRecvError::Empty) => break,
                Err(_) => Event::Error("Update worker stopped".into()),
            };
            if let Event::Progress(pct) = event {
                self.progress = Some(pct);
                continue;
            }
            self.rx = None;
            self.checking = false;
            match event {
                Event::Checked(offer) => {
                    self.last = Some(Instant::now());
                    self.offer = offer.filter(|o| self.manual || skip != Some(&o.version));
                    notify = !self.manual && enabled && self.offer.is_some();
                }
                Event::Ready(dir) => self.stage = Some(Arc::new(Mutex::new(Some(dir)))),
                Event::Error(e) => {
                    self.error = Some(e);
                    self.progress = None;
                }
                Event::Progress(_) => unreachable!(),
            }
        }
        notify
    }
}
