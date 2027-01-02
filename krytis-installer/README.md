# krytis-installer

A prototype of a graphical installer for krytis-cachy. It can't install anything: it starts only
as a dry run, and everything it shows is made up.

    mise run dry-run
    mise run dry-run --scenario fails-late

The "Dry run" button in the window changes the scenario. `--help` lists them. What it does and why
is in [docs/design.md](docs/design.md).

Debug builds can draw any state to a file: `--dry-run --list-scenes`, then
`--dry-run --scene review --settle --snap review.png --size 800x600`.
