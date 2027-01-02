//! Rosé Pine Moon, as on the krytis desktop.

use rune::{Color, Shadow, TextStyle};
use rune_kit::{Kit, PaletteFocus, PaletteSeed};

pub fn base() -> Color {
    Color::srgb(0x23_2136)
}

pub fn surface() -> Color {
    Color::srgb(0x2a_273f)
}

pub fn overlay() -> Color {
    Color::srgb(0x39_3552)
}

pub fn line() -> Color {
    Color::srgb(0x44_415a)
}

pub fn text() -> Color {
    Color::srgb(0xe0_def4)
}

pub fn muted() -> Color {
    Color::srgb(0x90_8caa)
}

pub fn rose() -> Color {
    Color::srgb(0xea_9a97)
}

pub fn iris() -> Color {
    Color::srgb(0xc4_a7e7)
}

pub fn foam() -> Color {
    Color::srgb(0x9c_cfd8)
}

pub fn pine() -> Color {
    Color::srgb(0x3e_8fb0)
}

pub fn love() -> Color {
    Color::srgb(0xeb_6f92)
}

pub const FONTS: (&str, &str) = (
    "Adwaita Sans, Cantarell, Noto Sans, sans-serif",
    "Adwaita Mono, Noto Sans Mono, monospace",
);

pub const TITLE: TextStyle = TextStyle::new(27.0, 700.0).lh(34.0);
pub const HEAD: TextStyle = TextStyle::new(15.0, 650.0).lh(22.0);
pub const BODY: TextStyle = TextStyle::new(15.0, 400.0).lh(22.0);
pub const NOTE: TextStyle = TextStyle::new(13.0, 400.0).lh(18.0);

pub fn kit() -> Kit {
    let seed = PaletteSeed {
        bg: base(),
        fg: text(),
        accent: rose(),
    };
    let mut kit = Kit::from_palette_focus(seed, PaletteFocus::Custom(foam())).with_text_scale(1.15);
    // The derived outline of text fields is too faint to find them by.
    kit.elevation = kit.elevation.with_input(vec![Shadow {
        spread: 1.0,
        color: muted().alpha(0.6),
        inset: true,
        ..Shadow::default()
    }]);
    kit
}
