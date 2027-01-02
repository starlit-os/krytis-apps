# krytis-apps

Desktop apps written for [Krytis](https://github.com/starlit-os/krytis). Each app is
built from source into the Krytis image from its own release tags. Each release also
has a tarball of the built app, which krytis-cachy installs.

| App | What it is |
|---|---|
| [`krytis-prompter`](krytis-prompter/) | Standalone GTK4 `org.gnome.keyring.SystemPrompter`: the password dialog for keyring unlocks (oo7, gnome-keyring, GCR clients) |

[`krytis-installer`](krytis-installer/) is a prototype of a graphical installer for
krytis-cachy. It only does dry runs, and it isn't released.

## Layout

One tree per app, each a standalone Cargo package with its own `Cargo.lock`,
`mise.toml`, mise tasks, docs and changelog. The trees are not
one Cargo workspace. A dependency bump for one app never touches another app's
lockfile, so each app's dependency graph, and the cargo sources Krytis vendors
for it, changes only for that app. That keeps the review of
`krytis-prompter`, which handles secrets, to its own dependencies.

Code shared between apps goes in a crate of its own at the top level, used by
path (`krytis-theme = { path = "../krytis-theme" }`). It is never released on its
own: a change to it reaches an app with that app's next release.

| Shared crate | What it is |
|---|---|
| [`krytis-theme`](krytis-theme/) | Noctalia's look for GTK 4 apps: reads its settings and builds the CSS |

It has its own `Cargo.lock` for its own checks. Each app that uses it runs its lint
and tests as part of `mise run lint ::: test`.

Repository-wide pieces live at the root: `.github/` (CI, the release workflow
and its tooling in `.github/release-please/`, Renovate config), the release-please
config and manifest, this README, `AGENTS.md`, `CONTRIBUTING.md`, `SECURITY.md` and
the license.

## Versions and releases

Each app has its own version and its own tags, `<app>-v<version>`. Versions are
calendar versions, `<year>.<month>.<n>`: the nth release of that app in that month,
UTC (`krytis-prompter-v2026.12.1`, then `-v2026.12.2`, then `-v2027.1.1`).
release-please keeps a release PR open per app, from the Conventional Commits
that touch its tree; merging it tags the release. Krytis's element for an app
tracks only that app's tags. `krytis-prompter`'s
[`docs/skills/release.md`](krytis-prompter/docs/skills/release.md) explains the
flow, which every app shares.

`krytis-prompter` moved here from `kitten-lily/krytis-prompter` with its history,
rewritten into its tree. Its tags `v0.1.0` and `v0.1.1` became
`krytis-prompter-v0.1.0` and `krytis-prompter-v0.1.1`. The rewritten commits carry
no signatures; the original repository keeps the signed ones.

## Working on an app

Work inside the app's tree: `cd krytis-prompter`, `mise trust` once, then the
tree's `README.md` and `CONTRIBUTING.md` explain the tasks and checks.

## License

MIT, see [`LICENSE`](LICENSE). An app's tree may say otherwise in its own `LICENSE`.
