// A release-please plugin that drops repeated changelog entries.
//
// krytis-apps merges with merge commits, and release-please reads both sides.
// For a PR's merge commit it parses the PR title as the message and the
// commit's own message as more changes; Renovate's automerge commit repeats the
// change again (`fix(deps): … (#2)` plus a body line), even with a type that
// differs from the PR's (`fix(deps)` for a `deps:` PR, #12). One update came out
// as three entries in the first release PR (#14).
//
// 1. When a PR's own commits are in the list, its merge commit
//    (pullRequest.mergeCommitOid) adds nothing and all its entries go. The
//    PR's commits get ` (#N)` so the entry still links the PR. A squash merge
//    has no other commits, so its one commit stays.
// 2. Of what's left, entries with the same type, scope, breaking flag and
//    message, ignoring a trailing ` (#N)`, count once; the first is kept.
//
// It changes only the notes: whether an app releases, and its version, never
// depend on it. Registered through the public registerPlugin API, like
// calver.cjs. krytis-prompter/docs/skills/release.md § The changelog.
'use strict';

const { registerPlugin } = require('release-please');

const PR_SUFFIX = /\s+\(#\d+\)$/;

function key(commit) {
  const message = commit.bareMessage.trim().replace(PR_SUFFIX, '');
  return [commit.type, commit.scope ?? '', commit.breaking ? '!' : '', message].join('\0');
}

const isMergeCommit = commit => commit.pullRequest?.mergeCommitOid === commit.sha;

function dropMergeCommits(commits) {
  // PRs with at least one commit of their own besides the merge commit.
  const withOwnCommits = new Set(
    commits.filter(c => c.pullRequest && !isMergeCommit(c)).map(c => c.pullRequest.number));
  return commits
    .filter(c => !(isMergeCommit(c) && withOwnCommits.has(c.pullRequest.number)))
    .map(c => {
      if (!c.pullRequest || isMergeCommit(c) || PR_SUFFIX.test(c.bareMessage)) return c;
      return { ...c, bareMessage: `${c.bareMessage} (#${c.pullRequest.number})` };
    });
}

function dedupeCommits(commits) {
  const seen = new Set();
  return dropMergeCommits(commits).filter(commit => {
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
