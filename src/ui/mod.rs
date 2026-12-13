//! Frontend state and page routing. Rendering lives in shell, controls and pages.
pub(crate) mod battery;
mod controls;
mod macro_editor;
mod pages;
mod recording;
mod shell;
mod state;
#[cfg(all(test, feature = "ui-tests"))]
mod tests;
pub mod theme;

use crate::{
    platform,
    profiles::{self, MOUSE_IMAGES, PRESETS},
    protocol::{Config, MODES},
};
use anyhow::Context as _;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    component::{
        Disableable,
        button::{Button, ButtonVariants},
        color_picker::{ColorPicker, ColorPickerEvent, ColorPickerState},
        input::{Input, InputEvent, InputState},
        label::Label,
        menu::{DropdownMenu, PopupMenuItem},
        slider::{Slider, SliderEvent, SliderState},
        switch::Switch,
    },
    *,
};

use controls::{mono, panel, row, text};
use theme::*;

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Overview,
    Lighting,
    Buttons,
    Macros,
    TrayIcon,
    Device,
    Profiles,
    Settings,
}
#[derive(Clone, Copy)]
pub(crate) enum QuickSection {
    Macros,
    Settings,
}
pub struct Ui {
    pub model: crate::model::Model,
    page: Page,
    dpi_editor: usize,
    fields: Vec<Entity<InputState>>,
    field_errors: std::collections::BTreeMap<usize, String>,
    _subscriptions: Vec<Subscription>,
    overwrite: Option<String>,
    delete: Option<String>,
    rename_profile: Option<String>,
    initialize_bank: Option<u8>,
    dpi_slider: Entity<SliderState>,
    brightness_slider: Entity<SliderState>,
    color_picker: Entity<ColorPickerState>,
    tray_pickers: Vec<Entity<ColorPickerState>>,
    macro_picker: Entity<ColorPickerState>,
    stage_pickers: Vec<Entity<ColorPickerState>>,
    button_slot: usize,
    button_options_open: bool,
    button_fields: Vec<Entity<InputState>>,
    macro_fields: Vec<Entity<InputState>>,
    macro_search: Entity<InputState>,
    macro_editor: macro_editor::Editor,
    macro_read_id: Entity<InputState>,
    recording: Option<recording::Recording>,
    recording_focus: FocusHandle,
}

impl Ui {
    pub(crate) fn recording_active(&self) -> bool {
        self.recording.is_some()
    }
    pub(crate) fn open_section(&mut self, section: Option<QuickSection>, cx: &mut Context<Self>) {
        self.recording = None;
        self.page = match section {
            Some(QuickSection::Macros) => Page::Macros,
            Some(QuickSection::Settings) => Page::Settings,
            None => Page::Overview,
        };
        cx.notify();
    }
}
