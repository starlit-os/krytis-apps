//! The dialog's own styling, on top of the look it shares with Krytis's other
//! apps (the `krytis-theme` crate). docs/skills/ui.md § Theming.

use krytis_theme::Look;

/// The application stylesheet.
pub fn css(look: &Look) -> String {
    let scale = look.ui_scale;
    let [s14, s16, s20, s32] = [14.0, 16.0, 20.0, 32.0].map(|length| length * scale);
    let (palette, font, card, controls) =
        (look.palette(), look.font_css(), look.card_css(), look.controls_css(".krytis-prompter"));
    // The layer surface ends at the card's margin and clips the shadow there, so
    // the margin must exceed the blur plus the offset.
    let shadow = look.popup_shadow();
    format!(
        "{palette}
window.krytis-prompter {{ background: transparent; font-size: {scale}em; {font} }}
.krytis-prompter .card {{
  {card}
  padding: {s20}px; margin: {s32}px;
  box-shadow: {shadow};
}}
.krytis-prompter .heading {{ font-size: {s16}px; font-weight: bold; }}
.krytis-prompter .body {{ font-size: {s14}px; }}
.krytis-prompter .warning {{ color: @error_bg_color; font-size: {s14}px; }}
{controls}"
    )
}

/// The largest scale, up to `ui_scale`, at which a dialog that measures `size` at
/// the scale `current` fits `screen`. All its lengths grow with the scale.
pub fn fitted_scale(look: &Look, current: f64, size: (i32, i32), screen: (i32, i32)) -> f64 {
    if size.0 <= 0 || size.1 <= 0 || screen.0 <= 0 || screen.1 <= 0 {
        return look.ui_scale;
    }
    let ratio = (f64::from(screen.0) / f64::from(size.0)).min(f64::from(screen.1) / f64::from(size.1));
    // Rounded down, so rounded widget lengths don't push it over the edge.
    let fits = (current * ratio * 100.0).floor() / 100.0;
    look.ui_scale.min(fits.max(0.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The body of the stylesheet's last rule with exactly this selector.
    fn rule(css: &str, selector: &str) -> String {
        let start = css.rfind(&format!("\n{selector} {{")).unwrap_or_else(|| panic!("no rule for {selector}"));
        css[start..].split(['{', '}']).nth(1).unwrap().to_owned()
    }

    #[test]
    fn stylesheet_carries_the_shared_look() {
        let look = Look { ui_scale: 1.25, shadow_alpha: 0.25, card_borders: false, ..Look::default() };
        let css = css(&look);
        assert!(css.starts_with(look.palette()));
        assert!(rule(&css, "window.krytis-prompter").contains("font-size: 1.25em;"));
        assert!(rule(&css, ".krytis-prompter .heading").contains("font-size: 20px;"));
        assert!(rule(&css, ".krytis-prompter .body").contains("font-size: 17.5px;"));
        let card = rule(&css, ".krytis-prompter .card");
        for part in ["border-color: transparent;", "padding: 25px;", "alpha(black, 0.25)"] {
            assert!(card.contains(part), "{part}: {card}");
        }
        assert!(rule(&css, ".krytis-prompter entry").contains("min-height: 40px;"));
    }

    #[test]
    fn scale_shrinks_only_as_far_as_the_screen_needs() {
        let look = Look { ui_scale: 2.5, ..Look::default() };
        assert_eq!(fitted_scale(&look, 2.5, (1150, 840), (1920, 1080)), 2.5);
        assert_eq!(fitted_scale(&look, 2.5, (1150, 840), (800, 1080)), 1.73);
        assert_eq!(fitted_scale(&look, 2.5, (1150, 840), (1920, 480)), 1.42);
        // Already shrunk: a larger screen restores the scale, up to the setting.
        assert_eq!(fitted_scale(&look, 1.0, (460, 336), (920, 1080)), 2.0);
        assert_eq!(fitted_scale(&look, 1.0, (460, 336), (3440, 1440)), 2.5);
        // Nothing measured or no screen known yet.
        assert_eq!(fitted_scale(&look, 2.5, (0, 0), (800, 600)), 2.5);
        assert_eq!(fitted_scale(&look, 2.5, (1150, 840), (0, 0)), 2.5);
    }
}
