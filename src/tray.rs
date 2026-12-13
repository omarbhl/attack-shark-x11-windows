//! Native tray and on-demand settings-window lifetime.
use crate::tray_popup::{Snapshot, TrayPopup};
use crate::{model::Model, platform, ui::Ui};
use gpui_kit::*;
use gpui_tray::Tray;
actions!(
    attackshark_x11_windows,
    [
        Show,
        ShowPopup,
        NextStage,
        NextPolling,
        ToggleLighting,
        ToggleAutorun,
        OpenLogs,
        Quit
    ]
);
pub struct Runtime {
    pub model: Model,
    pub ui: Option<Entity<Ui>>,
    pub window: Option<AnyWindowHandle>,
    pub tray: Option<Tray>,
    popup: Option<Entity<TrayPopup>>,
    popup_window: Option<AnyWindowHandle>,
    pub signature: String,
    icon_state: (crate::icon::TrayState, bool, Option<u32>),
    instance: platform::Instance,
    ui_initialized: bool,
    bounds: Option<WindowBounds>,
}
impl Global for Runtime {}
impl Runtime {
    fn active_model<'a>(&'a self, cx: &'a App) -> &'a Model {
        match &self.ui {
            Some(ui) => &ui.read(cx).model,
            None => &self.model,
        }
    }
}
fn with_model(cx: &mut App, update: impl FnOnce(&mut Model, &mut App)) {
    if let Some(ui) = cx.global::<Runtime>().ui.clone() {
        ui.update(cx, |ui, cx| {
            update(&mut ui.model, cx);
            cx.notify();
        });
    } else {
        cx.update_global::<Runtime, _>(|runtime, cx| update(&mut runtime.model, cx));
    }
}
pub fn install(model: Model, instance: platform::Instance, cx: &mut App) -> anyhow::Result<()> {
    let numeric = model.store.numeric_tray_icon;
    let colors = model.store.tray_colors;
    cx.set_global(Runtime {
        model,
        instance,
        ui: None,
        window: None,
        tray: None,
        popup: None,
        popup_window: None,
        signature: String::new(),
        icon_state: (crate::icon::TrayState::Disconnected, numeric, None),
        ui_initialized: false,
        bounds: None,
    });
    cx.on_action(|_: &Show, cx| show_window(cx));
    cx.on_action(|_: &ShowPopup, cx| show_popup(cx));
    cx.on_action(|_: &NextStage, cx| {
        with_model(cx, |model, _| model.next_stage());
        refresh_popup(cx);
    });
    cx.on_action(|_: &NextPolling, cx| {
        with_model(cx, |model, _| model.next_polling_rate());
        refresh_popup(cx);
    });
    cx.on_action(|_: &ToggleLighting, cx| {
        with_model(cx, |model, _| model.toggle_lighting());
        refresh_popup(cx);
    });
    cx.on_action(|_: &ToggleAutorun, cx| with_model(cx, |model, _| model.toggle_autorun()));
    cx.on_action(|_: &Quit, cx| {
        crate::diagnostics::event("APP", "Tray/app Quit requested");
        close_popup(cx);
        if let Some(tray) = cx.global::<Runtime>().tray.clone() {
            let _ = tray.close(cx);
        }
        cx.defer(|cx| cx.quit());
    });
    cx.on_action(|_: &OpenLogs, cx| {
        if let Err(error) = crate::diagnostics::open_folder() {
            with_model(cx, |model, _| {
                model.message = format!("Could not open logs: {error}")
            });
        }
    });
    cx.on_window_closed(|cx, id| {
        if cx
            .global::<Runtime>()
            .popup_window
            .is_some_and(|w| w.window_id() == id)
        {
            let runtime = cx.global_mut::<Runtime>();
            runtime.popup = None;
            runtime.popup_window = None;
            release_images(cx);
            crate::diagnostics::event("TRAY", "Popup released");
        }
        if cx
            .global::<Runtime>()
            .window
            .is_some_and(|w| w.window_id() == id)
        {
            detach_ui(cx);
        }
    })
    .detach();
    // This timer owns only plain state when no settings window exists.
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(100))
                .await;
            let running = cx.update(|cx| {
                let Some(runtime) = cx.try_global::<Runtime>() else {
                    return false;
                };
                if runtime.instance.show_requested() {
                    show_window(cx);
                }
                with_model(cx, |model, cx| model.poll(cx));
                let runtime = cx.global::<Runtime>();
                if runtime.active_model(cx).updates.ready()
                    && !runtime
                        .ui
                        .as_ref()
                        .is_some_and(|ui| ui.read(cx).recording_active())
                {
                    with_model(cx, |model, cx| model.try_install(cx));
                }
                refresh_popup(cx);
                true
            });
            if !running {
                break;
            }
        }
    })
    .detach();
    let tray = Tray::builder()
        .icon(crate::icon::tray_icon(
            crate::icon::TrayState::Disconnected,
            numeric,
            colors,
        )?)
        .tooltip("AttackShark X11 Windows")
        .on_activate(ShowPopup)
        .build(cx)?;
    cx.global_mut::<Runtime>().tray = Some(tray);
    crate::diagnostics::event("APP", "Native tray created; settings UI not loaded");
    Ok(())
}
pub fn show_window(cx: &mut App) {
    close_popup(cx);
    if let Some(window) = cx.global::<Runtime>().window {
        if window.update(cx, |_, w, _| platform::activate(w)).is_ok() {
            return;
        }
        detach_ui(cx);
    }
    init_ui(cx);
    let model = cx.global::<Runtime>().model.clone();
    let options = WindowOptions {
        window_bounds: Some(
            cx.global::<Runtime>()
                .bounds
                .unwrap_or_else(|| WindowBounds::Windowed(platform::main_window_bounds(cx))),
        ),
        titlebar: None,
        is_resizable: true,
        is_movable: true,
        window_min_size: Some(platform::main_window_min_size(cx)),
        ..Default::default()
    };
    match gpui_kit::open_window(options, cx, |window, cx| {
        window.set_window_title("AttackShark X11 Windows");
        cx.new(|cx| Ui::with_model(model, window, cx))
    }) {
        Ok((window, ui)) => {
            let runtime = cx.global_mut::<Runtime>();
            runtime.window = Some(window);
            runtime.ui = Some(ui);
            let _ = window.update(cx, |_, w, cx| {
                w.on_window_should_close(cx, |_, cx| {
                    cx.defer(close_window);
                    false
                });
                w.observe_window_visibility(|visibility, w, cx| {
                    if !visibility.is_visible()
                        && platform::is_minimized(w)
                        && cx.global::<Runtime>().tray.is_some()
                    {
                        cx.defer(unload_window);
                    }
                })
                .detach();
            });
            crate::diagnostics::event("APP", "Settings UI created on demand");
        }
        Err(error) => {
            let message = format!("Could not open settings window: {error:#}");
            crate::diagnostics::event("ERROR", &message);
            cx.global_mut::<Runtime>().model.message = message;
            if cx.global::<Runtime>().tray.is_none() {
                cx.quit();
            }
        }
    }
}
pub fn close_window(cx: &mut App) {
    let runtime = cx.global::<Runtime>();
    if !runtime.active_model(cx).store.close_to_tray || runtime.tray.is_none() {
        cx.quit();
        return;
    }
    unload_window(cx);
}
pub fn minimize_window(cx: &mut App) {
    if cx.global::<Runtime>().tray.is_some() {
        unload_window(cx);
    } else if let Some(window) = cx.global::<Runtime>().window {
        let _ = window.update(cx, |_, w, _| platform::minimize(w));
    }
}
fn detach_ui(cx: &mut App) {
    let snapshot = cx
        .global::<Runtime>()
        .ui
        .as_ref()
        .map(|ui| ui.read(cx).model.clone());
    let runtime = cx.global_mut::<Runtime>();
    if let Some(mut model) = snapshot {
        if !model.valid {
            model.valid = true;
            model.message =
                "Unfinished invalid input discarded; last valid settings retained".into();
        }
        runtime.model = model;
    }
    runtime.ui = None;
    runtime.window = None;
    release_images(cx);
}

pub fn unload_window(cx: &mut App) {
    let Some(window) = cx.global::<Runtime>().window else {
        return;
    };
    if let Err(error) = window.update(cx, |_, w, cx| {
        cx.global_mut::<Runtime>().bounds = Some(w.window_bounds());
        w.remove_window();
    }) {
        crate::diagnostics::event(
            "ERROR",
            format!("Could not unload settings window: {error:#}"),
        );
    }
    // on_window_closed transfers the model and drops the final retained view.
}
pub fn refresh(cx: &mut App) {
    let Some(runtime) = cx.try_global::<Runtime>() else {
        return;
    };
    let model = runtime.active_model(cx);
    let icon_state = crate::icon::TrayState::from_status(&model.status);
    let numeric = model.store.numeric_tray_icon;
    let colors = model.store.tray_colors;
    let icon_key = (icon_state, numeric, icon_state.percentage_color(colors));
    let icon_changed = runtime.icon_state != icon_key;
    let key = format!(
        "{:?}-{}-{:?}-{:?}-{}-{}-{}-{colors:?}",
        icon_state,
        model.battery_label(),
        model.status.connected.as_ref().map(|d| &d.path),
        model.store.config,
        model.autorun,
        model.status.message,
        numeric
    );
    if runtime.signature == key {
        return;
    }
    let tooltip = format!(
        "AttackShark X11 Windows\n{}\n{}",
        model.battery_label(),
        model.status.message
    );
    let tray = runtime.tray.clone();
    cx.global_mut::<Runtime>().signature = key;
    if let Some(tray) = tray {
        if icon_changed {
            match crate::icon::tray_icon(icon_state, numeric, colors)
                .and_then(|icon| tray.set_icon(icon, cx).map_err(Into::into))
            {
                Ok(()) => {
                    cx.global_mut::<Runtime>().icon_state = icon_key;
                    crate::diagnostics::event(
                        "TRAY",
                        format!("Icon state: {icon_state:?}, numeric={numeric}"),
                    );
                }
                Err(error) => {
                    crate::diagnostics::event("ERROR", format!("Tray icon: {error:#}"));
                    cx.global_mut::<Runtime>().signature.clear();
                }
            }
        }
        let _ = tray.set_tooltip(Some(tooltip), cx);
    }
}

fn release_images(cx: &mut App) {
    cx.defer(|cx| {
        if cx.global::<Runtime>().popup_window.is_none() {
            ImageSource::from("ui/tray-panel.png").remove_asset(cx);
        }
        if cx.global::<Runtime>().window.is_none() && cx.global::<Runtime>().popup_window.is_none()
        {
            for path in [
                "ui/backdrop.png",
                "ui/dpi-dial.png",
                "ui/mouse-halo.png",
                "ui/metal-texture.png",
                "mouse/white-cropped.png",
                "mouse/black-cropped.png",
                "mouse/black-side-transparent.png",
                "mouse/white-side-transparent.png",
            ] {
                ImageSource::from(path).remove_asset(cx);
            }
            crate::diagnostics::event("APP", "Window views and image cache released");
        }
    });
}
fn init_ui(cx: &mut App) {
    if !cx.global::<Runtime>().ui_initialized {
        gpui_kit::init(cx);
        crate::ui::theme::init(cx);
        cx.global_mut::<Runtime>().ui_initialized = true;
    }
}
pub fn show_popup(cx: &mut App) {
    if let Some(window) = cx.global::<Runtime>().popup_window {
        if window
            .update(cx, |_, window, _| window.remove_window())
            .is_ok()
        {
            return;
        }
        let runtime = cx.global_mut::<Runtime>();
        runtime.popup_window = None;
        runtime.popup = None;
    }
    init_ui(cx);
    let snapshot = Snapshot::from_model(cx.global::<Runtime>().active_model(cx));
    let bounds = platform::tray_popup_bounds(cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        titlebar: None,
        kind: WindowKind::PopUp,
        focus: false,
        show: false,
        is_resizable: false,
        is_movable: false,
        is_minimizable: false,
        window_background: WindowBackgroundAppearance::Transparent,
        ..Default::default()
    };
    // This simple popup needs no component window frame or overlay host.
    let mut popup_view = None;
    let opened = cx.open_window(options, |window, cx| {
        window.set_window_title("AttackShark X11 Windows quick controls");
        let popup = cx.new(|cx| TrayPopup::new(snapshot, window, cx));
        popup_view = Some(popup.clone());
        popup
    });
    match opened {
        Ok(window) => {
            let window: AnyWindowHandle = window.into();
            let runtime = cx.global_mut::<Runtime>();
            runtime.popup_window = Some(window);
            runtime.popup = popup_view;
            let _ = window.update(cx, |_, window, _| {
                platform::remove_popup_frame(window);
                window.activate_window();
                // Hidden Windows windows acquire their final client size on activation.
                window.on_next_frame(move |window, _| platform::remove_popup_frame(window));
                window.refresh();
            });
            crate::diagnostics::event("TRAY", "Popup created on demand");
        }
        Err(error) => {
            crate::diagnostics::event("ERROR", format!("Tray popup: {error:#}"));
            show_window(cx);
        }
    }
}
pub fn dismiss_popup_if(id: WindowId, cx: &mut App) {
    cx.spawn(async move |cx| {
        // Explorer takes focus on mouse-down, before the tray's mouse-up activation arrives.
        loop {
            let current = cx.update(|cx| {
                cx.try_global::<Runtime>()
                    .is_some_and(|r| r.popup_window.is_some_and(|w| w.window_id() == id))
            });
            if !current {
                return;
            }
            if !platform::popup_pointer_down() {
                break;
            }
            cx.background_executor()
                .timer(std::time::Duration::from_millis(16))
                .await;
        }
        cx.background_executor()
            .timer(std::time::Duration::from_millis(60))
            .await;
        cx.update(|cx| {
            let Some(window) = cx.try_global::<Runtime>().and_then(|r| r.popup_window) else {
                return;
            };
            if window.window_id() == id
                && window
                    .update(cx, |_, w, _| !w.is_window_active())
                    .unwrap_or(false)
            {
                close_popup(cx);
            }
        });
    })
    .detach();
}
pub fn close_popup(cx: &mut App) {
    if let Some(window) = cx.global::<Runtime>().popup_window {
        if let Err(error) = window.update(cx, |_, window, _| window.remove_window()) {
            crate::diagnostics::event("ERROR", format!("Close tray popup: {error:#}"));
        }
    }
}
fn refresh_popup(cx: &mut App) {
    let runtime = cx.global::<Runtime>();
    if let Some(popup) = runtime.popup.clone() {
        let snapshot = Snapshot::from_model(runtime.active_model(cx));
        popup.update(cx, |popup, cx| {
            popup.update_snapshot(snapshot, cx);
        });
    }
}

#[cfg(all(test, feature = "ui-tests"))]
mod tests {
    use super::{Model, Runtime, dismiss_popup_if, platform, show_popup};
    use gpui_kit::{AppContext, TestAppContext};
    #[gpui_kit::test]
    fn repeated_tray_clicks_toggle_and_stale_focus_loss_cannot_close_a_new_popup(
        cx: &mut TestAppContext,
    ) {
        cx.update(|cx| {
            cx.set_global(Runtime {
                model: Model::new(),
                instance: platform::test_instance(),
                ui: None,
                window: None,
                tray: None,
                popup: None,
                popup_window: None,
                signature: String::new(),
                icon_state: (crate::icon::TrayState::Disconnected, false, None),
                ui_initialized: false,
                bounds: None,
            });
            show_popup(cx);
        });
        let first = cx.update(|cx| cx.global::<Runtime>().popup_window.unwrap());
        cx.update(|cx| {
            dismiss_popup_if(first.window_id(), cx);
            show_popup(cx);
            assert!(
                first.update(cx, |_, _, _| ()).is_err(),
                "second click must close the popup"
            );
            show_popup(cx);
        });
        let next = cx.update(|cx| cx.global::<Runtime>().popup_window.unwrap());
        assert_ne!(next.window_id(), first.window_id());
        cx.run_until_parked();
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(100));
        cx.run_until_parked();
        cx.update(|cx| {
            assert!(
                next.update(cx, |_, _, _| ()).is_ok(),
                "stale focus-loss work must not dismiss the replacement"
            );
            show_popup(cx);
            assert!(
                next.update(cx, |_, _, _| ()).is_err(),
                "next click must close the replacement"
            );
        });
    }
}
pub fn show_section(section: Option<crate::ui::QuickSection>, cx: &mut App) {
    show_window(cx);
    if let Some(ui) = cx.global::<Runtime>().ui.clone() {
        ui.update(cx, |ui, cx| ui.open_section(section, cx));
    }
}
