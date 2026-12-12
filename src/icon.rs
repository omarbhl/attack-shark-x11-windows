//! Logo artwork fills the tray slot; numeric artwork preserves its path-based digits.
use gpui_tray::Icon;
use resvg::{
    tiny_skia::{Pixmap, Transform},
    usvg::{Options, Tree},
};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayState {
    Disconnected,
    Unknown,
    Charging(Option<u8>),
    Level(u8),
}
impl TrayState {
    pub fn percentage_color(self, colors: [u32; 4]) -> Option<u32> {
        let index = match self {
            Self::Level(0..=5) => 2,
            Self::Level(6..=20) => 1,
            Self::Level(21..=100) => 0,
            Self::Charging(Some(0..=100)) => 3,
            _ => return None,
        };
        Some(colors[index] & 0xffffff)
    }
    pub fn from_status(status: &crate::device::Status) -> Self {
        if status.connected.is_none() {
            Self::Disconnected
        } else if !status
            .battery_seen
            .is_some_and(|at| at.elapsed().as_secs() < 60)
        {
            Self::Unknown
        } else if status.battery_state == Some(3) {
            Self::Charging(status.battery.filter(|n| *n <= 100))
        } else {
            status
                .battery
                .filter(|n| *n <= 100)
                .map(Self::Level)
                .unwrap_or(Self::Unknown)
        }
    }
}

const LEVELS: [&[u8]; 101] = [
    include_bytes!("../assets/tray/battery-000.svg"),
    include_bytes!("../assets/tray/battery-001.svg"),
    include_bytes!("../assets/tray/battery-002.svg"),
    include_bytes!("../assets/tray/battery-003.svg"),
    include_bytes!("../assets/tray/battery-004.svg"),
    include_bytes!("../assets/tray/battery-005.svg"),
    include_bytes!("../assets/tray/battery-006.svg"),
    include_bytes!("../assets/tray/battery-007.svg"),
    include_bytes!("../assets/tray/battery-008.svg"),
    include_bytes!("../assets/tray/battery-009.svg"),
    include_bytes!("../assets/tray/battery-010.svg"),
    include_bytes!("../assets/tray/battery-011.svg"),
    include_bytes!("../assets/tray/battery-012.svg"),
    include_bytes!("../assets/tray/battery-013.svg"),
    include_bytes!("../assets/tray/battery-014.svg"),
    include_bytes!("../assets/tray/battery-015.svg"),
    include_bytes!("../assets/tray/battery-016.svg"),
    include_bytes!("../assets/tray/battery-017.svg"),
    include_bytes!("../assets/tray/battery-018.svg"),
    include_bytes!("../assets/tray/battery-019.svg"),
    include_bytes!("../assets/tray/battery-020.svg"),
    include_bytes!("../assets/tray/battery-021.svg"),
    include_bytes!("../assets/tray/battery-022.svg"),
    include_bytes!("../assets/tray/battery-023.svg"),
    include_bytes!("../assets/tray/battery-024.svg"),
    include_bytes!("../assets/tray/battery-025.svg"),
    include_bytes!("../assets/tray/battery-026.svg"),
    include_bytes!("../assets/tray/battery-027.svg"),
    include_bytes!("../assets/tray/battery-028.svg"),
    include_bytes!("../assets/tray/battery-029.svg"),
    include_bytes!("../assets/tray/battery-030.svg"),
    include_bytes!("../assets/tray/battery-031.svg"),
    include_bytes!("../assets/tray/battery-032.svg"),
    include_bytes!("../assets/tray/battery-033.svg"),
    include_bytes!("../assets/tray/battery-034.svg"),
    include_bytes!("../assets/tray/battery-035.svg"),
    include_bytes!("../assets/tray/battery-036.svg"),
    include_bytes!("../assets/tray/battery-037.svg"),
    include_bytes!("../assets/tray/battery-038.svg"),
    include_bytes!("../assets/tray/battery-039.svg"),
    include_bytes!("../assets/tray/battery-040.svg"),
    include_bytes!("../assets/tray/battery-041.svg"),
    include_bytes!("../assets/tray/battery-042.svg"),
    include_bytes!("../assets/tray/battery-043.svg"),
    include_bytes!("../assets/tray/battery-044.svg"),
    include_bytes!("../assets/tray/battery-045.svg"),
    include_bytes!("../assets/tray/battery-046.svg"),
    include_bytes!("../assets/tray/battery-047.svg"),
    include_bytes!("../assets/tray/battery-048.svg"),
    include_bytes!("../assets/tray/battery-049.svg"),
    include_bytes!("../assets/tray/battery-050.svg"),
    include_bytes!("../assets/tray/battery-051.svg"),
    include_bytes!("../assets/tray/battery-052.svg"),
    include_bytes!("../assets/tray/battery-053.svg"),
    include_bytes!("../assets/tray/battery-054.svg"),
    include_bytes!("../assets/tray/battery-055.svg"),
    include_bytes!("../assets/tray/battery-056.svg"),
    include_bytes!("../assets/tray/battery-057.svg"),
    include_bytes!("../assets/tray/battery-058.svg"),
    include_bytes!("../assets/tray/battery-059.svg"),
    include_bytes!("../assets/tray/battery-060.svg"),
    include_bytes!("../assets/tray/battery-061.svg"),
    include_bytes!("../assets/tray/battery-062.svg"),
    include_bytes!("../assets/tray/battery-063.svg"),
    include_bytes!("../assets/tray/battery-064.svg"),
    include_bytes!("../assets/tray/battery-065.svg"),
    include_bytes!("../assets/tray/battery-066.svg"),
    include_bytes!("../assets/tray/battery-067.svg"),
    include_bytes!("../assets/tray/battery-068.svg"),
    include_bytes!("../assets/tray/battery-069.svg"),
    include_bytes!("../assets/tray/battery-070.svg"),
    include_bytes!("../assets/tray/battery-071.svg"),
    include_bytes!("../assets/tray/battery-072.svg"),
    include_bytes!("../assets/tray/battery-073.svg"),
    include_bytes!("../assets/tray/battery-074.svg"),
    include_bytes!("../assets/tray/battery-075.svg"),
    include_bytes!("../assets/tray/battery-076.svg"),
    include_bytes!("../assets/tray/battery-077.svg"),
    include_bytes!("../assets/tray/battery-078.svg"),
    include_bytes!("../assets/tray/battery-079.svg"),
    include_bytes!("../assets/tray/battery-080.svg"),
    include_bytes!("../assets/tray/battery-081.svg"),
    include_bytes!("../assets/tray/battery-082.svg"),
    include_bytes!("../assets/tray/battery-083.svg"),
    include_bytes!("../assets/tray/battery-084.svg"),
    include_bytes!("../assets/tray/battery-085.svg"),
    include_bytes!("../assets/tray/battery-086.svg"),
    include_bytes!("../assets/tray/battery-087.svg"),
    include_bytes!("../assets/tray/battery-088.svg"),
    include_bytes!("../assets/tray/battery-089.svg"),
    include_bytes!("../assets/tray/battery-090.svg"),
    include_bytes!("../assets/tray/battery-091.svg"),
    include_bytes!("../assets/tray/battery-092.svg"),
    include_bytes!("../assets/tray/battery-093.svg"),
    include_bytes!("../assets/tray/battery-094.svg"),
    include_bytes!("../assets/tray/battery-095.svg"),
    include_bytes!("../assets/tray/battery-096.svg"),
    include_bytes!("../assets/tray/battery-097.svg"),
    include_bytes!("../assets/tray/battery-098.svg"),
    include_bytes!("../assets/tray/battery-099.svg"),
    include_bytes!("../assets/tray/battery-100.svg"),
];

const NUMERIC_LEVELS: [&[u8]; 101] = [
    include_bytes!("../assets/tray/numeric/battery-000.svg"),
    include_bytes!("../assets/tray/numeric/battery-001.svg"),
    include_bytes!("../assets/tray/numeric/battery-002.svg"),
    include_bytes!("../assets/tray/numeric/battery-003.svg"),
    include_bytes!("../assets/tray/numeric/battery-004.svg"),
    include_bytes!("../assets/tray/numeric/battery-005.svg"),
    include_bytes!("../assets/tray/numeric/battery-006.svg"),
    include_bytes!("../assets/tray/numeric/battery-007.svg"),
    include_bytes!("../assets/tray/numeric/battery-008.svg"),
    include_bytes!("../assets/tray/numeric/battery-009.svg"),
    include_bytes!("../assets/tray/numeric/battery-010.svg"),
    include_bytes!("../assets/tray/numeric/battery-011.svg"),
    include_bytes!("../assets/tray/numeric/battery-012.svg"),
    include_bytes!("../assets/tray/numeric/battery-013.svg"),
    include_bytes!("../assets/tray/numeric/battery-014.svg"),
    include_bytes!("../assets/tray/numeric/battery-015.svg"),
    include_bytes!("../assets/tray/numeric/battery-016.svg"),
    include_bytes!("../assets/tray/numeric/battery-017.svg"),
    include_bytes!("../assets/tray/numeric/battery-018.svg"),
    include_bytes!("../assets/tray/numeric/battery-019.svg"),
    include_bytes!("../assets/tray/numeric/battery-020.svg"),
    include_bytes!("../assets/tray/numeric/battery-021.svg"),
    include_bytes!("../assets/tray/numeric/battery-022.svg"),
    include_bytes!("../assets/tray/numeric/battery-023.svg"),
    include_bytes!("../assets/tray/numeric/battery-024.svg"),
    include_bytes!("../assets/tray/numeric/battery-025.svg"),
    include_bytes!("../assets/tray/numeric/battery-026.svg"),
    include_bytes!("../assets/tray/numeric/battery-027.svg"),
    include_bytes!("../assets/tray/numeric/battery-028.svg"),
    include_bytes!("../assets/tray/numeric/battery-029.svg"),
    include_bytes!("../assets/tray/numeric/battery-030.svg"),
    include_bytes!("../assets/tray/numeric/battery-031.svg"),
    include_bytes!("../assets/tray/numeric/battery-032.svg"),
    include_bytes!("../assets/tray/numeric/battery-033.svg"),
    include_bytes!("../assets/tray/numeric/battery-034.svg"),
    include_bytes!("../assets/tray/numeric/battery-035.svg"),
    include_bytes!("../assets/tray/numeric/battery-036.svg"),
    include_bytes!("../assets/tray/numeric/battery-037.svg"),
    include_bytes!("../assets/tray/numeric/battery-038.svg"),
    include_bytes!("../assets/tray/numeric/battery-039.svg"),
    include_bytes!("../assets/tray/numeric/battery-040.svg"),
    include_bytes!("../assets/tray/numeric/battery-041.svg"),
    include_bytes!("../assets/tray/numeric/battery-042.svg"),
    include_bytes!("../assets/tray/numeric/battery-043.svg"),
    include_bytes!("../assets/tray/numeric/battery-044.svg"),
    include_bytes!("../assets/tray/numeric/battery-045.svg"),
    include_bytes!("../assets/tray/numeric/battery-046.svg"),
    include_bytes!("../assets/tray/numeric/battery-047.svg"),
    include_bytes!("../assets/tray/numeric/battery-048.svg"),
    include_bytes!("../assets/tray/numeric/battery-049.svg"),
    include_bytes!("../assets/tray/numeric/battery-050.svg"),
    include_bytes!("../assets/tray/numeric/battery-051.svg"),
    include_bytes!("../assets/tray/numeric/battery-052.svg"),
    include_bytes!("../assets/tray/numeric/battery-053.svg"),
    include_bytes!("../assets/tray/numeric/battery-054.svg"),
    include_bytes!("../assets/tray/numeric/battery-055.svg"),
    include_bytes!("../assets/tray/numeric/battery-056.svg"),
    include_bytes!("../assets/tray/numeric/battery-057.svg"),
    include_bytes!("../assets/tray/numeric/battery-058.svg"),
    include_bytes!("../assets/tray/numeric/battery-059.svg"),
    include_bytes!("../assets/tray/numeric/battery-060.svg"),
    include_bytes!("../assets/tray/numeric/battery-061.svg"),
    include_bytes!("../assets/tray/numeric/battery-062.svg"),
    include_bytes!("../assets/tray/numeric/battery-063.svg"),
    include_bytes!("../assets/tray/numeric/battery-064.svg"),
    include_bytes!("../assets/tray/numeric/battery-065.svg"),
    include_bytes!("../assets/tray/numeric/battery-066.svg"),
    include_bytes!("../assets/tray/numeric/battery-067.svg"),
    include_bytes!("../assets/tray/numeric/battery-068.svg"),
    include_bytes!("../assets/tray/numeric/battery-069.svg"),
    include_bytes!("../assets/tray/numeric/battery-070.svg"),
    include_bytes!("../assets/tray/numeric/battery-071.svg"),
    include_bytes!("../assets/tray/numeric/battery-072.svg"),
    include_bytes!("../assets/tray/numeric/battery-073.svg"),
    include_bytes!("../assets/tray/numeric/battery-074.svg"),
    include_bytes!("../assets/tray/numeric/battery-075.svg"),
    include_bytes!("../assets/tray/numeric/battery-076.svg"),
    include_bytes!("../assets/tray/numeric/battery-077.svg"),
    include_bytes!("../assets/tray/numeric/battery-078.svg"),
    include_bytes!("../assets/tray/numeric/battery-079.svg"),
    include_bytes!("../assets/tray/numeric/battery-080.svg"),
    include_bytes!("../assets/tray/numeric/battery-081.svg"),
    include_bytes!("../assets/tray/numeric/battery-082.svg"),
    include_bytes!("../assets/tray/numeric/battery-083.svg"),
    include_bytes!("../assets/tray/numeric/battery-084.svg"),
    include_bytes!("../assets/tray/numeric/battery-085.svg"),
    include_bytes!("../assets/tray/numeric/battery-086.svg"),
    include_bytes!("../assets/tray/numeric/battery-087.svg"),
    include_bytes!("../assets/tray/numeric/battery-088.svg"),
    include_bytes!("../assets/tray/numeric/battery-089.svg"),
    include_bytes!("../assets/tray/numeric/battery-090.svg"),
    include_bytes!("../assets/tray/numeric/battery-091.svg"),
    include_bytes!("../assets/tray/numeric/battery-092.svg"),
    include_bytes!("../assets/tray/numeric/battery-093.svg"),
    include_bytes!("../assets/tray/numeric/battery-094.svg"),
    include_bytes!("../assets/tray/numeric/battery-095.svg"),
    include_bytes!("../assets/tray/numeric/battery-096.svg"),
    include_bytes!("../assets/tray/numeric/battery-097.svg"),
    include_bytes!("../assets/tray/numeric/battery-098.svg"),
    include_bytes!("../assets/tray/numeric/battery-099.svg"),
    include_bytes!("../assets/tray/numeric/battery-100.svg"),
];
const NUMERIC_CHARGING: [&[u8]; 101] = [
    include_bytes!("../assets/tray/numeric/charging-000.svg"),
    include_bytes!("../assets/tray/numeric/charging-001.svg"),
    include_bytes!("../assets/tray/numeric/charging-002.svg"),
    include_bytes!("../assets/tray/numeric/charging-003.svg"),
    include_bytes!("../assets/tray/numeric/charging-004.svg"),
    include_bytes!("../assets/tray/numeric/charging-005.svg"),
    include_bytes!("../assets/tray/numeric/charging-006.svg"),
    include_bytes!("../assets/tray/numeric/charging-007.svg"),
    include_bytes!("../assets/tray/numeric/charging-008.svg"),
    include_bytes!("../assets/tray/numeric/charging-009.svg"),
    include_bytes!("../assets/tray/numeric/charging-010.svg"),
    include_bytes!("../assets/tray/numeric/charging-011.svg"),
    include_bytes!("../assets/tray/numeric/charging-012.svg"),
    include_bytes!("../assets/tray/numeric/charging-013.svg"),
    include_bytes!("../assets/tray/numeric/charging-014.svg"),
    include_bytes!("../assets/tray/numeric/charging-015.svg"),
    include_bytes!("../assets/tray/numeric/charging-016.svg"),
    include_bytes!("../assets/tray/numeric/charging-017.svg"),
    include_bytes!("../assets/tray/numeric/charging-018.svg"),
    include_bytes!("../assets/tray/numeric/charging-019.svg"),
    include_bytes!("../assets/tray/numeric/charging-020.svg"),
    include_bytes!("../assets/tray/numeric/charging-021.svg"),
    include_bytes!("../assets/tray/numeric/charging-022.svg"),
    include_bytes!("../assets/tray/numeric/charging-023.svg"),
    include_bytes!("../assets/tray/numeric/charging-024.svg"),
    include_bytes!("../assets/tray/numeric/charging-025.svg"),
    include_bytes!("../assets/tray/numeric/charging-026.svg"),
    include_bytes!("../assets/tray/numeric/charging-027.svg"),
    include_bytes!("../assets/tray/numeric/charging-028.svg"),
    include_bytes!("../assets/tray/numeric/charging-029.svg"),
    include_bytes!("../assets/tray/numeric/charging-030.svg"),
    include_bytes!("../assets/tray/numeric/charging-031.svg"),
    include_bytes!("../assets/tray/numeric/charging-032.svg"),
    include_bytes!("../assets/tray/numeric/charging-033.svg"),
    include_bytes!("../assets/tray/numeric/charging-034.svg"),
    include_bytes!("../assets/tray/numeric/charging-035.svg"),
    include_bytes!("../assets/tray/numeric/charging-036.svg"),
    include_bytes!("../assets/tray/numeric/charging-037.svg"),
    include_bytes!("../assets/tray/numeric/charging-038.svg"),
    include_bytes!("../assets/tray/numeric/charging-039.svg"),
    include_bytes!("../assets/tray/numeric/charging-040.svg"),
    include_bytes!("../assets/tray/numeric/charging-041.svg"),
    include_bytes!("../assets/tray/numeric/charging-042.svg"),
    include_bytes!("../assets/tray/numeric/charging-043.svg"),
    include_bytes!("../assets/tray/numeric/charging-044.svg"),
    include_bytes!("../assets/tray/numeric/charging-045.svg"),
    include_bytes!("../assets/tray/numeric/charging-046.svg"),
    include_bytes!("../assets/tray/numeric/charging-047.svg"),
    include_bytes!("../assets/tray/numeric/charging-048.svg"),
    include_bytes!("../assets/tray/numeric/charging-049.svg"),
    include_bytes!("../assets/tray/numeric/charging-050.svg"),
    include_bytes!("../assets/tray/numeric/charging-051.svg"),
    include_bytes!("../assets/tray/numeric/charging-052.svg"),
    include_bytes!("../assets/tray/numeric/charging-053.svg"),
    include_bytes!("../assets/tray/numeric/charging-054.svg"),
    include_bytes!("../assets/tray/numeric/charging-055.svg"),
    include_bytes!("../assets/tray/numeric/charging-056.svg"),
    include_bytes!("../assets/tray/numeric/charging-057.svg"),
    include_bytes!("../assets/tray/numeric/charging-058.svg"),
    include_bytes!("../assets/tray/numeric/charging-059.svg"),
    include_bytes!("../assets/tray/numeric/charging-060.svg"),
    include_bytes!("../assets/tray/numeric/charging-061.svg"),
    include_bytes!("../assets/tray/numeric/charging-062.svg"),
    include_bytes!("../assets/tray/numeric/charging-063.svg"),
    include_bytes!("../assets/tray/numeric/charging-064.svg"),
    include_bytes!("../assets/tray/numeric/charging-065.svg"),
    include_bytes!("../assets/tray/numeric/charging-066.svg"),
    include_bytes!("../assets/tray/numeric/charging-067.svg"),
    include_bytes!("../assets/tray/numeric/charging-068.svg"),
    include_bytes!("../assets/tray/numeric/charging-069.svg"),
    include_bytes!("../assets/tray/numeric/charging-070.svg"),
    include_bytes!("../assets/tray/numeric/charging-071.svg"),
    include_bytes!("../assets/tray/numeric/charging-072.svg"),
    include_bytes!("../assets/tray/numeric/charging-073.svg"),
    include_bytes!("../assets/tray/numeric/charging-074.svg"),
    include_bytes!("../assets/tray/numeric/charging-075.svg"),
    include_bytes!("../assets/tray/numeric/charging-076.svg"),
    include_bytes!("../assets/tray/numeric/charging-077.svg"),
    include_bytes!("../assets/tray/numeric/charging-078.svg"),
    include_bytes!("../assets/tray/numeric/charging-079.svg"),
    include_bytes!("../assets/tray/numeric/charging-080.svg"),
    include_bytes!("../assets/tray/numeric/charging-081.svg"),
    include_bytes!("../assets/tray/numeric/charging-082.svg"),
    include_bytes!("../assets/tray/numeric/charging-083.svg"),
    include_bytes!("../assets/tray/numeric/charging-084.svg"),
    include_bytes!("../assets/tray/numeric/charging-085.svg"),
    include_bytes!("../assets/tray/numeric/charging-086.svg"),
    include_bytes!("../assets/tray/numeric/charging-087.svg"),
    include_bytes!("../assets/tray/numeric/charging-088.svg"),
    include_bytes!("../assets/tray/numeric/charging-089.svg"),
    include_bytes!("../assets/tray/numeric/charging-090.svg"),
    include_bytes!("../assets/tray/numeric/charging-091.svg"),
    include_bytes!("../assets/tray/numeric/charging-092.svg"),
    include_bytes!("../assets/tray/numeric/charging-093.svg"),
    include_bytes!("../assets/tray/numeric/charging-094.svg"),
    include_bytes!("../assets/tray/numeric/charging-095.svg"),
    include_bytes!("../assets/tray/numeric/charging-096.svg"),
    include_bytes!("../assets/tray/numeric/charging-097.svg"),
    include_bytes!("../assets/tray/numeric/charging-098.svg"),
    include_bytes!("../assets/tray/numeric/charging-099.svg"),
    include_bytes!("../assets/tray/numeric/charging-100.svg"),
];

pub fn tray_icon(state: TrayState, numeric: bool, colors: [u32; 4]) -> anyhow::Result<Icon> {
    let source: &[u8] = match state {
        TrayState::Disconnected => include_bytes!("../assets/tray/disconnected.svg"),
        TrayState::Unknown => include_bytes!("../assets/tray/unknown.svg"),
        TrayState::Charging(_) => include_bytes!("../assets/tray/charging.svg"),
        TrayState::Level(level) => LEVELS
            .get(level as usize)
            .copied()
            .unwrap_or(include_bytes!("../assets/tray/unknown.svg")),
    };
    let source = if numeric {
        match state {
            TrayState::Disconnected => {
                include_bytes!("../assets/tray/numeric/disconnected.svg").as_slice()
            }
            TrayState::Unknown => include_bytes!("../assets/tray/numeric/unknown.svg").as_slice(),
            TrayState::Charging(Some(level)) => NUMERIC_CHARGING
                .get(level as usize)
                .copied()
                .unwrap_or(include_bytes!("../assets/tray/numeric/charging.svg")),
            TrayState::Charging(None) => {
                include_bytes!("../assets/tray/numeric/charging.svg").as_slice()
            }
            TrayState::Level(level) => NUMERIC_LEVELS
                .get(level as usize)
                .copied()
                .unwrap_or(include_bytes!("../assets/tray/numeric/unknown.svg")),
        }
    } else {
        source
    };
    static OPTIONS: OnceLock<Options<'static>> = OnceLock::new();
    let options = OPTIONS.get_or_init(Options::default);
    // Taskbar artwork fills the slot; percentages remain available in the tooltip.
    let mut svg = std::str::from_utf8(source)?.to_owned();
    if !numeric {
        if let Some(start) = svg.find("<text ") {
            if let Some(end) = svg[start..].find("</text>") {
                svg.replace_range(start..start + end + "</text>".len(), "");
            }
        }
        svg = svg
            .replace("<g transform=\"translate(4 0) scale(.75)\">", "<g>")
            .replace("viewBox=\"0 0 32 32\"", "viewBox=\"1 1 30 30\"");
    }
    if let Some(color) = state.percentage_color(colors).filter(|_| numeric) {
        // Numeric assets use solid path fills, including the charging underline.
        if let Some((_, fill)) = svg.split_once("fill=\"#") {
            let old = fill.split('"').next().unwrap_or_default();
            svg = svg.replace(
                &format!("fill=\"#{old}\""),
                &format!("fill=\"#{color:06X}\""),
            );
        }
    } else {
        let color = match state {
            TrayState::Disconnected => "#9BA2AC",
            TrayState::Unknown => "#E8B76A",
            TrayState::Charging(_) => "#C7CDD4",
            TrayState::Level(0..=5) => "#F06B70",
            TrayState::Level(6..=20) => "#E8B76A",
            TrayState::Level(_) => "#E0E4EB",
        };
        for old in ["#E0E4EB", "#F06B70", "#F2B85B"] {
            svg = svg.replace(old, color);
        }
        if !matches!(state, TrayState::Level(1..=100)) {
            svg = svg.replace("#59606B", color);
        }
    }
    if state == TrayState::Unknown {
        svg = svg.replace(
            "stroke-width=\"2.5\"",
            "stroke-width=\"2.5\" stroke-dasharray=\"3 2\"",
        );
    }
    // usvg 0.47 does not normalize stroke dashes using SVG pathLength.
    if let TrayState::Level(level @ 1..=100) = state {
        let circumference = std::f32::consts::TAU * 13.5;
        let dash = circumference * level as f32 / 100.;
        svg = svg
            .replace(
                &format!("stroke-dasharray=\"{level} {}\"", 100 - level),
                &format!("stroke-dasharray=\"{dash} {}\"", circumference - dash),
            )
            .replace("pathLength=\"100\"", "");
    }
    let tree = Tree::from_data(svg.as_bytes(), options)?;
    const SIZE: u32 = 64;
    let mut pixmap =
        Pixmap::new(SIZE, SIZE).ok_or_else(|| anyhow::anyhow!("failed to create tray pixmap"))?;
    resvg::render(
        &tree,
        Transform::from_scale(
            SIZE as f32 / tree.size().width(),
            SIZE as f32 / tree.size().height(),
        ),
        &mut pixmap.as_mut(),
    );
    // tiny-skia stores premultiplied channels; Windows Icon expects straight RGBA.
    let mut rgba = pixmap.data().to_vec();
    for pixel in rgba.chunks_exact_mut(4) {
        let alpha = pixel[3] as u32;
        if alpha > 0 {
            for channel in &mut pixel[..3] {
                *channel = ((*channel as u32 * 255 + alpha / 2) / alpha).min(255) as u8;
            }
        }
    }
    Ok(Icon::from_rgba(rgba, SIZE, SIZE).build()?)
}
