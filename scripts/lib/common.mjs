/**
 * Plumbing the docs-site scripts share (ported from Freally Flipcopy's
 * `scripts/lib/common.mjs`, keeping only what the site needs): the repository
 * root, the site folder, the version, and a directory walk.
 *
 * ⚠ Unlike Flipcopy, whose site is its own private repository nested at
 * `docs/`, Freally Capture's site lives in this repository's `docs/` — so the
 * site gates never skip: a checkout without the site is a broken checkout.
 */

import { readdirSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

/** The repository root, whatever directory a script is run from. */
export const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', '..');

/** The docs site: static files, published as they are (`.nojekyll`). */
export const SITE = join(ROOT, 'docs');

/** The released version — `package.json`'s, the one the app reports. */
export const VERSION = JSON.parse(readFileSync(join(ROOT, 'package.json'), 'utf8')).version;

/**
 * Every file under `dir`, recursively, as absolute paths. `skipDirs` are
 * directory names never entered; `ext` (a Set of lower-case extensions with the
 * dot) keeps only those files.
 */
export function* walk(dir, { skipDirs = new Set(), ext = null } = {}) {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const full = join(dir, entry.name);
    if (entry.isDirectory()) {
      if (!skipDirs.has(entry.name)) yield* walk(full, { skipDirs, ext });
    } else if (!ext || ext.has(entry.name.slice(entry.name.lastIndexOf('.')).toLowerCase())) {
      yield full;
    }
  }
}
