'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const { getVersioningStrategyTypes } = require('release-please');
const { CalVer, CalVerUpdate, register } = require('./calver.cjs');

// release-please's Version isn't a public export. CalVerUpdate only relies on its
// major/minor/patch fields and its (major, minor, patch) constructor, so this stands in.
class Version {
  constructor(major, minor, patch) { Object.assign(this, { major, minor, patch }); }
  static parse(s) { return new Version(...s.split('.').map(Number)); }
  compare(o) { return this.major - o.major || this.minor - o.minor || this.patch - o.patch; }
  toString() { return `${this.major}.${this.minor}.${this.patch}`; }
}

const at = iso => new Date(iso);
const v = s => Version.parse(s);
const bump = (iso, from) => new CalVerUpdate(at(iso)).bump(v(from)).toString();

test('the same month counts up', () => {
  assert.equal(bump('2026-12-21T12:00:00Z', '2026.12.1'), '2026.12.2');
  assert.equal(bump('2026-12-21T12:00:00Z', '2026.12.9'), '2026.12.10');
});

test('a new month starts at 1', () => {
  assert.equal(bump('2027-02-01T00:05:00Z', '2027.1.4'), '2027.2.1');
});

test('a new year starts at <year>.1.1', () => {
  assert.equal(bump('2027-01-01T00:05:00Z', '2026.12.3'), '2027.1.1');
});

test('the first calendar release after 0.1.1', () => {
  assert.equal(bump('2026-12-21T12:00:00Z', '0.1.1'), '2026.12.1');
});

test('the month is UTC, not local time', () => {
  // 23:30 UTC on 31 December is already January in Stockholm; it is still December here.
  assert.equal(bump('2026-12-31T23:30:00Z', '2026.12.1'), '2026.12.2');
});

test('versions sort as SemVer across the switch', () => {
  const sorted = ['2027.1.1', '0.1.1', '2026.12.10', '2026.12.9'].map(v)
    .sort((a, b) => a.compare(b)).map(String);
  assert.deepEqual(sorted, ['0.1.1', '2026.12.9', '2026.12.10', '2027.1.1']);
});

test('the strategy ignores commit types: any release is the next calendar version', async () => {
  const strategy = new CalVer(at('2026-12-21T12:00:00Z'));
  assert.equal((await strategy.bump(v('2026.12.1'), [])).toString(), '2026.12.2');
});

test('register() makes `calver` available to release-please', () => {
  register(at('2026-12-21T12:00:00Z'));
  assert.ok(getVersioningStrategyTypes().includes('calver'));
});
