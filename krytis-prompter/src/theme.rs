//! The dialog's look, taken from noctalia.
//!
//! Colours come from noctalia's `gtk4` template, which writes libadwaita-style
//! `@define-color`s to `~/.config/gtk-4.0/noctalia.css` and imports it from
//! `gtk.css`. GTK loads that file itself at user priority, above the fallback
//! palette defined here, so a palette change applies to the next dialog with no
//! code here. The font, corner radius, borders, shadow, contrast and scale come
//! from noctalia's `[shell]` and `[accessibility]` settings.
//! docs/skills/ui.md § Theming.

use std::path::{Path, PathBuf};

/// What we read from noctalia's settings. Numbers are clamped to noctalia's own
/// ranges, and the defaults are noctalia's.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub font_family: Option<String>,
    /// noctalia's `shell.corner_radius_scale`, clamped to its 0–2 range.
    pub corner_radius_scale: f64,
    pub card_borders: bool,
    pub input_borders: bool,
    pub button_borders: bool,
    pub popup_shadows: bool,
    /// `shell.shadow.alpha`.
    pub shadow_alpha: f64,
    /// `shell.panel.border_width`, in unscaled pixels; the card's border.
    pub border_width: f64,
    pub high_contrast: bool,
    pub ui_scale: f64,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            font_family: None,
            corner_radius_scale: 1.0,
            card_borders: true,
            input_borders: true,
            button_borders: true,
            popup_shadows: true,
            shadow_alpha: 0.55,
            border_width: 1.0,
            high_contrast: false,
            ui_scale: 1.0,
        }
    }
}

impl Look {
    /// Reads the user's noctalia settings: every `*.toml` in
    /// `$XDG_CONFIG_HOME/noctalia` in name order, then the settings panel's
    /// `$XDG_STATE_HOME/noctalia/settings.toml`, later files winning, as
    /// noctalia merges them. Missing or unreadable files are skipped.
    pub fn load() -> Self {
        let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
        let config = xdg_dir("XDG_CONFIG_HOME", &home, ".config").join("noctalia");
        let state = xdg_dir("XDG_STATE_HOME", &home, ".local/state").join("noctalia/settings.toml");
        let mut files: Vec<PathBuf> = std::fs::read_dir(&config)
            .map(|dir| {
                dir.filter_map(Result::ok)
                    .map(|e| e.path())
                    .filter(|p| p.extension().is_some_and(|x| x == "toml"))
                    .collect()
            })
            .unwrap_or_default();
        files.sort();
        files.push(state);
        Self::from_files(&files)
    }

    fn from_files(files: &[PathBuf]) -> Self {
        let mut look = Self::default();
        for file in files {
            if let Ok(text) = std::fs::read_to_string(file) {
                look.apply(&text);
            }
        }
        look
    }

    fn apply(&mut self, toml_text: &str) {
        let Ok(table) = toml_text.parse::<toml::Table>() else { return };
        let section = |path: &[&str]| path.iter().try_fold(&table, |t, key| t.get(*key)?.as_table());
        if let Some(shell) = section(&["shell"]) {
            if let Some(font) = shell.get("font_family").and_then(|v| v.as_str()) {
                self.font_family = Some(font.to_owned()).filter(|f| !f.trim().is_empty());
            }
            set_number(&mut self.corner_radius_scale, shell, "corner_radius_scale", 0.0, 2.0);
            set_bool(&mut self.card_borders, shell, "card_borders");
            set_bool(&mut self.input_borders, shell, "input_borders");
            set_bool(&mut self.button_borders, shell, "button_borders");
            set_bool(&mut self.popup_shadows, shell, "popup_shadows");
        }
        if let Some(shadow) = section(&["shell", "shadow"]) {
            set_number(&mut self.shadow_alpha, shadow, "alpha", 0.0, 1.0);
        }
        if let Some(panel) = section(&["shell", "panel"]) {
            set_number(&mut self.border_width, panel, "border_width", 0.0, 20.0);
        }
        if let Some(accessibility) = section(&["accessibility"]) {
            set_bool(&mut self.high_contrast, accessibility, "high_contrast");
            set_number(&mut self.ui_scale, accessibility, "ui_scale", 0.5, 2.5);
        }
    }

    /// A length in noctalia's unscaled pixels, scaled and rounded for a widget
    /// property.
    pub fn px(&self, length: i32) -> i32 {
        (f64::from(length) * self.ui_scale).round() as i32
    }

    /// The largest scale, up to `ui_scale`, at which a dialog that measures `size`
    /// at the scale `current` fits `screen`. All its lengths grow with the scale.
    pub fn fitted_scale(&self, current: f64, size: (i32, i32), screen: (i32, i32)) -> f64 {
        if size.0 <= 0 || size.1 <= 0 || screen.0 <= 0 || screen.1 <= 0 {
            return self.ui_scale;
        }
        let ratio = (f64::from(screen.0) / f64::from(size.0)).min(f64::from(screen.1) / f64::from(size.1));
        // Rounded down, so rounded widget lengths don't push it over the edge.
        let fits = (current * ratio * 100.0).floor() / 100.0;
        self.ui_scale.min(fits.max(0.1))
    }

    /// The application stylesheet. noctalia's radii are 6 px for controls and
    /// 12 px for cards, times the scale (`Style::radiusMd`/`radiusXl`).
    pub fn css(&self) -> String {
        let scale = self.ui_scale;
        let [s2, s4, s8, s14, s16, s20, s24, s32] =
            [2.0, 4.0, 8.0, 14.0, 16.0, 20.0, 24.0, 32.0].map(|length| length * scale);
        let card = 12.0 * self.corner_radius_scale * scale;
        let control = 6.0 * self.corner_radius_scale * scale;
        let font =
            self.font_family.as_deref().and_then(css_string).map(|f| format!("font-family: {f};")).unwrap_or_default();
        let palette = if self.high_contrast { HIGH_CONTRAST_PALETTE } else { FALLBACK_PALETTE };
        // Without a border the width stays, so the layout doesn't shift.
        let border = |on: bool, normal: &str| match (on, self.high_contrast) {
            (false, _) => {
                "border-color: transparent; background-clip: border-box; background-origin: border-box;".to_owned()
            }
            (true, true) => "border-color: @window_fg_color;".to_owned(),
            (true, false) => normal.to_owned(),
        };
        let card_border = border(self.card_borders, "border-color: alpha(@window_fg_color, 0.12);");
        // Empty: GTK's own theme draws the control borders.
        let entry_border = border(self.input_borders, "");
        let button_border = border(self.button_borders, "");
        let border_width = self.border_width * scale;
        // The layer surface ends at the card's margin and clips the shadow there, so
        // the margin must exceed the blur plus the offset.
        let shadow = if self.popup_shadows {
            format!("0 {}px {s24}px alpha(black, {})", 6.0 * scale, self.shadow_alpha)
        } else {
            "none".to_owned()
        };
        // GTK dims placeholders, which defeats high contrast.
        let placeholder = if self.high_contrast {
            ".krytis-prompter entry > text > placeholder { opacity: 1; color: @view_fg_color; }\n"
        } else {
            ""
        };
        format!(
            "{palette}
window.krytis-prompter {{ background: transparent; font-size: {scale}em; {font} }}
window.krytis-prompter.toplevel {{ background: @window_bg_color; }}
.krytis-prompter .card {{
  background: @window_bg_color; color: @window_fg_color;
  border-radius: {card}px; border: {border_width}px solid; {card_border}
  padding: {s20}px; margin: {s32}px;
  box-shadow: {shadow};
}}
.krytis-prompter.toplevel .card {{ margin: 0; box-shadow: none; border: none; }}
.krytis-prompter .heading {{ font-size: {s16}px; font-weight: bold; }}
.krytis-prompter .body {{ font-size: {s14}px; }}
.krytis-prompter .warning {{ color: @error_bg_color; font-size: {s14}px; }}
.krytis-prompter entry, .krytis-prompter button {{ border-radius: {control}px; }}
.krytis-prompter entry {{ background: @view_bg_color; color: @view_fg_color; min-height: {s32}px; padding: 0 {s8}px; {entry_border} }}
.krytis-prompter button {{ min-height: {s24}px; padding: {s4}px {s16}px; {button_border} }}
.krytis-prompter button.suggested-action {{ background: @accent_bg_color; color: @accent_fg_color; }}
.krytis-prompter check {{ min-width: {s14}px; min-height: {s14}px; -gtk-icon-size: {s14}px; }}
.krytis-prompter levelbar block {{ min-height: {s2}px; }}
.krytis-prompter levelbar block.filled {{ background: @accent_bg_color; border-radius: {control}px; }}
{placeholder}"
        )
    }
}

/// Used when noctalia's `gtk4` template is off or the file is missing.
/// libadwaita's dark defaults; noctalia's file, loaded by GTK at user priority,
/// overrides every name it defines.
const FALLBACK_PALETTE: &str = "@define-color window_bg_color #242424;
@define-color window_fg_color #ffffff;
@define-color view_bg_color #1e1e1e;
@define-color view_fg_color #ffffff;
@define-color accent_bg_color #3584e4;
@define-color accent_fg_color #ffffff;
@define-color error_bg_color #c01c28;";

/// The fallback for `accessibility.high_contrast`. noctalia raises the contrast
/// of the palette it writes itself, so this too is only for a missing file.
const HIGH_CONTRAST_PALETTE: &str = "@define-color window_bg_color #000000;
@define-color window_fg_color #ffffff;
@define-color view_bg_color #000000;
@define-color view_fg_color #ffffff;
@define-color accent_bg_color #99c1f1;
@define-color accent_fg_color #000000;
@define-color error_bg_color #ff9a9a;";

/// Sets `value` if `key` is a boolean; a missing or mistyped key keeps it.
fn set_bool(value: &mut bool, table: &toml::Table, key: &str) {
    if let Some(new) = table.get(key).and_then(|v| v.as_bool()) {
        *value = new;
    }
}

/// Sets `value` if `key` is a finite number, clamped to `min..=max`.
fn set_number(value: &mut f64, table: &toml::Table, key: &str, min: f64, max: f64) {
    let new = table.get(key).and_then(|v| v.as_float().or_else(|| v.as_integer().map(|i| i as f64)));
    if let Some(new) = new.filter(|n| n.is_finite()) {
        *value = new.clamp(min, max);
    }
}

fn xdg_dir(var: &str, home: &Path, fallback: &str) -> PathBuf {
    std::env::var_os(var).map(PathBuf::from).filter(|p| p.is_absolute()).unwrap_or_else(|| home.join(fallback))
}

/// A CSS string literal for a font family name, or `None` if the name holds
/// characters that could escape the declaration.
fn css_string(name: &str) -> Option<String> {
    name.chars().all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.')).then(|| format!("\"{name}\""))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(dir: &Path, name: &str, text: &str) -> PathBuf {
        let path = dir.join(name);
        std::fs::write(&path, text).unwrap();
        path
    }

    fn parsed(text: &str) -> Look {
        let mut look = Look::default();
        look.apply(text);
        look
    }

    /// The body of the stylesheet's last rule with exactly this selector.
    fn rule(css: &str, selector: &str) -> String {
        let start = css.rfind(&format!("\n{selector} {{")).unwrap_or_else(|| panic!("no rule for {selector}"));
        css[start..].split(['{', '}']).nth(1).unwrap().to_owned()
    }

    const CARD: &str = ".krytis-prompter .card";
    const ENTRY: &str = ".krytis-prompter entry";
    const BUTTON: &str = ".krytis-prompter button";

    #[test]
    fn later_files_win_and_scale_is_clamped() {
        let dir = std::env::temp_dir().join(format!("krytis-prompter-theme-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let config = write(
            &dir,
            "config.toml",
            "[shell]\nfont_family = \"Inter\"\ncorner_radius_scale = 0.5\ncard_borders = false\n",
        );
        let settings =
            write(&dir, "settings.toml", "[shell]\ncorner_radius_scale = 5\n[accessibility]\nui_scale = 1.25\n");
        let look = Look::from_files(&[config, settings, dir.join("missing.toml")]);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(
            look,
            Look {
                font_family: Some("Inter".into()),
                corner_radius_scale: 2.0,
                card_borders: false,
                ui_scale: 1.25,
                ..Look::default()
            }
        );
    }

    #[test]
    fn reads_borders_shadows_and_accessibility() {
        let look = parsed(
            "[shell]\ncard_borders = false\ninput_borders = false\nbutton_borders = false\npopup_shadows = false
[shell.shadow]\nalpha = 0.25\n[shell.panel]\nborder_width = 3
[accessibility]\nhigh_contrast = true\nui_scale = 1.5\n",
        );
        assert_eq!(
            look,
            Look {
                font_family: None,
                corner_radius_scale: 1.0,
                card_borders: false,
                input_borders: false,
                button_borders: false,
                popup_shadows: false,
                shadow_alpha: 0.25,
                border_width: 3.0,
                high_contrast: true,
                ui_scale: 1.5,
            }
        );
    }

    #[test]
    fn missing_and_mistyped_keys_keep_noctalias_defaults() {
        let defaults = Look {
            font_family: None,
            corner_radius_scale: 1.0,
            card_borders: true,
            input_borders: true,
            button_borders: true,
            popup_shadows: true,
            shadow_alpha: 0.55,
            border_width: 1.0,
            high_contrast: false,
            ui_scale: 1.0,
        };
        assert_eq!(parsed(""), defaults);
        assert_eq!(parsed("[shell.shadow]\n[shell.panel]\n[accessibility]\n"), defaults);
        assert_eq!(
            parsed("[shell]\ncard_borders = 0\nshadow = 1\n[accessibility]\nui_scale = nan\nhigh_contrast = \"yes\"\n"),
            defaults
        );
    }

    #[test]
    fn numbers_are_clamped_to_noctalias_ranges() {
        let high = parsed("[shell]\nshadow.alpha = 7\npanel.border_width = 90\n[accessibility]\nui_scale = 40\n");
        assert_eq!((high.shadow_alpha, high.border_width, high.ui_scale), (1.0, 20.0, 2.5));
        let low = parsed("[shell]\nshadow.alpha = -1\npanel.border_width = -1\n[accessibility]\nui_scale = 0\n");
        assert_eq!((low.shadow_alpha, low.border_width, low.ui_scale), (0.0, 0.0, 0.5));
    }

    #[test]
    fn each_border_switch_removes_only_its_own_border() {
        for (key, off) in [("card_borders", CARD), ("input_borders", ENTRY), ("button_borders", BUTTON)] {
            let css = parsed(&format!("[shell]\n{key} = false\n")).css();
            for selector in [CARD, ENTRY, BUTTON] {
                let borderless = rule(&css, selector).contains("border-color: transparent;");
                assert_eq!(borderless, selector == off, "{key}: {selector}");
            }
        }
    }

    #[test]
    fn card_shadow_follows_the_switch_and_strength() {
        let css = parsed("[shell.shadow]\nalpha = 0.25\n").css();
        assert!(rule(&css, CARD).contains("alpha(black, 0.25)"));
        let css = parsed("[shell]\npopup_shadows = false\n").css();
        assert!(rule(&css, CARD).contains("box-shadow: none;"));
    }

    #[test]
    fn ui_scale_scales_text_and_spacing() {
        let look = parsed("[accessibility]\nui_scale = 1.25\n");
        let css = look.css();
        assert!(rule(&css, ".krytis-prompter .heading").contains("font-size: 20px;"));
        assert!(rule(&css, ".krytis-prompter .body").contains("font-size: 17.5px;"));
        assert!(rule(&css, "window.krytis-prompter").contains("font-size: 1.25em;"));
        assert!(rule(&css, CARD).contains("padding: 25px;"));
        assert_eq!(look.px(420), 525);
    }

    #[test]
    fn scale_shrinks_only_as_far_as_the_screen_needs() {
        let look = Look { ui_scale: 2.5, ..Look::default() };
        assert_eq!(look.fitted_scale(2.5, (1150, 840), (1920, 1080)), 2.5);
        assert_eq!(look.fitted_scale(2.5, (1150, 840), (800, 1080)), 1.73);
        assert_eq!(look.fitted_scale(2.5, (1150, 840), (1920, 480)), 1.42);
        // Already shrunk: a larger screen restores the scale, up to the setting.
        assert_eq!(look.fitted_scale(1.0, (460, 336), (920, 1080)), 2.0);
        assert_eq!(look.fitted_scale(1.0, (460, 336), (3440, 1440)), 2.5);
        // Nothing measured or no screen known yet.
        assert_eq!(look.fitted_scale(2.5, (0, 0), (800, 600)), 2.5);
        assert_eq!(look.fitted_scale(2.5, (1150, 840), (0, 0)), 2.5);
    }

    #[test]
    fn high_contrast_strengthens_borders_but_keeps_them_off_when_disabled() {
        let css = parsed("[accessibility]\nhigh_contrast = true\n").css();
        for selector in [CARD, ENTRY, BUTTON] {
            assert!(rule(&css, selector).contains("border-color: @window_fg_color;"), "{selector}");
        }
        let css = parsed("[shell]\ncard_borders = false\n[accessibility]\nhigh_contrast = true\n").css();
        assert!(rule(&css, CARD).contains("border-color: transparent;"));
    }

    #[test]
    fn font_names_cannot_inject_css() {
        let look = Look { font_family: Some("x; } * { color: red".into()), ..Look::default() };
        assert!(!look.css().contains("color: red"));
        let look = Look { font_family: Some("Adwaita Sans".into()), ..Look::default() };
        assert!(look.css().contains("font-family: \"Adwaita Sans\";"));
    }
}
