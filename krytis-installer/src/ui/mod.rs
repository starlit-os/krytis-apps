//! The window: state, the frame around the pages, and the dry-run menu.

mod pages;
#[cfg(test)]
mod tests;
mod theme;
mod widgets;

use rune::{
    App as Window, AppSpec, Cx, El, LiveRegion, SecretInput, TextEdit, Tx, col, el, icon, row, text,
};
use rune_kit::Kit;

use self::theme as t;
use self::widgets::{Look, button, button_off, choices, head, note};
use crate::backend::{Backend, Link, Request};
use crate::demo::{Demo, Scenario, Setup};
use crate::flow::{Flow, Page};

const SIZE: (f32, f32) = (960.0, 680.0);
const MIN_SIZE: (f32, f32) = (800.0, 600.0);
const RAIL: f32 = 208.0;

pub struct App {
    flow: Flow,
    backend: Demo,
    name: TextEdit,
    layout_search: TextEdit,
    zone_search: TextEdit,
    password: SecretInput,
    menu: bool,
    details: bool,
    opened: bool,
}

impl App {
    fn new(setup: Setup) -> App {
        let flow = Flow::default();
        App {
            name: TextEdit::new(&flow.name),
            flow,
            backend: Demo::new(setup),
            layout_search: TextEdit::default(),
            zone_search: TextEdit::default(),
            password: SecretInput::empty(),
            menu: false,
            details: false,
            opened: false,
        }
    }

    fn send(&mut self, request: Option<Request>) {
        if let Some(request) = request {
            self.backend.send(request);
        }
    }

    /// Runs `change`, and says so if it led to another page.
    fn go(&mut self, tx: &mut Tx, change: impl FnOnce(&mut Flow)) {
        let before = self.flow.page;
        change(&mut self.flow);
        self.entered(before, tx);
    }

    fn entered(&mut self, before: Page, tx: &mut Tx) {
        let page = self.flow.page;
        if page == before {
            return;
        }
        if before == Page::Network {
            self.password.clear();
        }
        self.details = false;
        tx.announce(pages::heading(&self.flow), LiveRegion::Polite);
        if page == Page::Keyboard {
            tx.scroll_center_in_instant(
                "Keyboard layout-scroll",
                pages::layout_key(self.flow.layout),
            );
            if let Some(zone) = self.flow.zone {
                tx.scroll_center_in_instant("Time zone-scroll", pages::zone_key(zone));
            }
        }
        self.focus_first(tx);
    }

    /// Puts the focus on the first thing to answer, so the keyboard goes on from there. Never on
    /// the button that erases the disk.
    fn focus_first(&self, tx: &mut Tx) {
        let key = match self.flow.page {
            Page::Welcome => pages::locale_key(self.flow.locale),
            Page::Keyboard => pages::layout_key(self.flow.layout),
            Page::Name => "name".into(),
            Page::Disk => match self.flow.disk().or(self.flow.disks.first()) {
                Some(disk) => pages::disk_key(disk.id),
                None => return,
            },
            Page::Review => "consent".into(),
            Page::Done => "restart".into(),
            Page::Failed => "details".into(),
            Page::Network | Page::Installing => return,
        };
        tx.focus_when_shown(key, true);
    }

    fn restart(&mut self, setup: Setup) {
        *self = App {
            menu: true,
            opened: true,
            ..App::new(setup)
        };
    }

    fn connect(&mut self) {
        let Self { flow, password, .. } = self;
        let request = password.expose_secret(|typed| flow.connect(typed));
        self.send(request);
    }
}

fn poll(s: &mut App, now: f64, tx: &mut Tx) -> bool {
    let before = s.flow.page;
    let events = s.backend.poll(now);
    let changed = !events.is_empty();
    for event in events {
        s.flow.apply(event);
    }
    // The connection holds the password from here on.
    if matches!(s.flow.link, Link::Wifi { .. }) && !s.password.is_empty() {
        s.password.clear();
    }
    s.entered(before, tx);
    if !s.opened {
        s.opened = true;
        s.focus_first(tx);
    }
    if let Some(due) = s.backend.next_due() {
        tx.wake_at(due);
    }
    changed
}

fn view(s: &App, cx: &mut Cx<App>) -> El {
    let k = theme::kit();
    let (width, height) = cx.window_size();
    let room = (width - RAIL - 2.0 * 36.0).min(620.0);
    let page = col()
        .key("page")
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .child(
            col()
                .key(format!("{:?}", s.flow.page))
                .grow(1.0)
                .min_h(0.0)
                .w_full()
                .px(36.0)
                .pt(32.0)
                .gap(18.0)
                .child(widgets::title(&pages::heading(&s.flow)).w(room))
                .child(pages::view(s, &k, room)),
        )
        .child(footer(s, &k));
    let mut root = row()
        .size(width, height)
        .fill(t::base())
        .child(rail(s, &k, height))
        .child(page);
    if s.menu {
        root = root.child(
            col()
                .absolute(14.0, 0.0)
                .h(height - 66.0)
                .justify_end()
                .child(menu(s, &k)),
        );
    }
    root
}

fn step_name(page: Page) -> &'static str {
    match page {
        Page::Welcome => "Language",
        Page::Keyboard => "Keyboard and time",
        Page::Name => "Computer name",
        Page::Network => "Network",
        Page::Disk => "Disk",
        Page::Review => "Review",
        Page::Installing | Page::Done | Page::Failed => "Install",
    }
}

/// Where you are. Steps that are done are also the way back to them.
fn rail(s: &App, k: &Kit, height: f32) -> El {
    let mut pages = s.flow.questions();
    pages.push(Page::Installing);
    let now = match s.flow.page {
        Page::Done | Page::Failed => Page::Installing,
        page => page,
    };
    let here = pages.iter().position(|p| *p == now).unwrap_or(0);
    let asking = now != Page::Installing;
    let finished = s.flow.page == Page::Done;

    let mut steps = col().key("steps").role("list").label("Steps").gap(2.0);
    for (at, page) in pages.into_iter().enumerate() {
        let done = at < here || finished;
        let current = at == here && !finished;
        let mark = if done {
            el().size(16.0, 16.0)
                .center()
                .child(icon(k.glyph.check_small, 16.0).color(t::foam()))
        } else {
            let fill = if current { t::rose() } else { t::line() };
            el().size(16.0, 16.0)
                .center()
                .child(el().size(8.0, 8.0).radius(4.0).fill(fill))
        };
        let name = step_name(page);
        let mut step = row()
            .key(format!("step-{name}"))
            .w_full()
            .px(10.0)
            .py(7.0)
            .gap(10.0)
            .center_y()
            .radius(8.0)
            .child(mark.a11y_hidden())
            .child(
                text(name)
                    .font(if current { t::HEAD } else { t::BODY })
                    .color(if current { t::text() } else { t::muted() }),
            );
        if done && asking {
            step = step
                .role("button")
                .label(format!("Back to {name}"))
                .focusable(true)
                .press_on_return()
                .hover(t::overlay())
                .focus_ring(2.0, -2.0, k.c.border_focus)
                .on_press(move |s: &mut App, tx: &mut Tx| s.go(tx, |f| f.go_to(page)));
        } else {
            step = step.role("listitem").a11y_selected(current);
        }
        steps = steps.child(step);
    }
    col()
        .key("rail")
        .w(RAIL)
        .h(height)
        .fill(t::surface())
        .padding(14.0)
        .justify_between()
        .child(
            col()
                .gap(22.0)
                .child(
                    col()
                        .px(10.0)
                        .pt(18.0)
                        .child(text("krytis").font(t::HEAD).color(t::rose()))
                        .child(
                            text(format!("Version {}", s.flow.version))
                                .font(t::NOTE)
                                .color(t::muted()),
                        ),
                )
                .child(steps),
        )
        .child(
            button(k, "dry-run", "Dry run", Look::Line, |s, _| {
                s.menu = !s.menu;
            })
            .description("Nothing is changed on this computer. Opens the scenarios.")
            .w_full(),
        )
}

fn footer(s: &App, k: &Kit) -> El {
    let page = s.flow.page;
    let bar = row()
        .key("footer")
        .w_full()
        .px(36.0)
        .py(20.0)
        .gap(14.0)
        .center_y()
        .justify_between();
    let back = if page == Page::Welcome {
        el()
    } else {
        button(k, "back", "Back", Look::Quiet, |s, tx| {
            s.go(tx, Flow::back);
        })
    };
    let forward = match page {
        Page::Installing => return el(),
        Page::Done => {
            return bar.child(el()).child(
                button(k, "restart", "Restart", Look::Main, |s, _| {
                    s.send(Some(Request::Power(crate::backend::Power::Restart)));
                })
                .default_button(),
            );
        }
        Page::Failed => {
            return bar.child(turn_off(k)).child(button(
                k,
                "start-over",
                "Start over",
                Look::Main,
                |s, tx| s.go(tx, Flow::start_over),
            ));
        }
        Page::Welcome if s.flow.tpm == Some(false) => return bar.child(el()).child(turn_off(k)),
        Page::Review if s.flow.plan().is_some() => {
            button(k, "install", "Erase and install", Look::Erase, |s, tx| {
                let before = s.flow.page;
                let request = s.flow.install();
                s.send(request);
                s.entered(before, tx);
            })
        }
        Page::Review => button_off(k, "install", "Erase and install", Look::Erase),
        _ => {
            // Connecting is the main thing on that page, so this steps back.
            let (label, look) = if page == Page::Network && s.flow.link == Link::Offline {
                ("Continue without a network", Look::Plain)
            } else {
                ("Continue", Look::Main)
            };
            if s.flow.answered() {
                button(k, "next", label, look, |s, tx| {
                    s.go(tx, Flow::next);
                })
                .default_button()
            } else {
                button_off(k, "next", label, look)
            }
        }
    };
    bar.child(back).child(forward)
}

fn turn_off(k: &Kit) -> El {
    button(k, "turn-off", "Turn off", Look::Plain, |s, _| {
        s.send(Some(Request::Power(crate::backend::Power::Off)));
    })
}

/// The dry-run menu: start over in another scenario, or pull out the chosen disk.
fn menu(s: &App, k: &Kit) -> El {
    let setup = s.backend.setup;
    let scenarios = Scenario::ALL
        .into_iter()
        .map(|(scenario, name, words)| {
            widgets::Choice::new(
                format!("scenario-{name}"),
                words,
                scenario == setup.scenario,
            )
            .build(k, move |s, _| s.restart(Setup { scenario, ..setup }))
        })
        .collect();
    let switch = |key: &str, label: &str, on: bool, next: Setup| {
        widgets::tick(k, key, label, None, on, move |s, _| s.restart(next))
    };
    let mut panel = col()
        .key("menu")
        .role("dialog")
        .label("Dry run")
        .w(340.0)
        .padding(18.0)
        .gap(12.0)
        .radius(12.0)
        .fill(t::surface())
        .border(1.0, t::line())
        .modal(true, |s: &mut App| s.menu = false)
        .child(head("Dry run"))
        .child(note(
            "Nothing is changed on this computer. A new choice starts over from the first page.",
        ))
        .child(choices("scenarios", "Scenario", scenarios))
        .child(switch(
            "cable",
            "Network cable",
            setup.cable,
            Setup {
                cable: !setup.cable,
                ..setup
            },
        ))
        .child(switch(
            "networks",
            "Wi-Fi networks in range",
            setup.networks,
            Setup {
                networks: !setup.networks,
                ..setup
            },
        ));
    if s.flow.disk().is_some() {
        panel = panel.child(button(
            k,
            "unplug",
            "Unplug the chosen disk for a moment",
            Look::Line,
            |s, _| {
                if let Some(disk) = s.flow.disk().cloned() {
                    s.backend.unplug(disk);
                }
                s.menu = false;
            },
        ));
    }
    panel
}

/// States to look at without clicking through to them: `--scene NAME`.
type Scene = (&'static str, fn(&mut App));
const SCENES: &[Scene] = &[
    ("welcome", |s| s.visit(Page::Welcome)),
    ("keyboard", |s| s.visit(Page::Keyboard)),
    ("name", |s| s.visit(Page::Name)),
    ("name-bad", |s| {
        s.visit(Page::Name);
        s.flow.name = "Lillys dator".into();
        s.name = TextEdit::new("Lillys dator");
    }),
    ("name-uppercase", |s| {
        s.visit(Page::Name);
        s.flow.name = "Anna-Laptop".into();
        s.name = TextEdit::new("Anna-Laptop");
    }),
    ("network-checking", |s| s.flow.page = Page::Network),
    ("network", |s| s.visit(Page::Network)),
    ("network-password", |s| {
        s.visit(Page::Network);
        s.flow.pick_network("Björkhaga");
        s.password.replace_str(crate::demo::REFUSED_PASSWORD);
    }),
    ("network-refused", |s| {
        s.visit(Page::Network);
        s.flow.pick_network("Björkhaga");
        s.password.replace_str(crate::demo::REFUSED_PASSWORD);
        s.flow.wrong_password = true;
    }),
    ("network-connected", |s| {
        s.visit(Page::Network);
        s.link("Björkhaga", true);
    }),
    ("network-no-internet", |s| {
        s.visit(Page::Network);
        s.link("Hotellet", false);
    }),
    ("network-none", |s| {
        s.visit(Page::Network);
        s.flow.networks = Some(Vec::new());
    }),
    ("network-cable", |s| {
        s.visit(Page::Network);
        s.flow.link = Link::Cable;
    }),
    ("disk", |s| {
        s.visit(Page::Disk);
        s.choose_first_disk();
    }),
    ("disk-none", |s| {
        s.visit(Page::Disk);
        s.flow.disks.clear();
    }),
    ("disk-lost", |s| {
        s.visit(Page::Disk);
        s.flow.disk_lost = true;
    }),
    ("review", |s| {
        s.visit(Page::Review);
        s.link("Björkhaga", true);
    }),
    ("review-consent", |s| {
        s.visit(Page::Review);
        s.flow.toggle_consent();
    }),
    ("installing", |s| {
        s.start_install(-4.0);
    }),
    ("done", |s| {
        s.start_install(-50.0);
        s.settle(0.0);
    }),
    ("done-warnings", |s| {
        s.start_install(-50.0);
        s.settle(0.0);
        s.flow.warnings = vec![
            crate::backend::Warning::StartEntry,
            crate::backend::Warning::WifiHandover,
        ];
    }),
    ("failed", |s| {
        s.backend.setup.scenario = Scenario::FailsLate;
        s.start_install(-50.0);
        s.settle(0.0);
        s.details = true;
    }),
    ("no-tpm", |s| {
        s.visit(Page::Welcome);
        s.flow.tpm = Some(false);
    }),
    ("menu", |s| {
        s.visit(Page::Disk);
        s.choose_first_disk();
        s.menu = true;
    }),
];

/// For [`SCENES`]: the demo's clock starts long before the window's, so its answers are in.
impl App {
    fn settle(&mut self, now: f64) {
        for event in self.backend.poll(now) {
            self.flow.apply(event);
        }
    }

    fn visit(&mut self, page: Page) {
        self.settle(-100.0);
        self.settle(-50.0);
        self.flow.choose_locale(1);
        if page == Page::Review {
            self.choose_first_disk();
        }
        self.flow.page = page;
    }

    fn choose_first_disk(&mut self) {
        let id = self.flow.disks[0].id;
        self.flow.choose_disk(id);
    }

    fn link(&mut self, ssid: &str, internet: bool) {
        self.flow.link = Link::Wifi {
            ssid: ssid.into(),
            internet,
        };
    }

    fn start_install(&mut self, at: f64) {
        self.visit(Page::Review);
        self.flow.toggle_consent();
        let request = self.flow.install();
        self.send(request);
        self.settle(at);
    }
}

fn spec() -> AppSpec<App> {
    AppSpec {
        min_size: Some(MIN_SIZE),
        families: theme::FONTS,
        scenes: SCENES,
        poll: Some(poll),
        ..AppSpec::new("Install krytis", SIZE, || App::new(Setup::default()), view)
    }
}

pub fn run(setup: Setup, flags: Vec<String>) {
    Window::new(spec())
        .init(move || App::new(setup))
        .app_id("io.github.starlit_os.krytis_installer")
        .args(flags)
        .run();
}
