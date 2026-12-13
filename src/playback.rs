//! Playback for X11 button reports. No global hooks or keyboard monitoring.
use crate::protocol::{Config, Macro, MacroAction};
use std::{
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

#[derive(Default)]
pub(super) struct Player {
    bindings: Vec<(usize, Macro)>,
    running: Option<(usize, mpsc::Sender<Signal>, thread::JoinHandle<()>)>,
}
enum Signal {
    Release,
    Cancel,
}

impl Player {
    pub fn playing(&self) -> bool {
        self.running
            .as_ref()
            .is_some_and(|(_, _, task)| !task.is_finished())
    }
    pub fn configure(&mut self, config: Option<&Config>) {
        let bindings: Vec<_> = config
            .into_iter()
            .flat_map(|c| {
                c.buttons
                    .iter()
                    .enumerate()
                    .filter_map(move |(slot, button)| {
                        let [19, 255, id] = *button else { return None };
                        c.macros
                            .iter()
                            .find(|m| {
                                m.id == id && m.complete() && m.events().all(|a| supported(a.key))
                            })
                            .map(|m| (slot, m.clone()))
                    })
            })
            .collect();
        if bindings != self.bindings {
            self.stop();
            self.bindings = bindings;
        }
    }
    pub fn stop(&mut self) {
        if let Some((_, cancel, worker)) = self.running.take() {
            let _ = cancel.send(Signal::Cancel);
            let _ = worker.join();
        }
    }
    pub fn event(&mut self, slot: usize, down: bool) {
        let Some((_, m)) = self.bindings.iter().find(|(i, _)| *i == slot) else {
            return;
        };
        if !down {
            if m.sequence.is_some() {
                if let Some((index, tx, _)) = &self.running {
                    if *index == slot {
                        let _ = tx.send(Signal::Release);
                    }
                }
                return;
            }
            if m.mode == 2 && self.running.as_ref().is_some_and(|r| r.0 == slot) {
                self.stop();
            }
            return;
        }
        let m = m.clone();
        if self
            .running
            .as_ref()
            .is_some_and(|r| r.0 == slot && !r.2.is_finished() && m.sequence.is_none())
        {
            if m.mode == 1 {
                self.stop();
            }
            return;
        }
        self.stop();
        let (cancel, rx) = mpsc::channel();
        if let Ok(worker) = thread::Builder::new()
            .name("X11 playback".into())
            .spawn(move || {
                run_macro(m, emit, &rx);
            })
        {
            self.running = Some((slot, cancel, worker));
        }
    }
}
impl Drop for Player {
    fn drop(&mut self) {
        self.stop();
    }
}

fn run_macro(mut m: Macro, mut send: impl FnMut(u8, bool) -> bool, rx: &mpsc::Receiver<Signal>) {
    let start = Instant::now();
    let wait = |delay: Duration| {
        let limit = Duration::from_secs(300).saturating_sub(start.elapsed());
        match rx.recv_timeout(delay.min(limit)) {
            Err(mpsc::RecvTimeoutError::Timeout) if delay < limit => None,
            Ok(signal) => Some(signal),
            _ => Some(Signal::Cancel),
        }
    };
    let Some([hold, release]) = m.sequence.take() else {
        play(&m, send, |d| wait(d).is_none());
        return;
    };
    m.mode = 0;
    m.loops = 1;
    for phase in 0..2 {
        let mut signal = None;
        if !m.actions.is_empty() {
            play(&m, &mut send, |d| {
                signal = wait(d);
                signal.is_none()
            });
        } else if phase == 1 {
            signal = wait(Duration::from_secs(300));
        }
        match signal {
            Some(Signal::Cancel) => return,
            Some(Signal::Release) => break,
            None if phase == 1 => return,
            None => {
                m.actions = hold.clone();
                m.mode = 2;
            }
        }
    }
    m.mode = 0;
    m.actions = release;
    play(&m, send, |d| wait(d).is_none());
}

fn play(m: &Macro, mut send: impl FnMut(u8, bool) -> bool, mut wait: impl FnMut(Duration) -> bool) {
    if !m.complete() {
        return;
    }
    let mut held = Vec::new();
    let mut loops = 0usize;
    'run: loop {
        for &MacroAction {
            key,
            release,
            delay,
        } in &m.actions
        {
            if !send(key, release) {
                break 'run;
            }
            if release {
                held.retain(|k| *k != key);
            } else {
                held.push(key);
            }
            if !wait(Duration::from_millis(
                m.standard_delay.unwrap_or(delay).into(),
            )) {
                break 'run;
            }
        }
        loops += 1;
        if m.mode == 0 && loops >= usize::from(m.loops) {
            break;
        }
    }
    for key in held.into_iter().rev() {
        send(key, true);
    }
}

pub(crate) fn supported(key: u8) -> bool {
    matches!(key,4..=82 | 0xe0..=0xe7 | 0xf1..=0xf5)
}
#[cfg(test)]
fn emit(_: u8, _: bool) -> bool {
    false
}

#[cfg(not(test))]
fn emit(key: u8, release: bool) -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::*;
    let input = if (0xf1..=0xf5).contains(&key) {
        let (down, up, data) = match key {
            0xf1 => (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, 0),
            0xf2 => (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, 0),
            0xf3 => (MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, 0),
            _ => (MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP, u32::from(key - 0xf3)),
        };
        INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    mouseData: data,
                    dwFlags: if release { up } else { down },
                    ..Default::default()
                },
            },
        }
    } else {
        let vk = match key {
            4..=29 => key - 4 + 65,
            30..=38 => key - 30 + 49,
            39 => 48,
            40..=57 => [
                13, 27, 8, 9, 32, 189, 187, 219, 221, 220, 226, 186, 222, 192, 188, 190, 191, 20,
            ][usize::from(key - 40)],
            58..=69 => key - 58 + 112,
            70..=82 => [44, 145, 19, 45, 36, 33, 46, 35, 34, 39, 37, 40, 38][usize::from(key - 70)],
            0xe0..=0xe7 => [162, 160, 164, 91, 163, 161, 165, 92][usize::from(key - 0xe0)],
            _ => return false,
        };
        let mut flags = if release {
            KEYEVENTF_KEYUP
        } else {
            KEYBD_EVENT_FLAGS(0)
        };
        if matches!(key, 70 | 73..=82 | 0xe3 | 0xe4 | 0xe6 | 0xe7) {
            flags |= KEYEVENTF_EXTENDEDKEY;
        }
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(vk.into()),
                    dwFlags: flags,
                    ..Default::default()
                },
            },
        }
    };
    unsafe { SendInput(&[input], std::mem::size_of::<INPUT>() as i32) == 1 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn windows_playback_honors_delays_and_cancels_down_keys() {
        let mut m = Macro {
            mode: 2,
            actions: [false, true]
                .map(|release| MacroAction {
                    key: 241,
                    release,
                    delay: 50,
                })
                .to_vec(),
            ..Default::default()
        };
        let mut events = Vec::new();
        let mut delays = Vec::new();
        play(
            &m,
            |k, r| {
                events.push((k, r));
                true
            },
            |d| {
                delays.push(d.as_millis());
                delays.len() < 3
            },
        );
        assert_eq!(
            events,
            [(241, false), (241, true), (241, false), (241, true)]
        );
        assert_eq!(delays, [50, 50, 50]);
        m.mode = 0;
        m.loops = 2;
        m.actions[1].delay = 150;
        delays.clear();
        play(
            &m,
            |_, _| true,
            |d| {
                delays.push(d.as_millis());
                true
            },
        );
        assert_eq!(delays, [50, 150, 50, 150]);
    }

    #[test]
    fn sequence_runs_press_hold_release_and_stops_on_cancel() {
        let pair = |key| {
            [false, true]
                .map(|release| MacroAction {
                    key,
                    release,
                    delay: 10,
                })
                .to_vec()
        };
        for cancel in [false, true] {
            let m = Macro {
                actions: pair(4),
                sequence: Some([pair(5), pair(6)]),
                ..Default::default()
            };
            let (tx, rx) = mpsc::channel();
            let mut events = Vec::new();
            run_macro(
                m,
                |k, r| {
                    events.push((k, r));
                    assert!(events.len() <= 6);
                    if k == 5 && !r {
                        tx.send(if cancel {
                            Signal::Cancel
                        } else {
                            Signal::Release
                        })
                        .unwrap();
                    }
                    true
                },
                &rx,
            );
            let expected = [
                (4, false),
                (4, true),
                (5, false),
                (5, true),
                (6, false),
                (6, true),
            ];
            assert_eq!(events, expected[..if cancel { 4 } else { 6 }]);
        }
    }
    #[test]
    fn standard_delay_is_reversible() {
        let mut m = Macro {
            actions: vec![
                MacroAction {
                    key: 4,
                    release: false,
                    delay: 80,
                },
                MacroAction {
                    key: 4,
                    release: true,
                    delay: 120,
                },
            ],
            ..Default::default()
        };
        for (setting, expected) in [(Some(25), [25, 25]), (None, [80, 120])] {
            m.standard_delay = setting;
            let mut delays = Vec::new();
            play(
                &m,
                |_, _| true,
                |d| {
                    delays.push(d.as_millis());
                    delays.len() < 3
                },
            );
            assert_eq!(delays, expected);
        }
    }
}
