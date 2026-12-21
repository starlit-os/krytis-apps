'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const { getPluginTypes } = require('release-please');
const { dedupeCommits, register } = require('./dedupe.cjs');

const pr = (number, mergeCommitOid) => ({ number, mergeCommitOid });
const commit = (sha, type, scope, bareMessage, pullRequest, breaking = false) =>
  ({ sha, type, scope, bareMessage, pullRequest, breaking, notes: [], references: [] });
const show = out => out.map(c => `${c.sha} ${c.type}${c.scope ? `(${c.scope})` : ''}: ${c.bareMessage}`);

test('a Renovate automerge counts once, with the PR link (#14)', () => {
  // As release-please parsed them on main: the merge commit twice (its PR
  // title, then its message), then the PR's own commit.
  const p2 = pr(2, '9167afc');
  const out = dedupeCommits([
    commit('9167afc', 'fix', 'deps', 'update rust crate zeroize to v1.9.2 (#2)', p2),
    commit('9167afc', 'fix', 'deps', 'update rust crate zeroize to v1.9.2', p2),
    commit('b4e48c8', 'fix', 'deps', 'update rust crate zeroize to v1.9.2', p2),
  ]);
  assert.deepEqual(show(out), ['b4e48c8 fix(deps): update rust crate zeroize to v1.9.2 (#2)']);
});

test('a merge commit typed differently from its PR still goes (#12)', () => {
  const p12 = pr(12, 'b0caeff');
  const out = dedupeCommits([
    commit('b0caeff', 'deps', null, 'update rust crate gtk4-layer-shell to 0.9', p12),
    commit('b0caeff', 'fix', 'deps', 'update rust crate gtk4-layer-shell to 0.9 (#12)', p12),
    commit('b93cb9c', 'deps', null, 'update rust crate gtk4-layer-shell to 0.9', p12),
  ]);
  assert.deepEqual(show(out), ['b93cb9c deps: update rust crate gtk4-layer-shell to 0.9 (#12)']);
});

test('a PR with several commits keeps each, and a squash merge keeps its one', () => {
  const p20 = pr(20, 'm20');
  const out = dedupeCommits([
    commit('m20', 'feat', null, 'add a theme picker', p20),
    commit('a', 'feat', 'ui', 'add a theme picker', p20),
    commit('b', 'fix', 'ui', 'keep the entry focused', p20),
    commit('s21', 'fix', null, 'exit when idle (#21)', pr(21, 's21')),
  ]);
  assert.deepEqual(show(out), [
    'a feat(ui): add a theme picker (#20)',
    'b fix(ui): keep the entry focused (#20)',
    's21 fix: exit when idle (#21)',
  ]);
});

test('different changes stay', () => {
  const out = dedupeCommits([
    commit('a', 'feat', null, 'add a theme'),
    commit('b', 'fix', null, 'add a theme'),
    commit('c', 'fix', 'ui', 'add a theme'),
    commit('d', 'fix', 'ui', 'add a theme', undefined, true),
    commit('e', 'deps', null, 'update rust crate zbus to v6.1.0'),
  ]);
  assert.equal(out.length, 5);
});

test('register() adds the dedupe-commits plugin', () => {
  register();
  assert.ok(getPluginTypes().includes('dedupe-commits'));
});
