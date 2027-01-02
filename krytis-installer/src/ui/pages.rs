//! What each page shows.

use rune::{El, TextEdit, Tx, col, row, secret_input, text};
use rune_kit::{Callout, Field, Kit, Spinner, TextInput};

use super::widgets::{
    Choice, Ink, Look, body, button, button_off, choices, contents, disk_map, disk_progress, head,
    lock, new_layout, note, scrolling, size, tick,
};
use super::{App, theme as t};
use crate::backend::{DiskId, Link, Network, Plan, Power, Step, Warning};
use crate::flow::{Flow, LAYOUTS, LOCALES, PASSWORD_LENGTH, Page, zones};

pub fn heading(flow: &Flow) -> String {
    match flow.page {
        Page::Welcome if flow.tpm == Some(false) => "krytis can't run on this computer yet",
        Page::Welcome => "Language",
        Page::Keyboard => "Keyboard and time",
        Page::Name => "Name this computer",
        Page::Network => "Connect to a network",
        Page::Disk => "Choose the disk to erase",
        Page::Review => "Ready to install",
        Page::Installing => "Installing",
        Page::Done if flow.warnings.is_empty() => "krytis is installed",
        Page::Done => "krytis is installed, with warnings",
        Page::Failed => "The installation stopped",
    }
    .into()
}

pub fn view(s: &App, k: &Kit, width: f32) -> El {
    if let Some((power, plan)) = &s.flow.would_power {
        return stack(width).child(would_power(k, *power, plan.as_ref()));
    }
    match s.flow.page {
        Page::Welcome => welcome(s, k, width),
        Page::Keyboard => keyboard(s, k, width),
        Page::Name => name(s, k, width),
        Page::Network => network(s, k, width),
        Page::Disk => disk(s, k, width),
        Page::Review => review(s, k, width),
        Page::Installing => installing(s, width),
        Page::Done => done(s, k, width),
        Page::Failed => failed(s, k, width),
    }
}

fn stack(width: f32) -> El {
    col().w(width).gap(18.0)
}

fn welcome(s: &App, k: &Kit, width: f32) -> El {
    let page = stack(width);
    if s.flow.tpm == Some(false) {
        return page
            .child(
                Callout::danger()
                    .title("No TPM 2.0 was found")
                    .description(
                        "The computer has none, or it is turned off. krytis keeps the key to the \
                         encrypted disk in it.",
                    )
                    .build(k),
            )
            .child(body(
                "Turn the computer off, open the firmware settings when it starts, and look for \
                 TPM, fTPM or PTT, often under Security. Then start from the USB drive again.",
            ));
    }
    let items = LOCALES
        .iter()
        .enumerate()
        .map(|(at, locale)| {
            let selected = at == s.flow.locale;
            Choice::new(locale_key(at), locale.name, selected)
                .note(locale.note)
                .build(k, move |s, _| s.flow.choose_locale(at))
        })
        .collect();
    page.child(body(
        "For krytis, and for how it writes dates, times and measurements. This installer is in \
         English.",
    ))
    .child(choices("locales", "Language", items))
}

pub fn locale_key(at: usize) -> String {
    format!("locale-{at}")
}

pub fn disk_key(DiskId(number): DiskId) -> String {
    format!("disk-{number}")
}

pub fn layout_key(at: usize) -> String {
    format!("layout-{}", LAYOUTS[at].xkb)
}

pub fn zone_key(zone: &str) -> String {
    format!("zone-{zone}")
}

/// Whether every typed word is somewhere in `name`.
fn matches(name: &str, typed: &TextEdit) -> bool {
    let name = name.to_lowercase().replace('_', " ");
    typed
        .text
        .to_lowercase()
        .split_whitespace()
        .all(|word| name.contains(word))
}

fn keyboard(s: &App, k: &Kit, width: f32) -> El {
    let half = (width - 24.0) / 2.0;
    let layouts: Vec<El> = LAYOUTS
        .iter()
        .enumerate()
        .filter(|(_, l)| matches(l.name, &s.layout_search))
        .map(|(at, l)| {
            Choice::new(layout_key(at), l.name, at == s.flow.layout)
                .build(k, move |s, _| s.flow.choose_layout(at))
        })
        .collect();
    let zones: Vec<El> = zones()
        .filter(|zone| matches(zone, &s.zone_search))
        .map(|zone| {
            let name = zone.replace('_', " ");
            let (region, city) = name.rsplit_once('/').unwrap_or(("", &name));
            Choice::new(zone_key(zone), city, s.flow.zone == Some(zone))
                .note(region.replace('/', ", "))
                .build(k, move |s, _| s.flow.choose_zone(zone))
        })
        .collect();
    let column = |name: &str, field: TextInput, items: Vec<El>| {
        let list = if items.is_empty() {
            col().grow(1.0).child(note("Nothing matches."))
        } else {
            scrolling(k, &format!("{name}-scroll"), choices(name, name, items))
        };
        col()
            .w(half)
            .h_full()
            .min_h(0.0)
            .gap(8.0)
            .child(head(name))
            .child(field.large().width(None).build(k))
            .child(list)
    };
    row()
        .w(width)
        .grow(1.0)
        .min_h(0.0)
        .gap(24.0)
        .child(column(
            "Keyboard layout",
            TextInput::new(&s.layout_search)
                .label("Search keyboard layouts")
                .placeholder("Search")
                .on_edit(|s: &mut App| &mut s.layout_search),
            layouts,
        ))
        .child(column(
            "Time zone",
            TextInput::new(&s.zone_search)
                .label("Search time zones")
                .placeholder("Search for a city")
                .on_edit(|s: &mut App| &mut s.zone_search),
            zones,
        ))
}

fn name(s: &App, k: &Kit, width: f32) -> El {
    let host = s.flow.host_name();
    let error = host.is_none().then_some(
        "Use letters a to z, digits and hyphens, at most 63, without a hyphen at the start or end.",
    );
    let hint = match &host {
        Some(host) if *host != s.flow.name.trim() => {
            format!("It will be {host}, because these names have no capital letters.")
        }
        _ => "You can change it later.".into(),
    };
    stack(width)
        .child(body("Other devices on your network see this name."))
        .child(
            Field::new()
                .label("Computer name")
                .control(
                    TextInput::new(&s.name)
                        .label("Computer name")
                        .large()
                        .width(Some(340.0))
                        .invalid(error.is_some())
                        .on_edit(|s: &mut App| &mut s.name)
                        .on_change(|s: &mut App, _: &mut Tx| s.flow.name = s.name.text.clone())
                        .on_submit(|s: &mut App, tx: &mut Tx| s.go(tx, Flow::next))
                        .build(k)
                        .key("name"),
                )
                .suffix(hint)
                .error_opt(error)
                .build(k),
        )
}

fn waiting(k: &Kit, words: impl Into<String>) -> El {
    row()
        .gap(12.0)
        .center_y()
        .role("status")
        .child(Spinner::new().build(k))
        .child(text(words.into()).font(t::BODY).color(t::text()))
}

fn network(s: &App, k: &Kit, width: f32) -> El {
    let page = stack(width).grow(1.0).min_h(0.0);
    match &s.flow.link {
        Link::Checking => page.child(waiting(k, "Checking for a network cable")),
        Link::Cable => page.child(
            Callout::success()
                .title("Connected by cable")
                .description("You don't need Wi-Fi to install. You can add it later.")
                .build(k),
        ),
        Link::Connecting(ssid) => page.child(waiting(k, format!("Connecting to {ssid}"))),
        Link::Wifi { ssid, internet } => {
            let change = button(
                k,
                "change-network",
                "Use another network",
                Look::Plain,
                |s, _| {
                    let request = s.flow.forget();
                    s.send(request);
                    let request = s.flow.scan();
                    s.send(Some(request));
                },
            );
            let state = if *internet {
                Callout::success()
                    .title(format!("Connected to {ssid}"))
                    .description("The installed system will use it too.")
            } else {
                Callout::warning()
                    .title(format!(
                        "Connected to {ssid}, but the internet doesn't answer"
                    ))
                    .description(
                        "The network may want you to sign in on a web page first. You can \
                         install anyway, and sign in when krytis has started. Some apps are \
                         fetched then.",
                    )
            };
            page.child(state.action(change).build(k))
        }
        Link::Offline => pick_network(s, k, page),
    }
}

fn pick_network(s: &App, k: &Kit, page: El) -> El {
    let page = page.child(body(
        "krytis installs without one, but some apps are fetched at the first start.",
    ));
    let Some(networks) = &s.flow.networks else {
        return page.child(waiting(k, "Searching for Wi-Fi networks"));
    };
    let again = button(k, "search-again", "Search again", Look::Plain, |s, _| {
        let request = s.flow.scan();
        s.send(Some(request));
    });
    if networks.is_empty() {
        return page
            .child(body("No Wi-Fi networks in range."))
            .child(row().child(again));
    }
    let picked = s.flow.picked_network();
    let items = networks
        .iter()
        .map(|n| {
            let ssid = n.ssid.clone();
            let selected = picked.is_some_and(|p| p.ssid == n.ssid);
            let signal = match n.signal {
                67.. => "Strong signal",
                34.. => "Fair signal",
                _ => "Weak signal",
            };
            let safety = if n.secured {
                signal.into()
            } else {
                format!("{signal}, open to anyone")
            };
            let mut choice = Choice::new(format!("network-{}", n.ssid), &n.ssid, selected);
            choice.note = safety;
            choice.end = n.secured.then(|| lock(k));
            choice.build(k, move |s, _| {
                if s.flow.network.as_deref() != Some(&ssid) {
                    s.password.clear();
                }
                s.flow.pick_network(&ssid);
            })
        })
        .collect();
    let page = page.child(scrolling(
        k,
        "networks-scroll",
        choices("networks", "Wi-Fi networks", items),
    ));
    let Some(picked) = picked else {
        return page.child(row().child(again));
    };
    if picked.secured {
        page.child(password(s, k, picked, again))
    } else {
        page.child(row().gap(10.0).child(connect_button(k, true)).child(again))
    }
}

fn connect_button(k: &Kit, on: bool) -> El {
    if on {
        button(k, "connect", "Connect", Look::Main, |s, _| {
            s.connect();
        })
    } else {
        button_off(k, "connect", "Connect", Look::Main)
    }
}

/// The password for a picked network, with the buttons beside it.
fn password(s: &App, k: &Kit, network: &Network, again: El) -> El {
    let length = s.password.len();
    let error = if s.flow.wrong_password {
        Some("The network didn't accept this password.")
    } else if length > *PASSWORD_LENGTH.end() {
        Some("Wi-Fi passwords have at most 63 characters.")
    } else {
        None
    };
    let field = row()
        .w(260.0)
        .h(40.0)
        .px(12.0)
        .center_y()
        .radius(8.0)
        .fill(t::surface())
        .border(
            1.0,
            if error.is_some() {
                t::love()
            } else {
                t::muted().alpha(0.6)
            },
        )
        .focus_within_ring(2.0, 0.0, k.c.border_focus)
        .child(
            secret_input(&s.password, t::BODY)
                .key("password")
                .label(format!("Password for {}", network.ssid))
                .grow(1.0)
                .color(t::text())
                .on_secret_edit(|s: &mut App| &mut s.password)
                .on_input_change(|s: &mut App, _: &mut Tx| s.flow.wrong_password = false)
                .on_submit(|s: &mut App, _: &mut Tx| s.connect()),
        );
    Field::new()
        .label(format!("Password for {}", network.ssid))
        .control(
            row()
                .gap(10.0)
                .center_y()
                .child(field)
                .child(connect_button(k, PASSWORD_LENGTH.contains(&length)))
                .child(again),
        )
        .suffix("At least 8 characters.")
        .error_opt(error)
        .build(k)
}

fn disk(s: &App, k: &Kit, width: f32) -> El {
    let mut page = stack(width).grow(1.0).min_h(0.0);
    if s.flow.disk_lost {
        page = page.child(
            Callout::warning()
                .title("The disk you chose was disconnected")
                .description("Choose a disk again, even if it is the same one.")
                .build(k),
        );
    }
    if s.flow.disks.is_empty() {
        return page
            .child(body(
                "No disk found that krytis can be installed on. It needs 24 GB or more.",
            ))
            .child(waiting(k, "Connect a disk and it shows up here"));
    }
    let chosen = s.flow.disk().map(|d| d.id);
    let items = s
        .flow
        .disks
        .iter()
        .map(|d| {
            let id = d.id;
            let about = match &d.unusable {
                Some(reason) => reason.clone(),
                None if d.contents.is_empty() => format!("{}. Empty.", d.connection),
                None => format!("{}. Has {} on it.", d.connection, contents(d)),
            };
            let mut choice = Choice::new(
                disk_key(d.id),
                format!("{}, {}", d.model, size(d.bytes)),
                chosen == Some(id),
            )
            .note(about);
            choice.enabled = d.unusable.is_none();
            choice.build(k, move |s, _| s.flow.choose_disk(id))
        })
        .collect();
    page = page
        .child(body(
            "krytis takes the whole disk. The USB drive you started from isn't listed.",
        ))
        .child(scrolling(
            k,
            "disks-scroll",
            choices("disks", "Disks", items),
        ));
    if let Some(disk) = s.flow.disk() {
        page = page.child(col().gap(8.0).child(head("On it now")).child(disk_map(
            &disk.contents,
            Ink::Old,
            width,
        )));
    }
    page
}

/// The way from an answer in the review to the page that asked for it.
fn change(k: &Kit, page: Page, answer: &str) -> El {
    text("Change")
        .key(format!("change-{page:?}"))
        .role("button")
        .label(format!("Change {}", answer.to_lowercase()))
        .font(t::NOTE)
        .color(t::foam())
        .focusable(true)
        .focus_ring(2.0, 3.0, k.c.border_focus)
        .on_press(move |s: &mut App, tx: &mut Tx| s.go(tx, |f| f.go_to(page)))
}

fn review(s: &App, k: &Kit, width: f32) -> El {
    let flow = &s.flow;
    let link = match &flow.link {
        Link::Cable => "Cable".into(),
        Link::Wifi { ssid, .. } => ssid.clone(),
        _ => "None".into(),
    };
    let answers = vec![
        (Page::Welcome, "Language", LOCALES[flow.locale].name.into()),
        (
            Page::Keyboard,
            "Keyboard and time",
            format!(
                "{}, {}",
                LAYOUTS[flow.layout].name,
                flow.zone.unwrap_or_default().replace('_', " ")
            ),
        ),
        (
            Page::Name,
            "Computer name",
            flow.host_name().unwrap_or_default(),
        ),
        (Page::Network, "Network", link),
    ];
    let asked = flow.questions();
    let mut list = col().w(width).gap(6.0);
    for (page, label, answer) in answers {
        list = list.child(
            row()
                .w_full()
                .gap(12.0)
                .center_y()
                .child(text(label).font(t::BODY).color(t::muted()).w(160.0))
                .child(
                    text(answer)
                        .font(t::BODY)
                        .color(t::text())
                        .truncate()
                        .shrink()
                        .grow(1.0),
                )
                // A cable leaves nothing to change.
                .children(asked.contains(&page).then(|| change(k, page, label)))
                .key(format!("answer-{page:?}")),
        );
    }
    let page = stack(width).child(list);
    let Some(disk) = flow.disk() else {
        return page.child(
            Callout::warning()
                .title("The disk you chose was disconnected")
                .description("Nothing was changed. Go back and choose a disk again.")
                .action(button(
                    k,
                    "choose-disk",
                    "Choose a disk",
                    Look::Plain,
                    |s, tx| s.go(tx, |f| f.go_to(Page::Disk)),
                ))
                .build(k),
        );
    };
    let name = format!("{}, {}", disk.model, size(disk.bytes));
    let lost = if disk.contents.is_empty() {
        format!("Use all of {name}. It is empty.")
    } else {
        format!("Erase {name}. This deletes {}.", contents(disk))
    };
    let warning = "This can't be undone.";
    page.child(
        col()
            .gap(8.0)
            .child(head(&format!("{} now", disk.model)))
            .child(disk_map(&disk.contents, Ink::Old, width)),
    )
    .child(
        col()
            .gap(8.0)
            .child(head("After the installation"))
            .child(disk_map(&new_layout(disk.bytes), Ink::New, width)),
    )
    .child(tick(
        k,
        "consent",
        &lost,
        Some(warning),
        flow.consents(),
        |s, _| {
            s.flow.toggle_consent();
        },
    ))
}

fn installing(s: &App, width: f32) -> El {
    let step = match s.flow.step {
        Step::Keys => "Making the keys for the disk",
        Step::Partitions => "Dividing the disk",
        Step::Copy => "Copying the system",
        Step::StartFiles => "Writing the start files",
        Step::Settings => "Saving your settings",
        Step::StartEntry => "Telling the firmware about krytis",
    };
    let mut page = stack(width).child(body("Keep the USB drive in and the computer on."));
    if let Some(disk) = &s.flow.target {
        page = page
            .child(head(&disk.model))
            .child(disk_progress(disk, s.flow.percent, width));
    }
    page.child(
        row()
            .w_full()
            .justify_between()
            .child(
                text(step)
                    .key("step")
                    .role("status")
                    .font(t::BODY)
                    .color(t::text()),
            )
            .child(
                text(format!("{} %", s.flow.percent))
                    .font(t::BODY.features("'tnum' 1"))
                    .color(t::muted()),
            ),
    )
}

fn done(s: &App, k: &Kit, width: f32) -> El {
    let mut page = stack(width);
    for warning in &s.flow.warnings {
        let (title, words) = match warning {
            Warning::StartEntry => (
                "The firmware didn't save krytis as a choice",
                "If something else starts, choose this disk in the computer's boot menu.",
            ),
            Warning::WifiHandover => (
                "The Wi-Fi password wasn't carried over",
                "Connect again after you have signed in.",
            ),
        };
        page = page.child(Callout::warning().title(title).description(words).build(k));
    }
    let steps = [
        "Press Restart.",
        "Take out the USB drive as soon as the screen goes dark.",
        "krytis starts from its own disk and encrypts it. This happens once.",
        "Then it asks for your user name and a password.",
    ];
    let mut list = col().role("list").gap(10.0);
    for (at, words) in steps.iter().enumerate() {
        list = list.child(
            row()
                .role("listitem")
                .gap(12.0)
                .child(
                    text(format!("{}.", at + 1))
                        .font(t::HEAD)
                        .color(t::rose())
                        .w(18.0),
                )
                .child(body(*words).w(width - 30.0)),
        );
    }
    page.child(list).child(note(
        "A recovery key for the disk is made at the first start. krytis can't show it to you \
             yet.",
    ))
}

fn failed(s: &App, k: &Kit, width: f32) -> El {
    let page = stack(width);
    let Some(failure) = &s.flow.failure else {
        return page;
    };
    let disk = if failure.disk_changed {
        "The disk was already changed, so what was on it is gone. You can start over with the same \
         disk or another one."
    } else {
        "The disk wasn't changed. What was on it is still there."
    };
    let open = s.details;
    let mut page = page.child(body(&*failure.reason)).child(body(disk)).child(
        row().child(
            button(
                k,
                "details",
                if open { "Hide details" } else { "Show details" },
                Look::Plain,
                |s, _| s.details = !s.details,
            )
            .expanded(open),
        ),
    );
    if open {
        page = page.child(
            text(failure.details.clone())
                .key("details-text")
                .font(t::NOTE.mono())
                .color(t::text())
                .wrap()
                .selectable(true)
                .w_full()
                .padding(14.0)
                .radius(8.0)
                .fill(t::surface()),
        );
    }
    page
}

/// What the dry run does instead of turning the computer off.
fn would_power(k: &Kit, power: Power, plan: Option<&Plan>) -> El {
    let words = match power {
        Power::Off => "The computer would turn off now.",
        Power::Restart => "The computer would restart now.",
    };
    Callout::info()
        .title("This is a dry run")
        .description(format!("{words} Nothing on it was changed."))
        .children(plan.map(|plan| {
            note(format!(
                "It would have {}, keyboard {} (console {}), time zone {}, name {} and {}.",
                plan.locale,
                plan.xkb_layout,
                plan.console_keymap,
                plan.time_zone,
                plan.name,
                match &plan.wifi {
                    Some(ssid) => format!("the Wi-Fi network {ssid}"),
                    None => "no Wi-Fi network".into(),
                },
            ))
        }))
        .build(k)
        .key("would-power")
}
