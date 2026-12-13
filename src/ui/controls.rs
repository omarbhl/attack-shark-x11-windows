use super::*;

#[track_caller]
pub(super) fn text(value: impl Into<SharedString>) -> Label {
    Label::new(value).font_family(UI_FONT).text_size(px(13.))
}
pub(super) fn mono(value: impl Into<SharedString>) -> Label {
    text(value)
        .font_family(MONO_FONT)
        .font_features(FontFeatures(std::sync::Arc::new(vec![("tnum".into(), 1)])))
}
pub(super) fn row() -> Div {
    div().flex().items_center().justify_between().gap_3()
}
pub(super) fn panel() -> Div {
    div()
        .flex()
        .flex_col()
        .gap_4()
        .p_5()
        .rounded(px(18.))
        .bg(glass_fill())
        .border_1()
        .border_color(rgba(BORDER))
        .shadow(glass_shadows())
}
pub(super) fn icon(name: &str, size: f32) -> Svg {
    svg()
        .path(SharedString::from(format!("ui/{name}.svg")))
        .size(px(size))
        .text_color(rgb(INK))
}
pub(super) fn heading(symbol: &str, title: &str, subtitle: &str) -> Div {
    row()
        .justify_start()
        .gap_3()
        .child(icon(symbol, 23.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap_0p5()
                .child(
                    text(title.to_owned())
                        .text_size(px(18.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .line_height(px(22.)),
                )
                .children((!subtitle.is_empty()).then(|| {
                    text(subtitle.to_owned())
                        .text_size(px(9.))
                        .line_height(px(12.))
                        .text_color(rgb(FROST))
                })),
        )
}

impl Ui {
    pub(super) fn field(&self, index: usize, label: &str) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .id(SharedString::from(format!("field-{index}")))
            .child(text(label.to_owned()))
            .child(Input::new(&self.fields[index]).aria_label(label.to_owned()))
            .into_any_element()
    }
    pub(super) fn toggle(
        &self,
        id: &'static str,
        label: &str,
        value: bool,
        cx: &Context<Self>,
        f: fn(&mut Config, &bool),
    ) -> AnyElement {
        row()
            .id(SharedString::from(format!("toggle-{id}")))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(text(label.to_owned()))
                    .child(
                        text(if id == "angle" {
                            "Straightens motion."
                        } else {
                            "Reduces sensor jitter."
                        })
                        .text_size(px(10.))
                        .line_height(px(13.))
                        .text_color(rgb(MUTED)),
                    ),
            )
            .child(
                Switch::new(id)
                    .accessibility_label(label.to_owned())
                    .checked(value)
                    .on_click(cx.listener(move |this, v, _, cx| {
                        f(&mut this.model.store.config, v);
                        this.discrete(cx);
                    })),
            )
            .into_any_element()
    }
    pub(super) fn dropdown(
        &self,
        id: &'static str,
        label: String,
        options: Vec<String>,
        cx: &Context<Self>,
        f: fn(&mut Self, usize, &mut Window, &mut Context<Self>),
    ) -> AnyElement {
        let weak = cx.entity().downgrade();
        Button::new(id)
            .accessibility_label(label.clone())
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(text(label).text_size(px(12.)))
                    .child(text("⌄").text_size(px(12.)).text_color(rgb(MUTED))),
            )
            .rounded_full()
            .border_1()
            .border_color(rgba(BORDER))
            .bg(recessed_fill())
            .dropdown_menu(move |mut menu, _, _| {
                for (i, label) in options.iter().enumerate() {
                    let weak = weak.clone();
                    menu = menu.item(PopupMenuItem::new(label.clone()).on_click(
                        move |_, window, cx| {
                            let _ = weak.update(cx, |s, cx| f(s, i, window, cx));
                        },
                    ));
                }
                menu
            })
            .into_any_element()
    }
    pub(super) fn profile_menu(&self, id: &'static str, cx: &Context<Self>) -> AnyElement {
        let names: Vec<String> = PRESETS
            .iter()
            .map(|s| s.to_string())
            .chain(self.model.store.profiles.keys().cloned())
            .collect();
        let selected = self.model.store.selected_profile.clone();
        let weak = cx.entity().downgrade();
        Button::new(id)
            .ghost()
            .h(px(44.))
            .when(id == "profiles", |b| b.w(px(174.)))
            .when(id != "profiles", |b| b.w_full())
            .px(px(12.))
            .rounded(px(12.))
            .bg(recessed_fill())
            .border_1()
            .border_color(rgba(BORDER_HIGHLIGHT))
            .accessibility_label(format!("Choose profile: {selected}"))
            .child(
                row()
                    .w_full()
                    .gap_3()
                    .child(icon("layers", 20.).text_color(rgb(LAVENDER)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .items_start()
                            .child(
                                text("PROFILE")
                                    .text_size(px(9.))
                                    .line_height(px(12.))
                                    .text_color(rgb(MUTED)),
                            )
                            .child(
                                text(selected.clone())
                                    .text_size(px(13.))
                                    .line_height(px(18.))
                                    .font_weight(FontWeight::MEDIUM),
                            ),
                    )
                    .child(icon("chevron-down", 16.).text_color(rgb(FROST))),
            )
            .dropdown_menu(move |mut menu, _, _| {
                for name in &names {
                    let weak = weak.clone();
                    let name = name.clone();
                    menu = menu.item(
                        PopupMenuItem::new(name.clone())
                            .checked(name == selected)
                            .on_click(move |_, w, cx| {
                                let _ = weak.update(cx, |s, cx| s.load_profile(&name, w, cx));
                            }),
                    );
                }
                menu
            })
            .into_any_element()
    }
    pub(super) fn load_profile(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(mut config) =
            profiles::preset(name).or_else(|| self.model.store.profiles.get(name).cloned())
        {
            // A PC snapshot targets the current bank. Only the onboard controls
            // may change which banks exist or which one is selected.
            let current = &self.model.store.config;
            config.profile = current.profile;
            config.profile_count = current.profile_count;
            config.tracking_flags = current.tracking_flags;
            if PRESETS.contains(&name) {
                config.buttons = current.buttons;
                config.macros = current.macros.clone();
            }
            if let Err(error) = config.validate() {
                self.model.message = error.to_string();
                cx.notify();
                return;
            }
            self.model.rebind_macro = None;
            self.model.macro_index = 0;
            self.recording = None;
            self.model.store.config = config;
            self.model.store.selected_profile = name.into();
            self.model.valid = true;
            self.model.lighting_before_off = None;
            self.sync_fields(window, cx);
            self.sync_macro_fields(window, cx);
            self.model.message = "Profile loaded · syncing automatically".into();
            self.model.apply();
            self.model.persist();
            cx.notify();
        }
    }
    pub(super) fn mouse_photo(&self) -> AnyElement {
        let (_, path) = self.model.store.mouse_artwork();
        div()
            .id("mouse-photo")
            .w(px(132.))
            .h(px(104.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(8.))
            .overflow_hidden()
            .child(
                img(path)
                    .size(px(104.))
                    .aspect_square()
                    .object_fit(ObjectFit::Contain)
                    .with_fallback(|| {
                        svg()
                            .path("attackshark-x11-windows-white.svg")
                            .size(px(52.))
                            .text_color(rgb(INK))
                            .into_any_element()
                    }),
            )
            .into_any_element()
    }
    pub(super) fn polling_rates(&self, cx: &Context<Self>) -> Div {
        let mut rates = div()
            .flex()
            .p_1()
            .rounded_full()
            .bg(recessed_fill())
            .border_1()
            .border_color(rgba(BORDER));
        for hz in [125, 250, 500, 1000] {
            rates = rates.child(
                Button::new(SharedString::from(format!("hz-{hz}")))
                    .ghost()
                    .when(self.model.store.config.polling == hz, |button| {
                        button.primary().bg(silver_fill())
                    })
                    .rounded_full()
                    .flex_1()
                    .min_w_0()
                    .label(hz.to_string())
                    .font_family(MONO_FONT)
                    .text_size(px(12.))
                    .px(px(4.))
                    .tooltip(format!("{hz} Hz polling"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.model.set_polling_rate(hz);
                        cx.notify();
                    })),
            )
        }
        rates
    }
}
