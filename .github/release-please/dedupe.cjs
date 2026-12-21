// A release-please plugin that drops repeated changelog entries.
//
// krytis-apps merges with merge commits, and release-please reads both sides:
// the PR's own commit and the merge commit. A human merge's message, "Merge
// pull request #N from …", isn't a Conventional Commit and is skipped. Renovate's
// automerge is not: its merge commit carries the PR title, `fix(deps): … (#2)`,
// and repeats it in the body, which release-please splits into a second commit.
// One update came out as three entries in the first release PR (#14).
//
// Entries count as the same when type, scope, breaking flag and message match,
// ignoring a trailing PR reference ` (#N)`. The first is kept: commits arrive
// newest first, so that is the merge commit's, with the PR link. It changes only
// the notes: whether an app releases, and its version, never depend on it.
// Registered through the public registerPlugin API, like calver.cjs.
// krytis-prompter/docs/skills/release.md § The changelog.
'use strict';

const { registerPlugin } = require('release-please');

const PR_SUFFIX = /\s+\(#\d+\)$/;

function key(commit) {
  const message = commit.bareMessage.trim().replace(PR_SUFFIX, '');
  return [commit.type, commit.scope ?? '', commit.breaking ? '!' : '', message].join('\0');
}

function dedupeCommits(commits) {
  const seen = new Set();
  return commits.filter(commit => {
    const k = key(commit);
    if (seen.has(k)) return false;
    seen.add(k);
    return true;
  });
}

// The manifest calls only these three methods on a plugin (manifest.js in
// release-please 17.13.1); ManifestPlugin itself isn't exported.
class DedupeCommits {
  async preconfigure(strategiesByPath) { return strategiesByPath; }
  processCommits(commits) { return dedupeCommits(commits); }
  async run(pullRequests) { return pullRequests; }
}

function register() {
  registerPlugin('dedupe-commits', () => new DedupeCommits());
}

module.exports = { DedupeCommits, dedupeCommits, register };
