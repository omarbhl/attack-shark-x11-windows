//! Window chrome, navigation and persistent application feedback.
use super::controls::icon;
use super::*;
use gpui_kit::component::scroll::ScrollableElement;

impl Ui {
    fn navigation(&self, _compact: bool, cx: &Context<Self>) -> Div {
        let mut links = div().flex().flex_col().gap(px(4.));
        for (page, id, symbol, title) in [
            (Page::Overview, "nav-overview", "home", "Overview"),
            (Page::Lighting, "nav-lighting", "sun", "Light settings"),
            (Page::Buttons, "nav-buttons", "mouse", "Button assignments"),
            (Page::Macros, "nav-macros", "macro", "Macros"),
            (Page::TrayIcon, "nav-tray-icon", "battery", "Tray icon"),
            (Page::Profiles, "nav-Profiles", "user", "Profiles"),
            (Page::Device, "nav-Device", "chip", "Device"),
        ] {
            links = links.child(self.nav_button(page, id, symbol, title, cx));
        }
        div()
            .w(px(NAV_WIDTH))
            .h_full()
            .flex_shrink_0()
            .border_r_1()
            .border_color(rgba(0xE0E4EB1A))
            .bg(linear_gradient(
                180.,
                linear_color_stop(rgba(0x1B2029B8), 0.),
                linear_color_stop(rgba(0x101319D6), 1.),
            ))
            .child(
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .p(px(16.))
                    .gap(px(24.))
                    .child(
                        div()
                            .h(px(60.))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .gap(px(12.))
                            .px(px(8.))
                            .child(
                                svg()
                                    .path("attackshark-x11-windows-white.svg")
                                    .w(px(34.))
                                    .h(px(25.))
                                    .text_color(rgb(SNOW)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.))
                                    .child(
                                        text("AttackShark")
                                            .text_size(px(16.))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(
                                        text("X11 · WINDOWS")
                                            .text_size(px(10.))
                                            .text_color(rgb(FROST)),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .id("sidebar-navigation")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scrollbar()
                            .child(links),
                    )
                    .child(
                        div()
                            .border_t_1()
                            .border_color(rgba(BORDER))
                            .pt(px(16.))
                            .flex()
                            .flex_col()
                            .gap(px(12.))
                            .child(self.nav_button(
                                Page::Settings,
                                "nav-settings",
                                "settings",
                                "Settings",
                                cx,
                            ))
                            .child(
                                mono(format!("v{} · Windows", env!("CARGO_PKG_VERSION")))
                                    .text_size(px(11.))
                                    .text_color(rgb(FROST))
                                    .px(px(12.)),
                            ),
                    ),
            )
    }

    fn nav_button(
        &self,
        page: Page,
        id: &'static str,
        symbol: &str,
        title: &str,
        cx: &Context<Self>,
    ) -> Button {
        Button::new(id)
            .ghost()
            .border_1()
            .border_color(rgba(0x00000000))
            .when(self.page == page, |b| {
                b.bg(elevated_fill()).border_color(rgba(BORDER_HIGHLIGHT))
            })
            .w_full()
            .h(px(40.))
            .rounded(px(14.))
            .justify_start()
            .px_3()
            .accessibility_label(title.to_owned())
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(icon(symbol, 21.).text_color(rgb(if self.page == page {
                        SNOW
                    } else {
                        FROST
                    })))
                    .child(
                        text(title.to_owned())
                            .flex_1()
                            .min_w_0()
                            .text_size(px(13.))
                            .text_color(rgb(if self.page == page { INK } else { FROST })),
                    ),
            )
            .on_click(cx.listener(move |s, _, _, cx| {
                s.recording = None;
                s.page = page;
                cx.notify();
            }))
    }

    fn window_chrome(&self, cx: &Context<Self>) -> Div {
        div()
            .h(px(30.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_end()
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .on_mouse_down(MouseButton::Left, |event, w, _| {
                        if event.click_count == 2 {
                            platform::toggle_maximize(w);
                        } else {
                            platform::begin_move(w);
                        }
                    }),
            )
            .child(
                Button::new("window-minimize")
                    .text_color(rgb(INK))
                    .ghost()
                    .accessibility_label("Minimize")
                    .tooltip("Minimize")
                    .icon(component::Icon::default().path("ui/minimize.svg"))
                    .on_click(|_, w, cx| {
                        cx.stop_propagation();
                        let _ = w;
                        cx.defer(crate::tray::minimize_window);
                    }),
            )
            .child(
                Button::new("window-maximize")
                    .text_color(rgb(INK))
                    .ghost()
                    .accessibility_label("Maximize or restore")
                    .tooltip("Maximize or restore")
                    .icon(component::Icon::default().path("ui/maximize.svg"))
                    .on_click(|_, w, cx| {
                        cx.stop_propagation();
                        platform::toggle_maximize(w);
                    }),
            )
            .child(
                Button::new("window-close")
                    .text_color(rgb(INK))
                    .ghost()
                    .accessibility_label("Close")
                    .tooltip("Close")
                    .icon(component::Icon::default().path("ui/close.svg"))
                    .on_click(cx.listener(|s, _, w, cx| {
                        cx.stop_propagation();
                        let _ = (s, w);
                        cx.defer(crate::tray::close_window);
                    })),
            )
    }

    fn sync_badge(&self, cx: &Context<Self>) -> Button {
        let (label, color) = if self.model.status.connected.is_none() {
            ("Offline", SILVER)
        } else if self.model.recovering() {
            ("Recovering…", INFO)
        } else if self.model.device.is_reading() {
            ("Reading…", INFO)
        } else if !self.model.valid {
            ("Check input", DANGER)
        } else if self.model.write_unconfirmed() {
            ("Retry sync", CAUTION)
        } else if self.model.in_flight.is_some() || self.model.dirty_at.is_some() {
            ("Syncing…", INFO)
        } else if self.model.confirmed.as_ref() == Some(&self.model.store.config) {
            ("Synced", GOOD)
        } else {
            ("Automatic sync", INFO)
        };
        Button::new("sync-details")
            .ghost()
            .w(px(138.))
            .h(px(32.))
            .px(px(6.))
            .tooltip(self.model.message.clone())
            .accessibility_label(if label == "Retry sync" {
                "Retry sync"
            } else {
                "Open device diagnostics"
            })
            .on_click(cx.listener(|s, _, _, cx| {
                if s.model.write_unconfirmed() {
                    if !s.model.recovering() {
                        s.model.retry_sync();
                    }
                    cx.notify();
                    return;
                }
                s.recording = None;
                s.page = Page::Device;
                cx.notify();
            }))
            .rounded_full()
            .border_1()
            .border_color(rgba(BORDER_HIGHLIGHT))
            .bg(glass_fill())
            .flex()
            .items_center()
            .gap_2()
            .child(icon("wave", 16.).text_color(rgb(color)))
            .child(
                text(if label == "Synced" {
                    "Automatic sync"
                } else {
                    label
                })
                .text_size(px(11.))
                .text_color(rgb(color)),
            )
    }
    fn page_header(&self, cx: &Context<Self>) -> Div {
        let title = match self.page {
            Page::Overview => "X11",
            Page::Lighting => "Light settings",
            Page::Buttons => "Button assignments",
            Page::Macros => "Macros",
            Page::TrayIcon => "Tray icon",
            Page::Profiles => "Profiles",
            Page::Device => "Device",
            Page::Settings => "Settings",
        };
        row()
            .h(px(76.))
            .flex_shrink_0()
            .gap(px(16.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(
                        text("ATTACK SHARK X11")
                            .text_size(px(10.))
                            .text_color(rgb(FROST)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .gap(px(12.))
                            .child(
                                text(title)
                                    .text_size(px(if self.page == Page::Buttons {
                                        22.
                                    } else if self.page == Page::Overview {
                                        32.
                                    } else {
                                        28.
                                    }))
                                    .line_height(px(38.))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .when(self.page == Page::Overview, |d| {
                                d.child(text("Wireless Gaming Mouse").text_color(rgb(FROST)))
                            }),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(self.sync_badge(cx))
                    .child(self.profile_menu("profiles", cx))
                    .child(
                        Button::new("header-settings")
                            .ghost()
                            .size(px(40.))
                            .rounded_full()
                            .bg(glass_fill())
                            .border_1()
                            .border_color(rgba(BORDER))
                            .icon(component::Icon::default().path("ui/settings.svg"))
                            .accessibility_label("Application settings")
                            .tooltip("Application settings")
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.recording = None;
                                s.page = Page::Settings;
                                cx.notify();
                            })),
                    ),
            )
    }
    fn connection_strip(&self) -> Div {
        let connected = self.model.status.connected.is_some();
        let fresh = connected
            && self
                .model
                .status
                .battery_seen
                .is_some_and(|at| at.elapsed().as_secs() < 60);
        let (symbol, connection, color) = match &self.model.status.connected {
            Some(d) if d.wired => ("usb", "USB wired", WIRED),
            Some(_) => ("radio", "2.4 GHz", WIRELESS),
            None => ("radio", "Not connected", SILVER),
        };
        div()
            .h(px(38.))
            .flex_shrink_0()
            .px_4()
            .rounded_full()
            .border_1()
            .border_color(rgba(BORDER_HIGHLIGHT))
            .bg(glass_fill())
            .flex()
            .items_center()
            .gap_4()
            .child(
                text(if connected {
                    "• Connected"
                } else {
                    "Disconnected"
                })
                .text_size(px(12.))
                .text_color(rgb(if connected { CONNECTED } else { DANGER })),
            )
            .child(text("│").text_color(rgb(SLATE)))
            .child(super::battery::BatteryVisual::from_status(&self.model.status).render(28.))
            .child(
                mono(
                    self.model
                        .status
                        .battery
                        .filter(|_| fresh)
                        .map(|p| format!("{p}%"))
                        .unwrap_or("—".into()),
                )
                .text_size(px(12.))
                .text_color(rgb(self.battery_color())),
            )
            .child(text("│").text_color(rgb(SLATE)))
            .child(icon(symbol, 18.).text_color(rgb(color)))
            .child(text(connection).text_size(px(12.)).text_color(rgb(SNOW)))
            .child(div().flex_1())
            .child(
                svg()
                    .path("attackshark-x11-windows-white.svg")
                    .w(px(44.))
                    .h(px(24.))
                    .text_color(rgb(SILVER)),
            )
    }
}

impl Render for Ui {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        window.set_rem_size(px(16.));
        if self.model.needs_field_sync {
            self.sync_fields(window, cx);
            self.sync_macro_fields(window, cx);
            self.model.needs_field_sync = false;
        }
        self.sync_sliders(window, cx);
        let viewport = window.viewport_size();
        let compact = viewport.width < px(1200.);
        let content = match self.page {
            Page::Overview => self.overview(cx, compact),
            Page::Lighting => self.lighting_controls(cx).into_any_element(),
            Page::Buttons => self
                .button_controls(cx, compact, f32::from(viewport.height))
                .into_any_element(),
            Page::Macros => self
                .macro_controls(cx, compact, f32::from(viewport.height))
                .into_any_element(),
            Page::TrayIcon => self.tray_icon_settings(cx).into_any_element(),
            Page::Profiles => self.profiles(cx),
            Page::Device => self.device_page(cx),
            Page::Settings => self.settings(cx, viewport.height),
        };
        let controls = if self.page == Page::Buttons {
            div()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(self.connection_strip())
                .child(content)
                .into_any_element()
        } else {
            div()
                .id(("right-scroll", self.page as usize))
                .flex_1()
                .min_w_0()
                .min_h_0()
                .h_full()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_4()
                        .pr_2()
                        .pb_4()
                        .child(self.connection_strip())
                        .child(content),
                )
                .overflow_y_scrollbar()
                .scroll_bounce(false)
                .into_any_element()
        };
        let workspace = div()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .flex()
            .gap(px(24.))
            .px(px(24.))
            .pb(px(24.))
            .when(matches!(self.page, Page::Overview | Page::Profiles), |d| {
                d.child(self.device_rail(cx, compact, f32::from(viewport.height)))
            })
            .child(controls);
        let main = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(self.window_chrome(cx))
            .child(
                div()
                    .px(px(24.))
                    .pb(px(12.))
                    .flex_shrink_0()
                    .child(self.page_header(cx)),
            )
            .child(workspace);
        div()
            .size_full()
            .relative()
            .bg(linear_gradient(
                145.,
                linear_color_stop(rgb(SURFACE), 0.),
                linear_color_stop(rgb(DEEP), 1.),
            ))
            .text_color(rgb(INK))
            .text_size(px(14.))
            .font_family(UI_FONT)
            .child(
                img("ui/lunar-backdrop.png")
                    .absolute()
                    .top_0()
                    .left_0()
                    .w(viewport.width)
                    .h(viewport.height)
                    .object_fit(ObjectFit::Fill),
            )
            .child(
                img("ui/curved-reflections.png")
                    .absolute()
                    .top_0()
                    .left_0()
                    .w(viewport.width)
                    .h(viewport.height)
                    .object_fit(ObjectFit::Fill),
            )
            .child(
                div()
                    .relative()
                    .size_full()
                    .flex()
                    .child(self.navigation(compact, cx))
                    .child(main),
            )
            .children((!window.is_maximized()).then(resize_grips))
    }
}

fn resize_grips() -> Div {
    let mut edges = div().absolute().inset_0();
    for (id, hit, cursor) in [
        ("left", 10, CursorStyle::ResizeLeftRight),
        ("right", 11, CursorStyle::ResizeLeftRight),
        ("top", 12, CursorStyle::ResizeUpDown),
        ("bottom", 15, CursorStyle::ResizeUpDown),
        ("tl", 13, CursorStyle::ResizeUpLeftDownRight),
        ("tr", 14, CursorStyle::ResizeUpRightDownLeft),
        ("bl", 16, CursorStyle::ResizeUpRightDownLeft),
        ("br", 17, CursorStyle::ResizeUpLeftDownRight),
    ] {
        let mut grip = div().id(id).absolute().cursor(cursor);
        grip = match id {
            "left" => grip.left_0().top(px(7.)).bottom(px(7.)).w(px(6.)),
            "right" => grip.right_0().top(px(7.)).bottom(px(7.)).w(px(6.)),
            "top" => grip.top_0().left(px(7.)).right(px(7.)).h(px(6.)),
            "bottom" => grip.bottom_0().left(px(7.)).right(px(7.)).h(px(6.)),
            "tl" => grip.top_0().left_0().size(px(9.)),
            "tr" => grip.top_0().right_0().size(px(9.)),
            "bl" => grip.bottom_0().left_0().size(px(9.)),
            _ => grip.bottom_0().right_0().size(px(9.)),
        };
        edges = edges.child(grip.on_mouse_down(MouseButton::Left, move |_, window, cx| {
            cx.stop_propagation();
            platform::begin_resize(window, hit);
        }));
    }
    edges
}
