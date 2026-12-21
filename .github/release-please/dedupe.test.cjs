'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const { getPluginTypes } = require('release-please');
const { dedupeCommits, register } = require('./dedupe.cjs');

const commit = (sha, type, scope, bareMessage, breaking = false) =>
  ({ sha, type, scope, bareMessage, breaking, notes: [], references: [] });

test('a Renovate automerge counts once, with the PR link (#14)', () => {
  // As release-please parsed them: the merge commit's subject, its body line,
  // then the PR's own commit.
  const out = dedupeCommits([
    commit('9167afc', 'fix', 'deps', 'update rust crate zeroize to v1.9.2 (#2)'),
    commit('9167afc', 'fix', 'deps', 'update rust crate zeroize to v1.9.2'),
    commit('b4e48c8', 'fix', 'deps', 'update rust crate zeroize to v1.9.2'),
  ]);
  assert.deepEqual(out.map(c => [c.sha, c.bareMessage]),
    [['9167afc', 'update rust crate zeroize to v1.9.2 (#2)']]);
});

test('different changes stay', () => {
  const out = dedupeCommits([
    commit('a', 'feat', null, 'add a theme'),
    commit('b', 'fix', null, 'add a theme'),
    commit('c', 'fix', 'ui', 'add a theme'),
    commit('d', 'fix', 'ui', 'add a theme', true),
    commit('e', 'deps', null, 'update rust crate zbus to v6.1.0'),
  ]);
  assert.equal(out.length, 5);
});

test('register() adds the dedupe-commits plugin', () => {
  register();
  assert.ok(getPluginTypes().includes('dedupe-commits'));
});
