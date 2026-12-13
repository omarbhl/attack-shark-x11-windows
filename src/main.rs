#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#[cfg(test)]
mod backend_tests;
mod device;
mod diagnostics;
mod icon;
mod model;
mod platform;
mod profiles;
mod protocol;
mod settings_read;
#[cfg(test)]
mod tests;
mod tray;
mod tray_popup;
mod ui;
mod updates;
use gpui_kit::*;
use std::borrow::Cow;
struct Assets;
impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        match path {
            "attackshark-x11-windows-white.svg" => Ok(Some(Cow::Borrowed(include_bytes!(
                "../assets/attackshark-x11-windows-white.svg"
            )))),
            "mouse/white-side-transparent.png" => Ok(Some(Cow::Borrowed(include_bytes!(
                "../assets/mouse/white-side-transparent.png"
            )))),
            "mouse/black-side-transparent.png" => Ok(Some(Cow::Borrowed(include_bytes!(
                "../assets/mouse/black-side-transparent.png"
            )))),

            "mouse/white-cropped.png" => Ok(Some(Cow::Borrowed(include_bytes!(
                "../assets/mouse/white-cropped.png"
            )))),
            "mouse/black-cropped.png" => Ok(Some(Cow::Borrowed(include_bytes!(
                "../assets/mouse/black-cropped.png"
            )))),
            _ => match ui::theme::asset(path) {
                Some(bytes) => Ok(Some(Cow::Owned(bytes))),
                None => assets::Assets.load(path),
            },
        }
    }
    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        assets::Assets.list(path)
    }
}
fn main() -> anyhow::Result<()> {
    if updates::run_helper()? {
        return Ok(());
    }
    let logging_error = diagnostics::init().err().map(|e| e.to_string());
    let result = run(logging_error);
    match &result {
        Ok(()) => diagnostics::event("SESSION", "Process exited normally"),
        Err(e) => diagnostics::event("FATAL", format!("{e:#}")),
    }
    result
}
fn run(logging_error: Option<String>) -> anyhow::Result<()> {
    let Some(instance) = platform::single_instance()? else {
        diagnostics::event("APP", "Second launch: activating existing instance");
        return Ok(());
    };
    if let Err(error) = platform::migrate_legacy_autorun() {
        diagnostics::event("ERROR", format!("Legacy startup migration: {error}"));
    }
    if std::env::args().any(|s| s == "--hardware-test" || s == "--verify-dpi") {
        anyhow::bail!(
            "Legacy hardware-test commands are retired. Use docs/implementation-status.md for manual acceptance."
        );
    }
    let hidden = std::env::args().any(|v| v == "--minimized");
    diagnostics::event(
        "APP",
        format!("Startup minimized={hidden} logging_error={logging_error:?}"),
    );
    application()
        .with_assets(Assets)
        .with_quit_mode(QuitMode::Explicit)
        .run(move |cx| {
            cx.set_app_identity("org.attacksharkx11.windows", "AttackShark X11 Windows");
            let mut model = model::Model::new();
            if let Some(error) = &logging_error {
                model.message = format!("File logging unavailable: {error}");
            }
            let tray_ready = match tray::install(model, instance, cx) {
                Ok(()) => true,
                Err(error) => {
                    diagnostics::event("ERROR", format!("Tray initialization: {error:#}"));
                    cx.global_mut::<tray::Runtime>().model.message =
                        format!("Tray unavailable: {error}. Keep this window open.");
                    false
                }
            };
            if !hidden || !tray_ready {
                tray::show_window(cx);
            }
            if tray_ready && (hidden || cx.global::<tray::Runtime>().window.is_some()) {
                updates::startup_ready();
            }
        });
    Ok(())
}
