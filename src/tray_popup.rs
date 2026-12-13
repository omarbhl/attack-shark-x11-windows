//! Small, disposable tray window. Its snapshot never owns a HID controller.
use crate::{
    model::Model,
    ui::{QuickSection, theme::*},
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    component::{
        Disableable,
        button::{Button, ButtonVariants},
        label::Label,
    },
    *,
};

#[derive(Clone, PartialEq)]
pub(crate) struct Snapshot {
    dpi: u16,
    polling: u16,
    lights_on: bool,
    can_change: bool,
    sync_label: &'static str,
    artwork: &'static str,
    connection: &'static str,
    connection_icon: &'static str,
    battery: String,
    percentage_color: u32,
    battery_percent: Option<u8>,
    battery_state: &'static str,
    battery_visual: crate::ui::battery::BatteryVisual,
    connection_color: u32,
}
impl Snapshot {
    pub(crate) fn from_model(model: &Model) -> Self {
        use crate::icon::TrayState;
        let state = TrayState::from_status(&model.status);
        let battery = match state {
            TrayState::Disconnected | TrayState::Unknown => "—".into(),
            TrayState::Charging(_) => model
                .status
                .battery
                .map(|p| format!("{p}%"))
                .unwrap_or("Charging".into()),
            TrayState::Level(p) => format!("{p}%"),
        };
        let (connection, connection_icon, connection_color) = match &model.status.connected {
            None => ("Disconnected", "radio", SILVER),
            Some(d) if d.wired => ("USB wired", "usb", WIRED),
            Some(_) => ("2.4 GHz", "radio", WIRELESS),
        };
        let battery_state = match state {
            TrayState::Disconnected => "Not connected",
            TrayState::Unknown => "Waiting for telemetry",
            TrayState::Charging(_) => "Charging",
            TrayState::Level(_) => match model.status.battery_state {
                Some(2) => "Fully charged",
                Some(1) => "Discharging",
                _ => "Charge state unknown",
            },
        };
        let battery_visual = crate::ui::battery::BatteryVisual::from_status(&model.status);
        let failed = model.write_unconfirmed();
        let reading = model.device.is_reading();
        let sync_label = if model.status.connected.is_none() {
            "Offline"
        } else if model.recovering() {
            "Recovering…"
        } else if reading {
            "Reading…"
        } else if failed {
            "Unconfirmed"
        } else if !model.valid {
            "Check app"
        } else if model.in_flight.is_some() || model.dirty_at.is_some() {
            "Syncing…"
        } else if model.confirmed.as_ref() == Some(&model.store.config) {
            "Synced"
        } else {
            "Local settings"
        };
        Self {
            dpi: model.store.config.dpi[model.store.config.stage],
            polling: model.store.config.polling,
            lights_on: model.lighting_enabled(),
            can_change: model.status.connected.is_some() && model.valid && !failed && !reading,
            sync_label,
            artwork: model.store.side_artwork(),
            connection,
            connection_icon,
            battery,
            percentage_color: state
                .percentage_color(model.store.tray_colors)
                .unwrap_or(SILVER),
            battery_percent: model.status.battery.filter(|_| battery_visual.available),
            battery_state,
            battery_visual,
            connection_color,
        }
    }
}
pub(crate) struct TrayPopup {
    pub(crate) snapshot: Snapshot,
    focus: FocusHandle,
    background: Option<std::sync::Arc<RenderImage>>,
    artwork: Option<std::sync::Arc<RenderImage>>,
}
fn decode_png(bytes: Vec<u8>, cx: &App) -> Option<std::sync::Arc<RenderImage>> {
    match Image::from_bytes(ImageFormat::Png, bytes).to_image_data(cx.svg_renderer()) {
        Ok(image) => Some(image),
        Err(error) => {
            crate::diagnostics::event("ERROR", format!("Popup image: {error}"));
            None
        }
    }
}
fn prepare_artwork(path: &str, cx: &App) -> Option<std::sync::Arc<RenderImage>> {
    match crate::Assets.load(path) {
        Ok(Some(bytes)) => decode_png(bytes.into_owned(), cx),
        _ => {
            crate::diagnostics::event("ERROR", format!("Popup artwork unavailable: {path}"));
            None
        }
    }
}
impl TrayPopup {
    pub(crate) fn new(snapshot: Snapshot, window: &mut Window, cx: &mut Context<Self>) -> Self {
        // Decode before the native popup is shown; resource-backed images load asynchronously.
        let background =
            crate::ui::theme::asset("ui/tray-panel.png").and_then(|bytes| decode_png(bytes, cx));
        let artwork = prepare_artwork(snapshot.artwork, cx);
        window.set_rem_size(px(16.));
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        cx.observe_window_activation(window, |_, window, cx| {
            if !window.is_window_active() {
                let id = window.window_handle().window_id();
                cx.defer(move |cx| crate::tray::dismiss_popup_if(id, cx));
            }
        })
        .detach();
        Self {
            snapshot,
            focus,
            background,
            artwork,
        }
    }
    pub(crate) fn update_snapshot(&mut self, snapshot: Snapshot, cx: &mut Context<Self>) {
        if self.snapshot != snapshot {
            if self.snapshot.artwork != snapshot.artwork {
                self.artwork = prepare_artwork(snapshot.artwork, cx);
            }
            self.snapshot = snapshot;
            cx.notify();
        }
    }
    fn shortcut(
        id: &'static str,
        title: &'static str,
        symbol: &'static str,
        value: String,
        enabled: bool,
        compact: bool,
        action: fn(&mut App),
    ) -> Button {
        let accented = enabled && (id == "quick-dpi" || (id == "quick-lighting" && value == "On"));
        Button::new(id)
            .ghost()
            .flex_1()
            .min_w_0()
            .h(px(if compact { 72. } else { 82. }))
            .p(px(4.))
            .rounded(px(13.))
            .border_1()
            .border_color(rgba(BORDER))
            .bg(glass_fill())
            .when(accented, |b| {
                b.bg(selected_fill()).border_color(rgb(LAVENDER)).border_2()
            })
            .shadow(glass_shadows())
            .disabled(!enabled)
            .accessibility_label(format!("{title}: {value}"))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_1()
                    .child(symbol_icon(symbol, 21.).text_color(rgb(if accented {
                        LAVENDER
                    } else {
                        FROST
                    })))
                    .child(
                        label(title)
                            .text_color(rgb(FROST))
                            .text_size(px(11.))
                            .line_height(px(14.)),
                    )
                    .child(
                        label(value)
                            .font_family(MONO_FONT)
                            .font_weight(FontWeight::BOLD)
                            .text_size(px(if id == "quick-polling" { 13. } else { 15. }))
                            .line_height(px(16.))
                            .text_color(rgb(if accented { LAVENDER_HIGHLIGHT } else { SNOW })),
                    ),
            )
            .on_click(move |_, _, cx| cx.defer(action))
    }
}
fn label(value: impl Into<SharedString>) -> Label {
    Label::new(value).font_family(UI_FONT)
}
fn symbol_icon(name: &str, size: f32) -> Svg {
    svg()
        .path(SharedString::from(format!("ui/{name}.svg")))
        .size(px(size))
        .text_color(rgb(SNOW))
}
impl Render for TrayPopup {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let s = &self.snapshot;
        let compact =
            window.viewport_size().height < px(360.) || window.viewport_size().width < px(360.);
        let header = div()
            .h(px(32.))
            .text_color(rgb(INK))
            .flex()
            .items_center()
            .gap(px(7.))
            .child(
                svg()
                    .path("attackshark-x11-windows-white.svg")
                    .w(px(50.))
                    .h(px(29.))
                    .text_color(rgb(INK)),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        label("AttackShark X11")
                            .text_size(px(17.))
                            .line_height(px(19.))
                            .font_weight(FontWeight::BOLD)
                            .italic(),
                    )
                    .child(
                        label("W I N D O W S    S T U D I O")
                            .text_size(px(8.))
                            .line_height(px(10.))
                            .text_color(rgb(SILVER)),
                    ),
            )
            .child(
                Button::new("popup-settings")
                    .ghost()
                    .p_0()
                    .size(px(31.))
                    .flex_shrink_0()
                    .accessibility_label("Open application settings")
                    .rounded_full()
                    .border_1()
                    .border_color(rgba(BORDER_HIGHLIGHT))
                    .bg(glass_fill())
                    .child(symbol_icon("settings", 17.).text_color(rgb(FROST)))
                    .on_click(|_, _, cx| {
                        cx.defer(|cx| crate::tray::show_section(Some(QuickSection::Settings), cx))
                    }),
            );
        let connected = s.connection != "Disconnected";
        let mut bar = div()
            .w_full()
            .h(px(5.))
            .rounded_full()
            .overflow_hidden()
            .relative()
            .bg(rgba(0xC7CDD42A))
            .child(
                div()
                    .h_full()
                    .w(relative(s.battery_percent.unwrap_or(0) as f32 / 100.))
                    .bg(rgb(s.battery_visual.color)),
            );
        for i in 1..10 {
            bar = bar.child(
                div()
                    .absolute()
                    .left(relative(i as f32 / 10.))
                    .top_0()
                    .h_full()
                    .w(px(1.))
                    .bg(rgba(0x10131933)),
            );
        }
        let telemetry = div()
            .id("popup-telemetry")
            .test_support()
            .w(px(122.))
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(px(3.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .h(px(15.))
                    .child(div().size(px(7.)).rounded_full().bg(rgb(if connected {
                        CONNECTED
                    } else {
                        SILVER
                    })))
                    .child(
                        label(if connected {
                            "Connected"
                        } else {
                            "Disconnected"
                        })
                        .text_size(px(12.))
                        .text_color(rgb(FROST)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .h(px(17.))
                    .child(symbol_icon(s.connection_icon, 17.).text_color(rgb(s.connection_color)))
                    .child(
                        label(if connected { s.connection } else { "Offline" })
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .h(px(32.))
                    .child(s.battery_visual.render(34.))
                    .child(
                        label(if s.battery_percent.is_some() {
                            s.battery.clone()
                        } else {
                            "—".into()
                        })
                        .font_family(MONO_FONT)
                        .text_size(px(24.))
                        .line_height(px(28.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(s.percentage_color)),
                    ),
            )
            .child(bar)
            .child(
                label(s.battery_state)
                    .line_height(px(14.))
                    .text_size(px(11.))
                    .text_color(rgb(SILVER)),
            );
        // The white side photo is square with transparent bands above and below.
        // Center its full canvas and clip only the padding inside the device row.
        let white = s.artwork == "mouse/white-side-transparent.png";
        let device = div()
            .w_full()
            .h(px(if compact { 102. } else { 112. }))
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(13.))
            .pb(px(if compact { 4. } else { 10. }))
            .border_b_1()
            .border_color(rgba(BORDER_HIGHLIGHT))
            .child(
                div()
                    .id("popup-mouse")
                    .test_support()
                    .flex_1()
                    .min_w_0()
                    .h(px(101.))
                    .pb(px(10.))
                    .when(white, |d| d.flex().items_center().overflow_hidden())
                    .children(self.artwork.clone().map(|image| {
                        img(image)
                            .id("popup-artwork")
                            .size_full()
                            .when(white, |i| i.h(px(220.)).flex_shrink_0())
                            .object_fit(ObjectFit::Contain)
                            .test_support()
                    })),
            )
            .child(telemetry);
        let shortcuts = div()
            .flex()
            .gap(px(6.))
            .w_full()
            .child(Self::shortcut(
                "quick-dpi",
                "DPI",
                "mouse",
                s.dpi.to_string(),
                s.can_change,
                compact,
                |cx| cx.dispatch_action(&crate::tray::NextStage),
            ))
            .child(Self::shortcut(
                "quick-polling",
                "Polling",
                "wave",
                format!("{} Hz", s.polling),
                s.can_change,
                compact,
                |cx| cx.dispatch_action(&crate::tray::NextPolling),
            ))
            .child(Self::shortcut(
                "quick-macros",
                "Macros",
                "layers",
                "Edit".into(),
                true,
                compact,
                |cx| crate::tray::show_section(Some(QuickSection::Macros), cx),
            ))
            .child(Self::shortcut(
                "quick-lighting",
                "Lighting",
                "sun",
                if s.lights_on { "On" } else { "Off" }.into(),
                s.can_change,
                compact,
                |cx| cx.dispatch_action(&crate::tray::ToggleLighting),
            ));
        let actions =
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(5.))
                .child(
                    Button::new("popup-open")
                        .custom(crate::ui::theme::primary_button(cx))
                        .w_full()
                        .h(px(34.))
                        .rounded(px(12.))
                        .border_1()
                        .border_color(rgb(LAVENDER_HIGHLIGHT))
                        .bg(linear_gradient(
                            110.,
                            linear_color_stop(rgb(0xC5B5F8), 0.),
                            linear_color_stop(rgb(LAVENDER), 1.),
                        ))
                        .text_color(rgb(DARK))
                        .accessibility_label("Open mouse settings")
                        .child(
                            div()
                                .w_full()
                                .relative()
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    label("Open mouse settings")
                                        .text_size(px(13.))
                                        .text_color(rgb(DARK))
                                        .font_weight(FontWeight::SEMIBOLD),
                                )
                                .child(
                                    symbol_icon("arrow-up-right", 15.)
                                        .text_color(rgb(DARK))
                                        .absolute()
                                        .right_0(),
                                ),
                        )
                        .on_click(|_, _, cx| cx.defer(|cx| crate::tray::show_section(None, cx))),
                )
                .child(
                    div()
                        .w_full()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .when(s.sync_label == "Synced", |d| {
                                    d.child(symbol_icon("check", 14.).text_color(rgb(FROST)))
                                })
                                .child(
                                    label(if s.sync_label == "Local settings" {
                                        ""
                                    } else {
                                        s.sync_label
                                    })
                                    .text_size(px(11.))
                                    .text_color(rgb(match s.sync_label {
                                        "Unconfirmed" | "Check app" => DANGER,
                                        "Synced" => FROST,
                                        _ => SILVER,
                                    })),
                                ),
                        )
                        .child(
                            Button::new("popup-quit")
                                .ghost()
                                .h(px(25.))
                                .px(px(4.))
                                .rounded(px(10.))
                                .accessibility_label("Quit AttackShark X11 Windows")
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .child(symbol_icon("power", 14.).text_color(rgb(FROST)))
                                        .child(label("Quit").text_size(px(11.))),
                                )
                                .on_click(|_, _, cx| {
                                    cx.defer(|cx| cx.dispatch_action(&crate::tray::Quit))
                                }),
                        ),
                );
        let panel = div()
            .absolute()
            .left_0()
            .right_0()
            .top_0()
            .bottom_0()
            .rounded(px(22.))
            .bg(rgb(DARK))
            .overflow_hidden()
            .children(self.background.clone().map(|image| {
                img(image)
                    .absolute()
                    .size_full()
                    .object_fit(ObjectFit::Fill)
            }))
            .child(
                div()
                    .relative()
                    .size_full()
                    .px(px(if compact { 12. } else { 16. }))
                    .pt(px(if compact { 10. } else { 14. }))
                    .pb(px(9.))
                    .flex()
                    .flex_col()
                    .justify_between()
                    .child(header)
                    .child(device)
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                label("Q U I C K   C O N T R O L S")
                                    .text_size(px(9.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .line_height(px(12.))
                                    .text_color(rgb(FROST)),
                            )
                            .child(shortcuts),
                    )
                    .child(actions),
            );
        div()
            .id("tray-popup")
            .size_full()
            .relative()
            .text_color(rgb(SNOW))
            .text_size(px(14.))
            .font_family(UI_FONT)
            .track_focus(&self.focus)
            .on_key_down(|event, window, cx| {
                if event.keystroke.key == "escape" {
                    cx.stop_propagation();
                    cx.defer(crate::tray::close_popup);
                } else if event.keystroke.key == "tab" {
                    cx.stop_propagation();
                    if event.keystroke.modifiers.shift {
                        window.focus_prev(cx);
                    } else {
                        window.focus_next(cx);
                    }
                }
            })
            .child(panel)
    }
}

#[cfg(all(test, feature = "ui-tests"))]
mod render_tests {
    use super::{Model, Snapshot, TrayPopup};
    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{TestAppContext, px, size};
    #[gpui_kit::test]
    fn white_mouse_stays_centered_across_display_scales(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::ui::theme::init(cx);
        });
        let mut model = Model::new();
        model.store.mouse_image = 0;
        let (_, cx) =
            cx.add_window_view(|w, cx| TrayPopup::new(Snapshot::from_model(&model), w, cx));
        for scale in [1., 1.25, 1.5, 1.75, 2.] {
            cx.simulate_scale_factor_change(scale);
            for (width, height) in [(380., 365.), (340., 345.)] {
                cx.simulate_resize(size(px(width), px(height)));
                let (frame, photo, telemetry, controls) = cx.update(|w, cx| {
                    w.render_frame(cx);
                    (
                        w.find("popup-mouse").bounds(),
                        w.find("popup-artwork").bounds(),
                        w.find("popup-telemetry").bounds(),
                        w.find("quick-dpi").bounds(),
                    )
                });
                assert!((photo.center().y - frame.center().y + px(5.)).abs() <= px(1.));
                assert!((photo.size.width - frame.size.width).abs() <= px(1.));
                assert!(photo.right() <= telemetry.left());
                assert!(frame.bottom() < controls.top());
            }
        }
    }
    #[gpui_kit::test]
    fn popup_controls_render_without_conflicting_hover_styles(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::ui::theme::init(cx);
        });
        let (popup, cx) =
            cx.add_window_view(|w, cx| TrayPopup::new(Snapshot::from_model(&Model::new()), w, cx));
        popup.read_with(cx, |s, _| {
            assert!(
                s.background.is_some(),
                "background must be decoded before the first frame"
            );
            assert!(
                s.artwork.is_some(),
                "mouse picture must be decoded before the first frame"
            );
        });
        let initial = popup.read_with(cx, |s, _| s.artwork.clone().unwrap());
        popup.update(cx, |s, cx| {
            let mut model = Model::new();
            model.store.mouse_image = 2;
            s.update_snapshot(Snapshot::from_model(&model), cx);
        });
        popup.read_with(cx, |s, _| {
            assert!(
                !std::sync::Arc::ptr_eq(&initial, s.artwork.as_ref().unwrap()),
                "artwork must swap with the saved color"
            )
        });
        for (width, height) in [(380., 365.), (340., 345.)] {
            cx.simulate_resize(size(px(width), px(height)));
            cx.update(|w, cx| {
                w.render_frame(cx);
                for id in [
                    "popup-settings",
                    "quick-dpi",
                    "quick-polling",
                    "quick-macros",
                    "quick-lighting",
                    "popup-open",
                    "popup-quit",
                ] {
                    let control = w.find(id);
                    let bounds = control.bounds();
                    assert!(control.visible(), "{id} hidden");
                    assert!(
                        bounds.origin.x >= px(0.)
                            && bounds.origin.x + bounds.size.width <= px(width),
                        "{id} horizontal overflow: {bounds:?}"
                    );
                    assert!(
                        bounds.origin.y >= px(0.)
                            && bounds.origin.y + bounds.size.height <= px(height - 6.),
                        "{id} vertical overflow: {bounds:?}"
                    );
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Snapshot;
    use crate::{device::DeviceEntry, model::Model, platform::HidCapabilities};
    use std::time::{Duration, Instant};
    #[test]
    fn disconnected_edits_never_report_syncing() {
        let mut m = Model::new();
        m.set_polling_rate(500);
        let s = Snapshot::from_model(&m);
        assert_eq!(s.sync_label, "Offline");
        assert!(!s.can_change);
    }
    #[test]
    fn popup_state_tracks_device_artwork_battery_and_synchronization() {
        let mut m = Model::new();
        let s = Snapshot::from_model(&m);
        assert!(!s.can_change);
        assert_eq!(s.battery, "—");
        m.status.connected = Some(DeviceEntry {
            path: "mock".into(),
            name: "Test".into(),
            wired: false,
            pid: 0xfa60,
            caps: HidCapabilities {
                page: 11,
                usage: 0,
                input: 0,
                output: 0,
                feature: 134,
            },
        });
        m.status.battery = Some(78);
        m.status.battery_state = Some(1);
        m.status.battery_seen = Some(Instant::now());
        m.store.mouse_image = 2;
        m.store.config.polling = 500;
        let s = Snapshot::from_model(&m);
        assert!(s.can_change);
        assert_eq!(s.battery, "78%");
        assert_eq!(s.battery_percent, Some(78));
        m.store.tray_colors[0] = 0x1211CC;
        assert_eq!(Snapshot::from_model(&m).percentage_color, 0x1211CC);
        assert_eq!(s.battery_state, "Discharging");
        assert_eq!(s.polling, 500);
        assert!(s.artwork.contains("black"));
        assert_eq!(s.connection_icon, "radio");
        m.status.battery_state = Some(3);
        assert_eq!(Snapshot::from_model(&m).battery_state, "Charging");
        assert_eq!(Snapshot::from_model(&m).connection, "2.4 GHz");
        assert_eq!(
            crate::icon::TrayState::from_status(&m.status),
            crate::icon::TrayState::Charging(Some(78))
        );
        assert_eq!(Snapshot::from_model(&m).battery, "78%");
        m.status.battery = None;
        assert_eq!(
            crate::icon::TrayState::from_status(&m.status),
            crate::icon::TrayState::Charging(None)
        );
        assert_eq!(Snapshot::from_model(&m).battery, "Charging");
        m.status.battery = Some(78);
        m.status.battery_state = Some(1);
        m.status.connected.as_mut().unwrap().wired = true;
        assert_eq!(Snapshot::from_model(&m).connection_icon, "usb");
        m.confirmed = Some(m.store.config.clone());
        assert_eq!(Snapshot::from_model(&m).sync_label, "Synced");
        m.status.result = Some((1, m.store.config.clone(), false));
        let s = Snapshot::from_model(&m);
        assert!(!s.can_change);
        assert_eq!(s.sync_label, "Recovering…");
        m.status.battery_seen = Some(Instant::now() - Duration::from_secs(61));
        assert_eq!(Snapshot::from_model(&m).battery, "—");
        assert_eq!(Snapshot::from_model(&m).battery_percent, None);
    }
}
