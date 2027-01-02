//! A prototype of a graphical installer for krytis-cachy. It runs as a dry run only: everything
//! it shows is made up, and there is no code in it that changes a disk, a network or a setting.

#![forbid(unsafe_code)]

mod backend;
mod demo;
mod flow;
mod ui;

use std::process::ExitCode;

use demo::{Scenario, Setup};

const USAGE: &str = "\
Usage: krytis-installer --dry-run [--scenario NAME]

Steps through an installation of krytis-cachy. Everything is made up, and nothing is changed.

Scenarios:
";

struct Args {
    dry_run: bool,
    help: bool,
    setup: Setup,
    /// Flags for Rune's own tools, such as --snap.
    rest: Vec<String>,
}

fn parse(args: impl IntoIterator<Item = String>) -> Result<Args, String> {
    let mut parsed = Args {
        dry_run: false,
        help: false,
        setup: Setup::default(),
        rest: Vec::new(),
    };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--dry-run" => parsed.dry_run = true,
            "--help" | "-h" => parsed.help = true,
            "--scenario" => {
                let name = args.next().ok_or("--scenario needs a name")?;
                parsed.setup.scenario =
                    Scenario::named(&name).ok_or(format!("There is no scenario \"{name}\""))?;
            }
            _ if cfg!(any(debug_assertions, feature = "tooling")) => parsed.rest.push(arg),
            _ => return Err(format!("Unknown option {arg}")),
        }
    }
    Ok(parsed)
}

fn main() -> ExitCode {
    let args = match parse(std::env::args().skip(1)) {
        Ok(args) => args,
        Err(message) => {
            eprintln!("{message}\nTry --help.");
            return ExitCode::from(2);
        }
    };
    if args.help {
        print!("{USAGE}");
        for (_, name, note) in Scenario::ALL {
            println!("  {name:<12} {note}");
        }
        return ExitCode::SUCCESS;
    }
    if !args.dry_run {
        eprintln!("This is a prototype that can't install anything. Start it with --dry-run.");
        return ExitCode::from(2);
    }
    ui::run(args.setup, args.rest);
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(line: &str) -> Result<Args, String> {
        parse(line.split_whitespace().map(String::from))
    }

    #[test]
    fn a_dry_run_has_to_be_asked_for() {
        assert!(!args("").unwrap().dry_run);
        assert!(!args("--scenario laptop").unwrap().dry_run);
        assert!(args("--dry-run").unwrap().dry_run);
    }

    #[test]
    fn scenarios_go_by_name() {
        let setup = args("--dry-run --scenario fails-late").unwrap().setup;
        assert_eq!(setup.scenario, Scenario::FailsLate);
        assert!(args("--scenario nope").is_err());
        assert!(args("--scenario").is_err());
    }
}
