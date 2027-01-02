//! The pages, the answers, and what is allowed when. No drawing and no system calls.

use crate::backend::{
    Disk, DiskId, Event, Failure, Link, Network, Plan, Power, Request, Secret, Step, Warning,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Welcome,
    Keyboard,
    Name,
    Network,
    Disk,
    Review,
    Installing,
    Done,
    Failed,
}

pub struct Locale {
    pub code: &'static str,
    pub name: &'static str,
    pub note: &'static str,
    layout: &'static str,
    /// Left out where a language is used in several time zones.
    zone: Option<&'static str>,
}

pub const LOCALES: &[Locale] = &[
    Locale {
        code: "en_US.UTF-8",
        name: "English (United States)",
        note: "1/31/2027, 5:30 PM, inches",
        layout: "us",
        zone: None,
    },
    Locale {
        code: "en_SE.UTF-8",
        name: "English (Sweden)",
        note: "2027-01-31, 17:30, centimetres",
        layout: "se",
        zone: Some("Europe/Stockholm"),
    },
    Locale {
        code: "sv_SE.UTF-8",
        name: "Svenska",
        note: "2027-01-31, 17.30, centimeter",
        layout: "se",
        zone: Some("Europe/Stockholm"),
    },
];

/// A keyboard layout for the desktop, and the console keymap that belongs to it in
/// `/usr/share/systemd/kbd-model-map`.
pub struct Layout {
    pub xkb: &'static str,
    pub name: &'static str,
    pub console: &'static str,
}

const fn layout(xkb: &'static str, name: &'static str, console: &'static str) -> Layout {
    Layout { xkb, name, console }
}

pub const LAYOUTS: &[Layout] = &[
    layout("be", "Belgian", "be-latin1"),
    layout("br", "Brazilian", "br-abnt2"),
    layout("cz", "Czech", "cz-lat2"),
    layout("dk", "Danish", "dk-latin1"),
    layout("nl", "Dutch", "nl"),
    layout("gb", "English (UK)", "uk"),
    layout("us", "English (US)", "us"),
    layout("ee", "Estonian", "et"),
    layout("fi", "Finnish", "fi"),
    layout("fr", "French", "fr-latin1"),
    layout("de", "German", "de-latin1"),
    layout("is", "Icelandic", "is-latin1"),
    layout("it", "Italian", "it"),
    layout("jp", "Japanese", "jp106"),
    layout("no", "Norwegian", "no"),
    layout("pl", "Polish", "pl2"),
    layout("pt", "Portuguese", "pt-latin1"),
    layout("es", "Spanish", "es"),
    layout("se", "Swedish", "sv-latin1"),
    layout("ch", "Swiss", "sg-latin1"),
];

pub fn zones() -> impl Iterator<Item = &'static str> {
    include_str!("zones.txt").lines()
}

/// Lengths that WPA allows for a password.
pub const PASSWORD_LENGTH: std::ops::RangeInclusive<usize> = 8..=63;

pub struct Flow {
    pub page: Page,
    /// Set as soon as the computer has answered. `Some(false)` stops on the first page.
    pub tpm: Option<bool>,
    pub version: String,

    pub locale: usize,
    pub layout: usize,
    layout_chosen: bool,
    pub zone: Option<&'static str>,
    zone_chosen: bool,
    /// As typed. See [`Flow::host_name`].
    pub name: String,

    pub link: Link,
    /// `None` while searching.
    pub networks: Option<Vec<Network>>,
    /// The network that is picked in the list, but not connected.
    pub network: Option<String>,
    pub wrong_password: bool,

    pub disks: Vec<Disk>,
    disk: Option<DiskId>,
    /// The chosen disk disappeared, and nothing else has been chosen since.
    pub disk_lost: bool,
    consent: Option<DiskId>,

    /// The disk as it was when the installation started.
    pub target: Option<Disk>,
    pub step: Step,
    pub percent: u8,
    pub warnings: Vec<Warning>,
    pub failure: Option<Failure>,
    pub would_power: Option<(Power, Option<Plan>)>,
}

impl Default for Flow {
    fn default() -> Self {
        let mut flow = Flow {
            page: Page::Welcome,
            tpm: None,
            version: String::new(),
            locale: 0,
            layout: 0,
            layout_chosen: false,
            zone: None,
            zone_chosen: false,
            name: "krytis".into(),
            link: Link::Checking,
            networks: None,
            network: None,
            wrong_password: false,
            disks: Vec::new(),
            disk: None,
            disk_lost: false,
            consent: None,
            target: None,
            step: Step::Keys,
            percent: 0,
            warnings: Vec::new(),
            failure: None,
            would_power: None,
        };
        flow.choose_locale(0);
        flow
    }
}

impl Flow {
    pub fn apply(&mut self, event: Event) {
        match event {
            Event::Computer { version, tpm } => {
                self.version = version;
                self.tpm = Some(tpm);
            }
            Event::Link(link) => {
                if matches!(link, Link::Wifi { .. }) {
                    self.wrong_password = false;
                    self.network = None;
                }
                self.link = link;
            }
            Event::Networks(networks) => {
                if let Some(picked) = &self.network
                    && !networks.iter().any(|n| n.ssid == *picked)
                {
                    self.network = None;
                }
                self.networks = Some(networks);
            }
            Event::WrongPassword(ssid) => {
                self.link = Link::Offline;
                self.wrong_password = true;
                self.network = Some(ssid);
            }
            Event::Disk(disk) => {
                match self.disks.iter_mut().find(|d| d.id == disk.id) {
                    Some(known) => {
                        // Consent was for erasing what the disk held then.
                        if *known != disk && self.consent == Some(disk.id) {
                            self.consent = None;
                        }
                        *known = disk;
                    }
                    None => self.disks.push(disk),
                }
            }
            Event::DiskGone(id) => {
                self.disks.retain(|d| d.id != id);
                if self.disk == Some(id) {
                    self.disk = None;
                    self.consent = None;
                    self.disk_lost = true;
                }
            }
            Event::Progress { step, percent } => {
                self.step = step;
                self.percent = percent;
            }
            Event::Installed(warnings) => {
                self.percent = 100;
                self.warnings = warnings;
                self.page = Page::Done;
            }
            Event::Failed(failure) => {
                self.failure = Some(failure);
                self.page = Page::Failed;
            }
            Event::WouldPower(power, plan) => self.would_power = Some((power, plan)),
        }
    }

    /// The pages that ask something, in order. The network page isn't needed with a cable, but it
    /// stays if it is the one on screen when the cable is found.
    pub fn questions(&self) -> Vec<Page> {
        let mut pages = vec![Page::Welcome, Page::Keyboard, Page::Name];
        if self.link != Link::Cable || self.page == Page::Network {
            pages.push(Page::Network);
        }
        pages.extend([Page::Disk, Page::Review]);
        pages
    }

    /// Whether the page that is on screen has the answer it asks for.
    pub fn answered(&self) -> bool {
        match self.page {
            Page::Welcome => self.tpm == Some(true),
            Page::Keyboard => self.zone.is_some(),
            Page::Name => self.host_name().is_some(),
            // Installing without a network is allowed. Moving on in the middle of connecting
            // would leave it open which of the two it was.
            Page::Network => !matches!(self.link, Link::Connecting(_)),
            Page::Disk => self.disk().is_some(),
            Page::Review | Page::Installing | Page::Done | Page::Failed => false,
        }
    }

    pub fn next(&mut self) {
        if !self.answered() {
            return;
        }
        self.step_by(1);
    }

    pub fn back(&mut self) {
        self.step_by(-1);
    }

    fn step_by(&mut self, by: isize) {
        let pages = self.questions();
        if let Some(at) = pages.iter().position(|p| *p == self.page)
            && let Some(page) = at.checked_add_signed(by).and_then(|at| pages.get(at))
        {
            self.page = *page;
        }
    }

    /// Goes back to a page that was answered before.
    pub fn go_to(&mut self, page: Page) {
        let pages = self.questions();
        let at = |wanted| pages.iter().position(|p| *p == wanted);
        if let (Some(here), Some(there)) = (at(self.page), at(page))
            && there < here
        {
            self.page = page;
        }
    }

    pub fn choose_locale(&mut self, locale: usize) {
        self.locale = locale;
        let suggested = &LOCALES[locale];
        if !self.layout_chosen
            && let Some(at) = LAYOUTS.iter().position(|l| l.xkb == suggested.layout)
        {
            self.layout = at;
        }
        if !self.zone_chosen {
            self.zone = suggested.zone;
        }
    }

    pub fn choose_layout(&mut self, layout: usize) {
        self.layout = layout;
        self.layout_chosen = true;
    }

    pub fn choose_zone(&mut self, zone: &'static str) {
        self.zone = Some(zone);
        self.zone_chosen = true;
    }

    /// The name in lowercase, if it can be used: a to z, digits and hyphens, at most 63, and no
    /// hyphen first or last.
    pub fn host_name(&self) -> Option<String> {
        let name = self.name.trim().to_lowercase();
        let allowed = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
        let good = (1..=63).contains(&name.len())
            && name.chars().all(allowed)
            && !name.starts_with('-')
            && !name.ends_with('-');
        good.then_some(name)
    }

    /// Searches again. The networks found before go away, so it shows that something happens.
    pub fn scan(&mut self) -> Request {
        self.networks = None;
        Request::Scan
    }

    pub fn pick_network(&mut self, ssid: &str) {
        if self.network.as_deref() != Some(ssid) {
            self.network = Some(ssid.to_owned());
            self.wrong_password = false;
        }
    }

    pub fn picked_network(&self) -> Option<&Network> {
        let ssid = self.network.as_deref()?;
        self.networks.as_ref()?.iter().find(|n| n.ssid == ssid)
    }

    /// Connects to the picked network, if `password` can be one.
    pub fn connect(&mut self, password: &str) -> Option<Request> {
        if self.link != Link::Offline {
            return None;
        }
        let network = self.picked_network()?;
        let password = if network.secured {
            if !PASSWORD_LENGTH.contains(&password.len()) {
                return None;
            }
            Some(Secret::new(password))
        } else {
            None
        };
        let ssid = network.ssid.clone();
        self.link = Link::Connecting(ssid.clone());
        self.wrong_password = false;
        Some(Request::Connect { ssid, password })
    }

    /// Leaves the connected network, to take another one or none at all.
    pub fn forget(&mut self) -> Option<Request> {
        let Link::Wifi { ssid, .. } = &self.link else {
            return None;
        };
        let request = Request::Forget(ssid.clone());
        self.link = Link::Offline;
        Some(request)
    }

    pub fn disk(&self) -> Option<&Disk> {
        let id = self.disk?;
        self.disks.iter().find(|d| d.id == id)
    }

    pub fn choose_disk(&mut self, id: DiskId) {
        if self
            .disks
            .iter()
            .any(|d| d.id == id && d.unusable.is_none())
        {
            self.disk = Some(id);
            self.disk_lost = false;
            self.consent = self.consent.filter(|c| *c == id);
        }
    }

    pub fn consents(&self) -> bool {
        self.disk.is_some() && self.consent == self.disk
    }

    pub fn toggle_consent(&mut self) {
        self.consent = if self.consents() { None } else { self.disk };
    }

    /// What to install, or nothing while an answer or the consent for this disk is missing.
    pub fn plan(&self) -> Option<Plan> {
        if self.page != Page::Review || self.tpm != Some(true) || !self.consents() {
            return None;
        }
        Some(Plan {
            locale: LOCALES[self.locale].code,
            xkb_layout: LAYOUTS[self.layout].xkb,
            console_keymap: LAYOUTS[self.layout].console,
            time_zone: self.zone?,
            name: self.host_name()?,
            wifi: match &self.link {
                Link::Wifi { ssid, .. } => Some(ssid.clone()),
                _ => None,
            },
            disk: self.disk()?.id,
        })
    }

    pub fn install(&mut self) -> Option<Request> {
        let plan = self.plan()?;
        self.target = self.disk().cloned();
        // One consent, one attempt.
        self.consent = None;
        self.step = Step::Keys;
        self.percent = 0;
        self.failure = None;
        self.page = Page::Installing;
        Some(Request::Install(plan))
    }

    /// Back to the first page after a failure. The answers and the connection stay. The disk has
    /// to be chosen again, because it may have been changed.
    pub fn start_over(&mut self) {
        if self.page == Page::Failed {
            self.page = Page::Welcome;
            self.disk = None;
            self.consent = None;
            self.target = None;
            self.disk_lost = false;
            self.would_power = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn disk(id: u64) -> Disk {
        Disk {
            id: DiskId(id),
            model: format!("Disk {id}"),
            connection: "NVMe".into(),
            bytes: 500_000_000_000,
            contents: Vec::new(),
            unusable: None,
        }
    }

    fn at_review() -> Flow {
        let mut flow = Flow::default();
        flow.apply(Event::Computer {
            version: "1".into(),
            tpm: true,
        });
        flow.apply(Event::Link(Link::Cable));
        flow.apply(Event::Disk(disk(1)));
        flow.apply(Event::Disk(disk(2)));
        flow.choose_zone("Europe/Oslo");
        for _ in 0..3 {
            flow.next();
        }
        assert_eq!(flow.page, Page::Disk);
        flow.choose_disk(DiskId(1));
        flow.next();
        assert_eq!(flow.page, Page::Review);
        flow
    }

    #[test]
    fn nothing_goes_on_without_a_tpm() {
        let mut flow = Flow::default();
        flow.next();
        assert_eq!(flow.page, Page::Welcome);
        flow.apply(Event::Computer {
            version: "1".into(),
            tpm: false,
        });
        flow.next();
        assert_eq!(flow.page, Page::Welcome);
    }

    #[test]
    fn a_language_suggests_but_does_not_overrule() {
        let mut flow = Flow::default();
        assert_eq!(flow.zone, None);
        flow.choose_locale(2);
        assert_eq!(LAYOUTS[flow.layout].xkb, "se");
        assert_eq!(flow.zone, Some("Europe/Stockholm"));

        let german = LAYOUTS.iter().position(|l| l.xkb == "de").unwrap();
        flow.choose_layout(german);
        flow.choose_zone("Europe/Berlin");
        flow.choose_locale(0);
        assert_eq!(flow.layout, german);
        assert_eq!(flow.zone, Some("Europe/Berlin"));
    }

    #[test]
    fn suggested_layouts_and_zones_exist() {
        for locale in LOCALES {
            assert!(LAYOUTS.iter().any(|l| l.xkb == locale.layout));
            assert!(locale.zone.is_none_or(|zone| zones().any(|z| z == zone)));
        }
    }

    #[test]
    fn computer_names_follow_the_rules() {
        let longest = "a".repeat(63);
        let mut flow = Flow::default();
        for (typed, name) in [
            ("krytis", Some("krytis")),
            (" Anna-Laptop ", Some("anna-laptop")),
            ("7", Some("7")),
            (longest.as_str(), Some(longest.as_str())),
            ("", None),
            ("-a", None),
            ("a-", None),
            ("a b", None),
            ("köket", None),
            ("a.b", None),
            (&"a".repeat(64), None),
        ] {
            flow.name = typed.into();
            assert_eq!(flow.host_name().as_deref(), name, "{typed:?}");
        }
    }

    #[test]
    fn a_cable_leaves_out_the_network_page_unless_it_is_open() {
        let mut flow = Flow::default();
        assert!(flow.questions().contains(&Page::Network));
        flow.page = Page::Network;
        flow.apply(Event::Link(Link::Cable));
        assert!(flow.questions().contains(&Page::Network));
        flow.next();
        assert_eq!(flow.page, Page::Disk);
        flow.back();
        assert_eq!(flow.page, Page::Name);
    }

    #[test]
    fn a_password_that_can_not_be_right_is_not_tried() {
        let mut flow = Flow {
            link: Link::Offline,
            ..Flow::default()
        };
        flow.apply(Event::Networks(vec![Network {
            ssid: "home".into(),
            secured: true,
            signal: 50,
        }]));
        // Only the length matters here.
        let typed =
            |length: u8| -> String { (0..length).map(|n| char::from(n % 10 + 48)).collect() };
        assert!(flow.connect(&typed(8)).is_none(), "nothing picked");
        flow.pick_network("home");
        assert!(flow.connect(&typed(7)).is_none());
        assert!(flow.connect(&typed(64)).is_none());
        let request = flow.connect(&typed(8)).unwrap();
        assert!(!format!("{request:?}").contains(&typed(8)));
        assert!(flow.connect(&typed(8)).is_none(), "already connecting");
    }

    #[test]
    fn leaving_a_network_forgets_it() {
        let mut flow = Flow::default();
        assert!(flow.forget().is_none());
        flow.apply(Event::Link(Link::Wifi {
            ssid: "home".into(),
            internet: true,
        }));
        assert!(matches!(flow.forget(), Some(Request::Forget(ssid)) if ssid == "home"));
        assert_eq!(flow.link, Link::Offline);
    }

    #[test]
    fn installing_needs_consent_for_the_chosen_disk() {
        let mut flow = at_review();
        assert!(flow.install().is_none());
        flow.toggle_consent();
        flow.back();
        flow.choose_disk(DiskId(2));
        flow.next();
        assert!(!flow.consents());
        assert!(flow.install().is_none());
        flow.toggle_consent();
        assert!(matches!(
            flow.install(),
            Some(Request::Install(plan)) if plan.disk == DiskId(2)
        ));
    }

    #[test]
    fn a_disk_that_returns_has_to_be_chosen_again() {
        let mut flow = at_review();
        flow.toggle_consent();
        flow.apply(Event::DiskGone(DiskId(1)));
        flow.apply(Event::Disk(disk(3)));
        assert!(flow.disk_lost);
        assert!(flow.disk().is_none());
        flow.toggle_consent();
        assert!(flow.install().is_none());
    }

    #[test]
    fn consent_ends_when_the_disk_holds_something_else() {
        let mut flow = at_review();
        flow.toggle_consent();
        flow.apply(Event::Disk(disk(1)));
        assert!(flow.plan().is_some());
        flow.apply(Event::Disk(Disk {
            contents: Vec::new(),
            bytes: 1,
            ..disk(1)
        }));
        assert!(flow.plan().is_none());
    }

    #[test]
    fn a_disk_that_does_not_fit_can_not_be_chosen() {
        let mut flow = Flow::default();
        flow.apply(Event::Disk(Disk {
            unusable: Some("Too small".into()),
            ..disk(1)
        }));
        flow.choose_disk(DiskId(1));
        assert!(flow.disk().is_none());
    }

    #[test]
    fn a_new_attempt_needs_a_new_choice() {
        let mut flow = at_review();
        flow.toggle_consent();
        flow.install().unwrap();
        flow.back();
        assert_eq!(flow.page, Page::Installing, "no way back while installing");
        flow.apply(Event::Failed(Failure {
            reason: String::new(),
            disk_changed: true,
            details: String::new(),
        }));
        flow.start_over();
        assert_eq!(flow.page, Page::Welcome);
        assert!(flow.disk().is_none() && !flow.consents());
        assert_eq!(flow.zone, Some("Europe/Oslo"));
    }
}
