//! Short-lived helper. Only the installed EXE is replaced. Verified bytes
//! are written to a fresh file beside the EXE before an atomic rename.
use super::*;
use std::{ffi::OsString, io::Write, os::windows::ffi::OsStringExt, path::PathBuf, thread};
use windows::Win32::{
    Foundation::{CloseHandle, WAIT_OBJECT_0},
    System::{
        SystemInformation::GetSystemDirectoryW,
        Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject},
    },
};
const FLAG: &str = "--x11-install";
const READY: &str = "X11_UPDATE_HEALTH_DIR";

pub(super) fn system_curl() -> Result<PathBuf> {
    let mut buffer = [0; 1024];
    let len = unsafe { GetSystemDirectoryW(Some(&mut buffer)) } as usize;
    ensure!(
        len > 0 && len < buffer.len(),
        "Windows system folder unavailable"
    );
    Ok(PathBuf::from(OsString::from_wide(&buffer[..len])).join("curl.exe"))
}

pub(super) fn launch(dir: &Path, offer: &Offer) -> Result<()> {
    let exe = std::env::current_exe()?;
    let helper = dir.join("helper.exe");
    ensure!(
        exe.extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("exe")),
        "Install from an .exe file"
    );
    // Only start a fresh copy of this process. Never launch the downloaded file as the helper.
    let mut output = fs::File::create_new(&helper)?;
    std::io::copy(&mut fs::File::open(&exe)?, &mut output)?;
    drop(output);
    Command::new(helper)
        .creation_flags(HIDDEN)
        .arg(FLAG)
        .arg(std::process::id().to_string())
        .arg(exe.file_name().unwrap())
        .arg(&offer.version)
        .arg(&offer.sha)
        .arg(offer.size.to_string())
        .spawn()?;
    Ok(())
}

pub(super) fn replace(
    target: &Path,
    dir: &Path,
    bytes: &[u8],
    start: impl FnOnce() -> Result<()>,
) -> Result<()> {
    let backup = dir.join("previous.exe");
    let mut old = fs::File::open(target)?;
    let mut copy = fs::File::create_new(&backup)?;
    std::io::copy(&mut old, &mut copy)?;
    copy.sync_all()?;
    drop(copy);
    drop(old);
    let mut new = tempfile::NamedTempFile::new_in(dir)?;
    new.write_all(bytes)?;
    new.as_file().sync_all()?;
    new.persist(target).map_err(|e| e.error)?;
    if let Err(e) = start() {
        fs::rename(&backup, target)
            .context("Rollback failed. Previous EXE retained in update folder")?;
        return Err(e);
    }
    let _ = fs::remove_file(backup);
    Ok(())
}

fn start_checked(target: &Path, dir: &Path) -> Result<()> {
    let ready = dir.join("started");
    ensure!(!ready.exists(), "Stale startup marker");
    let mut child = Command::new(target).env(READY, dir).spawn()?;
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(30) {
        ensure!(
            child.try_wait()?.is_none(),
            "Updated app exited during startup"
        );
        if ready.is_file() {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(150));
    }
    child.kill()?;
    child.wait()?;
    anyhow::bail!("Updated app did not finish starting")
}

pub fn startup_ready() {
    let Some(dir) = std::env::var_os(READY).map(PathBuf::from) else {
        return;
    };
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    if dir.parent() != exe.parent() || !is_stage(&dir) {
        return;
    }
    if fs::File::create_new(dir.join("started")).is_err() {
        return;
    }
    // Only the disposable helper and files belonging to this transaction.
    thread::spawn(move || {
        for _ in 0..60 {
            thread::sleep(Duration::from_millis(500));
            if fs::remove_file(dir.join("helper.exe")).is_ok() {
                for name in [EXE, SIG, "started"] {
                    let _ = fs::remove_file(dir.join(name));
                }
                let _ = fs::remove_dir(dir);
                break;
            }
        }
    });
}
fn is_stage(dir: &Path) -> bool {
    dir.file_name()
        .is_some_and(|s| s.to_string_lossy().starts_with(".x11-update-"))
        && dir.join("helper.exe").is_file()
}

pub fn run_helper() -> Result<bool> {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() != Some(std::ffi::OsStr::new(FLAG)) {
        return Ok(false);
    }
    let helper = std::env::current_exe()?;
    let dir = helper.parent().context("No staging folder")?;
    ensure!(
        is_stage(dir) && helper == dir.join("helper.exe"),
        "Not an update helper"
    );
    let mut arg = || args.next().context("Missing update argument");
    let pid = arg()?.to_string_lossy().parse::<u32>()?;
    let name = arg()?;
    let base = Path::new(&name);
    ensure!(
        base.file_name() == Some(name.as_os_str())
            && base
                .extension()
                .is_some_and(|s| s.eq_ignore_ascii_case("exe")),
        "Invalid application name"
    );
    let target = dir.parent().unwrap().join(base);
    let offer = Offer {
        version: arg()?.into_string().ok().context("Invalid version")?,
        summary: String::new(),
        sha: arg()?.into_string().ok().context("Invalid digest")?,
        size: arg()?.to_string_lossy().parse()?,
    };
    if let Ok(process) = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, pid) } {
        let result = unsafe { WaitForSingleObject(process, 30000) };
        unsafe {
            CloseHandle(process)?;
        }
        ensure!(result == WAIT_OBJECT_0, "Application still running");
    }
    ensure!(
        fs::read(&target)? == fs::read(&helper)?,
        "Installation changed since download"
    );
    let result = (|| -> Result<()> {
        let bytes = fs::read(dir.join(EXE))?;
        verify(&public_key(), &offer, &bytes, &fs::read(dir.join(SIG))?)?;
        replace(&target, dir, &bytes, || start_checked(&target, dir))
    })();
    if let Err(e) = result {
        crate::diagnostics::event("UPDATE", &format!("Install failed: {e:#}"));
        if fs::read(&target)? == fs::read(&helper)? {
            Command::new(target).spawn()?;
        }
        return Err(e);
    }
    Ok(true)
}
