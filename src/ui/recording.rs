//! Focused keyboard recording; drafts never reach the device until Stop validates them.
use super::*;
use crate::protocol::{Macro, MacroAction};
use std::{collections::BTreeSet, time::Instant};

#[derive(Clone)]
pub(super) struct Recording {
    pub macro_id: u8,
    pub actions: Vec<MacroAction>,
    held: BTreeSet<u8>,
    last: Instant,
}
impl Recording {
    pub fn new(macro_id: u8) -> Self {
        Self {
            macro_id,
            actions: vec![],
            held: BTreeSet::new(),
            last: Instant::now(),
        }
    }
    fn push(&mut self, key: u8, release: bool, now: Instant) -> anyhow::Result<()> {
        let changed = if release {
            self.held.remove(&key)
        } else {
            self.held.insert(key)
        };
        if !changed {
            return Ok(());
        }
        let elapsed = if self.actions.is_empty() {
            10
        } else {
            now.duration_since(self.last).as_millis()
        };
        anyhow::ensure!(
            elapsed <= 50000,
            "Recording pause exceeds the mouse's 50-second limit"
        );
        self.actions.push(MacroAction {
            key,
            release,
            delay: (((elapsed + 5) / 10) * 10).clamp(10, 50000) as u16,
        });
        self.last = now;
        Macro {
            actions: self.finished_actions(),
            ..Default::default()
        }
        .reports()?;
        Ok(())
    }
    pub fn stroke(&mut self, stroke: &Keystroke, release: bool) -> anyhow::Result<()> {
        // One event can add several modifiers plus the key. Commit it as a
        // unit so an over-capacity chord never leaves half a press behind.
        let mut next = self.clone();
        next.append_stroke(stroke, release)?;
        *self = next;
        Ok(())
    }
    fn append_stroke(&mut self, stroke: &Keystroke, release: bool) -> anyhow::Result<()> {
        let now = Instant::now();
        for (key, down) in [
            (0xe0, stroke.modifiers.control),
            (0xe1, stroke.modifiers.shift),
            (0xe2, stroke.modifiers.alt),
            (0xe3, stroke.modifiers.platform),
        ] {
            self.push(key, !down, now)?;
        }
        let key = hid_key(&stroke.key).ok_or_else(|| {
            anyhow::anyhow!(
                "Unsupported recording key: {}. Use the HID code editor for this key",
                stroke.key
            )
        })?;
        self.push(key, release, now)
    }
    pub fn finished_actions(&self) -> Vec<MacroAction> {
        let mut actions = self.actions.clone();
        // Release ordinary keys before the modifiers that qualify them.
        let mut held: Vec<_> = self.held.iter().copied().collect();
        held.sort_by_key(|key| (0xe0..=0xe7).contains(key));
        actions.extend(held.into_iter().map(|key| MacroAction {
            key,
            release: true,
            delay: 10,
        }));
        actions
    }
}
// USB Keyboard/Keypad page 07 usages, matching the driver's keyboard usage table.
fn hid_key(key: &str) -> Option<u8> {
    let key = key.to_ascii_lowercase();
    if key.len() == 1 {
        let c = key.as_bytes()[0];
        if c.is_ascii_lowercase() {
            return Some(c - b'a' + 4);
        }
        if (b'1'..=b'9').contains(&c) {
            return Some(c - b'1' + 0x1e);
        }
    }
    if let Some(number) = key
        .strip_prefix('f')
        .and_then(|v| v.parse::<u8>().ok())
        .filter(|v| (1..=12).contains(v))
    {
        return Some(0x3a + number - 1);
    }
    Some(match key.as_str() {
        "0" => 0x27,
        "enter" | "return" => 0x28,
        "escape" | "esc" => 0x29,
        "backspace" => 0x2a,
        "tab" => 0x2b,
        "space" | " " => 0x2c,
        "-" => 0x2d,
        "=" => 0x2e,
        "[" => 0x2f,
        "]" => 0x30,
        "\\" => 0x31,
        ";" => 0x33,
        "'" => 0x34,
        "`" => 0x35,
        "," => 0x36,
        "." => 0x37,
        "/" => 0x38,
        "capslock" => 0x39,
        "insert" => 0x49,
        "home" => 0x4a,
        "pageup" => 0x4b,
        "delete" => 0x4c,
        "end" => 0x4d,
        "pagedown" => 0x4e,
        "right" => 0x4f,
        "left" => 0x50,
        "down" => 0x51,
        "up" => 0x52,
        "control" | "ctrl" => 0xe0,
        "shift" => 0xe1,
        "alt" => 0xe2,
        "platform" | "win" | "super" | "cmd" => 0xe3,
        _ => return None,
    })
}
impl Ui {
    pub(super) fn toggle_recording(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(recording) = self.recording.take() {
            if recording.actions.is_empty() {
                self.macro_editor.error = Some("No keys recorded · previous sequence kept".into());
                cx.notify();
                return;
            }
            if let Some(index) = self
                .model
                .store
                .config
                .macros
                .iter()
                .position(|m| m.id == recording.macro_id)
            {
                let mut candidate = self.model.store.config.macros[index].clone();
                *candidate.phase_mut(self.macro_editor.phase) = recording.finished_actions();
                match candidate.validate_editor() {
                    Ok(_) => {
                        let mut macros = self.model.store.config.macros.clone();
                        macros[index] = candidate;
                        if self.commit_macros(macros, index, cx) {
                            self.macro_editor.row = None;
                            self.set_editor_error(102, None);
                        }
                    }
                    Err(error) => self.model.message = format!("Recording not applied: {error}"),
                }
            } else {
                self.model.message = "Recording not applied: the selected macro changed".into();
            }
        } else if let Some(m) = self.model.store.config.macros.get(self.model.macro_index) {
            if self.model.device.is_reading() {
                self.macro_editor.error = Some("Wait for the mouse read to finish".into());
                cx.notify();
                return;
            }
            self.macro_editor.error = None;
            self.recording = Some(Recording::new(m.id));
            self.recording_focus.focus(window, cx);
        }
        cx.notify();
    }
    pub(super) fn record_stroke(
        &mut self,
        stroke: &Keystroke,
        release: bool,
        cx: &mut Context<Self>,
    ) {
        if let Some(recording) = self.recording.as_mut() {
            if let Err(error) = recording.stroke(stroke, release) {
                self.macro_editor.error = Some(format!("{error} · Stop to keep recorded keys"));
            }
            cx.stop_propagation();
            cx.notify();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::{Keystroke, Macro, Recording};
    #[test]
    fn recorded_shortcuts_are_balanced_and_use_valid_hardware_delays() {
        let mut recording = Recording::new(1);
        recording
            .stroke(&Keystroke::parse("ctrl-a").unwrap(), false)
            .unwrap();
        recording
            .stroke(&Keystroke::parse("ctrl-a").unwrap(), true)
            .unwrap();
        let actions = recording.finished_actions();
        assert_eq!(
            actions
                .iter()
                .map(|a| (a.key, a.release))
                .collect::<Vec<_>>(),
            vec![(0xe0, false), (4, false), (4, true), (0xe0, true)]
        );
        assert!(actions.iter().all(|a| a.delay >= 10 && a.delay % 10 == 0));
        Macro {
            actions,
            ..Default::default()
        }
        .reports()
        .unwrap();
    }
    #[test]
    fn recording_rejects_unknown_keys_and_reserves_space_for_releases() {
        let mut recording = Recording::new(1);
        assert!(
            recording
                .stroke(&Keystroke::parse("unknown").unwrap(), false)
                .is_err()
        );
        let key = Keystroke::parse("a").unwrap();
        for _ in 0..25 {
            recording.stroke(&key, false).unwrap();
            recording.stroke(&key, true).unwrap();
        }
        assert!(recording.stroke(&key, false).is_err());
    }
}
