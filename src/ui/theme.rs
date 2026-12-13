//! Lunar Glass tokens, transcribed from design-reference/DESIGN.md and tailwind.config.js.
use gpui_kit::*;
pub const SNOW: u32 = 0xE0E4EB;
pub const FROST: u32 = 0xC7CDD4;
pub const SILVER: u32 = 0x9BA2AC;
pub const SLATE: u32 = 0x59606B;
pub const CHARCOAL: u32 = 0x252A32;
pub const DEEP: u32 = 0x14171D;
pub const DARK: u32 = 0x101319;
pub const DARK_GLASS: u32 = 0x1B2029;
pub const LAVENDER: u32 = 0xB9A5F5;
pub const LAVENDER_HIGHLIGHT: u32 = 0xD5C5FF;
pub const LAVENDER_DEEP: u32 = 0x8065C4;
pub const UI_FONT: &str = "Inter";
pub const MONO_FONT: &str = "JetBrains Mono";
pub const NAV_WIDTH: f32 = 220.;
pub const SURFACE: u32 = 0x303641;
pub const INK: u32 = 0xF1F3F7;
pub const MUTED: u32 = SILVER;
pub const GOOD: u32 = SNOW;
pub const CONNECTED: u32 = 0x8ED9B0;
pub const BATTERY_CHARGING: u32 = 0x91C8E4;
pub const BATTERY_CHARGED: u32 = 0x70D6A0;
pub const CAUTION: u32 = 0xE8B76A;
pub const DANGER: u32 = 0xF06B70;
pub const INFO: u32 = FROST;
pub const WIRED: u32 = 0x91C8E4;
pub const WIRELESS: u32 = LAVENDER;
pub const BORDER: u32 = 0xE0E4EB26;
pub const BORDER_HIGHLIGHT: u32 = 0xE0E4EB52;

pub fn primary_button(cx: &gpui_kit::App) -> gpui_kit::component::button::ButtonCustomVariant {
    gpui_kit::component::button::ButtonCustomVariant::new(cx)
        .color(rgb(LAVENDER).into())
        .foreground(rgb(DARK).into())
        .hover_foreground(rgb(DARK).into())
        .hover(rgb(LAVENDER_HIGHLIGHT).into())
        .active(rgb(0xA58BE8).into())
}

// Static gradients and inset reflections simulate frosted glass without backdrop capture.
pub fn glass_fill() -> Background {
    linear_gradient(
        145.,
        linear_color_stop(rgba(0xE0E4EB1A), 0.),
        linear_color_stop(rgba(0x1013194D), 1.),
    )
}
pub fn elevated_fill() -> Background {
    linear_gradient(
        145.,
        linear_color_stop(rgba(0x59606BB3), 0.),
        linear_color_stop(rgba(0x101319F0), 1.),
    )
}
pub fn recessed_fill() -> Background {
    rgba(0x0A0D125C).into()
}
pub fn selected_fill() -> Background {
    linear_gradient(
        145.,
        linear_color_stop(rgba(0xB9A5F538), 0.),
        linear_color_stop(rgba(0x8065C414), 1.),
    )
}
pub fn silver_fill() -> Background {
    linear_gradient(
        135.,
        linear_color_stop(rgb(SNOW), 0.),
        linear_color_stop(rgb(SILVER), 1.),
    )
}
pub fn glass_shadows() -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.), px(1.), rgba(0xFFFFFF1F).into()).inset(),
        BoxShadow::new(px(1.), px(0.), rgba(0xFFFFFF0D).into()).inset(),
        BoxShadow::new(px(0.), px(8.), rgba(0x00000038).into()).blur_radius(px(24.)),
    ]
}

pub fn init(cx: &mut App) {
    use std::borrow::Cow;
    cx.text_system()
        .add_fonts(vec![
            Cow::Borrowed(include_bytes!("../../assets/fonts/Inter.ttf").as_slice()),
            Cow::Borrowed(include_bytes!("../../assets/fonts/JetBrainsMono.ttf").as_slice()),
        ])
        .expect("bundled Lunar Glass fonts are valid");
    component::Theme::change(component::ThemeMode::Dark, None, cx);
    component::Theme::update(cx, |theme| {
        theme.font_family = UI_FONT.into();
        theme.mono_font_family = MONO_FONT.into();
        theme.font_size = px(13.);
        theme.radius = px(10.);
        theme.radius_lg = px(18.);
        let c = &mut theme.colors;
        c.background = rgb(DARK).into();
        c.foreground = rgb(INK).into();
        c.primary = rgb(LAVENDER).into();
        c.primary_hover = rgb(LAVENDER_HIGHLIGHT).into();
        c.primary_active = rgb(LAVENDER_DEEP).into();
        c.primary_foreground = rgb(DEEP).into();
        c.secondary = rgb(DEEP).into();
        c.secondary_hover = rgb(SURFACE).into();
        c.secondary_active = rgb(SURFACE).into();
        c.secondary_foreground = rgb(SNOW).into();
        c.button = rgb(CHARCOAL).into();
        c.button_hover = rgb(SURFACE).into();
        c.button_active = rgb(SURFACE).into();
        c.button_foreground = rgb(SNOW).into();
        c.button_primary = rgb(LAVENDER).into();
        c.button_primary_hover = rgb(LAVENDER_HIGHLIGHT).into();
        c.button_primary_active = rgb(LAVENDER_DEEP).into();
        c.button_primary_foreground = rgb(DEEP).into();
        c.input = rgba(0x0E111661).into();
        c.border = rgba(BORDER).into();
        c.ring = rgb(LAVENDER).into();
        c.caret = rgb(SNOW).into();
        c.muted = rgb(SURFACE).into();
        c.muted_foreground = rgb(SILVER).into();
        c.accent = rgb(SURFACE).into();
        c.accent_foreground = rgb(SNOW).into();
        c.popover = rgb(DARK_GLASS).into();
        c.popover_foreground = rgb(SNOW).into();
        c.slider_bar = rgb(LAVENDER).into();
        c.switch = rgb(0x454D5C).into();
        c.switch_thumb = rgb(SNOW).into();
        c.success = rgb(GOOD).into();
        c.warning = rgb(CAUTION).into();
        c.danger = rgb(DANGER).into();
        c.slider_thumb = rgb(SNOW).into();
        c.selection = rgba(0xB9A5F538).into();
        c.link = rgb(FROST).into();
        c.link_hover = rgb(SNOW).into();
        c.link_active = rgb(SILVER).into();
        c.list_active = rgb(SURFACE).into();
        c.list_active_border = rgba(BORDER_HIGHLIGHT).into();
        c.list_hover = rgb(CHARCOAL).into();
        c.list_head = rgb(DARK).into();
        c.list_highlight_foreground = rgb(SNOW).into();
        c.progress_bar = rgb(FROST).into();
        c.scrollbar = rgba(0x14171D40).into();
        c.scrollbar_thumb = rgb(SLATE).into();
        c.scrollbar_thumb_hover = rgb(SILVER).into();
        c.tab = rgb(DARK).into();
        c.tab_active = rgb(SURFACE).into();
        c.tab_active_foreground = rgb(SNOW).into();
        c.tab_bar = rgb(DEEP).into();
        c.tab_bar_segmented = rgb(DEEP).into();
        c.tab_foreground = rgb(FROST).into();
    });
}

pub fn asset(path: &str) -> Option<Vec<u8>> {
    match path {
        "ui/shield-check.svg" => Some(include_bytes!("../../assets/ui/shield-check.svg").to_vec()),
        "ui/refresh.svg" => Some(include_bytes!("../../assets/ui/refresh.svg").to_vec()),
        "ui/battery/full.png" => Some(rasterize(include_bytes!(
            "../../assets/ui/battery/battery-full.svg"
        ))),
        "ui/battery/normal.png" => Some(rasterize(include_bytes!(
            "../../assets/ui/battery/battery-normal.svg"
        ))),
        "ui/battery/low.png" => Some(rasterize(include_bytes!(
            "../../assets/ui/battery/battery-low.svg"
        ))),
        "ui/battery/critical.png" => Some(rasterize(include_bytes!(
            "../../assets/ui/battery/battery-critical.svg"
        ))),
        "ui/mouse-button-0.png" => Some(rasterize(include_bytes!(
            "../../assets/ui/mouse-button-0.svg"
        ))),
        "ui/mouse-button-1.png" => Some(rasterize(include_bytes!(
            "../../assets/ui/mouse-button-1.svg"
        ))),
        "ui/mouse-button-2.png" => Some(rasterize(include_bytes!(
            "../../assets/ui/mouse-button-2.svg"
        ))),
        "ui/mouse-button-6.png" => Some(rasterize(include_bytes!(
            "../../assets/ui/mouse-button-6.svg"
        ))),
        "ui/mouse-button-7.png" => Some(rasterize(include_bytes!(
            "../../assets/ui/mouse-button-7.svg"
        ))),

        "ui/lunar-backdrop.png" => Some(rasterize(include_bytes!(
            "../../assets/ui/lunar-backdrop.svg"
        ))),
        "ui/curved-reflections.png" => Some(rasterize(include_bytes!(
            "../../assets/ui/curved-reflections.svg"
        ))),
        "ui/orbital-halo.png" => Some(rasterize(include_bytes!(
            "../../assets/ui/orbital-halo.svg"
        ))),
        "ui/mouse-outline-white.png" => Some(rasterize(include_bytes!(
            "../../assets/ui/mouse-outline-white.svg"
        ))),
        "ui/mouse-thumbnail.png" => Some(rasterize(include_bytes!(
            "../../assets/ui/mouse-thumbnail.svg"
        ))),
        "ui/mouse-outline.png" => Some(rasterize(include_bytes!(
            "../../assets/ui/attackshark-x11-top-accurate.svg"
        ))),
        "ui/dpi-dial.png" => Some(rasterize(include_bytes!("../../assets/ui/dpi-dial.svg"))),
        "ui/mouse-halo.png" => Some(rasterize(include_bytes!("../../assets/ui/mouse-halo.svg"))),
        "ui/tray-panel.png" => Some(rasterize(include_bytes!("../../assets/ui/tray-panel.svg"))),
        "ui/arrow-up-right.svg" => {
            Some(include_bytes!("../../assets/ui/arrow-up-right.svg").to_vec())
        }
        "ui/power.svg" => Some(include_bytes!("../../assets/ui/power.svg").to_vec()),
        "ui/external.svg" => Some(include_bytes!("../../assets/ui/external.svg").to_vec()),
        "ui/home.svg" => Some(include_bytes!("../../assets/ui/home.svg").to_vec()),
        "ui/mouse.svg" => Some(include_bytes!("../../assets/ui/mouse.svg").to_vec()),
        "ui/target.svg" => Some(include_bytes!("../../assets/ui/target.svg").to_vec()),
        "ui/sun.svg" => Some(include_bytes!("../../assets/ui/sun.svg").to_vec()),
        "ui/macro.svg" => Some(include_bytes!("../../assets/ui/macro.svg").to_vec()),
        "ui/user.svg" => Some(include_bytes!("../../assets/ui/user.svg").to_vec()),
        "ui/settings.svg" => Some(include_bytes!("../../assets/ui/settings.svg").to_vec()),
        "ui/search.svg" => Some(include_bytes!("../../assets/ui/search.svg").to_vec()),
        "ui/plus.svg" => Some(include_bytes!("../../assets/ui/plus.svg").to_vec()),
        "ui/ellipsis.svg" => Some(include_bytes!("../../assets/ui/ellipsis.svg").to_vec()),
        "ui/pencil.svg" => Some(include_bytes!("../../assets/ui/pencil.svg").to_vec()),
        "ui/copy.svg" => Some(include_bytes!("../../assets/ui/copy.svg").to_vec()),
        "ui/trash2.svg" => Some(include_bytes!("../../assets/ui/trash2.svg").to_vec()),
        "ui/zap.svg" => Some(include_bytes!("../../assets/ui/zap.svg").to_vec()),
        "ui/list-ordered.svg" => Some(include_bytes!("../../assets/ui/list-ordered.svg").to_vec()),
        "ui/clock3.svg" => Some(include_bytes!("../../assets/ui/clock3.svg").to_vec()),
        "ui/circle.svg" => Some(include_bytes!("../../assets/ui/circle.svg").to_vec()),
        "ui/square.svg" => Some(include_bytes!("../../assets/ui/square.svg").to_vec()),
        "ui/list-plus.svg" => Some(include_bytes!("../../assets/ui/list-plus.svg").to_vec()),
        "ui/undo2.svg" => Some(include_bytes!("../../assets/ui/undo2.svg").to_vec()),
        "ui/redo2.svg" => Some(include_bytes!("../../assets/ui/redo2.svg").to_vec()),
        "ui/arrow-down-to-line.svg" => {
            Some(include_bytes!("../../assets/ui/arrow-down-to-line.svg").to_vec())
        }
        "ui/arrow-up-from-line.svg" => {
            Some(include_bytes!("../../assets/ui/arrow-up-from-line.svg").to_vec())
        }
        "ui/arrow-up.svg" => Some(include_bytes!("../../assets/ui/arrow-up.svg").to_vec()),
        "ui/arrow-down.svg" => Some(include_bytes!("../../assets/ui/arrow-down.svg").to_vec()),
        "ui/repeat.svg" => Some(include_bytes!("../../assets/ui/repeat.svg").to_vec()),
        "ui/hash.svg" => Some(include_bytes!("../../assets/ui/hash.svg").to_vec()),
        "ui/pointer.svg" => Some(include_bytes!("../../assets/ui/pointer.svg").to_vec()),
        "ui/sliders-horizontal.svg" => {
            Some(include_bytes!("../../assets/ui/sliders-horizontal.svg").to_vec())
        }
        "ui/download.svg" => Some(include_bytes!("../../assets/ui/download.svg").to_vec()),
        "ui/palette.svg" => Some(include_bytes!("../../assets/ui/palette.svg").to_vec()),
        "ui/code2.svg" => Some(include_bytes!("../../assets/ui/code2.svg").to_vec()),
        "ui/mouse-pointer2.svg" => {
            Some(include_bytes!("../../assets/ui/mouse-pointer2.svg").to_vec())
        }
        "ui/link2.svg" => Some(include_bytes!("../../assets/ui/link2.svg").to_vec()),
        "ui/loader-circle.svg" => {
            Some(include_bytes!("../../assets/ui/loader-circle.svg").to_vec())
        }
        "ui/check.svg" => Some(include_bytes!("../../assets/ui/check.svg").to_vec()),
        "ui/circle-alert.svg" => Some(include_bytes!("../../assets/ui/circle-alert.svg").to_vec()),
        "ui/info.svg" => Some(include_bytes!("../../assets/ui/info.svg").to_vec()),
        "ui/layers.svg" => Some(include_bytes!("../../assets/ui/layers.svg").to_vec()),
        "ui/keyboard.svg" => Some(include_bytes!("../../assets/ui/keyboard.svg").to_vec()),
        "ui/play.svg" => Some(include_bytes!("../../assets/ui/play.svg").to_vec()),
        "ui/circle-slash.svg" => Some(include_bytes!("../../assets/ui/circle-slash.svg").to_vec()),
        "ui/chevron-down.svg" => Some(include_bytes!("../../assets/ui/chevron-down.svg").to_vec()),
        "ui/chip.svg" => Some(include_bytes!("../../assets/ui/chip.svg").to_vec()),
        "ui/battery.svg" => Some(include_bytes!("../../assets/ui/battery.svg").to_vec()),
        "ui/wave.svg" => Some(include_bytes!("../../assets/ui/wave.svg").to_vec()),
        "ui/usb.svg" => Some(include_bytes!("../../assets/ui/usb.svg").to_vec()),
        "ui/radio.svg" => Some(include_bytes!("../../assets/ui/radio.svg").to_vec()),
        "ui/close.svg" => Some(include_bytes!("../../assets/ui/close.svg").to_vec()),
        "ui/minimize.svg" => Some(include_bytes!("../../assets/ui/minimize.svg").to_vec()),
        "ui/maximize.svg" => Some(include_bytes!("../../assets/ui/maximize.svg").to_vec()),
        "ui/backdrop.png" => Some(rasterize(include_bytes!("../../assets/ui/backdrop.svg"))),
        "ui/metal-texture.png" => Some(rasterize(include_bytes!(
            "../../assets/ui/metal-texture.svg"
        ))),
        p if p.starts_with("ui/mouse-button-") && p.ends_with(".png") => Some(rasterize(
            include_bytes!("../../assets/ui/attackshark-x11-top-accurate.svg"),
        )),
        _ => None,
    }
}
fn rasterize(svg: &[u8]) -> Vec<u8> {
    let mut options = resvg::usvg::Options::default();
    options
        .fontdb_mut()
        .load_font_data(include_bytes!("../../assets/fonts/JetBrainsMono.ttf").to_vec());
    let tree = resvg::usvg::Tree::from_data(svg, &options).expect("embedded UI SVG is valid");
    let size = tree.size().to_int_size();
    let mut pixels =
        resvg::tiny_skia::Pixmap::new(size.width(), size.height()).expect("UI raster allocation");
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::identity(),
        &mut pixels.as_mut(),
    );
    pixels.encode_png().expect("UI PNG encoding")
}
