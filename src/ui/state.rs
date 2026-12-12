use super::*;

impl Ui {
    #[cfg(test)]
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::with_model(crate::model::Model::new(), window, cx)
    }
    pub fn with_model(
        model: crate::model::Model,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let store = &model.store;
        let fields = Self::values(&store.config)
            .into_iter()
            .chain([String::new()])
            .map(|v| cx.new(|cx| InputState::new(window, cx).default_value(v)))
            .collect::<Vec<_>>();
        let mut subscriptions = Vec::new();
        for (i, field) in fields.iter().enumerate() {
            subscriptions.push(cx.subscribe_in(
                field,
                window,
                move |this, _, event, _window, cx| {
                    if matches!(event, InputEvent::Change) && i < 14 {
                        this.read_field(i, cx);
                        cx.notify();
                    }
                },
            ));
        }
        let dpi_slider = cx.new(|_| {
            SliderState::new().min(0.).max(349.).step(1.).default_value(
                crate::protocol::DPI_VALUES
                    .iter()
                    .position(|dpi| *dpi == store.config.dpi[store.config.stage])
                    .unwrap_or(0) as f32,
            )
        });
        let brightness_slider = cx.new(|_| {
            SliderState::new()
                .min(1.)
                .max(8.)
                .step(1.)
                .default_value(store.config.brightness as f32)
        });
        subscriptions.push(
            cx.subscribe_in(&dpi_slider, window, |this, _, event, window, cx| {
                if let SliderEvent::Change(value) = event {
                    let index = value
                        .start()
                        .round()
                        .clamp(0., (crate::protocol::DPI_VALUES.len() - 1) as f32)
                        as usize;
                    let dpi = crate::protocol::DPI_VALUES[index];
                    if dpi == this.model.store.config.dpi[this.dpi_editor] {
                        return;
                    }
                    this.fields[this.dpi_editor]
                        .update(cx, |field, cx| field.set_value(dpi.to_string(), window, cx));
                    this.read_field(this.dpi_editor, cx);
                    cx.notify();
                }
            }),
        );
        subscriptions.push(cx.subscribe_in(
            &brightness_slider,
            window,
            |this, _, event, window, cx| {
                if let SliderEvent::Change(value) = event {
                    if value.start().round() as u8 == this.model.store.config.brightness {
                        return;
                    }
                    this.fields[12].update(cx, |field, cx| {
                        field.set_value(
                            (value.start().round().clamp(1., 8.) as u8).to_string(),
                            window,
                            cx,
                        )
                    });
                    this.read_field(12, cx);
                    cx.notify();
                }
            },
        ));
        let tray_pickers = store
            .tray_colors
            .iter()
            .enumerate()
            .map(|(i, &color)| {
                let picker =
                    cx.new(|cx| ColorPickerState::new(window, cx).default_value(rgb(color)));
                subscriptions.push(cx.subscribe_in(
                    &picker,
                    window,
                    move |this, _, event, _, cx| {
                        if let ColorPickerEvent::Change(Some(color)) = event {
                            let c: Rgba = (*color).into();
                            let value = u32::from_be_bytes([
                                0,
                                (c.r * 255.).round() as u8,
                                (c.g * 255.).round() as u8,
                                (c.b * 255.).round() as u8,
                            ]);
                            if this.model.store.tray_colors[i] != value {
                                this.model.store.tray_colors[i] = value;
                                this.model.persist();
                                cx.defer(crate::tray::refresh);
                                cx.notify();
                            }
                        }
                    },
                ));
                picker
            })
            .collect();
        let color_picker = cx.new(|cx| {
            ColorPickerState::new(window, cx)
                .default_value(rgb(((store.config.rgb[0] as u32) << 16)
                    | ((store.config.rgb[1] as u32) << 8)
                    | store.config.rgb[2] as u32))
        });
        subscriptions.push(
            cx.subscribe_in(&color_picker, window, |this, _, event, window, cx| {
                if let ColorPickerEvent::Change(Some(color)) = event {
                    let rgba: Rgba = (*color).into();
                    this.fields[13].update(cx, |field, cx| {
                        field.set_value(
                            format!(
                                "#{:02X}{:02X}{:02X}",
                                (rgba.r * 255.).round() as u8,
                                (rgba.g * 255.).round() as u8,
                                (rgba.b * 255.).round() as u8
                            ),
                            window,
                            cx,
                        )
                    });
                    this.read_field(13, cx);
                    this.model.edit_delay = std::time::Duration::from_millis(180);
                    cx.notify();
                }
            }),
        );
        let mut stage_pickers = Vec::new();
        for stage in 0..8 {
            let [r, g, b] = store.config.stage_colors[stage];
            let picker = cx.new(|cx| {
                ColorPickerState::new(window, cx)
                    .default_value(rgb(((r as u32) << 16) | ((g as u32) << 8) | b as u32))
            });
            subscriptions.push(
                cx.subscribe_in(&picker, window, move |this, _, event, _, cx| {
                    if let ColorPickerEvent::Change(Some(color)) = event {
                        let color: Rgba = (*color).into();
                        let next_color = [
                            (color.r * 255.).round() as u8,
                            (color.g * 255.).round() as u8,
                            (color.b * 255.).round() as u8,
                        ];
                        if this.model.store.config.stage_colors[stage] == next_color {
                            return;
                        }
                        this.model.store.config.stage_colors[stage] = next_color;
                        this.discrete(cx);
                    }
                }),
            );
            stage_pickers.push(picker);
        }
        let macro_picker = cx.new(|cx| ColorPickerState::new(window, cx).default_value(rgb(0)));
        subscriptions.push(
            cx.subscribe_in(&macro_picker, window, |this, _, event, _, cx| {
                if let ColorPickerEvent::Change(Some(color)) = event {
                    if this.recording.is_none() {
                        let mut macros = this.model.store.config.macros.clone();
                        if let Some(m) = macros.get_mut(this.model.macro_index) {
                            let c: Rgba = (*color).into();
                            let next_color = [
                                (c.r * 255.).round() as u8,
                                (c.g * 255.).round() as u8,
                                (c.b * 255.).round() as u8,
                            ];
                            if m.rgb != next_color {
                                m.rgb = next_color;
                                this.commit_macros(macros, this.model.macro_index, cx);
                            }
                        }
                    }
                }
            }),
        );
        let macro_fields: Vec<Entity<InputState>> = ["1", "Macro 1", "1", "04", "100"]
            .into_iter()
            .map(|value| cx.new(|cx| InputState::new(window, cx).default_value(value)))
            .collect();
        let button_fields: Vec<_> = store.config.buttons[0][1..]
            .iter()
            .map(|v| cx.new(|cx| InputState::new(window, cx).default_value(v.to_string())))
            .collect();
        let macro_search = cx.new(|cx| InputState::new(window, cx).placeholder("Search macros…"));
        subscriptions.push(cx.subscribe_in(
            &macro_search,
            window,
            |_, _, _: &InputEvent, _, cx| cx.notify(),
        ));
        for field in &macro_fields[3..] {
            subscriptions.push(cx.subscribe_in(field, window, |this, _, event, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.edit_selected_macro_action(cx);
                    cx.notify();
                }
            }));
        }
        let macro_read_id = cx.new(|cx| InputState::new(window, cx).default_value("1"));
        for field in &button_fields {
            subscriptions.push(cx.subscribe_in(field, window, |this, _, event, _, cx| {
                if matches!(event, InputEvent::Change) {
                    if matches!(
                        this.model.store.config.buttons[this.button_slot],
                        [19, 255, _]
                    ) {
                        return;
                    }
                    let parsed = this
                        .button_fields
                        .iter()
                        .map(|field| field.read(cx).value().parse::<u8>())
                        .collect::<std::result::Result<Vec<_>, _>>();
                    match parsed {
                        Ok(v) => {
                            this.set_editor_error(101, None);
                            let slot = &mut this.model.store.config.buttons[this.button_slot];
                            if slot[1..] != v[..] {
                                slot[1] = v[0];
                                slot[2] = v[1];
                                this.model.edited();
                            }
                        }
                        Err(_) => {
                            this.set_editor_error(
                                101,
                                Some("Button parameters must be whole numbers from 0–255".into()),
                            );
                        }
                    };
                    this.refresh_validity();
                    cx.notify();
                }
            }));
        }
        for index in 0..3 {
            subscriptions.push(cx.subscribe_in(
                &macro_fields[index],
                window,
                move |this, _, event, _, cx| {
                    if matches!(event, InputEvent::Change) {
                        this.edit_macro(cx);
                        cx.notify();
                    }
                },
            ));
        }
        let dpi_editor = model.store.config.stage;
        let mut ui = Self {
            model,
            page: Page::Overview,
            dpi_editor,
            fields,
            field_errors: Default::default(),
            _subscriptions: subscriptions,
            overwrite: None,
            delete: None,
            rename_profile: None,
            initialize_bank: None,
            dpi_slider,
            brightness_slider,
            color_picker,
            tray_pickers,
            stage_pickers,
            button_slot: 0,
            button_options_open: false,
            button_fields,
            macro_fields,
            macro_search,
            macro_editor: Default::default(),
            macro_read_id,
            recording: None,
            recording_focus: cx.focus_handle(),
            macro_picker,
        };
        ui.sync_macro_fields(window, cx);
        ui
    }
    pub(super) fn values(c: &Config) -> Vec<String> {
        c.dpi
            .iter()
            .map(ToString::to_string)
            .chain([
                c.debounce.to_string(),
                c.sleep.to_string(),
                c.deep_sleep.to_string(),
                c.speed.to_string(),
                c.brightness.to_string(),
                format!("#{:02X}{:02X}{:02X}", c.rgb[0], c.rgb[1], c.rgb[2]),
            ])
            .collect()
    }
    pub(super) fn read_field(&mut self, index: usize, cx: &mut Context<Self>) {
        let was_invalid = !self.model.valid;
        match parse_field(
            &self.model.store.config,
            index,
            self.fields[index].read(cx).value().as_ref(),
        ) {
            Ok(config) => {
                self.field_errors.remove(&index);
                let changed = self.model.store.config != config;
                self.model.store.config = config;
                if changed || was_invalid {
                    self.model.edited();
                }
            }
            Err(error) => {
                self.field_errors.insert(index, error.to_string());
            }
        }
        self.model.valid = self.field_errors.is_empty();
        if let Some(error) = self.field_errors.values().next() {
            self.model.dirty_at = None;
            self.model.message = format!("Check input: {error}");
        }
    }
    pub(super) fn sync_fields(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.initialize_bank = None;
        self.rename_profile = None;
        self.overwrite = None;
        self.delete = None;
        self.macro_editor = Default::default();
        self.field_errors.clear();
        self.model.valid = true;
        self.dpi_editor = self.model.store.config.stage;
        self.model.macro_index = self
            .model
            .macro_index
            .min(self.model.store.config.macros.len().saturating_sub(1));
        for (field, value) in self
            .fields
            .iter()
            .zip(Self::values(&self.model.store.config))
        {
            field.update(cx, |s, cx| s.set_value(value, window, cx));
        }
        self.sync_button_fields(window, cx);
    }
    pub(super) fn sync_button_fields(&self, window: &mut Window, cx: &mut Context<Self>) {
        let slot = self.model.store.config.buttons[self.button_slot];
        for (field, value) in self.button_fields.iter().zip(&slot[1..]) {
            field.update(cx, |state, cx| {
                state.set_value(value.to_string(), window, cx)
            });
        }
    }
    pub(super) fn set_editor_error(&mut self, index: usize, error: Option<String>) {
        let was_invalid = !self.model.valid;
        if let Some(error) = error {
            self.field_errors.insert(index, error);
        } else {
            self.field_errors.remove(&index);
        }
        self.refresh_validity();
        if was_invalid
            && self.model.valid
            && self.model.dirty_at.is_none()
            && !self
                .model
                .store
                .config
                .changes(&self.model.queued_config)
                .is_empty()
        {
            self.model.edited();
        }
    }
    fn refresh_validity(&mut self) {
        self.model.valid = self.field_errors.is_empty();
        if let Some(error) = self.field_errors.values().next() {
            self.model.dirty_at = None;
            self.model.message = format!("Check input: {error}");
        }
    }
    pub(super) fn discrete(&mut self, cx: &mut Context<Self>) {
        self.model.edited();
        self.refresh_validity();
        self.model.edit_delay = std::time::Duration::from_millis(180);
        cx.notify();
    }
    pub(super) fn step_selected_dpi(
        &mut self,
        increment: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let index = self.dpi_editor;
        let value = stepped_dpi(self.model.store.config.dpi[index], increment);
        self.fields[index].update(cx, |field, cx| {
            field.set_value(value.to_string(), window, cx)
        });
        self.read_field(index, cx);
        self.model.edit_delay = std::time::Duration::from_millis(180);
        cx.notify();
    }
    pub(super) fn mark_test(&mut self, cx: &mut Context<Self>) {
        let marker = crate::diagnostics::marker(format!(
            "config={:?} connected={:?} battery={} apply_status={}",
            self.model.store.config,
            self.model.status.connected,
            self.model.battery_label(),
            self.model.message
        ));
        self.model.message =
            format!("Test marker #{marker} written · note this number with your observations");
        cx.notify();
    }
    pub(super) fn battery_color(&self) -> u32 {
        super::battery::BatteryVisual::from_status(&self.model.status).color
    }
    pub(super) fn sync_sliders(&self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(m) = self.model.store.config.macros.get(self.model.macro_index) {
            let [r, g, b] = m.rgb;
            let color: Hsla = rgb(((r as u32) << 16) | ((g as u32) << 8) | b as u32).into();
            if self.macro_picker.read(cx).value() != Some(color) {
                self.macro_picker
                    .update(cx, |state, cx| state.set_value(color, window, cx));
            }
        }
        let [r, g, b] = self.model.store.config.rgb;
        let color: Hsla = rgb(((r as u32) << 16) | ((g as u32) << 8) | b as u32).into();
        if self.color_picker.read(cx).value() != Some(color) {
            self.color_picker
                .update(cx, |state, cx| state.set_value(color, window, cx));
        }
        for (picker, [r, g, b]) in self
            .stage_pickers
            .iter()
            .zip(self.model.store.config.stage_colors)
        {
            let color: Hsla = rgb(((r as u32) << 16) | ((g as u32) << 8) | b as u32).into();
            if picker.read(cx).value() != Some(color) {
                picker.update(cx, |state, cx| state.set_value(color, window, cx));
            }
        }
        let dpi_index = crate::protocol::DPI_VALUES
            .iter()
            .position(|dpi| *dpi == self.model.store.config.dpi[self.dpi_editor])
            .unwrap_or(0) as f32;
        if self.dpi_slider.read(cx).value().start() != dpi_index {
            self.dpi_slider
                .update(cx, |state, cx| state.set_value(dpi_index, window, cx));
        }
        let brightness = self.model.store.config.brightness as f32;
        if self.brightness_slider.read(cx).value().start() != brightness {
            self.brightness_slider
                .update(cx, |state, cx| state.set_value(brightness, window, cx));
        }
    }
}

fn parse_field(current: &Config, index: usize, value: &str) -> anyhow::Result<Config> {
    let mut config = current.clone();
    match index {
        0..=7 => {
            config.dpi[index] = value
                .parse()
                .context("DPI needs a supported whole number")?
        }
        8 => {
            config.debounce = value
                .parse()
                .context("Debounce needs an even whole number from 4–50 ms")?
        }
        9 => {
            config.sleep = value
                .parse()
                .context("Sleep needs half-minute steps from 0.5–30")?
        }
        10 => {
            config.deep_sleep = value
                .parse()
                .context("Deep sleep needs whole minutes from 1–60")?
        }
        11 => {
            config.speed = value
                .parse()
                .context("Speed needs a whole number from 1–5")?
        }
        12 => {
            config.brightness = value
                .parse()
                .context("Brightness needs a whole number from 1–8")?
        }
        13 => {
            let hex = value.trim().trim_start_matches('#');
            anyhow::ensure!(
                hex.len() == 6 && hex.is_ascii(),
                "Color needs six hexadecimal digits"
            );
            for (i, channel) in config.rgb.iter_mut().enumerate() {
                *channel =
                    u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).context("Invalid hex color")?;
            }
        }
        _ => anyhow::bail!("Unknown mouse setting field"),
    }
    config.validate()?;
    Ok(config)
}

pub(super) fn stepped_dpi(value: u16, increment: bool) -> u16 {
    let values = &crate::protocol::DPI_VALUES;
    let index = if increment {
        values
            .partition_point(|dpi| *dpi <= value)
            .min(values.len() - 1)
    } else {
        values.partition_point(|dpi| *dpi < value).saturating_sub(1)
    };
    values[index]
}
