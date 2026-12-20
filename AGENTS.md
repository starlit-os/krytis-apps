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
  (`fix(krytis-prompter): …`), but release-plz decides an app's releases from the
  commits that touch its tree, not from the scope.
- Merge commits only. Never squash or rebase a pull request on GitHub.
- The maintainer approves and merges. No WIP pull requests.
- Each tree has its own `Cargo.lock`, `mise.toml` and versions. Do not turn the
  trees into one Cargo workspace or share a lockfile between apps
  ([`README.md`](README.md) § Layout).
- Code shared by apps goes in its own top-level crate, used by path.

## Adding an app

1. Create the tree with its own `Cargo.toml`, `Cargo.lock`, `mise.toml`, mise
   tasks, `AGENTS.md`, `README.md`, `CHANGELOG.md` and `release-plz.toml`. Copy
   `krytis-prompter`'s `release-plz.toml` tag, release name, PR name and branch
   prefix settings with the new package name.
2. Add a job for it to `.github/workflows/checks.yml` and both jobs to
   `.github/workflows/release.yml`, with the tree as working directory.
3. Add its tag pattern to the `Release tags` ruleset.
4. List it in [`README.md`](README.md).
