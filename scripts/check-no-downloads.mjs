#!/usr/bin/env node
/**
 * ⛔ No downloads on the docs site — at any version.
 *
 * ▶ Ported from Freally Flipcopy's gate. Flipcopy's opens at v1.0.0; Capture's
 * never does. The owner (2026-10-02): *"No downloads anywhere. No download
 * page, link or button."* Freally Capture is already past 1.0.0, so a
 * version-gated rule would have passed everything — this one has no
 * version switch at all.
 *
 * Any page or script under `docs/` that links a release asset, a
 * `releases/download` or `releases/latest` URL, a releases page, an installer
 * or bundle, the update manifest, or carries a `download` attribute fails the
 * run. A gate, not a promise.
 *
 * ⚠ What it does not flag: prose that *names* a format (".frec", "MP4"), and
 * the app's own update check described in words. Only the link shapes below.
 */

import { readFileSync } from 'node:fs';
import { join, relative } from 'node:path';
import { exit } from 'node:process';

import { ROOT, SITE, VERSION, walk } from './lib/common.mjs';

/** The public site's files. */
const SITE_EXT = new Set(['.html', '.js', '.mjs', '.json', '.css', '.xml', '.txt', '.webmanifest', '.md']);
/** Third-party code vendored as-is (PeerJS): not the site's own words or links. */
const SKIP_DIRS = new Set(['vendor']);

/** An installer, archive or bundle, by extension. */
const EXT = String.raw`\.(?:exe|msi|msix|dmg|pkg|zip|7z|tar\.gz|tgz|tar\.xz|appimage|deb|rpm|flatpak|flatpakref|snap)`;
const ASSET = new RegExp(String.raw`${EXT}\b`, 'i');
const RULES = [
  [/releases\/(?:download|latest|tag)/i, 'a GitHub release asset or release URL'],
  [/github\.com\/[^\s"')]+\/releases\b/i, 'a releases page'],
  // The attribute itself (`<a download …>`), not the word inside a URL.
  [/<a\b[^>]*\sdownload(?=[\s=>])/i, 'a download attribute'],
  [new RegExp(String.raw`href\s*=\s*["'][^"']*${EXT}["']`, 'i'), 'a link to an installer or bundle'],
  [/\]\([^)\s]*(?:releases|download)[^)\s]*\)/i, 'a Markdown link to a release or download'],
  [/updates\/latest\.json|\/latest\.json/i, 'the update manifest'],
  [/<(?:a|button)\b[^>]*>[^<]*\bdownload\b[^<]*<\/(?:a|button)>/i, 'a download link or button'],
];

const findings = [];
let scanned = 0;
for (const file of walk(SITE, { skipDirs: SKIP_DIRS, ext: SITE_EXT })) {
  scanned += 1;
  const where = relative(ROOT, file);
  readFileSync(file, 'utf8')
    .split('\n')
    .forEach((line, at) => {
      for (const [pattern, what] of RULES) {
        if (pattern.test(line)) findings.push(`${where}:${at + 1}: ${what}: ${line.trim().slice(0, 100)}`);
      }
      // Every URL on the line, not only the first.
      for (const [url] of line.matchAll(/https?:\/\/[^\s"'<>)]+/g)) {
        if (ASSET.test(url)) findings.push(`${where}:${at + 1}: an asset URL: ${url}`);
      }
    });
}

if (scanned === 0) {
  console.error('check-no-downloads: no site files found under docs/ — the gate is looking in the wrong place');
  exit(1);
}
if (findings.length) {
  console.error(`check-no-downloads: the docs site offers a download (version ${VERSION}):`);
  for (const f of findings) console.error(`  - ${f}`);
  console.error('The owner: no download page, link or button anywhere on the site.');
  exit(1);
}
console.log(`check-no-downloads: ${scanned} site files, no download anywhere (version ${VERSION})`);
