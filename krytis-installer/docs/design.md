# A graphical installer for krytis-cachy: prototype

Status: reviewed, and built as a dry run. It can't install anything.

The owner asked for a prototype in Rust with [Rune](https://github.com/anomalyco/rune) that starts
in a dry run and can be stepped through. Today's installer is a text script,
`ab/rootfs/usr/libexec/krytis-ab/install` in krytis-cachy. This document calls it "the script".

## What the prototype is for

It should answer three questions:

1. Are these the right pages, in the right order, with the right words?
2. Does Rune work for this: text entry, lists, keyboard use, look?
3. What would it cost on the USB drive: size, start time, and drawing without a graphics driver?

**It contains no code that can change a disk, the network or any system setting.** It starts only
with `--dry-run`, and everything it shows is made up. So it is safe to run on any desktop, as a
normal user. `clippy.toml` refuses the standard library's ways to write files, start programs and
open sockets.

## Pages

| # | Page | Asks | Notes |
|---|---|---|---|
| 1 | Language | Language and formats | Stops here without a TPM 2.0, and says where to turn it on. |
| 2 | Keyboard and time | Keyboard layout, time zone | Lists with a search field. The language suggests both, except a time zone for the United States, which has several. |
| 3 | Computer name | Name on the network | Filled in with `krytis`. Same rules as the script. Shows the name in lowercase when it was typed with capitals. |
| 4 | Network | Network, password | Left out with a working cable. Can be skipped. |
| 5 | Disk | The disk to erase | Nothing is chosen in advance, even with one disk. The USB drive isn't listed. Disks that are too small are listed with the reason. |
| 6 | Review | Consent | All answers, each with a way back. The disk as it is and as it becomes. |
| 7 | Installing | | Progress and the current step. No way back, and no cancel. |
| 8 | Done | Restart | Restart first, then take out the USB drive as soon as the screen goes dark. Has room for warnings. |
| - | Failed | Start over or turn off | What went wrong, whether the disk was already changed, and the details to open. |

The TPM is checked first, so nobody answers questions for nothing. The keyboard comes before the
Wi-Fi password, so the password isn't typed with the wrong layout. The network comes late, because
the check for a cable takes up to 15 seconds and can run meanwhile.

Back keeps every answer. The user account stays where it is, at the first start from the disk. Its
home folder is made by systemd-homed on the encrypted partition, which doesn't exist during the
installation.

### Network

The page has a state for each of these: checking for a cable, connected by cable, searching, no
networks, a list, connecting, password refused, connected, and connected without an answer from the
internet.

- Open networks need no password. Others need 8 to 63 characters, and the page checks that.
- "Use another network" disconnects and forgets the old one, so that it isn't carried over to the
  installed system.
- After starting over, the page shows the connection that is already there.
- The password is kept in a type that wipes itself and hides its value in `Debug`. It is dropped as
  soon as the connection is up, and when the page is left. It is never in the review, in logs or in
  the element tree.
- Left out on purpose: company networks (802.1X), WEP and hidden networks.

### Consent

The disk is chosen and agreed to by its `diskseq`, the kernel's number for that disk on that
connection, and not by its name in `/dev`. A disk that disappears and returns has to be chosen
again. Another disk, or another attempt, needs a new consent.

Consent is a box and then a button. The box names the disk, its size and what is lost. The button
is off until the box is ticked, doesn't get the focus by itself, and Return doesn't press it.

### Done, with warnings

Two things can go wrong without stopping the system from starting: the firmware refuses the start
entry, or the Wi-Fi password can't be handed over. The page then says what to do about it. It also
says that the recovery key is made at the first start and can't be shown yet (KC-31).

## Dry run

    krytis-installer --dry-run [--scenario NAME]

A "Dry run" button is always on screen. It opens a menu to choose a scenario and start over, so
that every state can be reached without restarting the program.

| Scenario | Shows |
|---|---|
| `laptop` (default) | Everything works. One disk with Windows, one empty, one too small |
| `no-tpm` | Stopped on the first page |
| `no-disk` | No disk, and one that appears after 20 seconds |
| `fails-early` | The installation fails before the disk is changed |
| `fails-late` | It fails halfway through the copy |
| `warnings` | It installs, with both warnings |

The menu also has switches for a network cable and for Wi-Fi networks in range, and a button that
unplugs the chosen disk for a moment. The network "Hotellet" has no internet. Every network refuses
the password `wrongwrong`. "Turn off" and "Restart" only say what they would have done.

## How it is built

    ui (Rune)  ->  flow  ->  Backend
                              |- Demo   the scenarios, all of this prototype
                              '- Real   later, in a program of its own

- **`flow`** is plain Rust without Rune: answers, which page comes next, what is still missing.
  Only `flow` can make an installation plan, and only with consent for that disk.
- **`Backend`** is a trait that takes requests (search, connect, forget, install) and sends events
  back (disk added or removed, connected, progress, failed). The window never waits.
- **`ui`** draws it, and holds the words except what a backend reports. English only for now.

The steps of the installation follow the phases of `io.systemd.SysInstall`, the Varlink interface
of `systemd-sysinstall` 263, which the script already uses. After the copy come steps of our own.

### Rune

Pinned to `b6370e54`, which Rex Rune uses already, with Rune's own changes to winit, wgpu,
wgpu-hal, naga and parley_engine. Not Rex Rune's changes. Rune has no stable version yet, so an
update is work each time. The default features are off and the ones in use are named in
`Cargo.toml`: turning off the defaults also turns off the accessibility tree and drawing on the
CPU.

The look is Rosé Pine Moon, like the desktop, with fonts that the image already has. Everything
works with the keyboard alone, in a window of 800 x 600 and up.

The keyboard list shows the desktop's layouts (XKB), and the console keymap follows from the
choice. There is no field to try the layout in: a dry run doesn't change the layout, so the field
would show the wrong thing.

### Where it lives

A tree of its own in krytis-apps, `krytis-installer/`, with its own lock file as its rules ask.
CI lints and tests it. It isn't in `release-please-config.json`, so it has no releases: a program
that can't install anything isn't worth one. Later, krytis-cachy can take a released file, as it
does for krytis-prompter.

## Checks

- Tests for `flow`: names, page order, going back, and when consent is lost.
- Tests in Rune's window without a screen, with the keyboard only: a whole installation, that
  Return alone never erases a disk, that the password isn't in the element tree, and that the power
  buttons do nothing.
- A picture of every state at 800 x 600, looked at: `--list-scenes`, then
  `--scene NAME --snap FILE`.

## Measured

On the owner's desktop (melog), release build, started from a warm disk cache, in a compositor
without a screen. A USB drive and a slow laptop will take longer.

| | With the graphics card | Without a Vulkan driver |
|---|---|---|
| Time to the first frame | 12 to 15 ms | 17 to 18 ms |
| Memory | 68 MB | 93 to 115 MB |

The program is 34 MB, and 11 MB when compressed. Without a Vulkan driver Rune draws on the CPU, and
the pages look the same. A release build takes 5 minutes from nothing.

## Later, if the owner wants to go on

Not in the prototype. A real installer needs these:

**Two processes.** The window runs without rights. A small root helper does what the script does
now.

- It receives the consent together with the disk's identity, and checks both again just before it
  erases. Varlink's `Run` asks for no confirmation.
- It owns the installation, and finishes it even if the window closes or crashes.
- It is not part of normal builds, and refuses to run without `krytis.installer` on the kernel
  command line. The program would otherwise land on every installed system.

**systemd's Varlink interface**, and what it doesn't do:

- Its list of disks needs our own filters: 24 GB or more, not the USB drive, not read-only, not
  zram. It doesn't say what is on a disk, so that has to be read separately.
- Call `Run` with `variables: false`, and write language, keyboard and time zone to the live `/etc`
  first.
- It knows nothing about the steps after the copy: shim and the start files, the Wi-Fi hand-over
  sealed to the TPM, and the firmware's start entries. They need their own progress.

**On the drive:**

- `krytis-ab-install.service` starts Umbriel with only the installer in it. Nobody has tried it as
  root without a graphics driver there.
- The text installer gets its own entry in the boot menu. A black screen doesn't count as a failed
  start, so nothing can switch over by itself.
- The keyboard layout changes in the compositor as soon as it is chosen.
- Sleep is blocked. Closing the lid on battery would otherwise suspend halfway.
- NetworkManager is used over D-Bus, not with the password on a command line.

**A security key to unlock the disk** can't be added by the installer. The encrypted partition
doesn't exist yet: the first start from the disk makes it, in the initramfs, together with its TPM
and recovery keys. The place for it is the first sign-in, next to showing the recovery key (KC-31).
The installer could ask whether you want one, and hand that over like the other answers.

**Gaps:** the image has no screen reader, and the VM tests can't use a window yet.
