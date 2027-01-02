//! What the pages need from the system, and nothing about how it is done.
//!
//! A backend takes [`Request`]s and answers with [`Event`]s some time later, so the window never
//! waits. This prototype has one backend, [`crate::demo::Demo`]. It makes everything up.

use std::fmt;

use zeroize::Zeroizing;

/// The kernel's number for a disk that was attached (`diskseq`). A disk that is taken out and put
/// back gets a new one, so a choice can't pass to another disk that got the same name in `/dev`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DiskId(pub u64);

#[derive(Clone, Debug, PartialEq)]
pub struct Disk {
    pub id: DiskId,
    pub model: String,
    pub connection: String,
    pub bytes: u64,
    /// What is on it now. Empty for an empty disk.
    pub contents: Vec<Part>,
    /// Why it can't be used, if it can't.
    pub unusable: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub name: String,
    pub bytes: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Network {
    pub ssid: String,
    pub secured: bool,
    /// 0 to 100.
    pub signal: u8,
}

/// The state of the network connection.
#[derive(Clone, Debug, PartialEq)]
pub enum Link {
    /// Waiting to see if there is a cable.
    Checking,
    Cable,
    Offline,
    Connecting(String),
    Wifi {
        ssid: String,
        internet: bool,
    },
}

/// Steps of an installation. The first four follow the phases that `io.systemd.SysInstall`
/// reports. The rest is work that the installer does itself after the copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Keys,
    Partitions,
    Copy,
    StartFiles,
    Settings,
    StartEntry,
}

/// Things that went wrong, but not so that the system can't start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Warning {
    /// The firmware didn't take a start entry.
    StartEntry,
    /// The Wi-Fi connection couldn't be handed over to the installed system.
    WifiHandover,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Failure {
    pub reason: String,
    pub disk_changed: bool,
    pub details: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Computer {
        version: String,
        tpm: bool,
    },
    Link(Link),
    Networks(Vec<Network>),
    /// The network didn't accept the password.
    WrongPassword(String),
    Disk(Disk),
    DiskGone(DiskId),
    Progress {
        step: Step,
        percent: u8,
    },
    Installed(Vec<Warning>),
    Failed(Failure),
    /// A dry run has nothing to turn off. This says what would have happened, and with which plan
    /// the computer would have been installed.
    WouldPower(Power, Option<Plan>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Power {
    Off,
    Restart,
}

/// A password that is wiped when it is dropped, and can't end up in a log through `Debug`.
pub struct Secret(Zeroizing<String>);

impl Secret {
    pub fn new(value: &str) -> Self {
        Self(Zeroizing::new(value.to_owned()))
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(..)")
    }
}

/// Everything an installation needs. Only [`crate::flow::Flow::plan`] makes one, and only with
/// consent for that disk.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub locale: &'static str,
    pub xkb_layout: &'static str,
    pub console_keymap: &'static str,
    pub time_zone: &'static str,
    pub name: String,
    pub wifi: Option<String>,
    pub disk: DiskId,
}

#[derive(Debug)]
pub enum Request {
    Scan,
    Connect {
        ssid: String,
        password: Option<Secret>,
    },
    /// Disconnect, and remove what was saved about the network.
    Forget(
        #[cfg_attr(
            not(test),
            expect(dead_code, reason = "the demo has nothing to forget")
        )]
        String,
    ),
    Install(Plan),
    Power(Power),
}

pub trait Backend {
    fn send(&mut self, request: Request);
    /// Events that are due at `now`, in seconds since the program started.
    fn poll(&mut self, now: f64) -> Vec<Event>;
    /// When to poll again, if something is on its way.
    fn next_due(&self) -> Option<f64>;
}
