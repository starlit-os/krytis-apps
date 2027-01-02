# A graphical installer for krytis-cachy: prototype

Status: design, waiting for review. Nothing is built yet.

The owner asked for a prototype in Rust with [Rune](https://github.com/anomalyco/rune) that starts
in a dry run and can be stepped through. Today's installer is a text script,
`ab/rootfs/usr/libexec/krytis-ab/install` in krytis-cachy. This document calls it "the script".

## What the prototype is for

It should answer three questions:

1. Are these the right pages, in the right order, with the right words?
2. Does Rune work for this: text entry, lists, keyboard use, screen readers, look?
3. What would it cost on the USB drive: size, start time, and drawing without a graphics driver?

It is not an installer yet. **It contains no code that can change a disk, the network or any
system setting.** It starts only with `--dry-run`, and everything it shows is made up. So it is
safe to run on any desktop, as a normal user.

## Pages

| # | Page | Asks | Notes |
|---|---|---|---|
| 1 | Welcome | Language and formats | Shows the version. Stops here without a TPM 2.0 and says where to turn it on. |
| 2 | Keyboard and time | Keyboard layout, time zone | Both are lists with a search field. A field to try the keyboard in. |
| 3 | Wi-Fi | Network, password | Left out with a working cable. Can be skipped, and says what that means: apps come later. |
| 4 | Computer name | Name on the network | Filled in with `krytis`. Same rules as the script. |
| 5 | Disk | The disk to erase | Size, model, connection and what is on it now. Nothing is chosen in advance, even with one disk. The USB drive isn't listed. Disks that are too small are listed with the reason. |
| 6 | Review | Consent | All answers, each with a way back to its page. Names the disk and what is lost. The button is "Erase and install", off until a box is ticked. |
| 7 | Installing | | Progress and the current step. No way back, and no cancel. |
| 8 | Done | Restart | Take out the USB drive. What comes next: the disk is encrypted, then the computer asks for a user name. |
| - | Failed | Start over or turn off | What went wrong in one sentence, whether the disk was already changed, and the details to open. |

Back keeps every answer. Changing the disk unticks the box on the review page. The Wi-Fi password
is never shown in the review, in logs or in the element tree.

The user account stays where it is, at the first start from the disk. Its home folder is made by
systemd-homed on the encrypted partition, which doesn't exist during the installation.

## Dry run

    krytis-installer --dry-run [--scenario NAME] [--speed N]

A "Dry run" mark is always on screen. It opens a small menu to change the scenario and start over,
so that every state can be reached without restarting the program.

| Scenario | Shows |
|---|---|
| `laptop` (default) | Wi-Fi, one empty disk and one with Windows |
| `desktop` | Cable, so no Wi-Fi page, and four disks, one too small |
| `no-tpm` | Stopped on the first page |
| `no-disk` | No suitable disk, and one that appears after a few seconds |
| `no-wifi` | No networks in range |
| `fails-early` | The installation fails before the disk is changed |
| `fails-late` | It fails halfway through the copy |

In every scenario the Wi-Fi password `wrong` is refused. At the end, a dry run shows the answers
that a real installation would have used, with the password left out, instead of restarting.

## How it is built

    ui (Rune)  ->  flow  ->  Backend
                              |- Demo   the scenarios, all of this prototype
                              '- Real   later, not in the prototype

- **`flow`** is plain Rust without Rune: answers, which page comes next, what is still missing.
- **`Backend`** is a trait that takes requests (scan Wi-Fi, connect, list disks, install) and
  sends events back (disk added or removed, connected, progress, failed). The UI never waits.
- **`ui`** has one file per page, and the strings in one place. English only for now.

The events follow systemd's own. `systemd-sysinstall` 263, which the script already uses, also has
a Varlink interface, `io.systemd.SysInstall`:

- `ListCandidateDevices` lists disks with model, size and whether the system fits, and reports
  disks that come and go.
- `Run` reports a phase and a percentage while it installs.

So the demo's progress has the same phases, and the real one needs no parsing of text output.

### Rune

Pinned to `b6370e54`, which Rex Rune uses already, with the same upstream patches for winit, wgpu
and naga. Not Rex Rune's own changes. Rune has no stable version yet, so an update is work each
time. Wayland only, without X11, media and the web parts. It draws on the CPU when there is no
Vulkan driver.

The look is Rosé Pine Moon, like the desktop, with fonts that the image already has. Everything
works with the keyboard alone, in a window of 800 x 600 and up.

### Where it lives

A tree of its own in krytis-apps, `krytis-installer/`, with its own lock file as its rules ask.
krytis-cachy can later take a released file, as it does for krytis-prompter. Until the owner
decides to keep it, it stays on a local branch: no release setup, no CI job.

## Checks

- Tests for `flow`: the order of pages in each scenario, names, going back, and that consent is
  lost when the disk changes.
- Tests in Rune's headless window: walk through each scenario with the keyboard only, and check
  that installing is impossible without a disk and consent, and that the password isn't in the
  element tree.
- A picture of every page, looked at, at 800 x 600 and 1920 x 1080.
- Size of the program, time to the first frame, and memory, also without a graphics driver.

## Later, if the owner wants to go on

Not in the prototype, but the design shouldn't block it:

1. **On the drive:** `krytis-ab-install.service` starts Umbriel with only the installer in it. No
   second compositor is needed. The script stays as the fallback when graphics don't start.
2. **Two processes:** the window runs without rights. A small root helper does what the script does
   now, and accepts only the requests above. It checks the disk again just before it erases it
   (still the same disk, not the USB drive).
3. **The rest of the script** moves into that helper: shim and the start files, the Wi-Fi hand-over
   sealed to the TPM, and the firmware's start entries.
4. The keyboard layout has to change in the compositor as soon as it is chosen, or the Wi-Fi
   password is typed with the wrong one.

## Questions for the review

1. Is the page order right? The keyboard comes before the Wi-Fi password on purpose.
2. Is a ticked box plus a button that names the disk enough consent, or should it ask once more?
3. Is anything from the script, or from the tests on the laptop, missing?
4. Is Varlink a sound base for the real backend, given that the script has to work around
   `systemd-sysinstall` in several places?
5. Is the prototype too big? `--speed` and some scenarios could go.
