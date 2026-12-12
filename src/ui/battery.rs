//! User-supplied segmented artwork; display bands do not change device alerts.
use super::theme::*;
use crate::device::Status;
use gpui_kit::{Div, ObjectFit, ParentElement, Styled, StyledImage, div, img, px};

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct BatteryVisual {
    pub path: &'static str,
    pub color: u32,
    pub available: bool,
}
impl BatteryVisual {
    pub fn from_status(status: &Status) -> Self {
        let fresh = status.connected.is_some()
            && status
                .battery_seen
                .is_some_and(|at| at.elapsed().as_secs() < 60);
        Self::select(status.battery, status.battery_state, fresh)
    }
    fn select(percent: Option<u8>, state: Option<u8>, fresh: bool) -> Self {
        let available = fresh && percent.is_some();
        let (path, color) = if !available {
            ("ui/battery/normal.png", SILVER)
        } else if state == Some(2) {
            ("ui/battery/full.png", BATTERY_CHARGED)
        } else {
            match percent.unwrap() {
                0..=10 => ("ui/battery/critical.png", DANGER),
                11..=30 => ("ui/battery/low.png", CAUTION),
                31..=75 => ("ui/battery/normal.png", SNOW),
                _ => ("ui/battery/full.png", BATTERY_CHARGED),
            }
        };
        Self {
            path,
            color: if fresh && state == Some(3) {
                BATTERY_CHARGING
            } else {
                color
            },
            available,
        }
    }
    pub fn render(self, size: f32) -> Div {
        div()
            .size(px(size))
            .flex_shrink_0()
            .opacity(if self.available { 1. } else { 0.35 })
            .child(img(self.path).size_full().object_fit(ObjectFit::Contain))
    }
}

#[cfg(test)]
mod tests {
    use super::BatteryVisual;
    use crate::ui::theme::{self, BATTERY_CHARGED, BATTERY_CHARGING, SILVER};
    #[test]
    fn segmented_bands_charge_and_unavailable_states_follow_the_supplied_legend() {
        for (percent, band) in [
            (0, "critical"),
            (10, "critical"),
            (11, "low"),
            (30, "low"),
            (31, "normal"),
            (75, "normal"),
            (76, "full"),
            (100, "full"),
        ] {
            let visual = BatteryVisual::select(Some(percent), Some(1), true);
            assert_eq!(visual.path, format!("ui/battery/{band}.png"));
            assert!(visual.available);
        }
        assert_eq!(
            BatteryVisual::select(Some(50), Some(3), true).color,
            BATTERY_CHARGING
        );
        assert_eq!(
            BatteryVisual::select(Some(50), Some(2), true).color,
            BATTERY_CHARGED
        );
        for visual in [
            BatteryVisual::select(Some(50), Some(1), false),
            BatteryVisual::select(None, None, true),
        ] {
            assert!(!visual.available);
            assert_eq!(visual.color, SILVER);
        }
    }
    #[test]
    fn supplied_segmented_icons_render_with_their_original_colors_and_transparency() {
        for (band, color) in [
            ("full", [0x70, 0xD6, 0xA0]),
            ("normal", [0xE0, 0xE4, 0xEB]),
            ("low", [0xE8, 0xB7, 0x6A]),
            ("critical", [0xF0, 0x6B, 0x70]),
        ] {
            let bytes = theme::asset(&format!("ui/battery/{band}.png")).unwrap();
            let pixels = resvg::tiny_skia::Pixmap::decode_png(&bytes).unwrap();
            assert_eq!((pixels.width(), pixels.height()), (32, 32));
            assert_eq!(pixels.pixel(0, 0).unwrap().alpha(), 0);
            let active = pixels.pixel(6, 15).unwrap();
            assert_eq!([active.red(), active.green(), active.blue()], color);
        }
    }
}
