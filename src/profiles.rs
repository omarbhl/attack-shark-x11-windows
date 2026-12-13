use crate::protocol::Config;
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::PathBuf};
pub const TRAY_COLORS: [u32; 4] = [0xE0E4EB, 0xE8B76A, 0xF06B70, 0xB9A5F5];
pub const MOUSE_IMAGES: [(usize, &str, &str); 2] = [
    (0, "White", "mouse/white-cropped.png"),
    (2, "Black", "mouse/black-cropped.png"),
];
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Store {
    pub version: u8,
    pub config: Config,
    pub profiles: BTreeMap<String, Config>,
    pub close_to_tray: bool,
    pub numeric_tray_icon: bool,
    pub check_updates: bool,
    pub skipped_version: Option<String>,
    pub tray_colors: [u32; 4],
    pub auto_apply: bool,
    pub selected_profile: String,
    pub mouse_image: usize,
}
impl Default for Store {
    fn default() -> Self {
        Self {
            version: 2,
            config: Config::default(),
            profiles: BTreeMap::new(),
            close_to_tray: true,
            numeric_tray_icon: false,
            check_updates: true,
            skipped_version: None,
            tray_colors: TRAY_COLORS,
            auto_apply: true,
            selected_profile: "Custom".into(),
            mouse_image: 0,
        }
    }
}
fn path() -> Result<PathBuf> {
    Ok(
        PathBuf::from(std::env::var_os("LOCALAPPDATA").context("LOCALAPPDATA is unavailable")?)
            .join("attackshark-x11-windows")
            .join("settings.json"),
    )
}
impl Store {
    pub fn backup_before_update() -> Result<()> {
        Self::backup_file(&path()?)
    }
    pub(crate) fn backup_file(path: &std::path::Path) -> Result<()> {
        if !path.try_exists()? {
            return Ok(());
        }
        // Preserve the exact bytes, including fields a future version might not understand.
        let raw = fs::read(path)?;
        Self::load_from(path)?;
        let backups = path.parent().unwrap().join("backups");
        fs::create_dir_all(&backups)?;
        let mut file = tempfile::Builder::new()
            .prefix("before-update-")
            .suffix(".json")
            .tempfile_in(backups)?;
        use std::io::Write;
        file.write_all(&raw)?;
        file.as_file().sync_all()?;
        file.keep()?;
        Ok(())
    }
    pub fn mouse_artwork(&self) -> (&'static str, &'static str) {
        let (_, label, path) = MOUSE_IMAGES
            .iter()
            .find(|(id, _, _)| *id == self.mouse_image)
            .unwrap_or(&MOUSE_IMAGES[0]);
        (label, path)
    }
    pub fn side_artwork(&self) -> &'static str {
        match self.mouse_image {
            2 => "mouse/black-side-transparent.png",
            _ => "mouse/white-side-transparent.png",
        }
    }
    pub fn load() -> Result<Self> {
        let current = path()?;
        let legacy = current
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("OpenShark/settings.json");
        Self::load_with_legacy(&current, &legacy)
    }
    pub(crate) fn load_with_legacy(
        current: &std::path::Path,
        legacy: &std::path::Path,
    ) -> Result<Self> {
        if current.exists() || !legacy.exists() {
            return Self::load_from(current);
        }
        let settings = Self::load_from(legacy)?;
        settings
            .save_to(current)
            .context("Could not migrate OpenShark settings; original preserved")?;
        Ok(settings)
    }
    pub(crate) fn load_from(p: &std::path::Path) -> Result<Self> {
        if !p.exists() {
            return Ok(Self::default());
        }
        let mut data: Self = serde_json::from_slice(&fs::read(p)?)
            .context("Could not read settings; original file preserved")?;
        if ![1, 2].contains(&data.version) {
            bail!("Unsupported settings version; original file preserved");
        }
        if data.version == 1 {
            data.config.active_stages = 0x1f;
            for config in data.profiles.values_mut() {
                config.active_stages = 0x1f;
            }
        }
        data.version = 2;
        data.auto_apply = true;
        if (6..=8).contains(&data.config.speed) {
            data.config.speed = 5;
        }
        for config in data.profiles.values_mut() {
            if (6..=8).contains(&config.speed) {
                config.speed = 5;
            }
        }
        data.config.validate()?;
        for c in data.profiles.values() {
            c.validate()?;
        }
        // Keep the existing black choice (2); the removed side view (1) uses white.
        if !MOUSE_IMAGES
            .iter()
            .any(|(id, _, _)| *id == data.mouse_image)
        {
            data.mouse_image = 0;
        }
        Ok(data)
    }
    pub fn save(&self) -> Result<()> {
        self.save_to(&path()?)
    }
    pub(crate) fn save_to(&self, p: &std::path::Path) -> Result<()> {
        self.config.validate()?;
        for config in self.profiles.values() {
            config.validate()?;
        }
        fs::create_dir_all(p.parent().unwrap())?;
        let temp = p.with_extension("json.tmp");
        {
            use std::io::Write;
            let mut f = fs::File::create(&temp)?;
            f.write_all(&serde_json::to_vec_pretty(self)?)?;
            f.sync_all()?;
        }
        #[cfg(windows)]
        {
            use std::os::windows::ffi::OsStrExt;
            use windows::{
                Win32::Storage::FileSystem::{
                    MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW,
                },
                core::PCWSTR,
            };
            let from: Vec<u16> = temp.as_os_str().encode_wide().chain(Some(0)).collect();
            let to: Vec<u16> = p.as_os_str().encode_wide().chain(Some(0)).collect();
            unsafe {
                MoveFileExW(
                    PCWSTR(from.as_ptr()),
                    PCWSTR(to.as_ptr()),
                    MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
                )?;
            }
        }
        #[cfg(not(windows))]
        fs::rename(temp, p)?;
        Ok(())
    }
}
pub const PRESETS: [&str; 3] = [
    "Battery Saver / Office",
    "Balanced / Everyday",
    "Competitive Gaming",
];
pub fn preset(name: &str) -> Option<Config> {
    let mut c = Config::default();
    match name {
        "Battery Saver / Office" => {
            c.dpi[..5].copy_from_slice(&[400, 800, 1200, 1600, 2400]);
            c.stage = 1;
            c.polling = 125;
            c.mode = 0;
            c.rgb = [0, 0, 0];
            c.debounce = 10;
            c.sleep = 1.;
            c.deep_sleep = 5;
        }
        "Balanced / Everyday" => {
            c.dpi[..5].copy_from_slice(&[400, 800, 1600, 2400, 3200]);
            c.polling = 500;
            c.mode = 2;
            c.rgb = [0, 180, 255];
            c.ripple = true;
            c.deep_sleep = 15;
        }
        "Competitive Gaming" => {
            c.dpi[..5].copy_from_slice(&[400, 800, 1600, 3200, 6400]);
            c.debounce = 4;
            c.sleep = 10.;
            c.deep_sleep = 30;
        }
        _ => return None,
    }
    Some(c)
}
pub fn profile_name(s: &str) -> Result<String> {
    let s = s.trim();
    if s.is_empty()
        || s.len() > 64
        || s.chars()
            .any(|c| c.is_control() || "\\/:*?\"<>|.".contains(c))
        || s.eq_ignore_ascii_case("Custom")
        || PRESETS.iter().any(|p| p.eq_ignore_ascii_case(s))
    {
        bail!("Use a unique profile name of 1–64 characters, without path punctuation");
    }
    Ok(s.to_owned())
}
