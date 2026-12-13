use crate::protocol::{self, Config, Input};
#[path = "playback.rs"]
pub(crate) mod playback;
use hidapi::{HidApi, HidDevice};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Debug)]
pub struct DeviceEntry {
    pub path: String,
    pub name: String,
    pub wired: bool,
    pub pid: u16,
    pub caps: crate::platform::HidCapabilities,
}
#[derive(Clone, Default, Debug)]
pub struct RecoveryStats {
    pub timeouts: u64,
    pub verified: u64,
    pub retries: u64,
    pub reopens: u64,
    pub unexpected: u64,
    pub unresolved: u64,
}
#[derive(Clone, Default, Debug)]
pub struct Status {
    pub recovery: RecoveryStats,
    pub devices: Vec<DeviceEntry>,
    pub connection_revision: u64,
    pub connected: Option<DeviceEntry>,
    pub battery: Option<u8>,
    pub battery_state: Option<u8>,
    pub battery_seen: Option<Instant>,
    pub battery_unchanged_since: Option<Instant>,
    pub hardware_stage: Option<usize>,
    pub stage_revision: u64,
    pub message: String,
    pub result: Option<(u64, Config, bool)>,
    pub log: Vec<String>,
    pub hardware_profile: Option<u8>,
    pub profile_revision: u64,
    pub read_config: Option<Config>,
    pub read_revision: u64,
    pub reading: bool,
    pub write_blocked: bool,
    pub read_macro: Option<crate::protocol::Macro>,
    pub macro_revision: u64,
}
struct Shared {
    player: playback::Player,
    verification_only: bool,
    verification_logical_writes: bool,
    status: Status,
    job: Option<(u64, Config, Vec<Vec<u8>>)>,
    selection: Option<String>,
    selection_changed: bool,
    read: Option<(u8, u8)>,
    reopen_for_read: bool,
    read_macro: Option<u8>,
}
#[derive(Clone)]
pub struct Controller {
    worker: Arc<Worker>,
}
struct Worker {
    shared: Arc<Mutex<Shared>>,
    stop: Arc<AtomicBool>,
    thread: Option<thread::JoinHandle<()>>,
}
impl Controller {
    #[cfg(test)]
    pub(crate) fn take_recovery_read(&self) -> Option<bool> {
        let mut s = self.worker.shared.lock().unwrap();
        assert_eq!(s.read.take()?, (0, 0));
        s.status.reading = false;
        Some(std::mem::take(&mut s.reopen_for_read))
    }
    #[cfg(test)]
    pub(crate) fn take_test_job(&self) -> Option<(u64, Config, Vec<Vec<u8>>)> {
        self.worker.shared.lock().unwrap().job.take()
    }
    pub fn new() -> Self {
        Self::start(false)
    }
    fn start(verification_only: bool) -> Self {
        let shared = Arc::new(Mutex::new(Shared {
            player: Default::default(),
            verification_only,
            verification_logical_writes: false,
            status: Status {
                message: "Searching for Attack Shark X11…".into(),
                ..Status::default()
            },
            job: None,
            selection: None,
            selection_changed: false,
            read: None,
            reopen_for_read: false,
            read_macro: None,
        }));
        let stop = Arc::new(AtomicBool::new(false));
        let s = shared.clone();
        let t = stop.clone();
        #[cfg(not(test))]
        let thread = Some(thread::spawn(move || run(s, t)));
        #[cfg(test)]
        let thread = {
            let _ = (s, t);
            None
        };
        Self {
            worker: Arc::new(Worker {
                shared,
                stop,
                thread,
            }),
        }
    }
    pub fn status(&self) -> Status {
        self.worker
            .shared
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .status
            .clone()
    }
    pub fn configure_playback(&self, config: Option<&Config>) {
        self.worker
            .shared
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .player
            .configure(config);
    }
    /// Diagnostic worker: no background lighting or unrelated setting writes.
    #[allow(dead_code)]
    pub fn new_for_verification() -> Self {
        Self::start(true)
    }
    #[allow(dead_code)]
    pub fn use_logical_lengths_for_verification(&self) -> anyhow::Result<()> {
        let mut shared = self.worker.shared.lock().unwrap();
        anyhow::ensure!(
            shared.verification_only,
            "Logical-length diagnostic requires the verification worker"
        );
        shared.verification_logical_writes = true;
        Ok(())
    }
    pub fn apply_changes(&self, id: u64, config: Config, reports: Vec<Vec<u8>>) {
        crate::diagnostics::event(
            "APPLY",
            format!(
                "queued batch={id} reports={:?}",
                reports.iter().map(|r| r[0]).collect::<Vec<_>>()
            ),
        );
        let mut shared = self.worker.shared.lock().unwrap_or_else(|e| e.into_inner());
        let mut pending = shared
            .job
            .take()
            .map(|(_, _, reports)| reports)
            .unwrap_or_default();
        for report in reports {
            let key = |r: &Vec<u8>| {
                (
                    r[0],
                    if r[0] == 9 { r[2] } else { 0 },
                    if r[0] == 9 { r[3] } else { 0 },
                )
            };
            pending.retain(|old| key(old) != key(&report));
            pending.push(report);
        }
        pending.sort_by_key(|r| match r[0] {
            12 => (0, 0, 0),
            4 => (1, 0, 0),
            5 => (2, 0, 0),
            6 => (3, 0, 0),
            9 => (4, r[2], r[3]),
            _ => (5, 0, 0),
        });
        shared.job = Some((id, config, pending));
    }
    pub fn read_settings(&self) {
        let mut shared = self.worker.shared.lock().unwrap_or_else(|e| e.into_inner());
        shared.reopen_for_read = false;
        shared.job = None;
        shared.read = Some((0, 0));
        shared.status.reading = true;
    }
    pub fn recover_settings(&self, reopen: bool) -> bool {
        let mut s = self.worker.shared.lock().unwrap_or_else(|e| e.into_inner());
        if s.verification_only
            || s.selection_changed
            || s.status.reading
            || s.job.is_some()
            || s.read.is_some()
            || s.read_macro.is_some()
        {
            return false;
        }
        s.reopen_for_read = reopen;
        s.read = Some((0, 0));
        s.status.reading = true;
        true
    }
    pub fn is_reading(&self) -> bool {
        let s = self.worker.shared.lock().unwrap_or_else(|e| e.into_inner());
        s.status.reading || s.read.is_some() || s.read_macro.is_some()
    }
    pub fn update_busy(&self) -> bool {
        let s = self.worker.shared.lock().unwrap_or_else(|e| e.into_inner());
        s.player.playing()
            || s.selection_changed
            || s.job.is_some()
            || s.status.reading
            || s.read.is_some()
            || s.read_macro.is_some()
    }
    pub fn select_profile(&self, profile: u8, count: u8) {
        let mut shared = self.worker.shared.lock().unwrap_or_else(|e| e.into_inner());
        shared.job = None;
        shared.read = Some((profile, count));
        shared.status.reading = true;
    }
    pub fn read_macro(&self, id: u8) {
        let mut shared = self.worker.shared.lock().unwrap_or_else(|e| e.into_inner());
        shared.read_macro = Some(id);
        shared.status.reading = true;
    }
    pub fn select(&self, path: Option<String>) {
        crate::diagnostics::event("DEVICE", format!("Selection requested: {path:?}"));
        let mut s = self.worker.shared.lock().unwrap_or_else(|e| e.into_inner());
        s.selection = path;
        s.selection_changed = true;
        s.reopen_for_read = false;
        s.job = None;
        s.read = None;
        s.read_macro = None;
        s.status.reading = false;
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        crate::diagnostics::event("DEVICE", "Stopping HID worker");
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}
fn change(s: &Arc<Mutex<Shared>>, f: impl FnOnce(&mut Status)) {
    f(&mut s.lock().unwrap_or_else(|e| e.into_inner()).status);
}
fn message(s: &Arc<Mutex<Shared>>, m: String) {
    crate::diagnostics::event("DEVICE", &m);
    change(s, |v| {
        v.message = m.clone();
        v.log.push(m);
        if v.log.len() > 60 {
            v.log.remove(0);
        }
    });
}
fn incoming(s: &Arc<Mutex<Shared>>, input: Input) {
    if let Input::Button(slot, down) = input {
        let mut shared = s.lock().unwrap_or_else(|e| e.into_inner());
        if !down
            || (!shared.status.reading && !shared.selection_changed && !shared.status.write_blocked)
        {
            shared.player.event(slot, down);
        }
        return;
    }
    if matches!(input, Input::Profile(_)) {
        s.lock()
            .unwrap_or_else(|e| e.into_inner())
            .player
            .configure(None);
    }
    change(s, |v| match input {
        Input::Battery(p, state) => {
            if v.battery != Some(p) || v.battery_state != Some(state) {
                v.battery_unchanged_since = Some(Instant::now());
            }
            v.battery = Some(p);
            v.battery_state = Some(state);
            v.battery_seen = Some(Instant::now());
        }
        Input::Stage(stage) => {
            v.hardware_stage = Some(stage);
            v.stage_revision += 1;
        }
        Input::Profile(profile) => {
            v.hardware_profile = Some(profile);
            v.profile_revision += 1;
            v.write_blocked = true;
        }
        Input::Ack(_, _) | Input::Button(..) => {}
    });
}
fn received(bytes: &[u8]) -> Option<Input> {
    if bytes.is_empty() {
        return None;
    }
    crate::diagnostics::packet("RX", bytes);
    let input = protocol::parse(bytes);
    crate::diagnostics::event("PARSE", format!("{input:?}"));
    input
}
struct Link {
    channels: std::cell::RefCell<Option<HidChannels>>,
    info: DeviceEntry,
    feature_len: usize,
    last_ack: std::cell::Cell<Option<Instant>>,
}
struct HidChannels {
    device: HidDevice,
    readers: Vec<(String, HidDevice)>,
}
// This boundary lets tests drive the production ACK loop without opening a mouse.
trait CommandIo {
    fn wired(&self) -> bool;
    fn feature_len(&self) -> usize;
    fn last_ack(&self) -> Option<Instant>;
    fn set_last_ack(&self, at: Instant);
    fn write(&self, report: &[u8]) -> anyhow::Result<()>;
    fn read(&self, bytes: &mut [u8], wait: bool) -> anyhow::Result<usize>;
    fn recover(&self) -> anyhow::Result<()>;
    fn verify_setting(&self, report: &[u8]) -> anyhow::Result<bool>;
    fn now(&self) -> Instant {
        Instant::now()
    }
    fn pause(&self, duration: Duration) {
        thread::sleep(duration);
    }
}
impl CommandIo for Link {
    fn wired(&self) -> bool {
        self.info.wired
    }
    fn feature_len(&self) -> usize {
        self.feature_len
    }
    fn last_ack(&self) -> Option<Instant> {
        self.last_ack.get()
    }
    fn set_last_ack(&self, at: Instant) {
        self.last_ack.set(Some(at));
    }
    fn write(&self, report: &[u8]) -> anyhow::Result<()> {
        let channels = self.channels.borrow();
        let channels = channels
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("HID channels are closed"))?;
        Ok(channels.device.send_feature_report(report)?)
    }
    fn read(&self, bytes: &mut [u8], wait: bool) -> anyhow::Result<usize> {
        read_input(self, bytes, wait)
    }
    fn verify_setting(&self, report: &[u8]) -> anyhow::Result<bool> {
        crate::settings_read::matches_setting(self, self.feature_len, report)
    }
    fn recover(&self) -> anyhow::Result<()> {
        let reader_paths: Vec<_> = self
            .channels
            .borrow()
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("HID channels are closed"))?
            .readers
            .iter()
            .map(|(path, _)| path.clone())
            .collect();
        // Close both collections before reopening the exact same device, as Device/reconnect does.
        self.channels.borrow_mut().take();
        self.last_ack.set(None);
        let api = HidApi::new()?;
        let device = open_path(&api, &self.info.path)
            .ok_or_else(|| anyhow::anyhow!("Could not reopen the configuration channel"))?;
        let mut readers = Vec::new();
        for path in reader_paths {
            let reader = open_path(&api, &path)
                .ok_or_else(|| anyhow::anyhow!("Could not reopen the telemetry channel"))?;
            readers.push((path, reader));
        }
        *self.channels.borrow_mut() = Some(HidChannels { device, readers });
        self.pause(Duration::from_millis(150));
        crate::diagnostics::event(
            "RECOVERY",
            "Same-device HID channels reopened; validated readback or firmware ACK is still required",
        );
        Ok(())
    }
}
impl crate::settings_read::FeatureIo for Link {
    fn send(&self, bytes: &[u8]) -> anyhow::Result<()> {
        self.write(bytes)
    }
    fn get(&self, bytes: &mut [u8]) -> anyhow::Result<usize> {
        let channels = self.channels.borrow();
        let channels = channels
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("HID channels are closed"))?;
        Ok(channels.device.get_feature_report(bytes)?)
    }
}
// Windows names sibling top-level collections separately. Match both USB identity
// and the parent instance; never collect telemetry from a second physical mouse.
fn physical_key(path: &str) -> String {
    let path = path.to_ascii_lowercase();
    let parts: Vec<_> = path.split('#').collect();
    if parts.len() < 3 {
        return path.to_ascii_lowercase();
    }
    let id = parts[1].split("&col").next().unwrap_or(parts[1]);
    let parent = parts[2]
        .rsplit_once('&')
        .map(|(p, _)| p)
        .unwrap_or(parts[2]);
    format!("{id}#{parent}").to_ascii_lowercase()
}
fn open_path(api: &HidApi, path: &str) -> Option<HidDevice> {
    std::ffi::CString::new(path.as_bytes()).ok().and_then(|p| {
        api.open_path(&p)
            .inspect_err(|e| {
                crate::diagnostics::event("ERROR", format!("HID open path={path} failed: {e}"))
            })
            .ok()
    })
}
fn is_telemetry(caps: crate::platform::HidCapabilities) -> bool {
    caps.input > 0
        && (caps.page >= 0xff00
            || caps.feature > 0
            || (caps.page == 0x000a && caps.usage == 0 && caps.input == 5))
}
fn read_input(link: &Link, buffer: &mut [u8], wait: bool) -> anyhow::Result<usize> {
    let channels = link.channels.borrow();
    let channels = channels
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("HID channels are closed"))?;
    if link.info.caps.input > 0 {
        let n = channels.device.read_timeout(buffer, 0)?;
        if n > 0 {
            crate::diagnostics::event("RX_SOURCE", &link.info.path);
            return Ok(n);
        }
    }
    for (path, device) in &channels.readers {
        let n = device.read_timeout(buffer, 0)?;
        if n > 0 {
            crate::diagnostics::event("RX_SOURCE", path);
            return Ok(n);
        }
    }
    if wait {
        thread::sleep(Duration::from_millis(10));
    }
    Ok(0)
}
fn sync_on_connect(shared: &mut Shared) {
    if !shared.verification_only && !shared.selection_changed && shared.read.is_none() {
        shared.read = Some((0, 0));
        shared.status.reading = true;
    }
}

fn run(s: Arc<Mutex<Shared>>, stop: Arc<AtomicBool>) {
    crate::diagnostics::event("DEVICE", "HID worker started");
    let mut api = match HidApi::new() {
        Ok(v) => v,
        Err(e) => {
            message(&s, format!("HID initialization failed: {e}"));
            return;
        }
    };
    let mut link: Option<Link> = None;
    let mut scan = Instant::now() - Duration::from_secs(2);
    let mut lighting: Option<(Instant, Config)> = None;
    let mut last_config: Option<Config> = None;
    let mut last_stage = 0;
    let mut quarantine = false;
    let mut last_discovery = String::new();
    while !stop.load(Ordering::Relaxed) {
        let forced = {
            let mut sh = s.lock().unwrap_or_else(|e| e.into_inner());
            let f = sh.selection_changed;
            if f || sh.status.connected.is_none() || sh.status.reading || sh.job.is_some() {
                sh.player.configure(None);
            }
            sh.selection_changed = false;
            f
        };
        if forced {
            change(&s, |v| {
                v.connected = None;
                v.connection_revision += 1;
                v.result = None;
                v.battery_seen = None;
                v.battery = None;
                v.battery_state = None;
                v.hardware_stage = None;
                v.hardware_profile = None;
                v.write_blocked = false;
            });
            link = None;
            quarantine = false;
            lighting = None;
            last_config = None;
        }
        if scan.elapsed() >= Duration::from_secs(2) || forced {
            scan = Instant::now();
            if let Err(e) = api.refresh_devices() {
                message(&s, format!("Discovery failed: {e}"));
            }
            let mut devices: Vec<_> = api
                .device_list()
                .filter(|d| {
                    d.vendor_id() == 0x1d57
                        && [0xfa60, 0xfa55].contains(&d.product_id())
                        && d.interface_number() == 2
                })
                .filter_map(|d| {
                    let path = d.path().to_string_lossy().into_owned();
                    let caps = match crate::platform::capabilities(&path) {
                        Ok(v) => v,
                        Err(e) => {
                            crate::diagnostics::event(
                                "DESCRIPTOR_ERROR",
                                format!("path={path} {e}"),
                            );
                            return None;
                        }
                    };
                    Some(DeviceEntry {
                        path,
                        name: if d.product_id() == 0xfa60 {
                            "Attack Shark X11 · 2.4 GHz".into()
                        } else {
                            "Attack Shark X11 · USB".into()
                        },
                        wired: d.product_id() != 0xfa60,
                        pid: d.product_id(),
                        caps,
                    })
                })
                .collect();
            devices.sort_by_key(|d| (!d.wired, std::cmp::Reverse(d.caps.feature), d.path.clone()));
            let discovered = format!("{} matching collections: {devices:?}", devices.len());
            if discovered != last_discovery || forced {
                crate::diagnostics::event("DISCOVERY", &discovered);
                for d in &devices {
                    crate::diagnostics::event(
                        "COLLECTION",
                        format!(
                            "pid={:04X} usage_page={:04X} usage={:04X} input_len={} output_len={} feature_len={} path={}",
                            d.pid,
                            d.caps.page,
                            d.caps.usage,
                            d.caps.input,
                            d.caps.output,
                            d.caps.feature,
                            d.path
                        ),
                    );
                }
                last_discovery = discovered;
            }
            let selected = s
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .selection
                .clone();
            let target = devices
                .iter()
                .find(|d| d.caps.feature > 0 && selected.as_ref().is_none_or(|p| p == &d.path))
                .cloned();
            change(&s, |v| {
                v.devices = devices
                    .iter()
                    .filter(|d| d.caps.feature > 0)
                    .cloned()
                    .collect()
            });
            let differs = link.as_ref().map(|l| &l.info.path) != target.as_ref().map(|d| &d.path);
            if link.is_none() && target.is_none() {
                let reason = if devices.is_empty() {
                    "Mouse not found. Connect USB or the 2.4 GHz receiver."
                } else {
                    "Receiver found, but no configuration Feature Report collection is available. See logs."
                };
                if s.lock().unwrap_or_else(|e| e.into_inner()).status.message != reason {
                    message(&s, reason.into());
                }
            }
            if differs {
                quarantine = false;
                link = None;
                lighting = None;
                last_config = None;
                change(&s, |v| {
                    v.connected = None;
                    v.battery = None;
                    v.battery_state = None;
                    v.battery_seen = None;
                    v.hardware_stage = None;
                    v.hardware_profile = None;
                    v.write_blocked = false;
                    v.result = None;
                });
                if let Some(info) = target {
                    let opened = open_path(&api, &info.path);
                    if let Some(device) = opened {
                        if let Some(metadata) = api
                            .device_list()
                            .find(|d| d.path().to_string_lossy() == info.path)
                        {
                            crate::diagnostics::event(
                                "DEVICE_IDENTITY",
                                format!(
                                    "product={:?} manufacturer={:?} release={:04X}",
                                    metadata.product_string(),
                                    metadata.manufacturer_string(),
                                    metadata.release_number()
                                ),
                            );
                        }
                        let feature_len = info.caps.feature as usize;
                        let key = physical_key(&info.path);
                        let readers: Vec<_> = devices
                            .iter()
                            .filter(|d| {
                                d.path != info.path
                                    // This X11 declares its five-byte report-3 input
                                    // on Ordinal page 0x000A, not a vendor usage page.
                                    && is_telemetry(d.caps)
                                    && physical_key(&d.path) == key
                            })
                            .filter_map(|d| {
                                open_path(&api, &d.path).map(|device| (d.path.clone(), device))
                            })
                            .collect();
                        crate::diagnostics::event(
                            "READERS",
                            format!(
                                "configuration_input_len={} telemetry_collections={:?}",
                                info.caps.input,
                                readers.iter().map(|(p, _)| p).collect::<Vec<_>>()
                            ),
                        );
                        crate::diagnostics::event(
                            "DESCRIPTOR",
                            format!(
                                "vid=1D57 pid={:04X} interface=2 feature_len={feature_len} path={}",
                                info.pid, info.path
                            ),
                        );
                        {
                            let mut shared = s.lock().unwrap_or_else(|e| e.into_inner());
                            shared.status.connected = Some(info.clone());
                            shared.status.connection_revision += 1;
                            sync_on_connect(&mut shared);
                        }
                        message(&s, format!("Connected: {}", info.name));
                        link = Some(Link {
                            channels: std::cell::RefCell::new(Some(HidChannels {
                                device,
                                readers,
                            })),
                            info,
                            feature_len,
                            last_ack: std::cell::Cell::new(None),
                        });
                    } else {
                        message(&s,"Cannot open configuration interface. Check permissions and other mouse software.".into());
                    }
                } else {
                    message(
                        &s,
                        "Mouse not found. Connect USB or the 2.4 GHz receiver.".into(),
                    );
                }
            }
        }
        let (read, reopen) = {
            let mut sh = s.lock().unwrap_or_else(|e| e.into_inner());
            (sh.read.take(), std::mem::take(&mut sh.reopen_for_read))
        };
        if let Some((profile, count)) = read {
            lighting = None;
            let result = (|| -> anyhow::Result<Config> {
                let l = link
                    .as_ref()
                    .ok_or_else(|| anyhow::anyhow!("Connect the mouse first"))?;
                if profile > 0 {
                    anyhow::ensure!(
                        !quarantine,
                        "Read current settings or reconnect before switching profiles after an unconfirmed write"
                    );
                    anyhow::ensure!(
                        (1..=5).contains(&profile) && profile <= count && count <= 5,
                        "Device profiles must be 1–5"
                    );
                    // Selecting a slot must never silently change the number of banks.
                    let header = crate::settings_read::profile_header(l, l.feature_len)?;
                    anyhow::ensure!(
                        header[4] == count,
                        "Slot count changed. Read mouse settings before switching"
                    );
                    if header[2] != profile {
                        if let Err(error) = send(
                            l,
                            &[12, 10, profile, !profile, count, !count, 0, 0, 0, 0],
                            &s,
                            &stop,
                            0,
                        ) {
                            if !error.is::<AckTimeout>() {
                                return Err(error);
                            }
                            crate::diagnostics::event(
                                "PROFILE",
                                "Missing switch ACK, verifying the requested bank without replay",
                            );
                        }
                    }
                }
                if reopen && profile == 0 {
                    change(&s, |v| v.recovery.reopens += 1);
                    l.recover()?;
                }
                let config = read_with_recovery(l, &s, &stop, || {
                    crate::settings_read::read(l, l.feature_len)
                })?;
                if profile != 0 && config.profile != profile {
                    return Err(crate::settings_read::WrongSlot(config.profile, profile).into());
                }
                Ok(config)
            })();
            match result {
                Ok(config) => {
                    let mut config = config;
                    if let Some(previous) = last_config.as_ref() {
                        config.macros = previous.macros.clone();
                    }
                    last_config = Some(config.clone());
                    quarantine = false;
                    change(&s, |status| {
                        status.hardware_profile = Some(config.profile);
                        status.hardware_stage = None;
                        status.read_config = Some(config);
                        status.result = None;
                        status.write_blocked = false;
                        status.reading = false;
                        status.read_revision += 1;
                    });
                    message(&s, "Settings read from mouse".into());
                }
                Err(error) => {
                    if link.is_some()
                        || profile > 0
                        || error.is::<crate::settings_read::InvalidSettings>()
                        || s.lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .status
                            .write_blocked
                    {
                        quarantine = true;
                        last_config = None;
                    }
                    change(&s, |status| {
                        status.read_config = None;
                        status.write_blocked = quarantine;
                        status.reading = false;
                        status.read_revision += 1;
                    });
                    message(&s, format!("Could not read mouse settings: {error:#}"));
                }
            }
        }
        let macro_id = s
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .read_macro
            .take();
        if let Some(id) = macro_id {
            let result = link
                .as_ref()
                .ok_or_else(|| anyhow::anyhow!("Connect the mouse first"))
                .and_then(|l| {
                    read_with_recovery(l, &s, &stop, || {
                        crate::settings_read::read_macro(l, l.feature_len, id)
                    })
                });
            match result {
                Ok(m) => change(&s, |status| {
                    status.read_macro = Some(m);
                    status.macro_revision += 1;
                }),
                Err(e) => message(&s, format!("Could not read macro: {e:#}")),
            }
            change(&s, |status| status.reading = false);
        }
        let job = s.lock().unwrap_or_else(|e| e.into_inner()).job.take();
        if let Some((id, config, reports)) = job {
            let batch_started = Instant::now();
            crate::diagnostics::event("BATCH", format!("begin id={id} config={config:?}"));
            lighting = None;
            let mut failed_macro = None;
            let result = config.validate().and_then(|_| {
                let l = link
                    .as_ref()
                    .ok_or_else(|| anyhow::anyhow!("No connected mouse"))?;
                if quarantine {
                    anyhow::bail!("Reconnect before retrying an unconfirmed write");
                }
                // Reconnecting loses all knowledge of the active slot. Never trust
                // the saved PC slot for the first batch on a fresh HID connection.
                if last_config.is_none() {
                    let header = crate::settings_read::profile_header(l, l.feature_len)?;
                    if header[2] != config.profile {
                        return Err(
                            crate::settings_read::WrongSlot(header[2], config.profile).into()
                        );
                    }
                }
                message(&s, "Applying settings…".into());
                let mut native_repeat = false;
                for report in reports {
                    if let [9, 64, macro_id, page, ..] = report.as_slice() {
                        failed_macro = Some((*macro_id, *page));
                        crate::diagnostics::event(
                            "MACRO",
                            format!(
                                "batch={id} macro={macro_id} page={page} awaiting individual ACK"
                            ),
                        );
                    }
                    send(l, &report, &s, &stop, id)?;
                    if stop.load(Ordering::Relaxed) {
                        anyhow::bail!("Application closing");
                    }
                    if report[0] == 9 && report[3] == 2 {
                        thread::sleep(Duration::from_millis(300));
                        let actual = read_with_recovery(l, &s, &stop, || {
                            crate::settings_read::read_macro(l, l.feature_len, report[2])
                        })?;
                        anyhow::ensure!(
                            config.macros.contains(&actual),
                            "Onboard macro readback mismatch · button left unchanged"
                        );
                        failed_macro = None;
                    }
                    if report[0] == 8 {
                        thread::sleep(Duration::from_millis(300));
                        anyhow::ensure!(
                            read_with_recovery(l, &s, &stop, || l.verify_setting(&report))?,
                            "Button mapping readback differs from the requested settings"
                        );
                        native_repeat = config.buttons[6..8].contains(&[8, 0, 0]);
                    } else {
                        thread::sleep(Duration::from_millis(150));
                    }
                }
                Ok(native_repeat)
            });
            let ok = result.is_ok();
            crate::diagnostics::event(
                "BATCH",
                format!(
                    "end id={id} elapsed_ms={} result={result:?}",
                    batch_started.elapsed().as_millis()
                ),
            );
            match result {
                Ok(native_repeat) => {
                    last_config = Some(config.clone());
                    message(
                        &s,
                        if config.buttons.iter().any(|b| matches!(b, [19, 255, _])) {
                            "Settings verified · Windows macros require the app or tray"
                        } else if native_repeat {
                            "Rapid fire verified · repeats while held at the mouse’s built-in rate"
                        } else {
                            "Settings confirmed by mouse"
                        }
                        .into(),
                    );
                }
                Err(e) => {
                    if let Some(slot) = e.downcast_ref::<crate::settings_read::WrongSlot>() {
                        crate::diagnostics::event(
                            "PROFILE",
                            format!("{slot} · dropping queued writes and reading active slot"),
                        );
                        let mut shared = s.lock().unwrap_or_else(|e| e.into_inner());
                        shared.job = None;
                        shared.read = Some((0, 0));
                        shared.status.reading = true;
                    }
                    if let Some((macro_id, page)) = failed_macro {
                        // Do not retry a partial sequence or install its binding. Recover
                        // only by reading the hardware settings, including the original map.
                        if let Some(l) = link.as_ref() {
                            if let Ok(actual) = read_with_recovery(l, &s, &stop, || {
                                crate::settings_read::read(l, l.feature_len)
                            }) {
                                last_config = Some(actual.clone());
                                change(&s, |status| {
                                    status.result = None;
                                    status.write_blocked = false;
                                    status.read_config = Some(actual);
                                    status.read_revision += 1;
                                });
                                message(
                                    &s,
                                    format!(
                                        "Onboard macro {macro_id} failed on page {page}: {e}. Button mapping reloaded · use Windows playback."
                                    ),
                                );
                                continue;
                            }
                        }
                    }
                    message(
                        &s,
                        format!("Apply incomplete: {e}. Checking mouse settings automatically."),
                    );
                    quarantine = true;
                    change(&s, |status| status.write_blocked = true);
                    s.lock().unwrap_or_else(|e| e.into_inner()).job = None;
                }
            }
            change(&s, |v| v.result = Some((id, config, ok)));
        }
        if let Some(l) = link.as_ref() {
            let mut b = [0; 128];
            match read_input(l, &mut b, true) {
                Ok(n) if n > 0 => {
                    if let Some(input) = received(&b[..n]) {
                        incoming(&s, input);
                    }
                }
                Ok(_) => {}
                Err(e) => {
                    message(&s, format!("Disconnected: {e}"));
                    link = None;
                    lighting = None;
                    last_config = None;
                    quarantine = false;
                    change(&s, |v| {
                        v.connected = None;
                        v.battery = None;
                        v.battery_state = None;
                        v.battery_seen = None;
                        v.result = None;
                        v.write_blocked = false;
                    });
                }
            }
        } else {
            thread::sleep(Duration::from_millis(50));
        }
        let (status, verification_only) = {
            let shared = s.lock().unwrap_or_else(|e| e.into_inner());
            (shared.status.clone(), shared.verification_only)
        };
        if status.stage_revision != last_stage {
            last_stage = status.stage_revision;
            if let (Some(stage), Some(config)) = (status.hardware_stage, last_config.as_mut()) {
                config.stage = stage;
                if config.mode != 5 && !verification_only {
                    lighting = Some((Instant::now() + Duration::from_secs(1), config.clone()));
                }
            }
        }
        if !verification_only
            && lighting
                .as_ref()
                .is_some_and(|(at, _)| Instant::now() >= *at)
        {
            if let (Some(l), Some((_, config))) = (link.as_ref(), lighting.take()) {
                if !quarantine
                    && !status.write_blocked
                    && status.hardware_profile.is_none_or(|p| p == config.profile)
                {
                    crate::diagnostics::event(
                        "LIGHTING",
                        "Restoring lighting after physical DPI event (batch=0)",
                    );
                    if let Err(e) = send(l, &config.lighting_report(), &s, &stop, 0) {
                        message(&s, format!("Lighting restore unconfirmed: {e}"));
                        quarantine = true;
                        change(&s, |status| status.write_blocked = true);
                    }
                }
            }
        }
    }
    s.lock()
        .unwrap_or_else(|e| e.into_inner())
        .player
        .configure(None);
    crate::diagnostics::event("DEVICE", "HID worker exited");
}
#[derive(Debug)]
struct AckTimeout(u8);
impl std::fmt::Display for AckTimeout {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "No ACK for report 0x{:02X}; hardware state is unconfirmed",
            self.0
        )
    }
}
impl std::error::Error for AckTimeout {}

fn retry_missing_ack(
    report: u8,
    batch: u64,
    mut attempt: impl FnMut() -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    match attempt() {
        // These are absolute settings writes; replaying identical bytes cannot append a macro.
        Err(error) if error.is::<AckTimeout>() && matches!(report, 4 | 5 | 6) => {
            crate::diagnostics::event(
                "RETRY",
                format!(
                    "batch={batch} report={report:02X} missing ACK; bounded recovery after 150ms, with one identical replay only if still unconfirmed"
                ),
            );
            thread::sleep(Duration::from_millis(150));
            attempt()
        }
        result => result,
    }
}
fn read_with_recovery<T>(
    l: &impl CommandIo,
    shared: &Arc<Mutex<Shared>>,
    stop: &AtomicBool,
    mut read: impl FnMut() -> anyhow::Result<T>,
) -> anyhow::Result<T> {
    let active = || -> anyhow::Result<()> {
        anyhow::ensure!(
            !stop.load(Ordering::Relaxed)
                && !shared
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .selection_changed,
            "Connection selection changed or application is closing"
        );
        Ok(())
    };
    active()?;
    let result = read();
    active()?;
    match result {
        Ok(value) => Ok(value),
        Err(error) if !error.is::<hidapi::HidError>() && !error.is::<std::io::Error>() => {
            Err(error)
        }
        Err(error) => {
            crate::diagnostics::event(
                "READ_RECOVERY",
                format!("Read failed: {error:#}; reopening same-device channels once"),
            );
            change(shared, |v| v.recovery.reopens += 1);
            l.recover()?;
            active()?;
            // Restart authorization and the entire read; never reuse a partial snapshot.
            let result = read();
            active()?;
            result
        }
    }
}
fn send(
    l: &impl CommandIo,
    report: &[u8],
    s: &Arc<Mutex<Shared>>,
    stop: &AtomicBool,
    batch: u64,
) -> anyhow::Result<()> {
    let id = report
        .first()
        .copied()
        .ok_or_else(|| anyhow::anyhow!("Empty write report"))?;
    anyhow::ensure!(
        !s.lock()
            .unwrap_or_else(|e| e.into_inner())
            .verification_only
            || [8, 9].contains(&id),
        "Verification worker permits only assignment and macro writes"
    );
    let mut retry = false;
    let mut missed_ack = false;
    let started = l.now();
    let outcome = retry_missing_ack(id, batch, || {
        let (blocked, active) = {
            let shared = s.lock().unwrap_or_else(|e| e.into_inner());
            (shared.status.write_blocked, shared.status.hardware_profile)
        };
        if blocked {
            anyhow::bail!("Read current mouse settings before writing");
        }
        if matches!(id, 4 | 5 | 6 | 8) {
            if let (Some(slot), Some(&requested)) = (active, report.get(2)) {
                if slot != requested {
                    return Err(crate::settings_read::WrongSlot(slot, requested).into());
                }
            }
        }
        if !matches!(id, 4 | 5 | 6) {
            return send_once(l, report, s, stop, batch);
        }
        let phase = if retry {
            change(s, |v| v.recovery.retries += 1);
            "after-retry"
        } else {
            "same-connection"
        };
        retry = true;
        let result = send_once_with_deadline(l, report, s, stop, batch, Duration::from_millis(250));
        if result.as_ref().is_err_and(|e| e.is::<AckTimeout>()) {
            missed_ack = true;
            if verify_after_timeout(l, report, s, stop, batch, phase)? {
                return Ok(());
            }
        }
        result
    });
    if missed_ack {
        if outcome.is_err() {
            change(s, |v| v.recovery.unresolved += 1);
        }
        let totals = s
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .status
            .recovery
            .clone();
        crate::diagnostics::event(
            "ACK_RECOVERY",
            format!(
                "batch={batch} report={id:02X} confirmed={} elapsed_ms={} session={totals:?}",
                outcome.is_ok(),
                l.now().duration_since(started).as_millis()
            ),
        );
    }
    outcome
}
fn verify_after_timeout(
    l: &impl CommandIo,
    report: &[u8],
    shared: &Arc<Mutex<Shared>>,
    stop: &AtomicBool,
    batch: u64,
    phase: &str,
) -> anyhow::Result<bool> {
    // Only absolute settings have a verified readback representation; never replay macros here.
    if !matches!(report.first(), Some(4 | 5 | 6)) {
        return Ok(false);
    }
    let active = || {
        !stop.load(Ordering::Relaxed)
            && !shared
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .selection_changed
    };
    anyhow::ensure!(
        active(),
        "Connection selection changed or application is closing"
    );
    let started = l.now();
    crate::diagnostics::event(
        "VERIFY",
        format!("batch={batch} report={:02X} phase={phase} begin", report[0]),
    );
    // A valid mismatch means the link is responsive. Only I/O failures
    // justify a reopen, and only once per command.
    let result = if phase == "same-connection" {
        read_with_recovery(l, shared, stop, || l.verify_setting(report))
    } else {
        l.verify_setting(report)
    };
    anyhow::ensure!(
        active(),
        "Connection selection changed or application is closing"
    );
    match result {
        Ok(true) => {
            l.set_last_ack(l.now());
            change(shared, |v| v.recovery.verified += 1);
            crate::diagnostics::event(
                "READBACK_CONFIRMED",
                format!(
                    "batch={batch} report={:02X} phase={phase} elapsed_ms={} matches validated device settings; ACK was missing",
                    report[0],
                    l.now().duration_since(started).as_millis()
                ),
            );
            Ok(true)
        }
        Ok(false) => {
            crate::diagnostics::event(
                "READBACK_MISMATCH",
                format!(
                    "batch={batch} report={:02X} phase={phase}; requested settings not confirmed",
                    report[0]
                ),
            );
            Ok(false)
        }
        Err(error) if error.is::<crate::settings_read::WrongSlot>() => Err(error),
        Err(error) => {
            crate::diagnostics::event(
                "READBACK_FAILED",
                format!(
                    "batch={batch} report={:02X} phase={phase} {error:#}; write remains unconfirmed",
                    report[0]
                ),
            );
            Err(error)
        }
    }
}

fn send_once(
    l: &impl CommandIo,
    report: &[u8],
    s: &Arc<Mutex<Shared>>,
    stop: &AtomicBool,
    batch: u64,
) -> anyhow::Result<()> {
    send_once_with_deadline(
        l,
        report,
        s,
        stop,
        batch,
        Duration::from_millis(if l.wired() { 1000 } else { 2000 }),
    )
}
fn send_once_with_deadline(
    l: &impl CommandIo,
    report: &[u8],
    s: &Arc<Mutex<Shared>>,
    stop: &AtomicBool,
    batch: u64,
    deadline: Duration,
) -> anyhow::Result<()> {
    anyhow::ensure!(
        report
            .first()
            .is_some_and(|id| [4, 5, 6, 8, 9, 12].contains(id)),
        "Unsupported write report"
    );
    let expected = match report[0] {
        4 => 56,
        5 => 15,
        6 => 9,
        8 => 59,
        9 => 64,
        12 => 10,
        _ => unreachable!(),
    };
    anyhow::ensure!(
        report.len() == expected && report[1] as usize == expected,
        "Invalid write report length"
    );
    // Apply the same settling gap to foreground writes and background LED restoration.
    if let Some(at) = l.last_ack() {
        l.pause(Duration::from_millis(150).saturating_sub(l.now().duration_since(at)));
    }
    let mut drain = [0; 128];
    for _ in 0..64 {
        if stop.load(Ordering::Relaxed)
            || s.lock()
                .unwrap_or_else(|e| e.into_inner())
                .selection_changed
        {
            anyhow::bail!("Connection selection changed or application is closing");
        }
        let n = l.read(&mut drain, false)?;
        if n == 0 {
            break;
        }
        if let Some(i) = received(&drain[..n]) {
            incoming(s, i);
        }
    }
    // A physical profile notification may have arrived during the drain.
    anyhow::ensure!(
        !s.lock()
            .unwrap_or_else(|e| e.into_inner())
            .status
            .write_blocked,
        "Active profile changed before write"
    );
    let mut padded = report.to_vec();
    if l.feature_len() > 0 {
        if l.feature_len() < report.len() {
            anyhow::bail!(
                "Descriptor feature length {} is shorter than report {}",
                l.feature_len(),
                report.len()
            );
        }
        let logical = {
            let shared = s.lock().unwrap_or_else(|e| e.into_inner());
            shared.verification_only && shared.verification_logical_writes
        };
        if !logical {
            padded.resize(l.feature_len(), 0);
        }
    }
    crate::diagnostics::event(
        "WRITE",
        format!(
            "batch={batch} report={:02X} logical_len={} padded_len={} ack_deadline_ms={}",
            report[0],
            report.len(),
            padded.len(),
            deadline.as_millis()
        ),
    );
    crate::diagnostics::packet("TX", &padded);
    anyhow::ensure!(
        !stop.load(Ordering::Relaxed)
            && !s
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .selection_changed,
        "Connection selection changed or application is closing"
    );
    l.write(&padded)?;
    crate::diagnostics::event(
        "WRITE",
        format!("batch={batch} OS accepted Feature Report; awaiting firmware ACK"),
    );
    let start = l.now();
    while l.now().duration_since(start) < deadline && !stop.load(Ordering::Relaxed) {
        if s.lock()
            .unwrap_or_else(|e| e.into_inner())
            .selection_changed
        {
            anyhow::bail!("Connection selection changed; previous write remains unconfirmed");
        }
        let mut b = [0; 128];
        let n = l.read(&mut b, true)?;
        let input = received(&b[..n]);
        if n > 0 && (input.is_none() || matches!(&input,Some(Input::Ack(id,_)) if *id!=report[0])) {
            change(s, |v| v.recovery.unexpected += 1);
            crate::diagnostics::event(
                "UNEXPECTED_EVENT",
                format!(
                    "batch={batch} expected={:02X} elapsed_ms={} bytes={:02X?}",
                    report[0],
                    l.now().duration_since(start).as_millis(),
                    &b[..n.min(5)]
                ),
            );
        }
        if let Some(input) = input {
            if let Input::Ack(id, ok) = input {
                crate::diagnostics::event(
                    "ACK",
                    format!(
                        "batch={batch} expected={:02X} received={id:02X} accepted={ok} elapsed_ms={}",
                        report[0],
                        l.now().duration_since(start).as_millis()
                    ),
                );
                if id == report[0] {
                    if ok {
                        l.set_last_ack(l.now());
                        return Ok(());
                    }
                    anyhow::bail!("Mouse rejected report 0x{id:02X}");
                }
            }
            incoming(s, input);
        }
    }
    anyhow::ensure!(
        !stop.load(Ordering::Relaxed),
        "Application closing; write remains unconfirmed"
    );
    change(s, |v| v.recovery.timeouts += 1);
    crate::diagnostics::event(
        "TIMEOUT",
        format!(
            "batch={batch} report={:02X} elapsed_ms={}",
            report[0],
            l.now().duration_since(start).as_millis()
        ),
    );
    Err(AckTimeout(report[0]).into())
}

#[cfg(test)]
#[path = "device_backend_tests.rs"]
mod backend_tests;

#[cfg(test)]
mod tests {
    use super::{AckTimeout, is_telemetry, physical_key, retry_missing_ack};
    use crate::platform::HidCapabilities;
    #[test]
    fn pending_batches_merge_latest_reports_and_preserve_macro_page_order() {
        let controller = super::Controller::new();
        let mut config = crate::protocol::Config::default();
        controller.apply_changes(1, config.clone(), vec![config.dpi_report()]);
        config.polling = 500;
        controller.apply_changes(2, config.clone(), vec![config.reports()[2].clone()]);
        config.dpi[1] = 3200;
        let mut reports = vec![
            config.dpi_report(),
            config.buttons_report(),
            config.profile_report(),
            config.lighting_report(),
        ];
        reports.extend(crate::protocol::Macro::default().reports().unwrap());
        controller.apply_changes(3, config.clone(), reports);
        let (id, snapshot, reports) = controller.worker.shared.lock().unwrap().job.take().unwrap();
        assert_eq!(id, 3);
        assert_eq!(snapshot, config);
        assert_eq!(
            reports.iter().map(|p| p[0]).collect::<Vec<_>>(),
            vec![12, 4, 5, 6, 9, 9, 9, 8]
        );
        assert_eq!(reports[1], config.dpi_report());
        assert_eq!(reports[3][3], 2);
        assert_eq!(
            reports[4..7].iter().map(|p| p[3]).collect::<Vec<_>>(),
            vec![0, 1, 2]
        );
    }
    #[test]
    fn unknown_firmware_response_is_never_treated_as_confirmation() {
        assert!(crate::protocol::parse(&[3, 0x55, 1, 0, 0]).is_none());
        assert!(crate::protocol::parse(&[3, 0x55, 0, 0, 0xff]).is_none());
        assert!(matches!(
            crate::protocol::parse(&[3, 0x55, 0x50, 0, 4]),
            Some(crate::protocol::Input::Ack(4, true))
        ));
    }
    #[test]
    fn missing_ack_retries_absolute_settings_once() {
        for report in [4, 5, 6] {
            let mut attempts = 0;
            let result = retry_missing_ack(report, 7, || {
                attempts += 1;
                if attempts == 1 {
                    Err(AckTimeout(report).into())
                } else {
                    Ok(())
                }
            });
            assert!(result.is_ok());
            assert_eq!(attempts, 2);
        }
        let mut attempts = 0;
        let result = retry_missing_ack(4, 7, || {
            attempts += 1;
            Err(AckTimeout(4).into())
        });
        assert!(result.unwrap_err().is::<AckTimeout>());
        assert_eq!(attempts, 2);
    }
    #[test]
    fn missing_ack_does_not_retry_rejections_transfer_errors_or_other_commands() {
        for report in [8, 9, 12] {
            let mut attempts = 0;
            assert!(
                retry_missing_ack(report, 7, || {
                    attempts += 1;
                    Err(AckTimeout(report).into())
                })
                .is_err()
            );
            assert_eq!(attempts, 1);
        }
        for message in [
            "Mouse rejected report 0x04",
            "USB transfer failed",
            "Connection selection changed",
        ] {
            let mut attempts = 0;
            assert!(
                retry_missing_ack(4, 7, || {
                    attempts += 1;
                    anyhow::bail!(message)
                })
                .is_err()
            );
            assert_eq!(attempts, 1);
        }
        let mut attempts = 0;
        assert!(
            retry_missing_ack(4, 7, || {
                attempts += 1;
                Ok(())
            })
            .is_ok()
        );
        assert_eq!(attempts, 1);
    }
    #[test]
    fn windows_collection_fixture_keeps_telemetry_and_excludes_system_controls() {
        let caps = |page, usage, input, feature| HidCapabilities {
            page,
            usage,
            input,
            feature,
            output: 0,
        };
        assert!(is_telemetry(caps(0x0a, 0, 5, 0)));
        assert!(!is_telemetry(caps(0x0b, 0, 0, 134)));
        assert!(!is_telemetry(caps(1, 128, 2, 0)));
        assert!(!is_telemetry(caps(12, 1, 3, 0)));
        assert!(!is_telemetry(caps(0x0a, 0, 4, 0)));
        assert!(is_telemetry(caps(0xff00, 1, 64, 0)));
    }
    #[test]
    fn collection_grouping_never_mixes_mouse_instances() {
        let a = r"\\?\HID#VID_1D57&PID_FA60&MI_02&Col04#8&5fc918d&0&0003#{guid}";
        let b = r"\\?\HID#VID_1D57&PID_FA60&MI_02&Col03#8&5fc918d&0&0002#{guid}";
        let other = r"\\?\HID#VID_1D57&PID_FA60&MI_02&Col03#8&other&0&0002#{guid}";
        assert_eq!(physical_key(a), physical_key(b));
        assert_eq!(physical_key(a), physical_key(&b.to_lowercase()));
        assert_ne!(physical_key(a), physical_key(other));
        assert_ne!(physical_key(a), physical_key(&b.replace("MI_02", "MI_01")));
    }
}
