# Releases

release-please keeps a release PR open from the Conventional Commits that touch
this tree. Merging it creates `krytis-prompter-v<version>` and a GitHub Release
with a tarball of the built app (§ The tarball); the crate is not published. Krytis
tracks the tag and builds from source, krytis-cachy installs the tarball.

The release tooling serves every app in krytis-apps and lives at the repository
root: `release-please-config.json`, `.release-please-manifest.json`,
`.github/workflows/release.yml`, `publish.yml` and `package.yml` beside it, and
`.github/release-please/` (the versioning
strategy, its runner and tests, and their own `mise.toml`). This page documents it
for all of them.

## Versions

Versions are calendar versions, `<year>.<month>.<n>`: `2026.12.1`, `2026.12.2`,
`2027.1.1`. The month is 1–12 with no leading zero, because Cargo needs SemVer and
SemVer forbids leading zeros. `<n>` counts this app's releases in that month and
restarts at 1 each month. The month is UTC, the same clock as the changelog dates.
The first release from krytis-apps follows `0.1.1`.

release-please has no calendar mode. `.github/release-please/calver.cjs` registers
a `calver` versioning strategy through release-please's public API, and `run.cjs`
drives the public `Manifest` API, as release-please-action does. Commit types
decide whether a release happens, never the version.

A release PR keeps the version it was built with until something rebuilds it. A
PR built in December and merged in January tags `2026.12.n`, which is harmless:
`2027.1.1` still sorts higher. The workflow also runs at 00:05 UTC on the 1st of
each month to rebuild open release PRs.

**No version overrides.** BuildStream's `git_repo` track picks the highest version
tag, not the newest. One release forced above the calendar
(`Release-As: 3000.1.1`) would outrank every later tag in Krytis for good. So
`ignore-pull-request-overrides` is set in the config and in `run.cjs`, the config
has no `release-as`, and Checks fails on any commit in a PR with a `Release-As:`
line.

## Tags in a repository of several apps

`include-component-in-tag` and `separate-pull-requests` give each app its own
tags (`krytis-prompter-v<version>`), its own release PR (branch
`release-please--branches--main--components--krytis-prompter`) and its own GitHub
Release. release-please finds the last release from the tag for the manifest's
version, and counts only commits that touch the app's path. The tags from before
the move, `v0.1.0` and `v0.1.1`, were renamed to `krytis-prompter-v*` when the
history was imported.

## What opens a release PR

Only the commit type counts, by `changelog-sections` in
`release-please-config.json`:

| Type | Changelog section |
|---|---|
| `feat` | Added |
| `fix`, `perf`, `revert` | Fixed |
| `deps` | Dependencies |
| `docs`, `chore`, `ci`, `build`, `test`, `refactor`, `style` | hidden, no release |

A breaking change (`chore!:`) releases even with a hidden type. Tooling changes use
`ci`, `build` or `chore`, never `fix(<tool>)`: a `fix` would release the app and
show up under Fixed.

Renovate types Cargo updates and lock file maintenance `deps` with no scope
(`deps: update rust crate zeroize to v1.9.2`), so they release the app.
`mise run renovate-check --explain` shows each update's type. mise, GitHub Actions,
Dockerfile and npm updates are `chore`.

## The changelog

The changelog records what a release said at that time. `mise run docs-links`
skips it; later path renames must not rewrite release history. release-please
inserts each new entry above the first `## [` heading, so the header has no
`## [Unreleased]` section.

Merge commits are read too. For a PR's merge commit release-please parses the PR
title as the message and the commit's own message as further changes, and
Renovate's automerge commit repeats the change once more, sometimes with another
type (`fix(deps)` for a `deps:` PR). The `dedupe-commits` plugin
(`.github/release-please/dedupe.cjs`) drops a merge commit's entries when the PR's
own commits are listed, adds ` (#N)` to those so each entry links its PR, and then
keeps one entry per type, scope and message. Without it the first release PR
listed one update three times.

## The tarball

`mise run package` packs what `mise run install` installs, plus the licence, as
`krytis-prompter-<version>-linux-x86_64.tar.gz`. It unpacks over `/`. Checks builds
it on every PR, and that artifact is what to try before a release.

It is built on Ubuntu 26.04 and links to the system's GTK 4, gtk4-layer-shell,
gcr-4 and glibc, so it needs those at the same version or newer.

Releases here are immutable, so the tarball has to be on the release before it is
published:

1. release-please tags the merge and creates the release as a draft (`draft` in
   `release-please-config.json`). A draft alone has no tag, hence
   `force-tag-creation`.
2. The tag starts `.github/workflows/publish.yml`. It runs at the tag, not on
   `main`, so the build record names the commit that was built. One job builds,
   with a token that can only read.
3. Another job signs the build record, attaches the tarball and publishes.

If step 2 or 3 fails, the tag exists and the release stays a draft: rerun the failed
jobs of that run. Krytis tracks tags, so it can pick the version up before the
tarball is out.

To check a downloaded tarball:

```sh
gh attestation verify <file> --repo starlit-os/krytis-apps \
    --signer-workflow starlit-os/krytis-apps/.github/workflows/publish.yml \
    --source-ref refs/tags/krytis-prompter-v<version>
```

## The token

A PR or tag made by the default `GITHUB_TOKEN` does not start other workflows, so
the release PR would get no Checks run. The release job mints a GitHub App token
with contents, pull requests and issues write. Issues write is for labels:
release-please finds a merged release PR only by its `autorelease: pending`
label, and marks it `autorelease: tagged` once released. Both labels must exist.

The job runs only on `main`, because the App bypasses the `Release tags` ruleset.
Its private key is in the `release` environment, which only `main` can use. A
repository secret would be readable by a workflow pushed to any branch: Krytis
showed it by reading its tracking key from a throwaway branch
([krytis#2168](https://github.com/starlit-os/krytis/issues/2168)). The job's
`if: github.ref == 'refs/heads/main'` is no gate on its own, since a branch can
change it; the environment's branch policy is. `deployment: false` keeps each run
from writing a deployment record and still enforces the policy.

Create the environment and its branch policy by hand before anything runs the job:
GitHub creates a missing environment on first use, unprotected. `environment:` is
job-level only, and a job that calls a reusable workflow can't carry it.

On a new repository, leave `RELEASE_APP_CLIENT_ID` unset. The job skips until it
is set, so an unprovisioned repository doesn't fail every push to `main`.

The App is `krytis-apps-release`: org-owned, installable only on `starlit-os`,
installed only on this repository, with contents, pull requests and issues write
and no webhook. It does nothing else, so its key is the only one that can create
release tags here. Not `krytis-tracking-bot`: an App's key mints tokens for every
repository the App is installed on, so sharing it would let Krytis's hourly
tracking key tag prompter releases, and a leaked release key write to krytis.
Permissions are per App, too, so the issues write release-please needs would
reach krytis. Not the private `kitten-lily-release` App this tree used in
`kitten-lily/krytis-prompter`: it can only be installed on the account that owns
it.

Provision it in this order. Never pass the private key through an issue, pull
request or chat.

1. In starlit-os's Developer settings, create the App: webhook inactive,
   repository permissions contents, pull requests and issues read and write,
   installable only on this account. Note its client ID and App ID.
2. Generate a private key and keep the `.pem` in the maintainer's password
   manager.
3. Install the App on `starlit-os/krytis-apps` only.
4. Create the labels `autorelease: pending` and `autorelease: tagged`.
5. Create the `release` environment, with deployments limited to the `main`
   branch, then add `RELEASE_APP_PRIVATE_KEY` to it from the file
   (`gh secret set RELEASE_APP_PRIVATE_KEY --env release < <file>.pem`) and
   delete the downloaded file.
6. Create the `Release tags` tag ruleset for `*-v*`, with the App as an
   `always` bypass actor and creation, update, deletion and non-fast-forward
   restricted.
7. Set the repository variable `RELEASE_APP_CLIENT_ID` to the App's client ID.
   Set it last, because it is the workflow's bootstrap guard.

GitHub rejects step 6 with `Actor <app-name> integration must be part of the
ruleset source or owner organization` while the App is not installed. Do
not work around that by creating the ruleset without a bypass: it makes every
release tag impossible.

## Supply chain

`release-please` installs 163 npm packages, and they run next to a token that can
create release tags.

- `.github/release-please/package-lock.json` pins all of them. CI installs with
  `npm ci --ignore-scripts`, so no install script runs.
- Renovate's npm manager covers only that directory. Its updates never auto-merge,
  wait seven days after release, and are left out of lock file maintenance.
- The App tags any merged PR that has the pending label, a release-please branch
  name and a title it can parse, and takes the version from the title. Check the
  title before merging (§ Cutting a release).

`mise -C .github/release-please run test`, from the repository root, installs the same way and runs the
strategy's tests. Checks runs it on every PR.

## Previewing a release

From the repository root, run
`mise -C .github/release-please run release-preview`. It prints the tags the
workflow would create and the release PRs it would open, with their versions and
files, and changes nothing. release-please reads the config, tags and commits from
GitHub, so this previews `main` on GitHub, not the local checkout. The token is
borrowed from `gh`.

## Cutting a release

1. Merge the implementation only after Checks and `mise run live-check` pass.
2. Confirm the release workflow updated the release PR and that Checks ran on it.
3. Run `mise run live-check` on the release PR's head, and note that commit:
   `tested=$(git rev-parse HEAD)`.
4. Check that the title's version is the next calendar version: this month's
   `<year>.<month>.<n+1>`, or `.1` in a new month. If it carries last month,
   rerun the release workflow from the Actions tab to rebuild it, and live-check
   the new head.
5. Right before merging, check whether the app changed on `main` since then. The PR may
   merge while behind `main`:

   ```sh
   git fetch origin
   git diff --stat "$tested"...origin/main -- :/krytis-prompter
   ```

   Add the path of any shared crate the app uses. If this lists program code, build
   files or `Cargo.lock`, merge `main` into the release branch and repeat step 3 on the
   new head. A `feat`, `fix` or `deps` change rebuilds the release PR by itself, but a
   hidden type such as `refactor` doesn't.
6. The maintainer approves and merges the release PR, only at the tested commit:
   `gh pr merge <number> --merge --match-head-commit "$tested"`. It refuses if the PR
   was rebuilt; go back to step 3.
7. Confirm the `krytis-prompter-v<version>` tag points at that merge, and that the
   GitHub Release is published with its tarball (§ The tarball).
8. Another PR can still land between steps 5 and 6, so compare the tag with the tested
   commit before merging Krytis's track PR:

   ```sh
   git fetch origin --tags
   git diff --stat "$tested" krytis-prompter-v<version> -- :/krytis-prompter
   ```

   If it lists program code, build files or `Cargo.lock`, live-check the tag first.

The release is a human gate because this binary enters the keyring unlock path.
