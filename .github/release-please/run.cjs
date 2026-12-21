// Runs release-please for krytis-apps with the `calver` versioning strategy.
//
//   node run.cjs            tag and publish merged release PRs, then open or update
//                           each app's release PR (the release workflow)
//   node run.cjs --dry-run  print what it would release and open, change nothing
//
// GITHUB_TOKEN authenticates. GITHUB_REPOSITORY (owner/repo) defaults to
// starlit-os/krytis-apps. With --dry-run, RELEASE_PREVIEW_BRANCH reads another
// branch than main. The config, manifest, tags and commits all come from GitHub,
// not from the working tree. Only the public API (GitHub, Manifest) is used, the way
// release-please-action does. krytis-prompter/docs/skills/release.md.
'use strict';

const { GitHub, Manifest } = require('release-please');
const calver = require('./calver.cjs');
const dedupe = require('./dedupe.cjs');

const CONFIG = 'release-please-config.json';
const MANIFEST = '.release-please-manifest.json';

async function main() {
  const dryRun = process.argv.includes('--dry-run');
  // A preview may read another branch (a scratch branch with test commits);
  // real runs only ever release from main.
  const branch = process.env.RELEASE_PREVIEW_BRANCH || 'main';
  if (!dryRun && branch !== 'main') throw new Error('RELEASE_PREVIEW_BRANCH needs --dry-run');
  const token = process.env.GITHUB_TOKEN;
  if (!token) throw new Error('GITHUB_TOKEN is not set');
  const [owner, repo] = (process.env.GITHUB_REPOSITORY || 'starlit-os/krytis-apps').split('/');

  calver.register();
  dedupe.register();
  const github = await GitHub.create({ owner, repo, token, defaultBranch: branch });
  // A Release-As footer or a version override in a PR body would bypass calver, and
  // BuildStream tracks the highest version, so a stray one would pin Krytis to it.
  // The config sets this too; passing it here keeps it on if the config loses it.
  const manifest = await Manifest.fromManifest(github, branch, CONFIG, MANIFEST, {
    ignorePullRequestOverrides: true,
  });

  if (dryRun) {
    for (const release of await manifest.buildReleases()) {
      console.log(`would release ${release.tag.toString()} from #${release.pullRequest.number}`);
    }
    for (const pr of await manifest.buildPullRequests()) {
      console.log(`would open or update: ${pr.title.toString()}`);
      console.log(`  branch ${pr.headRefName}`);
      for (const update of pr.updates) console.log(`  updates ${update.path}`);
    }
    return;
  }

  // Releases first: release-pr refuses to run while a merged release is untagged.
  for (const release of (await manifest.createReleases()).filter(Boolean)) {
    console.log(`released ${release.tagName} (${release.url})`);
  }
  for (const pr of (await manifest.createPullRequests()).filter(Boolean)) {
    console.log(`release PR #${pr.number}: ${pr.title}`);
  }
}

main().catch(err => {
  // Never print the token: errors from the API carry the request, not the header.
  console.error(`release-please failed: ${err.message}`);
  process.exitCode = 1;
});
