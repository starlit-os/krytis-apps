//! Pieces that more than one page uses.

use rune::{Color, El, ScrollSpec, Tx, col, el, icon, row, text};
use rune_kit::{Button, ButtonSkin, ButtonVariant, ControlSize, Kit, ScrollBar};

use super::{App, theme as t};
use crate::backend::{Disk, Part};

pub fn title(words: &str) -> El {
    text(words)
        .key("title")
        .role("heading")
        .level(1)
        .font(t::TITLE)
        .color(t::text())
        .wrap()
        .w_full()
}

pub fn head(words: &str) -> El {
    text(words)
        .role("heading")
        .level(2)
        .font(t::HEAD)
        .color(t::text())
}

pub fn body(words: impl Into<String>) -> El {
    text(words.into())
        .font(t::BODY)
        .color(t::text())
        .wrap()
        .w_full()
}

pub fn note(words: impl Into<String>) -> El {
    text(words.into())
        .font(t::NOTE)
        .color(t::muted())
        .wrap()
        .w_full()
}

#[derive(Clone, Copy, PartialEq)]
pub enum Look {
    /// What most people press next.
    Main,
    Erase,
    Plain,
    Line,
    Quiet,
}

fn plain_button(k: &Kit, label: &str, look: Look) -> Button {
    let filled = |color: Color| {
        ButtonSkin::for_variant(k, ButtonVariant::Contrast)
            .fill(color)
            .ink(t::base())
    };
    let skin = match look {
        Look::Main => filled(t::rose()),
        Look::Erase => filled(t::love()),
        Look::Plain => ButtonSkin::for_variant(k, ButtonVariant::Neutral).fill(t::overlay()),
        Look::Line => ButtonSkin::for_variant(k, ButtonVariant::Outline),
        Look::Quiet => ButtonSkin::for_variant(k, ButtonVariant::Ghost),
    };
    Button::new(label)
        .control_size(ControlSize::ExtraLarge)
        .skin(skin)
}

pub fn button(
    k: &Kit,
    key: &str,
    label: &str,
    look: Look,
    on_press: impl Fn(&mut App, &mut Tx) + 'static,
) -> El {
    let button = plain_button(k, label, look)
        .on_press(on_press)
        .build(k)
        .key(key);
    // Without this, Enter goes to the page's default button, whatever has the focus.
    if look == Look::Erase {
        button
    } else {
        button.press_on_return()
    }
}

/// A button that is drawn but can't be pressed yet.
pub fn button_off(k: &Kit, key: &str, label: &str, look: Look) -> El {
    plain_button(k, label, look)
        .disabled(true)
        .build(k)
        .key(key)
}

/// One of several answers. Goes into [`choices`].
pub struct Choice {
    pub key: String,
    pub title: String,
    pub note: String,
    pub selected: bool,
    pub enabled: bool,
    /// Drawn at the right edge.
    pub end: Option<El>,
}

impl Choice {
    pub fn new(key: impl Into<String>, title: impl Into<String>, selected: bool) -> Choice {
        Choice {
            key: key.into(),
            title: title.into(),
            note: String::new(),
            selected,
            enabled: true,
            end: None,
        }
    }

    pub fn note(mut self, note: impl Into<String>) -> Choice {
        self.note = note.into();
        self
    }

    pub fn build(self, k: &Kit, on_press: impl Fn(&mut App, &mut Tx) + 'static) -> El {
        let dot = el().size(8.0, 8.0).radius(4.0).fill(if self.selected {
            t::base()
        } else {
            t::base().alpha(0.0)
        });
        let ring = el()
            .size(18.0, 18.0)
            .radius(9.0)
            .center()
            .border(1.5, if self.selected { t::rose() } else { t::muted() })
            .fill(if self.selected {
                t::rose()
            } else {
                t::rose().alpha(0.0)
            })
            .child(dot);
        let mut words = col().grow(1.0).shrink().min_w(0.0).child(
            text(self.title.clone())
                .font(t::BODY)
                .color(t::text())
                .truncate()
                .w_full(),
        );
        if !self.note.is_empty() {
            words = words.child(note(self.note.clone()));
        }
        let mut item = row()
            .key(self.key)
            .role("radio")
            .checked(self.selected)
            .label(self.title)
            .description(self.note)
            .focus_selected(self.selected)
            .w_full()
            .px(12.0)
            .py(8.0)
            .gap(12.0)
            .center_y()
            .radius(8.0)
            .child(ring.a11y_hidden())
            .child(words.a11y_hidden());
        if let Some(end) = self.end {
            item = item.child(end.a11y_hidden());
        }
        if self.selected {
            item = item.fill(t::overlay());
        }
        if self.enabled {
            item = item
                .focusable(true)
                .focus_ring(2.0, -2.0, k.c.border_focus)
                .on_press(on_press);
            if !self.selected {
                item = item.hover(t::surface());
            }
        } else {
            item = item.disabled(true).opacity(0.55);
        }
        item
    }
}

/// A box to tick, with words that wrap.
pub fn tick(
    k: &Kit,
    key: &str,
    label: &str,
    words: Option<&str>,
    on: bool,
    on_press: impl Fn(&mut App, &mut Tx) + 'static,
) -> El {
    let mut mark = el()
        .size(20.0, 20.0)
        .radius(5.0)
        .center()
        .border(1.5, if on { t::rose() } else { t::muted() })
        .fill(if on { t::rose() } else { t::rose().alpha(0.0) });
    if on {
        mark = mark.child(icon(k.glyph.check_small, 18.0).color(t::base()));
    }
    let mut lines = col().grow(1.0).shrink().min_w(0.0).child(body(label));
    if let Some(words) = words {
        lines = lines.child(note(words));
    }
    row()
        .key(key)
        .role("checkbox")
        .checked(on)
        .label(label)
        .description(words.unwrap_or_default())
        .w_full()
        .px(12.0)
        .py(8.0)
        .gap(12.0)
        .radius(8.0)
        .focusable(true)
        .focus_ring(2.0, -2.0, k.c.border_focus)
        .hover(t::overlay())
        .on_press(on_press)
        .child(mark.a11y_hidden())
        .child(lines.a11y_hidden())
}

/// A group of [`Choice`]s: one Tab stop, and the arrow keys move between them.
pub fn choices(key: &str, label: &str, items: Vec<El>) -> El {
    col()
        .key(key)
        .role("radiogroup")
        .label(label)
        .w_full()
        .gap(2.0)
        .focus_group()
        .focus_follows()
        .children(items)
}

/// Lets `content` scroll when it is taller than the room that is left.
pub fn scrolling(k: &Kit, key: &str, content: El) -> El {
    col()
        .key(key)
        .w_full()
        .shrink()
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .child(content)
        .scroll_bar(k)
}

pub fn lock(k: &Kit) -> El {
    icon(k.glyph.lock, 16.0).color(t::muted())
}

/// 500 GB, 1 TB: the way sizes are written on the box.
pub fn size(bytes: u64) -> String {
    let gb = bytes as f64 / 1e9;
    if gb >= 1000.0 {
        let tb = (gb / 100.0).round() / 10.0;
        format!("{tb} TB")
    } else {
        format!("{} GB", gb.round())
    }
}

/// The names of what a disk holds.
pub fn contents(disk: &Disk) -> String {
    let names: Vec<_> = disk.contents.iter().map(|p| p.name.as_str()).collect();
    match names.as_slice() {
        [] => String::new(),
        [one] => (*one).into(),
        [most @ .., last] => format!("{} and {last}", most.join(", ")),
    }
}

/// What the installation makes of a disk of this size.
pub fn new_layout(bytes: u64) -> Vec<Part> {
    let part = |name: &str, gb: u64| Part {
        name: name.into(),
        bytes: gb * 1_000_000_000,
    };
    let mut parts = vec![part("Start files", 1), part("System, two copies", 13)];
    let used: u64 = parts.iter().map(|p| p.bytes).sum();
    parts.push(Part {
        name: "Your files, encrypted".into(),
        bytes: bytes.saturating_sub(used),
    });
    parts
}

#[derive(Clone, Copy, PartialEq)]
pub enum Ink {
    /// What is on the disk now.
    Old,
    New,
}

const MAP_HEIGHT: f32 = 30.0;

/// Widths for `parts` on a bar of `width`. Small parts get a sliver, so they can be seen.
fn widths(parts: &[Part], width: f32) -> Vec<f32> {
    const SLIVER: f32 = 7.0;
    let total: u64 = parts.iter().map(|p| p.bytes).sum::<u64>().max(1);
    let mut widths: Vec<f32> = parts
        .iter()
        .map(|p| (width * (p.bytes as f64 / total as f64) as f32).max(SLIVER))
        .collect();
    let extra = widths.iter().sum::<f32>() - width;
    if let Some(widest) = widths.iter_mut().max_by(|a, b| a.total_cmp(b)) {
        *widest = (*widest - extra).max(SLIVER);
    }
    widths
}

fn colors(ink: Ink) -> [Color; 3] {
    match ink {
        Ink::Old => [t::muted(), t::muted().alpha(0.65), t::muted().alpha(0.4)],
        Ink::New => [t::rose(), t::iris(), t::pine()],
    }
}

fn strip(parts: &[Part], ink: Ink, width: f32) -> El {
    let mut bar = row().size(width, MAP_HEIGHT).gap(2.0);
    if parts.is_empty() {
        return bar.child(
            el().size(width, MAP_HEIGHT)
                .radius(4.0)
                .border(1.0, t::line()),
        );
    }
    let room = width - 2.0 * (parts.len() - 1) as f32;
    for (i, w) in widths(parts, room).into_iter().enumerate() {
        bar = bar.child(
            el().size(w, MAP_HEIGHT)
                .radius(4.0)
                .fill(colors(ink)[i % 3]),
        );
    }
    bar
}

/// A disk drawn as a bar, with the names of its parts below.
pub fn disk_map(parts: &[Part], ink: Ink, width: f32) -> El {
    let mut names = row().gap(18.0).flex_wrap();
    for (i, part) in parts.iter().enumerate() {
        names = names.child(
            row()
                .gap(6.0)
                .center_y()
                .child(
                    el().size(9.0, 9.0)
                        .radius(2.0)
                        .fill(colors(ink)[i % 3])
                        .a11y_hidden(),
                )
                .child(
                    text(format!("{}, {}", part.name, size(part.bytes)))
                        .font(t::NOTE)
                        .color(t::muted()),
                ),
        );
    }
    if parts.is_empty() {
        names = names.child(text("Empty").font(t::NOTE).color(t::muted()));
    }
    col()
        .gap(8.0)
        .child(strip(parts, ink, width).a11y_hidden())
        .child(names)
}

/// The new layout drawn over the old contents, as far as the installation has come.
pub fn disk_progress(disk: &Disk, percent: u8, width: f32) -> El {
    let done = width * f32::from(percent) / 100.0;
    el().key("progress")
        .role("progressbar")
        .label("Installation")
        .range_value(f64::from(percent), 0.0, 100.0)
        .size(width, MAP_HEIGHT)
        .child(
            el().absolute(0.0, 0.0)
                .child(strip(&disk.contents, Ink::Old, width)),
        )
        .child(
            el().key("written")
                .absolute(0.0, 0.0)
                .size(done, MAP_HEIGHT)
                .clip_rounded(0.0)
                .fill(t::base())
                .child(strip(&new_layout(disk.bytes), Ink::New, width)),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_read_as_on_the_box() {
        assert_eq!(size(16_000_000_000), "16 GB");
        assert_eq!(size(500_107_862_016), "500 GB");
        assert_eq!(size(1_000_204_886_016), "1 TB");
        assert_eq!(size(1_920_383_410_176), "1.9 TB");
    }

    #[test]
    fn a_map_fills_its_width_and_shows_every_part() {
        let widths = widths(&new_layout(1_000_000_000_000), 500.0);
        assert!((widths.iter().sum::<f32>() - 500.0).abs() < 0.01);
        assert!(widths.iter().all(|w| *w >= 7.0));
    }
}
