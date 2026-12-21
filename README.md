# krytis-apps

Desktop apps written for [Krytis](https://github.com/starlit-os/krytis). Each app is
built from source into the Krytis image from its own release tags.

| App | What it is |
|---|---|
| [`krytis-prompter`](krytis-prompter/) | Standalone GTK4 `org.gnome.keyring.SystemPrompter`: the password dialog for keyring unlocks (oo7, gnome-keyring, GCR clients) |

## Layout

One tree per app, each a standalone Cargo package with its own `Cargo.lock`,
`mise.toml`, mise tasks, docs, changelog and `release-plz.toml`. The trees are not
one Cargo workspace. A dependency bump for one app never touches another app's
lockfile, so each app's dependency graph, and the cargo sources Krytis vendors
for it, changes only for that app. That keeps the review of
`krytis-prompter`, which handles secrets, to its own dependencies.

Code shared between apps goes in a crate of its own at the top level, used by
path (`krytis-theme = { path = "../krytis-theme" }`). It is never released on its
own: a change to it reaches an app with that app's next release.

Repository-wide pieces live at the root: `.github/` (CI, release workflow,
Renovate config), this README, `AGENTS.md`, `SECURITY.md` and the license.

## Versions and releases

Each app has its own version and its own tags, `<app>-v<version>` (for example
`krytis-prompter-v0.2.0`), set by release-plz from Conventional Commits. Krytis's
element for an app tracks only that app's tags. An app's tree explains its release
flow in its `docs/skills/release.md`.

release-plz does not yet work in this layout: it expects the Cargo project at the
repository root. The release tooling is open in
[#4](https://github.com/starlit-os/krytis-apps/issues/4); until then nothing is
released from here.

`krytis-prompter` moved here from `kitten-lily/krytis-prompter` with its history,
rewritten into its tree. Its tags `v0.1.0` and `v0.1.1` became
`krytis-prompter-v0.1.0` and `krytis-prompter-v0.1.1`. The rewritten commits carry
no signatures; the original repository keeps the signed ones.

## Working on an app

Work inside the app's tree: `cd krytis-prompter`, `mise trust` once, then the
tree's `README.md` and `CONTRIBUTING.md` explain the tasks and checks.

## License

MIT, see [`LICENSE`](LICENSE). An app's tree may say otherwise in its own `LICENSE`.
