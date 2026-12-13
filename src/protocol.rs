//! Protocol authority: HarukaYamamoto0/attack-shark-x11-driver @ 247eda6 (MIT).
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    #[serde(deserialize_with = "read_stages")]
    pub dpi: [u16; 8],
    pub stage: usize,
    pub active_stages: u8,
    pub stage_colors: [[u8; 3]; 8],
    pub indicator: u8,
    pub profile: u8,
    pub profile_count: u8,
    pub buttons: [[u8; 3]; 18],
    pub macros: Vec<Macro>,
    pub polling: u16,
    pub mode: usize,
    pub rgb: [u8; 3],
    pub brightness: u8,
    pub speed: u8,
    pub angle_snap: bool,
    // Upper nibbles in report 04 belong to the active device slot, never a PC preset.
    #[serde(skip)]
    pub tracking_flags: [u8; 2],
    pub ripple: bool,
    pub debounce: u8,
    pub sleep: f32,
    pub deep_sleep: u8,
}
fn read_stages<'de, D: serde::Deserializer<'de>>(d: D) -> std::result::Result<[u16; 8], D::Error> {
    let values = Vec::<u16>::deserialize(d)?;
    if ![5, 8].contains(&values.len()) {
        return Err(serde::de::Error::custom(
            "Expected five legacy or eight DPI stages",
        ));
    }
    let mut result = Config::default().dpi;
    result[..values.len()].copy_from_slice(&values);
    Ok(result)
}
impl Default for Config {
    fn default() -> Self {
        Self {
            dpi: [800, 1600, 2400, 3200, 5000, 22000, 0, 0],
            stage: 1,
            active_stages: 0x3f,
            stage_colors: [
                [255, 0, 0],
                [0, 255, 0],
                [0, 0, 255],
                [255, 255, 0],
                [0, 255, 255],
                [255, 0, 255],
                [255, 64, 0],
                [255, 255, 255],
            ],
            indicator: 3,
            profile: 1,
            profile_count: 1,
            buttons: default_buttons(),
            macros: Vec::new(),
            polling: 1000,
            mode: 0,
            rgb: [0, 255, 0],
            brightness: 8,
            speed: 3,
            angle_snap: false,
            tracking_flags: [0; 2],
            ripple: true,
            debounce: 8,
            sleep: 0.5,
            deep_sleep: 10,
        }
    }
}
pub const MODES: [&str; 7] = [
    "Off",
    "Static",
    "Breathing",
    "Neon",
    "Color breathing",
    "Static DPI",
    "Breathing DPI",
];
pub fn default_buttons() -> [[u8; 3]; 18] {
    let mut slots = [[1, 0, 0]; 18];
    for (index, action) in [
        (0, 2),
        (1, 3),
        (2, 4),
        (5, 13),
        (6, 6),
        (7, 5),
        (16, 9),
        (17, 10),
    ] {
        slots[index][0] = action;
    }
    slots
}
pub const ACTIONS: &[(u8, &str)] = &[
    (1, "Disabled"),
    (2, "Left click"),
    (3, "Right click"),
    (4, "Middle click"),
    (5, "Back"),
    (6, "Forward"),
    (7, "Double click"),
    (8, "Rapid fire"),
    (9, "Scroll up"),
    (10, "Scroll down"),
    (13, "DPI cycle"),
    (14, "DPI +"),
    (15, "DPI −"),
    (16, "Sniper DPI"),
    (17, "Keyboard shortcut"),
    (18, "Custom macro"),
    (20, "Start menu"),
    (21, "Media player"),
    (22, "Previous track"),
    (23, "Next track"),
    (24, "Play / pause"),
    (25, "Stop media"),
    (26, "Mute"),
    (27, "Volume +"),
    (28, "Volume −"),
    (29, "Calculator"),
    (30, "Email"),
    (31, "Browser favorites"),
    (32, "Browser forward"),
    (33, "Browser back"),
    (34, "Browser stop"),
    (35, "My computer"),
    (36, "Browser refresh"),
    (37, "Browser home"),
    (38, "Browser search"),
    (40, "Polling cycle"),
    (41, "Lighting cycle"),
    (48, "LED toggle"),
    (52, "Profile cycle"),
    (53, "Profile +"),
    (54, "Profile −"),
];
impl Config {
    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.stage < 8
                && self.active_stages != 0
                && self.active_stages & (1 << self.stage) != 0,
            "Select an enabled DPI stage"
        );
        ensure!(
            (1..=5).contains(&self.profile)
                && self.profile <= self.profile_count
                && self.profile_count <= 5,
            "Device profiles must be 1–5"
        );
        ensure!(
            self.mode < 7 && (1..=3).contains(&self.indicator),
            "Invalid lighting or DPI indication mode"
        );
        ensure!(
            [125, 250, 500, 1000].contains(&self.polling),
            "Polling must be 125, 250, 500 or 1000 Hz"
        );
        ensure!(
            self.dpi
                .iter()
                .enumerate()
                .all(|(i, v)| DPI_VALUES.contains(v)
                    || (*v == 0 && self.active_stages & (1 << i) == 0)),
            "DPI must be a supported value from 50–25,000"
        );
        ensure!(
            (1..=5).contains(&self.speed) && (1..=8).contains(&self.brightness),
            "Speed must be 1–5; brightness 1–8"
        );
        ensure!(
            (4..=50).contains(&self.debounce) && self.debounce % 2 == 0,
            "Debounce must be even, 4–50 ms"
        );
        ensure!(
            self.sleep.is_finite()
                && (0.5..=30.).contains(&self.sleep)
                && (self.sleep * 2.).fract() == 0.
                && (1..=60).contains(&self.deep_sleep),
            "Sleep must be 0.5–30 minutes in half-minute steps; deep sleep 1–60"
        );
        ensure!(
            self.buttons
                .iter()
                .all(|s| ACTIONS.iter().any(|(id, _)| *id == s[0])
                    || [0, 0x13, 0x32, 0x33, 0x3c].contains(&s[0])),
            "Unsupported button action"
        );
        let mut macro_ids = [false; 256];
        for m in &self.macros {
            ensure!(!macro_ids[m.id as usize], "Macro IDs must be unique");
            macro_ids[m.id as usize] = true;
            m.validate_editor()?;
        }
        Ok(())
    }
    pub fn dpi_report(&self) -> Vec<u8> {
        let mut b = vec![0; 56];
        b[..6].copy_from_slice(&[
            4,
            56,
            self.profile,
            (self.tracking_flags[0] & 0xf0) | self.angle_snap as u8,
            (self.tracking_flags[1] & 0xf0) | self.ripple as u8,
            self.active_stages,
        ]);
        for (i, dpi) in self.dpi.iter().enumerate() {
            let (low, high, double, triple) = encode_dpi(*dpi);
            b[8 + i] = low;
            b[16 + i] = high;
            b[6] |= (double as u8) << i;
            b[7] |= (triple as u8) << i;
            b[25 + i * 3..28 + i * 3].copy_from_slice(&self.stage_colors[i]);
        }
        b[24] = (self.stage + 1) as u8;
        b[49] = self.indicator;
        checksum(&mut b, 3, 49, 50);
        b
    }
    pub fn lighting_report(&self) -> Vec<u8> {
        let mut b = vec![
            5,
            15,
            self.profile,
            (self.mode as u8) << 4,
            (self.deep_sleep & 0xf0) | self.speed,
            ((self.deep_sleep & 15) << 4) | self.brightness,
            0,
            0,
            0,
            (self.sleep * 2.) as u8,
            self.debounce / 2,
            0,
            0,
            0,
            0,
        ];
        b[6..9].copy_from_slice(&self.rgb);
        checksum(&mut b, 3, 10, 11);
        b
    }
    pub fn buttons_report(&self) -> Vec<u8> {
        let mut b = vec![0; 59];
        b[..3].copy_from_slice(&[8, 59, self.profile]);
        for (i, slot) in self.buttons.iter().enumerate() {
            // FF and the library ID belong to local storage only.
            let wire = if matches!(slot, [19, 255, _]) {
                &[19, 0, 0]
            } else {
                slot
            };
            b[3 + i * 3..6 + i * 3].copy_from_slice(wire);
        }
        checksum(&mut b, 3, 56, 57);
        b
    }
    pub fn profile_report(&self) -> Vec<u8> {
        vec![
            12,
            10,
            self.profile,
            !self.profile,
            self.profile_count,
            !self.profile_count,
            0,
            0,
            0,
            0,
        ]
    }
    pub fn reports(&self) -> Vec<Vec<u8>> {
        let rate = match self.polling {
            125 => 8,
            250 => 4,
            500 => 2,
            _ => 1,
        };
        vec![
            self.dpi_report(),
            self.lighting_report(),
            vec![6, 9, self.profile, rate, !rate, 0, 0, 0, 0],
            self.buttons_report(),
        ]
    }
    // A draft is valid editor state, but must never replace a working onboard
    // sequence or become the target of a new button assignment.
    pub fn upload_target(&self, previous: &Self) -> Self {
        let mut target = self.clone();
        for (index, slot) in target.buttons.iter_mut().enumerate() {
            if let [18, 0, id] = *slot {
                if let Some(m) = self.macros.iter().find(|m| m.id == id) {
                    *slot = if m.complete() && m.onboard_compatible() {
                        m.binding(index)
                    } else {
                        previous.buttons[index]
                    };
                }
            }
        }
        // The library is local. Only upload definitions needed by an onboard
        // macro binding, never intermediate edits or native button actions.
        target.macros.retain_mut(|m| {
            if !target.buttons.contains(&[18, 0, m.id]) {
                return false;
            }
            if m.complete() && m.onboard_compatible() {
                return true;
            }
            if let Some(old) = previous
                .macros
                .iter()
                .find(|old| old.id == m.id && old.complete() && old.onboard_compatible())
            {
                *m = old.clone();
                return true;
            }
            false
        });
        target
    }
    pub fn changes(&self, previous: &Self) -> Vec<Vec<u8>> {
        let mut reports = Vec::new();
        if self.profile != previous.profile || self.profile_count != previous.profile_count {
            reports.push(self.profile_report());
        }
        for m in &self.macros {
            // A local definition loaded at startup isn't proof that the mouse
            // has it. Send all three pages before installing a new binding.
            let binding = [18, 0, m.id];
            let assigned = self
                .buttons
                .iter()
                .zip(&previous.buttons)
                .any(|(new, old)| *new == binding && new != old);
            if assigned || !previous.macros.contains(m) {
                if let Ok(pages) = m.reports() {
                    reports.extend(pages);
                }
            }
        }
        for (next, old) in self.reports().into_iter().zip(previous.reports()) {
            if next != old {
                reports.push(next);
            }
        }
        reports
    }
}
fn checksum(b: &mut [u8], start: usize, end: usize, out: usize) {
    let sum: u16 = b[start..=end].iter().map(|v| *v as u16).sum();
    b[out..out + 2].copy_from_slice(&sum.to_be_bytes());
}
fn encode_dpi(value: u16) -> (u8, u8, bool, bool) {
    let base = if value >= 24100 {
        (value as f32 / 3.).round() as u16
    } else if value > 12000 {
        (value as f32 / 2.).round() as u16
    } else {
        value
    };
    let base = if base <= 10000 {
        ((base as f32 / 50.).round() as u16) * 50
    } else {
        ((base as f32 / 100.).round() as u16) * 100
    };
    let code = DPI_TABLE
        .iter()
        .find(|(dpi, _)| *dpi == base)
        .map(|(_, code)| *code)
        .unwrap_or(0);
    (
        code,
        (base > 10000) as u8,
        value > 12000 && value < 24000,
        value >= 24100,
    )
}
pub fn decode_dpi(low: u8, high: u8, double: bool, triple: bool) -> Option<u16> {
    // Factory X11 banks can mirror the double bit in both masks. Haruka's
    // convertBytesToDpi uses the X mask in that case. Keep triple-only writes.
    if double {
        // Prefer the sensor's exact step over the first rounded alias
        // (21,900 and 22,000 both encode to 0x81/01).
        let base = DPI_TABLE
            .iter()
            .find(|&&(dpi, code)| code == low && (dpi > 10000) as u8 == high)?
            .0;
        let exact = base * 2;
        if encode_dpi(exact) == (low, high, true, false) {
            return Some(exact);
        }
    }
    // Invert the source encoder; equivalent quantized requests use the first label.
    DPI_VALUES
        .iter()
        .copied()
        .find(|value| encode_dpi(*value) == (low, high, double, triple))
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Macro {
    pub id: u8,
    pub name: String,
    pub mode: u8,
    pub loops: u8,
    pub rgb: [u8; 3],
    pub actions: Vec<MacroAction>,
    /// Windows-only phases after the initial press, in hold/release order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sequence: Option<[Vec<MacroAction>; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub standard_delay: Option<u16>,
}
impl Default for Macro {
    fn default() -> Self {
        Self {
            id: 1,
            name: "Macro 1".into(),
            mode: 0,
            loops: 1,
            rgb: [0, 0, 0],
            actions: Vec::new(),
            sequence: None,
            standard_delay: None,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MacroAction {
    pub key: u8,
    pub release: bool,
    pub delay: u16,
}
impl Macro {
    pub fn phase(&self, phase: usize) -> &[MacroAction] {
        match (&self.sequence, phase) {
            (Some(extra), 1..=2) => &extra[phase - 1],
            _ => &self.actions,
        }
    }
    pub fn phase_mut(&mut self, phase: usize) -> &mut Vec<MacroAction> {
        match (&mut self.sequence, phase) {
            (Some(extra), 1..=2) => &mut extra[phase - 1],
            _ => &mut self.actions,
        }
    }
    pub fn events(&self) -> impl Iterator<Item = &MacroAction> {
        self.actions
            .iter()
            .chain(self.sequence.iter().flatten().flatten())
    }
    pub fn onboard_compatible(&self) -> bool {
        self.sequence.is_none() && self.standard_delay.is_none()
    }
    pub fn validate_editor(&self) -> Result<()> {
        if let Some(delay) = self.standard_delay {
            ensure!(
                (10..=50000).contains(&delay),
                "Standard delay must be 10–50,000 ms"
            );
        }
        if self.onboard_compatible() {
            return self.reports().map(|_| ());
        }
        for phase in 0..if self.sequence.is_some() { 3 } else { 1 } {
            let m = Self {
                actions: self.phase(phase).to_vec(),
                sequence: None,
                standard_delay: None,
                ..self.clone()
            };
            m.reports()?;
        }
        Ok(())
    }
    pub fn binding(&self, _slot: usize) -> [u8; 3] {
        [18, 0, self.id]
    }
    pub fn complete(&self) -> bool {
        self.events().next().is_some()
            && (0..if self.sequence.is_some() { 3 } else { 1 })
                .all(|phase| Self::balanced(self.phase(phase)))
    }
    fn balanced(actions: &[MacroAction]) -> bool {
        let mut held = [false; 256];
        for action in actions {
            let down = &mut held[action.key as usize];
            // HID 00–03 are reserved/error usages; 03 also marks extended delays.
            if action.key < 4 || *down != action.release {
                return false;
            }
            *down = !action.release;
        }
        !held.contains(&true)
    }

    pub fn reports(&self) -> Result<Vec<Vec<u8>>> {
        ensure!(
            self.onboard_compatible(),
            "Sequence and standard delay require Windows playback"
        );
        ensure!(
            self.mode <= 2 && self.loops > 0 && self.name.len() <= 20,
            "Macro name must fit 20 UTF-8 bytes; loops 1–255"
        );
        let mut actions = Vec::new();
        for a in &self.actions {
            ensure!(
                (10..=50000).contains(&a.delay) && a.delay % 10 == 0,
                "Macro delay must be 10–50,000 ms, step 10"
            );
            let direction = if a.release { 128 } else { 0 };
            if a.delay <= 1270 {
                actions.extend([direction | (a.delay / 10) as u8, a.key]);
            } else {
                actions.extend([
                    direction | ((a.delay % 200) / 10) as u8,
                    a.key,
                    (a.delay / 200) as u8,
                    3,
                ]);
            }
        }
        ensure!(actions.len() <= 100, "Macro actions exceed 100 bytes");
        let count = actions.len() / 2;
        actions.resize(100, 0);
        let mut pages = vec![vec![0; 64]; 3];
        for (i, p) in pages.iter_mut().enumerate() {
            p[..4].copy_from_slice(&[9, 64, self.id, i as u8]);
        }
        pages[0][4] = self.mode;
        pages[0][5..8].copy_from_slice(&self.rgb);
        pages[0][8] = self.loops;
        pages[0][9..9 + self.name.len()].copy_from_slice(self.name.as_bytes());
        pages[0][29] = count as u8;
        pages[0][30..64].copy_from_slice(&actions[..34]);
        pages[1][4..64].copy_from_slice(&actions[34..94]);
        pages[2][4..10].copy_from_slice(&actions[94..]);
        // The upstream builder sums page 2 through offset 8, excluding offset 9.
        let sum: u16 = pages[0][4..]
            .iter()
            .chain(&pages[1][4..])
            .chain(&pages[2][4..9])
            .map(|v| *v as u16)
            .sum();
        pages[2][10..12].copy_from_slice(&sum.to_be_bytes());
        Ok(pages)
    }
}
#[derive(Clone, Debug)]
pub enum Input {
    Button(usize, bool),
    Ack(u8, bool),
    Stage(usize),
    Battery(u8, u8),
    Profile(u8),
}
pub fn parse(b: &[u8]) -> Option<Input> {
    if b.len() < 5 || b[0] != 3 || b[1] != 0x55 {
        return None;
    }
    match b[2] {
        // Captured X11 reports use one-based slot numbers and 01 for down.
        0x30 if matches!(b[3], 1..=3 | 7 | 8) && b[4] <= 1 => {
            Some(Input::Button(usize::from(b[3] - 1), b[4] == 1))
        }
        0x50 if b[3] <= 1 => Some(Input::Ack(b[4], b[3] == 0)),
        0x10 if (1..=8).contains(&b[3]) => Some(Input::Stage(b[3] as usize - 1)),
        0x40 | 0x41 if (1..=3).contains(&b[3]) && b[4] <= 100 => Some(Input::Battery(b[4], b[3])),
        0x80 if b[3] < 5 => Some(Input::Profile(b[3] + 1)),
        _ => None,
    }
}

pub const DPI_TABLE: [(u16, u8); 220] = [
    (50, 0x01),
    (100, 0x02),
    (150, 0x03),
    (200, 0x04),
    (250, 0x05),
    (300, 0x06),
    (350, 0x08),
    (400, 0x09),
    (450, 0x0a),
    (500, 0x0b),
    (550, 0x0c),
    (600, 0x0e),
    (650, 0x0f),
    (700, 0x10),
    (750, 0x11),
    (800, 0x12),
    (850, 0x13),
    (900, 0x15),
    (950, 0x16),
    (1000, 0x17),
    (1050, 0x18),
    (1100, 0x19),
    (1150, 0x1b),
    (1200, 0x1c),
    (1250, 0x1d),
    (1300, 0x1e),
    (1350, 0x1f),
    (1400, 0x20),
    (1450, 0x22),
    (1500, 0x23),
    (1550, 0x24),
    (1600, 0x25),
    (1650, 0x26),
    (1700, 0x27),
    (1750, 0x29),
    (1800, 0x2a),
    (1850, 0x2b),
    (1900, 0x2c),
    (1950, 0x2d),
    (2000, 0x2f),
    (2050, 0x30),
    (2100, 0x31),
    (2150, 0x32),
    (2200, 0x33),
    (2250, 0x34),
    (2300, 0x36),
    (2350, 0x37),
    (2400, 0x38),
    (2450, 0x39),
    (2500, 0x3a),
    (2550, 0x3b),
    (2600, 0x3d),
    (2650, 0x3e),
    (2700, 0x3f),
    (2750, 0x40),
    (2800, 0x41),
    (2850, 0x43),
    (2900, 0x44),
    (2950, 0x45),
    (3000, 0x46),
    (3050, 0x47),
    (3100, 0x48),
    (3150, 0x4a),
    (3200, 0x4b),
    (3250, 0x4c),
    (3300, 0x4d),
    (3350, 0x4e),
    (3400, 0x4f),
    (3450, 0x51),
    (3500, 0x52),
    (3550, 0x53),
    (3600, 0x54),
    (3650, 0x55),
    (3700, 0x57),
    (3750, 0x58),
    (3800, 0x59),
    (3850, 0x5a),
    (3900, 0x5b),
    (3950, 0x5c),
    (4000, 0x5e),
    (4050, 0x5f),
    (4100, 0x60),
    (4150, 0x61),
    (4200, 0x62),
    (4250, 0x63),
    (4300, 0x65),
    (4350, 0x66),
    (4400, 0x67),
    (4450, 0x68),
    (4500, 0x69),
    (4550, 0x6b),
    (4600, 0x6c),
    (4650, 0x6d),
    (4700, 0x6e),
    (4750, 0x6f),
    (4800, 0x70),
    (4850, 0x72),
    (4900, 0x73),
    (4950, 0x74),
    (5000, 0x75),
    (5050, 0x76),
    (5100, 0x77),
    (5150, 0x79),
    (5200, 0x7a),
    (5250, 0x7b),
    (5300, 0x7c),
    (5350, 0x7d),
    (5400, 0x7f),
    (5450, 0x80),
    (5500, 0x81),
    (5550, 0x82),
    (5600, 0x83),
    (5650, 0x84),
    (5700, 0x86),
    (5750, 0x87),
    (5800, 0x88),
    (5850, 0x89),
    (5900, 0x8a),
    (5950, 0x8b),
    (6000, 0x8d),
    (6050, 0x8e),
    (6100, 0x8f),
    (6150, 0x90),
    (6200, 0x91),
    (6250, 0x93),
    (6300, 0x94),
    (6350, 0x95),
    (6400, 0x96),
    (6450, 0x97),
    (6500, 0x98),
    (6550, 0x9a),
    (6600, 0x9b),
    (6650, 0x9c),
    (6700, 0x9d),
    (6750, 0x9e),
    (6800, 0x9f),
    (6850, 0xa1),
    (6900, 0xa2),
    (6950, 0xa3),
    (7000, 0xa4),
    (7050, 0xa5),
    (7100, 0xa7),
    (7150, 0xa8),
    (7200, 0xa9),
    (7250, 0xaa),
    (7300, 0xab),
    (7350, 0xac),
    (7400, 0xae),
    (7450, 0xaf),
    (7500, 0xb0),
    (7550, 0xb1),
    (7600, 0xb2),
    (7650, 0xb3),
    (7700, 0xb5),
    (7750, 0xb6),
    (7800, 0xb7),
    (7850, 0xb8),
    (7900, 0xb9),
    (7950, 0xbb),
    (8000, 0xbc),
    (8050, 0xbd),
    (8100, 0xbe),
    (8150, 0xbf),
    (8200, 0xc0),
    (8250, 0xc2),
    (8300, 0xc3),
    (8350, 0xc4),
    (8400, 0xc5),
    (8450, 0xc6),
    (8500, 0xc7),
    (8550, 0xc9),
    (8600, 0xca),
    (8650, 0xcb),
    (8700, 0xcc),
    (8750, 0xcd),
    (8800, 0xcf),
    (8850, 0xd0),
    (8900, 0xd1),
    (8950, 0xd2),
    (9000, 0xd3),
    (9050, 0xd4),
    (9100, 0xd6),
    (9150, 0xd7),
    (9200, 0xd8),
    (9250, 0xd9),
    (9300, 0xda),
    (9350, 0xdb),
    (9400, 0xdd),
    (9450, 0xde),
    (9500, 0xdf),
    (9550, 0xe0),
    (9600, 0xe1),
    (9650, 0xe3),
    (9700, 0xe4),
    (9750, 0xe5),
    (9800, 0xe6),
    (9850, 0xe7),
    (9900, 0xe8),
    (9950, 0xea),
    (10000, 0xeb),
    (10100, 0x76),
    (10200, 0x77),
    (10300, 0x79),
    (10400, 0x7a),
    (10500, 0x7b),
    (10600, 0x7c),
    (10700, 0x7d),
    (10800, 0x7f),
    (10900, 0x80),
    (11000, 0x81),
    (11100, 0x82),
    (11200, 0x83),
    (11300, 0x84),
    (11400, 0x86),
    (11500, 0x87),
    (11600, 0x88),
    (11700, 0x89),
    (11800, 0x8a),
    (11900, 0x8b),
    (12000, 0x8d),
];

pub const DPI_VALUES: [u16; 350] = [
    50, 100, 150, 200, 250, 300, 350, 400, 450, 500, 550, 600, 650, 700, 750, 800, 850, 900, 950,
    1000, 1050, 1100, 1150, 1200, 1250, 1300, 1350, 1400, 1450, 1500, 1550, 1600, 1650, 1700, 1750,
    1800, 1850, 1900, 1950, 2000, 2050, 2100, 2150, 2200, 2250, 2300, 2350, 2400, 2450, 2500, 2550,
    2600, 2650, 2700, 2750, 2800, 2850, 2900, 2950, 3000, 3050, 3100, 3150, 3200, 3250, 3300, 3350,
    3400, 3450, 3500, 3550, 3600, 3650, 3700, 3750, 3800, 3850, 3900, 3950, 4000, 4050, 4100, 4150,
    4200, 4250, 4300, 4350, 4400, 4450, 4500, 4550, 4600, 4650, 4700, 4750, 4800, 4850, 4900, 4950,
    5000, 5050, 5100, 5150, 5200, 5250, 5300, 5350, 5400, 5450, 5500, 5550, 5600, 5650, 5700, 5750,
    5800, 5850, 5900, 5950, 6000, 6050, 6100, 6150, 6200, 6250, 6300, 6350, 6400, 6450, 6500, 6550,
    6600, 6650, 6700, 6750, 6800, 6850, 6900, 6950, 7000, 7050, 7100, 7150, 7200, 7250, 7300, 7350,
    7400, 7450, 7500, 7550, 7600, 7650, 7700, 7750, 7800, 7850, 7900, 7950, 8000, 8050, 8100, 8150,
    8200, 8250, 8300, 8350, 8400, 8450, 8500, 8550, 8600, 8650, 8700, 8750, 8800, 8850, 8900, 8950,
    9000, 9050, 9100, 9150, 9200, 9250, 9300, 9350, 9400, 9450, 9500, 9550, 9600, 9650, 9700, 9750,
    9800, 9850, 9900, 9950, 10000, 10100, 10200, 10300, 10400, 10500, 10600, 10700, 10800, 10900,
    11000, 11100, 11200, 11300, 11400, 11500, 11600, 11700, 11800, 11900, 12000, 12100, 12200,
    12300, 12400, 12500, 12600, 12700, 12800, 12900, 13000, 13100, 13200, 13300, 13400, 13500,
    13600, 13700, 13800, 13900, 14000, 14100, 14200, 14300, 14400, 14500, 14600, 14700, 14800,
    14900, 15000, 15100, 15200, 15300, 15400, 15500, 15600, 15700, 15800, 15900, 16000, 16100,
    16200, 16300, 16400, 16500, 16600, 16700, 16800, 16900, 17000, 17100, 17200, 17300, 17400,
    17500, 17600, 17700, 17800, 17900, 18000, 18100, 18200, 18300, 18400, 18500, 18600, 18700,
    18800, 18900, 19000, 19100, 19200, 19300, 19400, 19500, 19600, 19700, 19800, 19900, 20000,
    20100, 20200, 20300, 20400, 20500, 20600, 20700, 20800, 20900, 21000, 21100, 21200, 21300,
    21400, 21500, 21600, 21700, 21800, 21900, 22000, 22100, 22200, 22300, 22400, 22500, 22600,
    22700, 22800, 22900, 23000, 23100, 23200, 23300, 23400, 23500, 23600, 23700, 23800, 23900,
    24000, 24100, 24200, 24300, 24400, 24500, 24600, 24700, 24800, 24900, 25000,
];
