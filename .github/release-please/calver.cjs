// Calendar versions for krytis-apps: <year>.<month>.<n>, in UTC.
// <n> counts an app's releases in that month, starting at 1. Cargo needs SemVer, so the
// parts are dot-separated and the month has no leading zero (2027.1.1, not 2027.01.1).
// krytis-prompter/docs/skills/release.md § Versions.
//
// Only release-please's public API is used (registerVersioningStrategy, and the
// constructor of the Version it hands us), so an upgrade can't break a deep import.
'use strict';

const { registerVersioningStrategy } = require('release-please');

class CalVerUpdate {
  constructor(now) {
    this.year = now.getUTCFullYear();
    this.month = now.getUTCMonth() + 1;
  }

  bump(current) {
    const n = current.major === this.year && current.minor === this.month ? current.patch + 1 : 1;
    return new current.constructor(this.year, this.month, n);
  }
}

class CalVer {
  constructor(now) {
    this.update = new CalVerUpdate(now);
  }

  async determineReleaseType() {
    return this.update;
  }

  async bump(current) {
    return this.update.bump(current);
  }
}

// Read the clock once per run, so every app released in one run agrees on the month.
function register(now = new Date()) {
  registerVersioningStrategy('calver', () => new CalVer(now));
}

module.exports = { CalVer, CalVerUpdate, register };
