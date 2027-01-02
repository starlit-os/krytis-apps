//! The window without a screen, used with the keyboard only.

use rune::{Env, Key, KeyEvent, Mods, Runtime};

use super::*;
use crate::backend::Power;
use crate::demo::REFUSED_PASSWORD;

struct Window(Runtime<App>);

impl Window {
    fn open(setup: Setup) -> Window {
        let mut window = Window(
            super::Window::new(spec())
                .init(move || App::new(setup))
                .headless_runtime(MIN_SIZE, Env::default()),
        );
        window.wait(0.1);
        window
    }

    fn scenario(scenario: Scenario) -> Window {
        Self::open(Setup {
            scenario,
            cable: true,
            ..Setup::default()
        })
    }

    fn wait(&mut self, seconds: f64) {
        for _ in 0..(seconds / 0.1).ceil() as usize {
            self.0.frame(0.1);
        }
    }

    fn press(&mut self, key: Key, mods: Mods) {
        self.0.key(KeyEvent { key, mods });
        self.0.frame(0.05);
        self.0.frame(0.05);
    }

    fn enter(&mut self) {
        self.press(Key::Enter, Mods::NONE);
    }

    fn space(&mut self) {
        self.press(Key::Text(" ".into()), Mods::NONE);
    }

    fn write(&mut self, words: &str) {
        for c in words.chars() {
            self.press(Key::Text(c.into()), Mods::NONE);
        }
    }

    /// Tabs until the element with this key has the focus.
    fn tab_to(&mut self, key: &str) {
        let mut seen = Vec::new();
        for _ in 0..40 {
            self.press(Key::Tab, Mods::NONE);
            let focus = self.focus();
            if focus == key {
                return;
            }
            seen.push(focus);
        }
        panic!("Tab never reached {key}, only {seen:?}");
    }

    fn focus(&self) -> String {
        self.0.presented_focus_key().unwrap_or_default().to_owned()
    }

    fn shows(&self, key: &str) -> bool {
        self.0.find(key).is_some()
    }

    fn page(&self) -> Page {
        self.0.state.flow.page
    }

    /// From the first page to the review, with the first disk in the list.
    fn walk_to_review(&mut self) {
        // The dry-run clock has to find the cable first.
        self.wait(7.0);
        self.press(Key::Down, Mods::NONE);
        self.enter();
        assert_eq!(self.page(), Page::Keyboard);
        self.enter();
        assert_eq!(self.page(), Page::Name);
        self.enter();
        assert_eq!(self.page(), Page::Disk);
        self.enter();
        assert_eq!(self.page(), Page::Disk, "no disk is chosen in advance");
        self.space();
        self.enter();
        assert_eq!(self.page(), Page::Review);
    }

    fn install(&mut self) {
        self.tab_to("consent");
        self.space();
        self.tab_to("install");
        self.space();
        assert_eq!(self.page(), Page::Installing);
    }
}

#[test]
fn the_keyboard_is_enough_to_install() {
    let mut window = Window::scenario(Scenario::Laptop);
    window.walk_to_review();
    window.install();
    window.wait(3.0);
    assert!(window.shows("progress"));
    window.wait(12.0);
    assert_eq!(window.page(), Page::Done);
}

#[test]
fn the_suggested_layout_and_time_zone_are_in_view() {
    let mut window = Window::scenario(Scenario::Laptop);
    window.press(Key::Down, Mods::NONE);
    window.enter();
    window.wait(0.5);
    for key in ["layout-se", "zone-Europe/Stockholm"] {
        let ([_, y, _, h], _) = window.0.presented(key).unwrap();
        assert!(y > 150.0 && y + h < 530.0, "{key} is at {y}");
    }
}

#[test]
fn return_alone_never_erases_a_disk() {
    let mut window = Window::scenario(Scenario::Laptop);
    window.walk_to_review();
    assert_ne!(window.focus(), "install");
    window.enter();
    assert_eq!(window.page(), Page::Review);
    window.tab_to("consent");
    window.space();
    assert!(window.0.state.flow.consents());
    window.enter();
    assert_eq!(window.page(), Page::Review);
}

#[test]
fn return_presses_the_button_that_has_the_focus() {
    let mut window = Window::open(Setup::default());
    window
        .0
        .update(|s, tx| s.go(tx, |f| f.page = Page::Network));
    window.wait(9.0);
    window
        .0
        .update(|s, _| s.flow.pick_network("Björkhaga gäst"));
    window.wait(0.1);
    window.tab_to("connect");
    window.enter();
    window.wait(3.0);
    assert_eq!(window.page(), Page::Network);
    assert!(matches!(window.0.state.flow.link, Link::Wifi { .. }));
}

#[test]
fn the_password_shows_nowhere_and_is_gone_when_connected() {
    let mut window = Window::open(Setup::default());
    window.wait(9.0);
    window.0.update(|s, _| s.flow.page = Page::Network);
    window.wait(0.1);
    window.tab_to("network-Björkhaga");
    window.space();
    window.tab_to("password");
    window.write(REFUSED_PASSWORD);
    assert_eq!(window.0.state.password.len(), REFUSED_PASSWORD.len());
    let hidden = |window: &Window| {
        let tree = window.0.accessibility_json().to_string();
        assert!(tree.contains("Password for"));
        assert!(!tree.contains("wrong"), "{tree}");
    };
    hidden(&window);
    window.enter();
    window.wait(3.0);
    assert!(window.0.state.flow.wrong_password);
    hidden(&window);

    window.tab_to("password");
    window.write("1");
    window.enter();
    window.wait(3.0);
    assert!(matches!(
        window.0.state.flow.link,
        Link::Wifi { internet: true, .. }
    ));
    assert!(window.0.state.password.is_empty());
}

#[test]
fn power_buttons_only_say_what_they_would_do() {
    let mut window = Window::scenario(Scenario::NoTpm);
    window.tab_to("turn-off");
    window.space();
    window.wait(0.2);
    assert_eq!(window.0.state.flow.would_power, Some((Power::Off, None)));
    assert!(window.shows("would-power"));

    let mut window = Window::scenario(Scenario::Warnings);
    window.walk_to_review();
    window.install();
    window.wait(14.0);
    assert_eq!(window.0.state.flow.warnings.len(), 2);
    window.enter();
    window.wait(0.2);
    let Some((Power::Restart, Some(plan))) = &window.0.state.flow.would_power else {
        panic!("no restart with a plan");
    };
    assert_eq!(plan.locale, "en_SE.UTF-8");
    assert_eq!(plan.console_keymap, "sv-latin1");
    assert_eq!(plan.time_zone, "Europe/Stockholm");
    assert_eq!(plan.wifi, None);
    assert!(window.shows("would-power"));
}

#[test]
fn a_failure_tells_about_the_disk_and_allows_a_new_start() {
    for (scenario, disk_changed) in [(Scenario::FailsEarly, false), (Scenario::FailsLate, true)] {
        let mut window = Window::scenario(scenario);
        window.walk_to_review();
        window.install();
        window.wait(14.0);
        assert_eq!(window.page(), Page::Failed);
        let failure = window.0.state.flow.failure.as_ref().unwrap();
        assert_eq!(failure.disk_changed, disk_changed);
        window.tab_to("start-over");
        window.space();
        assert_eq!(window.page(), Page::Welcome);
    }
}

#[test]
fn a_disk_that_is_connected_late_shows_up() {
    let mut window = Window::scenario(Scenario::NoDisk);
    window.0.update(|s, _| s.flow.page = Page::Disk);
    window.wait(1.0);
    assert!(!window.shows("disks"));
    window.wait(20.0);
    window.tab_to("disk-1");
}

#[test]
fn every_scene_fits_the_smallest_window() {
    for (name, scene) in SCENES {
        let mut window = Window::open(Setup::default());
        window.0.update(|s, _| scene(s));
        window.wait(0.5);
        for key in [
            "title", "next", "install", "restart", "consent", "password", "dry-run",
        ] {
            if let Some([x, y, w, h]) = window.0.presented(key).map(|(rect, _)| rect) {
                assert!(
                    x >= 0.0 && y >= 0.0 && x + w <= MIN_SIZE.0 && y + h <= MIN_SIZE.1,
                    "{key} is outside the window in {name}: {x} {y} {w} {h}"
                );
            }
        }
    }
}
