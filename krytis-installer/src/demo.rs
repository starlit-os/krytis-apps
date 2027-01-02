//! A backend that makes everything up. It reads nothing from this computer and changes nothing.

use crate::backend::{
    Backend, Disk, DiskId, Event, Failure, Link, Network, Part, Plan, Request, Step, Warning,
};

/// The password that every network refuses.
pub const REFUSED_PASSWORD: &str = "wrongwrong";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scenario {
    Laptop,
    NoTpm,
    NoDisk,
    FailsEarly,
    FailsLate,
    Warnings,
}

impl Scenario {
    pub const ALL: [(Scenario, &'static str, &'static str); 6] = [
        (Scenario::Laptop, "laptop", "Everything works"),
        (Scenario::NoTpm, "no-tpm", "No TPM 2.0"),
        (Scenario::NoDisk, "no-disk", "No disk at first"),
        (
            Scenario::FailsEarly,
            "fails-early",
            "Fails before the disk is changed",
        ),
        (
            Scenario::FailsLate,
            "fails-late",
            "Fails halfway through the copy",
        ),
        (Scenario::Warnings, "warnings", "Installs, with warnings"),
    ];

    pub fn named(name: &str) -> Option<Scenario> {
        Self::ALL.iter().find(|s| s.1 == name).map(|s| s.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Setup {
    pub scenario: Scenario,
    /// A cable with a working connection.
    pub cable: bool,
    /// Wi-Fi networks in range.
    pub networks: bool,
}

impl Default for Setup {
    fn default() -> Self {
        Setup {
            scenario: Scenario::Laptop,
            cable: false,
            networks: true,
        }
    }
}

pub struct Demo {
    pub setup: Setup,
    started: bool,
    requests: Vec<Request>,
    unplug: Option<Disk>,
    /// Events with the time they are due, in no order.
    coming: Vec<(f64, Event)>,
    next_disk: u64,
    plan: Option<Plan>,
}

const GB: u64 = 1_000_000_000;

impl Demo {
    pub fn new(setup: Setup) -> Demo {
        Demo {
            setup,
            started: false,
            requests: Vec::new(),
            unplug: None,
            coming: Vec::new(),
            next_disk: 1,
            plan: None,
        }
    }

    /// Takes a disk out, and puts it back a few seconds later.
    pub fn unplug(&mut self, disk: Disk) {
        self.unplug = Some(disk);
    }

    fn start(&mut self, now: f64) {
        let tpm = self.setup.scenario != Scenario::NoTpm;
        self.at(
            now,
            Event::Computer {
                version: "2027.01".into(),
                tpm,
            },
        );
        // The real check waits up to 15 seconds for a cable.
        let link = if self.setup.cable {
            Link::Cable
        } else {
            Link::Offline
        };
        self.at(now + 6.0, Event::Link(link));
        self.at(now + 8.0, Event::Networks(self.networks()));
        if self.setup.scenario == Scenario::NoDisk {
            let disk = self.portable_disk();
            self.at(now + 20.0, Event::Disk(disk));
        } else {
            for disk in [self.windows_disk(), self.empty_disk(), self.small_disk()] {
                self.at(now, Event::Disk(disk));
            }
        }
    }

    fn at(&mut self, due: f64, event: Event) {
        self.coming.push((due, event));
    }

    fn networks(&self) -> Vec<Network> {
        let network = |ssid: &str, secured, signal| Network {
            ssid: ssid.into(),
            secured,
            signal,
        };
        if self.setup.networks {
            vec![
                network("Björkhaga", true, 88),
                network("Björkhaga gäst", false, 84),
                network("TP-Link_4C7A", true, 41),
                network("Hotellet", false, 23),
            ]
        } else {
            Vec::new()
        }
    }

    fn disk(&mut self, model: &str, connection: &str, gb: u64, contents: &[(&str, u64)]) -> Disk {
        let id = DiskId(self.next_disk);
        self.next_disk += 1;
        Disk {
            id,
            model: model.into(),
            connection: connection.into(),
            bytes: gb * GB,
            contents: contents
                .iter()
                .map(|(name, gb)| Part {
                    name: (*name).into(),
                    bytes: gb * GB,
                })
                .collect(),
            unusable: None,
        }
    }

    fn windows_disk(&mut self) -> Disk {
        self.disk(
            "Samsung SSD 990 PRO",
            "Built in, NVMe",
            1000,
            &[("Windows", 640), ("Data", 330), ("Recovery", 30)],
        )
    }

    fn empty_disk(&mut self) -> Disk {
        self.disk("WD Blue SA510", "Built in, SATA", 500, &[])
    }

    fn small_disk(&mut self) -> Disk {
        Disk {
            unusable: Some("Too small. krytis needs 24 GB.".into()),
            ..self.disk("Generic SD card", "Card reader", 16, &[("Photos", 16)])
        }
    }

    fn portable_disk(&mut self) -> Disk {
        self.disk("SanDisk Extreme 55AE", "USB", 1000, &[("Backup", 1000)])
    }

    fn handle(&mut self, now: f64, request: Request) {
        match request {
            Request::Scan => {
                self.coming
                    .retain(|(_, e)| !matches!(e, Event::Networks(_)));
                self.at(now + 2.0, Event::Networks(self.networks()));
            }
            Request::Connect { ssid, password } => {
                let refused = password.is_some_and(|p| p.expose() == REFUSED_PASSWORD);
                let event = if refused {
                    Event::WrongPassword(ssid)
                } else {
                    // A network that wants a sign-in on a web page first.
                    let internet = ssid != "Hotellet";
                    Event::Link(Link::Wifi { ssid, internet })
                };
                self.at(now + 2.0, event);
            }
            Request::Forget(_) => self.coming.retain(|(_, e)| !matches!(e, Event::Link(_))),
            Request::Install(plan) => {
                self.plan = Some(plan);
                self.install(now);
            }
            Request::Power(power) => {
                let plan = self.plan.take();
                self.at(now, Event::WouldPower(power, plan));
            }
        }
    }

    fn install(&mut self, now: f64) {
        // Seconds, and the percentage of the whole when the step is finished.
        let steps = [
            (Step::Keys, 0.8, 4),
            (Step::Partitions, 1.2, 10),
            (Step::Copy, 8.0, 88),
            (Step::StartFiles, 0.8, 93),
            (Step::Settings, 0.8, 97),
            (Step::StartEntry, 0.6, 100),
        ];
        let (mut time, mut percent) = (now, 0);
        for (step, seconds, end) in steps {
            if self.setup.scenario == Scenario::FailsEarly && step == Step::Partitions {
                self.at(
                    time,
                    Event::Failed(Failure {
                        reason: "The TPM did not accept the key for the disk.".into(),
                        disk_changed: false,
                        details: "encrypt_credentials: Failed to seal to TPM2: State not \
                                  recoverable\nio.systemd.SysInstall.Run: exit status 1"
                            .into(),
                    }),
                );
                return;
            }
            for p in percent..=end {
                let part = f64::from(p - percent) / f64::from(end - percent);
                let due = time + part * seconds;
                if self.setup.scenario == Scenario::FailsLate && p > 47 {
                    self.at(
                        due,
                        Event::Failed(Failure {
                            reason: "The disk stopped answering while the system was copied."
                                .into(),
                            disk_changed: true,
                            details: "install_partitions: Failed to write to partition 2: \
                                      Input/output error\nio.systemd.SysInstall.Run: exit status 1"
                                .into(),
                        }),
                    );
                    return;
                }
                self.at(due, Event::Progress { step, percent: p });
            }
            time += seconds;
            percent = end;
        }
        let warnings = if self.setup.scenario == Scenario::Warnings {
            vec![Warning::StartEntry, Warning::WifiHandover]
        } else {
            Vec::new()
        };
        self.at(time, Event::Installed(warnings));
    }
}

impl Backend for Demo {
    fn send(&mut self, request: Request) {
        self.requests.push(request);
    }

    fn poll(&mut self, now: f64) -> Vec<Event> {
        if !self.started {
            self.started = true;
            self.start(now);
        }
        for request in std::mem::take(&mut self.requests) {
            self.handle(now, request);
        }
        if let Some(disk) = self.unplug.take() {
            self.at(now, Event::DiskGone(disk.id));
            let id = DiskId(self.next_disk);
            self.next_disk += 1;
            self.at(now + 4.0, Event::Disk(Disk { id, ..disk }));
        }
        let (mut due, later): (Vec<_>, Vec<_>) =
            self.coming.drain(..).partition(|(at, _)| *at <= now);
        self.coming = later;
        due.sort_by(|a, b| a.0.total_cmp(&b.0));
        due.into_iter().map(|(_, event)| event).collect()
    }

    fn next_due(&self) -> Option<f64> {
        self.coming.iter().map(|(at, _)| *at).min_by(f64::total_cmp)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_disk_that_returns_is_another_disk() {
        let mut demo = Demo::new(Setup::default());
        let first = |events: Vec<Event>| {
            events.into_iter().find_map(|e| match e {
                Event::Disk(disk) => Some(disk),
                _ => None,
            })
        };
        let disk = first(demo.poll(0.0)).unwrap();
        demo.unplug(disk.clone());
        assert!(demo.poll(1.0).contains(&Event::DiskGone(disk.id)));
        let returned = first(demo.poll(5.0)).unwrap();
        assert_eq!(returned.model, disk.model);
        assert_ne!(returned.id, disk.id);
    }
}
