# AGENTS.md

This repository holds Krytis's own desktop apps, one tree per app
([`README.md`](README.md) § Layout). Work happens inside a tree: read that tree's
`AGENTS.md` before changing anything in it, and follow its rules, gates and
checks. They are not repeated here.

## Repository-wide rules

- Fetch `origin`, then create a feature branch and worktree from `origin/main`.
  Never push directly to `main`.
- Commits use Conventional Commits, are signed, and include an AI attribution
  trailer when an AI assistant contributed. A commit touches one app's tree, plus
  repository-wide files if needed. The scope names the app when it helps
  (`fix(krytis-prompter): …`), but release-please decides an app's releases from
  the commits that touch its tree and their type, not from the scope. `feat`,
  `fix`, `perf`, `revert` and `deps` release the app; tooling changes use `ci`,
  `build` or `chore`, never `fix(<tool>)`.
- Never add a `Release-As:` line to a commit or a release-as override anywhere:
  versions are calendar-only, and Krytis tracks the highest tag, so one forced
  version would outrank every later release. Checks fails on such a line.
- Merge commits only. Never squash or rebase a pull request on GitHub.
- The maintainer approves and merges. No WIP pull requests.
- Each tree has its own `Cargo.lock`, `mise.toml` and versions. Do not turn the
  trees into one Cargo workspace or share a lockfile between apps
  ([`README.md`](README.md) § Layout).
- Code shared by apps goes in its own top-level crate, used by path. Each app's
  `lint` and `test` tasks run the crate's checks too, so a change to it is checked
  with every app that uses it.

## Adding an app

1. Create the tree with its own `Cargo.toml`, `Cargo.lock`, `mise.toml`, mise
   tasks, `AGENTS.md`, `README.md` and `CHANGELOG.md`.
2. Add a package entry to `release-please-config.json`, copying
   `krytis-prompter`'s with the new path and component, and its current version
   to `.release-please-manifest.json`. The release workflow needs no change.
3. Add a job for it to `.github/workflows/checks.yml`, with the tree as working
   directory, and one that calls `package.yml`. It needs a `package` task that
   writes `target/package/<app>-<version>-linux-x86_64.tar.gz`; add its C libraries
   to `package.yml`.
4. Add its tag pattern to the `Release tags` ruleset, unless the ruleset already
   covers `refs/tags/*-v*`.
5. List it in [`README.md`](README.md), and its contributing guide in
   [`CONTRIBUTING.md`](CONTRIBUTING.md).
