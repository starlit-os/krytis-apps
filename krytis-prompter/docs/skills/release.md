# Releases

release-plz maintains a release PR from Conventional Commit subjects. Merging
that PR creates `krytis-prompter-v<version>` and a GitHub Release; the crate is
not published and there are no binary assets. krytis tracks the tag and builds from source.

## Tags in a repository of several apps

krytis-apps versions each app on its own (the repository's
[README](../../../README.md#layout)), so
`release-plz.toml` names everything after the package: tags
`krytis-prompter-v<version>`, release PRs from `release-plz-krytis-prompter-*`
branches. release-plz closes outdated release PRs by branch prefix and the
release job acts only on a merged PR whose branch has the prefix, so an app with
the bare default prefix would close another app's release PR. The tags before the
move to krytis-apps were `v0.1.0` and `v0.1.1`. They were renamed when the history
was imported, so release-plz finds the last release through `git_tag_name`.

**Known problem:** release-plz's `git_only` mode opens the git repository at the
Cargo project's directory without searching upward, so it fails in an app tree
with `could not find repository at '…/krytis-prompter'`. Until
[krytis-apps#4](https://github.com/starlit-os/krytis-apps/issues/4) settles the
release tooling, `mise run release-preview`, `release-pr` and `release` fail here.

## What opens a release PR

`release-plz.toml` includes user-visible `feat` and `fix` commits plus explicit
lockfile maintenance. CI, docs and task-only commits do not create a release.
Renovate dependency fixes use `fix(deps)` so they appear in the dependency group.
The first matching changelog parser wins.

## The changelog

The changelog records what a release said at that time. `mise run docs-links`
skips it; later path renames must not rewrite release history. Task scopes listed
in the skip parser must include any new tooling-only task name.

## The token

A PR or tag made by the default `GITHUB_TOKEN` does not start other workflows.
Both release jobs mint a narrowly scoped GitHub App token: the release job writes
contents, and the release-PR job writes contents and pull requests.

On a new repository, leave `RELEASE_APP_CLIENT_ID` unset. The workflow jobs skip
until the app is installed and both that variable and `RELEASE_APP_PRIVATE_KEY`
exist; otherwise every push to `main` would fail at token creation.

The App must belong to `starlit-os` or be installable there. The private
`kitten-lily-release` App this tree used in `kitten-lily/krytis-prompter` can only
be installed on the account that owns it, so it cannot serve this repository. The
candidate is the org's `krytis-tracking-bot` (integration `4895119`, contents and
pull requests write), already installed on selected `starlit-os` repositories.
Provision it in this order:

1. Add `starlit-os/krytis-apps` to the App's installation.
2. Add `RELEASE_APP_PRIVATE_KEY` directly as an Actions secret; never pass the
   private key through an issue, pull request or chat. Actions secrets are
   write-only, so a key that exists only as another repository's secret cannot
   be reused: generate a new key in the App's settings and keep the `.pem` in
   the maintainer's password manager. An App holds several active keys, so a new
   one does not break repositories still using an older key.
3. Set `RELEASE_APP_CLIENT_ID` to the App's client ID. Set this last because it
   is the workflow's bootstrap guard.
4. Create the `Release tags` ruleset for `refs/tags/krytis-prompter-v*` (one
   pattern per app, or `refs/tags/*-v*` for all of them), with the App's
   integration as an `always` bypass actor and creation, update, deletion and
   non-fast-forward restricted.

GitHub rejects step 4 with `Actor <app-name> integration must be part of the
ruleset source or owner organization` while the App is not installed. Do
not work around that by creating the ruleset without a bypass: it makes every
release tag impossible.

## Previewing a release

Fetch tags, then run `mise run release-preview`. It computes the next version and
changelog without writing. The shared repository's tags are the version source;
a stale local tag set gives a false preview.

## Cutting a release

1. Merge the implementation only after Checks and `mise run live-check` pass.
2. Confirm the release workflow updated its release PR and that Checks ran on it.
3. Replace the release PR body's `<sha>` with the exact live-checked head.
4. The maintainer approves and merges the release PR.
5. Confirm the `krytis-prompter-v<version>` tag and GitHub Release point at that
   merge.

The release is a human gate because this binary enters the keyring unlock path.
