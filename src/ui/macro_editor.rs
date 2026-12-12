//! Validated macro edits and bounded, editor-local undo history.
use super::*;
use crate::protocol::{Macro, MacroAction};

#[derive(Default)]
pub(super) struct Editor {
    pub picking: bool,
    pub library: bool,
    pub phase: usize,
    pub hide_direction: bool,
    pub baseline: Option<Macro>,
    pub row: Option<usize>,
    pub advanced: bool,
    pub rename: bool,
    pub confirm_delete: bool,
    pub error: Option<String>,
    undo: Vec<(Vec<Macro>, usize)>,
    redo: Vec<(Vec<Macro>, usize)>,
    expected: Option<Vec<Macro>>,
}

impl Editor {
    pub fn can_undo(&self, macros: &[Macro]) -> bool {
        self.expected.as_deref() == Some(macros) && !self.undo.is_empty()
    }
    pub fn can_redo(&self, macros: &[Macro]) -> bool {
        self.expected.as_deref() == Some(macros) && !self.redo.is_empty()
    }
    fn checkpoint(&mut self, macros: &[Macro], index: usize) {
        if self.expected.as_deref() != Some(macros) {
            self.undo.clear();
        }
        if self.undo.len() == 64 {
            self.undo.remove(0);
        }
        self.undo.push((macros.to_vec(), index));
        self.redo.clear();
    }
}

pub(super) fn key_name(key: u8) -> String {
    match key {
        4..=29 => ((b'A' + key - 4) as char).to_string(),
        30..=38 => (key - 29).to_string(),
        39 => "0".into(),
        40 => "Enter".into(),
        41 => "Escape".into(),
        42 => "Backspace".into(),
        43 => "Tab".into(),
        44 => "Space".into(),
        45 => "−".into(),
        46 => "=".into(),
        47 => "[".into(),
        48 => "]".into(),
        49 => "\\".into(),
        51 => ";".into(),
        52 => "'".into(),
        53 => "`".into(),
        54 => ",".into(),
        55 => ".".into(),
        56 => "/".into(),
        57 => "Caps Lock".into(),
        58..=69 => format!("F{}", key - 57),
        70 => "Print Screen".into(),
        71 => "Scroll Lock".into(),
        72 => "Pause".into(),
        73 => "Insert".into(),
        74 => "Home".into(),
        75 => "Page Up".into(),
        76 => "Delete".into(),
        77 => "End".into(),
        78 => "Page Down".into(),
        79 => "Right Arrow".into(),
        80 => "Left Arrow".into(),
        81 => "Down Arrow".into(),
        82 => "Up Arrow".into(),
        0xE0 => "Left Ctrl".into(),
        0xE1 => "Left Shift".into(),
        0xE2 => "Left Alt".into(),
        0xE3 => "Left Win".into(),
        0xE4 => "Right Ctrl".into(),
        0xE5 => "Right Shift".into(),
        0xE6 => "Right Alt".into(),
        0xE7 => "Right Win".into(),
        0xF1 => "Left Click".into(),
        0xF2 => "Right Click".into(),
        0xF3 => "Middle Click".into(),
        0xF4 => "Back".into(),
        0xF5 => "Forward".into(),
        _ => format!("HID 0x{key:02X}"),
    }
}

#[cfg(test)]
pub(super) fn encoded_bytes(m: &Macro) -> usize {
    m.actions
        .iter()
        .map(|a| if a.delay <= 1270 { 2 } else { 4 })
        .sum()
}

impl Ui {
    pub(super) fn update_sequence(
        &mut self,
        cx: &mut Context<Self>,
        edit: impl FnOnce(&mut Macro),
    ) {
        let mut library = self.model.store.config.macros.clone();
        let Some(m) = library.get_mut(self.model.macro_index) else {
            return;
        };
        edit(m);
        if self.commit_macros(library, self.model.macro_index, cx) {
            cx.notify();
        }
    }
    pub(super) fn choose_kind(&mut self, kind: usize, w: &mut Window, cx: &mut Context<Self>) {
        if self.recording.is_some() {
            return;
        }
        let creating = self.macro_editor.picking || self.model.store.config.macros.is_empty();
        if creating {
            let old_len = self.model.store.config.macros.len();
            self.new_macro(false, w, cx);
            if self.model.store.config.macros.len() == old_len {
                return;
            }
            self.macro_editor.rename = true;
        }
        self.macro_editor.phase = 0;
        self.macro_editor.row = None;
        self.set_editor_error(102, None);
        self.update_sequence(cx, |m| {
            if kind == 3 {
                m.sequence.get_or_insert_with(Default::default);
                m.mode = 0;
            } else {
                if let Some([hold, release]) = m.sequence.take() {
                    m.actions.extend(hold);
                    m.actions.extend(release);
                }
                m.mode = [0, 2, 1][kind];
            }
            m.loops = 1;
        });
        if creating {
            self.macro_editor.baseline = self
                .model
                .store
                .config
                .macros
                .get(self.model.macro_index)
                .cloned();
        }
        self.sync_macro_fields(w, cx);
    }
    pub(super) fn append_pair(&mut self, key: u8, w: &mut Window, cx: &mut Context<Self>) {
        let mut library = self.model.store.config.macros.clone();
        let Some(m) = library.get_mut(self.model.macro_index) else {
            return;
        };
        let actions = m.phase_mut(self.macro_editor.phase);
        let row = actions.len();
        actions.extend([false, true].map(|release| MacroAction {
            key,
            release,
            delay: 50,
        }));
        if self.commit_macros(library, self.model.macro_index, cx) {
            self.select_macro_row(row, w, cx);
        }
    }
    pub(super) fn bind_macro(&mut self, slot: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.assign_macro(slot, self.model.macro_index, false, window, cx);
    }
    pub(in crate::ui) fn assign_macro(
        &mut self,
        slot: usize,
        index: usize,
        onboard: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.recording.is_some() || !matches!(slot, 0..=2 | 6 | 7) {
            return;
        }
        let Some(m) = self.model.store.config.macros.get(index) else {
            return;
        };
        if !m.complete()
            || (onboard && !m.onboard_compatible())
            || (!onboard
                && !m
                    .events()
                    .all(|a| crate::device::playback::supported(a.key)))
        {
            self.macro_editor.error =
                Some("Finish the sequence and pair each supported press with a release".into());
            cx.notify();
            return;
        }
        let id = m.id;
        let binding = if onboard {
            m.binding(slot)
        } else {
            [19, 255, id]
        };
        if !onboard
            && self.model.store.config.buttons[slot] == binding
            && self
                .model
                .confirmed
                .as_ref()
                .is_some_and(|c| c.buttons[slot] == binding)
        {
            return;
        }
        self.model.rebind_macro = Some((slot, id));
        self.model.store.config.buttons[slot] = binding;
        self.button_slot = slot;
        self.macro_editor.error = None;
        self.set_editor_error(101, None);
        self.sync_button_fields(window, cx);
        self.discrete(cx);
    }
    pub(super) fn sync_macro_fields(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.macro_editor.row = None;
        if let Some(m) = self.model.store.config.macros.get(self.model.macro_index) {
            for (field, value) in self.macro_fields.iter().zip([
                m.id.to_string(),
                m.name.clone(),
                m.loops.to_string(),
            ]) {
                field.update(cx, |s, cx| s.set_value(value, window, cx));
            }
        }
    }

    pub(super) fn commit_macros(
        &mut self,
        macros: Vec<Macro>,
        index: usize,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.recording.is_some() {
            return false;
        }
        let validation = (|| -> anyhow::Result<()> {
            let mut ids = std::collections::BTreeSet::new();
            for m in &macros {
                anyhow::ensure!(ids.insert(m.id), "Macro ID already exists");
                m.validate_editor()?;
            }
            Ok(())
        })();
        if let Err(e) = validation {
            self.macro_editor.error = Some(e.to_string());
            cx.notify();
            return false;
        }
        if macros == self.model.store.config.macros {
            return true;
        }
        if self.macro_editor.baseline.is_none() {
            self.macro_editor.baseline = self
                .model
                .store
                .config
                .macros
                .get(self.model.macro_index)
                .cloned();
        }
        self.macro_editor
            .checkpoint(&self.model.store.config.macros, self.model.macro_index);
        self.macro_editor.expected = Some(macros.clone());
        self.model.store.config.macros = macros;
        self.model.macro_index = index.min(self.model.store.config.macros.len().saturating_sub(1));
        self.macro_editor.error = None;
        self.discrete(cx);
        true
    }

    pub(super) fn edit_macro(&mut self, cx: &mut Context<Self>) {
        if self.recording.is_some() {
            return;
        }
        let result = (|| -> anyhow::Result<Vec<Macro>> {
            let mut macros = self.model.store.config.macros.clone();
            let m = macros
                .get_mut(self.model.macro_index)
                .context("Create a macro first")?;
            m.id = self.macro_fields[0]
                .read(cx)
                .value()
                .parse()
                .context("Macro ID must be 0–255")?;
            let original = self.model.store.config.macros[self.model.macro_index].id;
            anyhow::ensure!(
                m.id == original
                    || !self
                        .model
                        .store
                        .config
                        .buttons
                        .contains(&[19, 255, original]),
                "Unassign this Windows macro before changing its ID"
            );
            m.name = self.macro_fields[1].read(cx).value().to_string();
            m.loops = self.macro_fields[2]
                .read(cx)
                .value()
                .parse()
                .context("Loops must be 1–255")?;
            anyhow::ensure!(
                !macros
                    .iter()
                    .enumerate()
                    .any(|(i, m)| i != self.model.macro_index
                        && m.id == macros[self.model.macro_index].id),
                "Macro ID already exists"
            );
            macros[self.model.macro_index].validate_editor()?;
            Ok(macros)
        })();
        match result {
            Ok(macros) => {
                self.set_editor_error(100, None);
                let changed = macros != self.model.store.config.macros;
                if self.commit_macros(macros, self.model.macro_index, cx) && changed {
                    self.model.edit_delay = std::time::Duration::from_millis(350);
                }
            }
            Err(e) => self.set_editor_error(100, Some(e.to_string())),
        }
    }

    pub(super) fn select_macro(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.recording.is_some()
            || index >= self.model.store.config.macros.len()
                && !self.model.store.config.macros.is_empty()
        {
            return;
        }
        self.model.macro_index = index;
        self.macro_editor.library = false;
        self.macro_editor.picking = false;
        self.macro_editor.phase = 0;
        self.macro_editor.advanced = false;
        self.macro_editor.baseline = self.model.store.config.macros.get(index).cloned();
        self.macro_editor.row = None;
        self.macro_editor.rename = false;
        self.macro_editor.confirm_delete = false;
        self.macro_editor.error = None;
        self.set_editor_error(100, None);
        self.set_editor_error(102, None);
        self.sync_macro_fields(window, cx);
        cx.notify();
    }

    pub(super) fn new_macro(
        &mut self,
        duplicate: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.recording.is_some() {
            return;
        }
        let mut macros = self.model.store.config.macros.clone();
        let Some(id) = (1..=255).find(|id| {
            !macros.iter().any(|m| m.id == *id)
                && !self
                    .model
                    .store
                    .config
                    .buttons
                    .iter()
                    .any(|b| b[0] == 18 && b[2] == *id)
        }) else {
            self.macro_editor.error = Some("No unused macro IDs available".into());
            cx.notify();
            return;
        };
        let mut m = if duplicate {
            macros
                .get(self.model.macro_index)
                .cloned()
                .unwrap_or_default()
        } else {
            Macro::default()
        };
        m.id = id;
        m.name = if duplicate {
            let mut name = m.name.clone();
            while name.len() > 15 {
                name.pop();
            }
            format!("{name} copy")
        } else {
            format!("Macro {id}")
        };
        macros.push(m);
        let index = macros.len() - 1;
        if self.commit_macros(macros, index, cx) {
            self.macro_search
                .update(cx, |s, cx| s.set_value("", window, cx));
            self.select_macro(index, window, cx);
        }
    }

    pub(super) fn delete_local_macro(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut macros = self.model.store.config.macros.clone();
        if self.recording.is_some() || self.model.macro_index >= macros.len() {
            return;
        }
        let removed = macros.remove(self.model.macro_index);
        for (button, default) in self
            .model
            .store
            .config
            .buttons
            .iter_mut()
            .zip(crate::protocol::default_buttons())
        {
            if *button == [19, 255, removed.id] {
                *button = default;
            }
        }
        // A deferred assignment to a draft must not become a real binding
        // just because the draft was deleted.
        if !removed.complete() {
            for (button, old) in self
                .model
                .store
                .config
                .buttons
                .iter_mut()
                .zip(&self.model.queued_config.buttons)
            {
                if *button == [18, 0, removed.id] {
                    *button = *old;
                }
            }
        }
        if self.commit_macros(macros, self.model.macro_index, cx) {
            self.select_macro(self.model.macro_index, window, cx);
        }
    }

    pub(super) fn macro_history(
        &mut self,
        redo: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.recording.is_some()
            || self.macro_editor.expected.as_ref() != Some(&self.model.store.config.macros)
        {
            return;
        }
        let source = if redo {
            &mut self.macro_editor.redo
        } else {
            &mut self.macro_editor.undo
        };
        let Some((macros, index)) = source.pop() else {
            return;
        };
        let previous_index = self.model.macro_index;
        let previous = (
            self.model.store.config.macros.clone(),
            self.model.macro_index,
        );
        if redo {
            self.macro_editor.undo.push(previous);
        } else {
            self.macro_editor.redo.push(previous);
        }
        self.macro_editor.expected = Some(macros.clone());
        self.model.store.config.macros = macros;
        self.model.macro_index = index;
        let baseline = self.macro_editor.baseline.clone();
        self.select_macro(index, window, cx);
        if previous_index == index {
            self.macro_editor.baseline = baseline;
        }
        self.discrete(cx);
    }

    pub(super) fn select_macro_row(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.recording.is_some() {
            return;
        }
        if let Some(a) = self
            .model
            .store
            .config
            .macros
            .get(self.model.macro_index)
            .and_then(|m| m.phase(self.macro_editor.phase).get(index))
        {
            self.macro_editor.row = Some(index);
            for (field, value) in self.macro_fields[3..]
                .iter()
                .zip([format!("{:02X}", a.key), a.delay.to_string()])
            {
                field.update(cx, |s, cx| s.set_value(value, window, cx));
            }
            self.set_editor_error(102, None);
            cx.notify();
        }
    }

    pub(super) fn edit_selected_macro_action(&mut self, cx: &mut Context<Self>) {
        let Some(row) = self.macro_editor.row else {
            return;
        };
        if self.recording.is_some() {
            return;
        }
        let result = (|| -> anyhow::Result<Vec<Macro>> {
            let mut macros = self.model.store.config.macros.clone();
            let action = macros
                .get_mut(self.model.macro_index)
                .and_then(|m| m.phase_mut(self.macro_editor.phase).get_mut(row))
                .context("Select an action")?;
            action.key = u8::from_str_radix(
                self.macro_fields[3]
                    .read(cx)
                    .value()
                    .trim()
                    .trim_start_matches("0x"),
                16,
            )
            .context("HID code must be hexadecimal 00–FF")?;
            action.delay = self.macro_fields[4]
                .read(cx)
                .value()
                .parse()
                .context("Delay must be 10–50,000 ms, step 10")?;
            macros[self.model.macro_index].validate_editor()?;
            Ok(macros)
        })();
        match result {
            Ok(macros) => {
                self.set_editor_error(102, None);
                let changed = macros != self.model.store.config.macros;
                if self.commit_macros(macros, self.model.macro_index, cx) && changed {
                    self.model.edit_delay = std::time::Duration::from_millis(350);
                }
            }
            Err(e) => self.set_editor_error(102, Some(e.to_string())),
        }
    }

    pub(super) fn insert_macro_action(
        &mut self,
        release: bool,
        after: bool,
        cx: &mut Context<Self>,
    ) {
        let mut macros = self.model.store.config.macros.clone();
        let Some(m) = macros.get_mut(self.model.macro_index) else {
            return;
        };
        let key = u8::from_str_radix(
            self.macro_fields[3]
                .read(cx)
                .value()
                .trim()
                .trim_start_matches("0x"),
            16,
        );
        let delay = self.macro_fields[4].read(cx).value().parse::<u16>();
        let (Ok(key), Ok(delay)) = (key, delay) else {
            self.macro_editor.error = Some("Enter a valid HID code and delay".into());
            cx.notify();
            return;
        };
        let actions = m.phase_mut(self.macro_editor.phase);
        let index = self
            .macro_editor
            .row
            .map(|row| row + usize::from(after))
            .unwrap_or(actions.len())
            .min(actions.len());
        actions.insert(
            index,
            MacroAction {
                key,
                release,
                delay,
            },
        );
        if self.commit_macros(macros, self.model.macro_index, cx) {
            self.macro_editor.row = Some(index);
        }
    }

    pub(super) fn mutate_macro_action(
        &mut self,
        operation: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(row) = self.macro_editor.row else {
            return;
        };
        let mut macros = self.model.store.config.macros.clone();
        let Some(m) = macros.get_mut(self.model.macro_index) else {
            return;
        };
        let actions = m.phase_mut(self.macro_editor.phase);
        if row >= actions.len() {
            return;
        }
        let mut selected = row;
        match operation {
            "up" if row > 0 => {
                actions.swap(row, row - 1);
                selected -= 1;
            }
            "down" if row + 1 < actions.len() => {
                actions.swap(row, row + 1);
                selected += 1;
            }
            "copy" => {
                actions.insert(row + 1, actions[row].clone());
                selected += 1;
            }
            "delete" => {
                actions.remove(row);
                selected = row.min(actions.len().saturating_sub(1));
            }
            "clear" => actions.clear(),
            _ => return,
        }
        if self.commit_macros(macros, self.model.macro_index, cx) {
            self.macro_editor.row = None;
            self.set_editor_error(102, None);
            self.select_macro_row(selected, window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{encoded_bytes, key_name};
    use crate::protocol::{Macro, MacroAction};
    #[test]
    fn readable_keys_and_byte_meter_match_encoding() {
        assert_eq!(key_name(4), "A");
        assert_eq!(key_name(0xE0), "Left Ctrl");
        assert_eq!(key_name(0xF4), "Back");
        assert_eq!(key_name(0xF5), "Forward");
        assert_eq!(key_name(0xFF), "HID 0xFF");
        let mut m = Macro::default();
        m.actions = vec![
            MacroAction {
                key: 4,
                release: false,
                delay: 1270,
            },
            MacroAction {
                key: 4,
                release: true,
                delay: 1280,
            },
        ];
        assert_eq!(encoded_bytes(&m), 6);
        m.reports().unwrap();
    }
}
