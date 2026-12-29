# Continuous integration

## System libraries

Rust tools come from mise, but C libraries belong to the runner image. Checks on
Ubuntu 26.04 install `libgtk-4-dev`, `libgtk4-layer-shell-dev`, `libgcr-4-dev`,
`pkgconf`, `dbus-daemon` and `libgtk-4-bin`. The first four satisfy `pkg-config`
probes from the `-sys` crates; `dbus-daemon` runs the private-bus tests, and
`libgtk-4-bin` has `gtk4-broadwayd` for the startup test. Keep crate feature floors at
or below Ubuntu's GTK 4.22.2 unless the runner changes.

The package names and versions were checked against Ubuntu resolute on
2026-11-03. Recheck the workflow rather than treating this dated inventory as
current forever.

`containers/live-check.Containerfile` installs the same packages on the same
Ubuntu, so that `mise run live-check --container` builds what CI builds. Change
the two together.

## The Rust toolchain

`jdx/mise-action` installs the exact Rust from `mise.toml`. A runner also has a
system Rust, so `mise run toolchain-check` compares `rustc --version` with the
configured pin; a successful `cargo --locked` alone does not prove the intended
toolchain ran.

## Pinning mise

The action version and its `version:` input are both pinned. The action SHA is a
supply-chain boundary; the exact mise version makes `mise.lock` deterministic.
Renovate updates the annotated version in checks and release workflows together.

## Writing the workflow

Use full action SHAs with version comments and least-privilege job permissions.
The multi-task command must be quoted: `run: "mise run lint ::: test"`; unquoted
`:::` followed by a space can be parsed as YAML syntax instead of a scalar.

## Repository settings

What the workflows of every app run under, read with `gh api` on 2026-12-23. They
live in GitHub, not in a file, so a change to one belongs here too. The read
commands take `repos/starlit-os/krytis-apps/` as their prefix.

- **Ruleset "Default"**, on the default branch (`rules/branches/main`): no deletion
  or force push; changes only through a PR, merged with a merge commit, with every
  conversation resolved; `Checks` required, but the branch may be behind `main`
  (below); signed commits; CodeQL results, blocking on errors and on security alerts high or higher.
- **Ruleset "Release tags"** (`rulesets`): `*-v*` tags can't be created, moved or
  deleted, except by the release App ([`release.md`](release.md) § The token).
- **Actions policy** (`actions/permissions`, `actions/permissions/selected-actions`):
  only actions owned by GitHub, plus `jdx/mise-action@*`, each pinned to a full
  commit SHA. **A new third-party action fails until it is added** under Settings →
  Actions → General.
- **Tokens and forks** (`actions/permissions/workflow`,
  `actions/permissions/fork-pr-contributor-approval`): `GITHUB_TOKEN` is read-only by
  default, and workflows can't approve pull requests. Workflows from any external
  contributor's fork wait for approval.
- **CodeQL default setup** (`code-scanning/default-setup`), for Actions and Rust. The
  API that configures it rejects `rust` as an explicit language; without `languages`
  it takes the detected ones, Rust included.
- **Alerts**: secret scanning with push protection, and Dependabot alerts
  (`vulnerability-alerts`: 204 is on, 404 is off). Dependabot security updates are
  off, because Renovate opens the update PRs ([`renovate.md`](renovate.md)
  § Vulnerability alerts).
- **Immutable releases** (`immutable-releases`): a published release's tag and assets
  can't change. `publish.yml` attaches the tarball while the release is a draft
  ([`release.md`](release.md) § The tarball).

**Secrets live only in environments that allow only `main`.** There are no
repository-level Actions secrets: `gh secret list` prints nothing. A workflow pushed
to any branch can read a repository secret, and a job's `if:` on the branch is no
gate, since that branch can change it. Create and protect the environment by hand
before a workflow names it, as was done for the release key
([`release.md`](release.md) § The token).

**A PR last pushed before the code-scanning rule can't merge.** It shows `BLOCKED`
with `Checks` green, because CodeQL never analysed it, and closing and reopening it
doesn't start an analysis. A new push or a new PR from a branch of this repository
does (seen in
[presence-bridge#29](https://github.com/kitten-lily/presence-bridge/pull/29)).

**A PR from a fork can't merge as it is.** CodeQL default setup
[skips pull requests from forks](https://docs.github.com/en/code-security/concepts/code-scanning/setup-types),
so the rule never gets its results, whatever the contributor pushes. After reviewing
the commits, a maintainer pushes them unchanged to a branch here, which keeps their
authorship and signatures, and opens a PR from it that links the original.

**A branch behind `main` can merge** if it has no conflicts. The status check was
strict until 2026-12-24: every merge made Renovate rebase its open PRs and rerun
Checks, and updating a release PR voided its live check. The cost is that two PRs
that pass alone can break `main` together. Checks also runs on every push to `main`,
so look there after merging. A release PR that is behind needs one more look first
([`release.md`](release.md) § Cutting a release).
