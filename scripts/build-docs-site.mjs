#!/usr/bin/env node
/**
 * ⛔⛔ **THE DOCS SITE'S GENERATED PARTS** — ported from Freally Flipcopy's
 * generator, so every Freally site is built the same way.
 *
 * ▶ Five things on the site are derived from something else in the repository,
 * and each is a place a public page could quietly stop matching the product:
 *
 *   1. **The ladder** on `index.html`, from `docs/ladder.json`.
 *   2. **`changelog.html`'s body**, from `CHANGELOG.md` — one changelog,
 *      rendered twice, never a second copy kept by hand.
 *   3. **`documentation.html`'s manual and its contents**, from
 *      `docs/manual.md` (Capture's addition: the manual is long, so it is
 *      written once as Markdown and translated block by block, exactly like the
 *      changelog).
 *   4. **The catalogue scripts**: `i18n/<code>.js` (the page strings) and
 *      `i18n/changelog/<code>.js` + `i18n/manual/<code>.js` (each long page's
 *      blocks, loaded only by the page that shows them), one per language.
 *   5. **`search-index.js`**, from the rendered pages themselves.
 *
 * ⛔ **`--check` is the gate and it writes nothing.** It regenerates in memory
 * and fails on any difference.
 *
 * ```
 * npm run site:build          # write
 * npm run site:check          # fail on drift
 * ```
 */

import { createHash } from 'node:crypto';
import {
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  unlinkSync,
  writeFileSync,
} from 'node:fs';
import { join } from 'node:path';

import { ROOT, SITE as DOCS } from './lib/common.mjs';
import { escapeHtml, renderInline, renderMarkdown, textOf } from './lib/markdown.mjs';

const CHECK = process.argv.includes('--check');

const problems = [];
const written = [];

/** Writes, or in `--check` mode compares and records a problem. */
function put(path, next, what) {
  let current = null;
  try {
    current = readFileSync(path, 'utf8').replace(/\r\n/g, '\n');
  } catch {
    /* not generated yet — a real state on a fresh checkout */
  }
  if (current === next) return;
  if (CHECK) {
    problems.push(
      current === null
        ? `⛔ ${what} has never been generated (${path} is missing)`
        : `⛔ ${what} is out of date — ${path}`,
    );
    return;
  }
  writeFileSync(path, next, 'utf8');
  written.push(what);
}

/** Replaces the text between two HTML comment markers. */
function betweenMarkers(source, name, replacement, path) {
  const start = `<!-- ${name}:START`;
  const end = `<!-- ${name}:END -->`;
  const from = source.indexOf(start);
  const to = source.indexOf(end);
  if (from === -1 || to === -1 || to < from) {
    problems.push(`⛔ ${path} has no ${name}:START / ${name}:END markers`);
    return source;
  }
  const afterStart = source.indexOf('-->', from) + '-->'.length;
  const lineStart = source.lastIndexOf('\n', to) + 1;
  return source.slice(0, afterStart) + '\n' + replacement + '\n' + source.slice(lineStart);
}

const indent = (html, spaces) =>
  html
    .split('\n')
    .map((line) => (line === '' ? line : ' '.repeat(spaces) + line))
    .join('\n');

const readPage = (name) => readFileSync(join(DOCS, name), 'utf8').replace(/\r\n/g, '\n');

// ── the catalogues on disk ──────────────────────────────────────────────────

const localeFiles = readdirSync(join(DOCS, 'i18n'))
  .filter((name) => name.endsWith('.json'))
  .sort();
const codes = localeFiles.map((name) => name.replace(/\.json$/, ''));

// ── 1. the ladder ───────────────────────────────────────────────────────────

/**
 * ⚠ Every rung's state is a word as well as a colour — a reader who cannot
 * tell the green from the grey still reads "Done".
 */
const STATE_WORDS = { done: 'Done', planned: 'Planned', goal: 'The goal', later: 'Later' };

function ladderRows() {
  const ladder = JSON.parse(readFileSync(join(DOCS, 'ladder.json'), 'utf8'));
  const rows = ['          <tbody>'];
  for (const rung of ladder.rungs) {
    const word = STATE_WORDS[rung.state];
    if (word === undefined) {
      problems.push(
        `⛔ ${rung.version} has the state "${rung.state}", which is not one of ${Object.keys(STATE_WORDS).join(', ')}`,
      );
      continue;
    }
    rows.push('            <tr>');
    rows.push(`              <td><code>${escapeHtml(rung.version)}</code></td>`);
    rows.push(
      `              <td><span class="state state-${escapeHtml(rung.state)}" data-i18n="ladder.state.${escapeHtml(rung.state)}">${escapeHtml(word)}</span></td>`,
    );
    rows.push(
      `              <td data-i18n="ladder.rung.${escapeHtml(rung.version)}">${escapeHtml(rung.summary)}</td>`,
    );
    rows.push('            </tr>');
  }
  rows.push('          </tbody>');
  return rows.join('\n');
}

const indexNext = betweenMarkers(readPage('index.html'), 'LADDER', ladderRows(), 'docs/index.html');
put(join(DOCS, 'index.html'), indexNext, 'the version ladder on index.html');

// ── 2 + 3. the long pages, keyed block by block ─────────────────────────────

/**
 * ⛔ **A long page in every language the site has.** Each heading, paragraph,
 * list item and quote paragraph is keyed by its own English — `<bundle>.` and
 * the first twelve hex digits of its SHA-256 — and carries the key as
 * `data-i18n-html`, which `site.js` fills with that language's HTML.
 *
 * `docs/i18n/<bundle>/en.json` is GENERATED: every key and its English
 * Markdown, in page order — what a translation is made from.
 * `docs/i18n/<bundle>/<code>.json` is the translation: the same keys, each
 * block's Markdown in that language.
 *
 * ⚠ **A changed block is an untranslated block, by construction**: new English
 * is a new key. A language missing a key fails the build and names the block,
 * so the site never shows half a page in a language it says it speaks; a
 * translation of a block that is gone fails `--check` and is dropped by a build.
 */
function keyedBundle(bundle) {
  const english = new Map();
  const blockKey = (markdown) => {
    const key = `${bundle}.${createHash('sha256').update(markdown).digest('hex').slice(0, 12)}`;
    english.set(key, markdown);
    return key;
  };
  return { bundle, english, blockKey, folder: join(DOCS, 'i18n', bundle) };
}

/** Writes the bundle's English and returns `code → { key: HTML }` for its scripts. */
function translationsOf({ bundle, english, folder }) {
  if (!CHECK) mkdirSync(folder, { recursive: true });
  put(
    join(folder, 'en.json'),
    `${JSON.stringify(Object.fromEntries(english), null, 2)}\n`,
    `the ${bundle}'s English blocks (i18n/${bundle}/en.json)`,
  );
  const out = {};
  for (const code of codes.filter((c) => c !== 'en')) {
    const path = join(folder, `${code}.json`);
    const translated = existsSync(path) ? JSON.parse(readFileSync(path, 'utf8')) : {};
    const html = {};
    for (const key of english.keys()) {
      const markdown = translated[key];
      if (typeof markdown !== 'string' || markdown.trim() === '') {
        problems.push(
          `⛔ the ${bundle} has no ${code} for ${key}: "${english.get(key).slice(0, 70)}…" (docs/i18n/${bundle}/${code}.json)`,
        );
        continue;
      }
      html[key] = renderInline(markdown);
    }
    const gone = Object.keys(translated).filter((key) => !english.has(key));
    if (gone.length > 0) {
      const kept = Object.fromEntries(
        Object.entries(translated).filter(([key]) => english.has(key)),
      );
      put(
        path,
        `${JSON.stringify(kept, null, 2)}\n`,
        `the ${code} ${bundle} without ${gone.length} block(s) it no longer has`,
      );
    }
    out[code] = html;
  }
  return out;
}

// ── 2. the changelog ────────────────────────────────────────────────────────

/**
 * ⚠ An empty `## [Unreleased]` — Keep a Changelog's placeholder between
 * releases — is dropped from the public page: a heading with nothing under it
 * reads as a mistake. The moment it has entries, it is rendered like the rest.
 */
const changelogSource = readFileSync(join(ROOT, 'CHANGELOG.md'), 'utf8')
  .replace(/\r\n/g, '\n')
  .replace(/^## \[Unreleased\][ \t]*\n(?:[ \t]*\n)*(?=## )/m, '');

const changelog = keyedBundle('changelog');
const changelogBody = renderMarkdown(changelogSource, {
  // ⚠ The page already has its `<h1>`; two is an outline a screen reader
  // cannot navigate.
  skipFirstHeading: true,
  blockKey: changelog.blockKey,
});
const changelogNext = betweenMarkers(
  readPage('changelog.html'),
  'CHANGELOG',
  indent(`<h1 data-i18n="nav.changelog">Changelog</h1>\n${changelogBody}`, 6),
  'docs/changelog.html',
);
put(join(DOCS, 'changelog.html'), changelogNext, "changelog.html's body");

// ── 3. the manual ───────────────────────────────────────────────────────────

const manual = keyedBundle('manual');
const headings = [];
const manualBody = renderMarkdown(readFileSync(join(DOCS, 'manual.md'), 'utf8'), {
  blockKey: manual.blockKey,
  headings,
});
const toc = headings
  .filter((heading) => heading.level === 2)
  .map(
    (heading) =>
      `<li><a href="#${escapeHtml(heading.id)}" data-i18n-html="${escapeHtml(heading.key)}">${renderInline(heading.text)}</a></li>`,
  )
  .join('\n');
let documentationNext = readPage('documentation.html');
documentationNext = betweenMarkers(documentationNext, 'TOC', indent(toc, 12), 'docs/documentation.html');
documentationNext = betweenMarkers(
  documentationNext,
  'MANUAL',
  indent(manualBody, 10),
  'docs/documentation.html',
);
put(join(DOCS, 'documentation.html'), documentationNext, "documentation.html's manual");

// ── 4. the catalogue scripts ────────────────────────────────────────────────

const catalogues = {};
for (const code of codes) {
  catalogues[code] = JSON.parse(readFileSync(join(DOCS, 'i18n', `${code}.json`), 'utf8'));
}

/**
 * ⛔ **One script per language and per long page, loaded only by a reader who
 * chose that language, on the page that needs it.** A script tag rather than a
 * `fetch`, so the site works from `file://`. English has no script: it is the
 * markup.
 */
const scriptLine = (code, strings) =>
  [
    '/* ⛔ GENERATED by scripts/build-docs-site.mjs. Do not edit by hand —',
    ' * `npm run site:check` fails if you do. */',
    `(function (all) { var mine = all[${JSON.stringify(code)}] = all[${JSON.stringify(code)}] || {}; var add = ${JSON.stringify(strings)}; for (var k in add) mine[k] = add[k]; })(window.CAPTURE_I18N = window.CAPTURE_I18N || {});`,
    '',
  ].join('\n');

const generated = new Set();
function writeScript(relative, code, strings, what) {
  generated.add(join(DOCS, relative));
  put(join(DOCS, relative), scriptLine(code, strings), what);
}

for (const code of codes.filter((c) => c !== 'en')) {
  writeScript(join('i18n', `${code}.js`), code, catalogues[code], `the ${code} catalogue script`);
}
for (const bundle of [changelog, manual]) {
  const html = translationsOf(bundle);
  for (const [code, strings] of Object.entries(html)) {
    writeScript(
      join('i18n', bundle.bundle, `${code}.js`),
      code,
      strings,
      `the ${code} ${bundle.bundle} script`,
    );
  }
}

/** A generated script with nothing left to generate it is stale. */
const stale = [];
for (const folder of ['', 'changelog', 'manual']) {
  const dir = join(DOCS, 'i18n', folder);
  if (!existsSync(dir)) continue;
  for (const name of readdirSync(dir).filter((n) => n.endsWith('.js'))) {
    const path = join(dir, name);
    if (!generated.has(path)) stale.push(path);
  }
}
for (const path of stale) {
  if (CHECK) {
    problems.push(`⛔ ${path} is generated by nothing any more — run site:build to delete it`);
  } else {
    unlinkSync(path);
    written.push(`deleted ${path}`);
  }
}

// ── 5. the search index ─────────────────────────────────────────────────────

/**
 * ⛔ **Built from the RENDERED pages**, so a section that exists on the site is
 * findable and a section that does not is not.
 */
function sectionsOf(html, url) {
  const entries = [];
  const pattern = /<h([23])[^>]*\bid="([^"]+)"[^>]*>([\s\S]*?)<\/h\1>/g;
  const found = [];
  let match = pattern.exec(html);
  while (match !== null) {
    found.push({ at: match.index, end: pattern.lastIndex, id: match[2], title: textOf(match[3]) });
    match = pattern.exec(html);
  }
  for (let i = 0; i < found.length; i += 1) {
    const until = i + 1 < found.length ? found[i + 1].at : html.length;
    entries.push({
      url: `${url}#${found[i].id}`,
      heading: found[i].title,
      text: textOf(html.slice(found[i].end, until)).slice(0, 1200),
    });
  }
  return entries;
}

const pages = [
  ['index.html', indexNext],
  ['features.html', readPage('features.html')],
  ['documentation.html', documentationNext],
  ['changelog.html', changelogNext],
];

const index = [];
for (const [url, html] of pages) {
  // The footer and header are on every page; only `<main>` is content.
  const main = html.slice(html.indexOf('<main'), html.indexOf('</main>'));
  index.push(...sectionsOf(main, url));
}

const searchJs = [
  '/*',
  ' * ⛔ GENERATED by scripts/build-docs-site.mjs from the rendered pages.',
  ' * Do not edit by hand.',
  ' *',
  ' * ⚠ There is no search service behind the box on this site. Typing in it',
  ' * contacts nothing — the index is this file, which the page already loaded.',
  ' */',
  `window.CAPTURE_SEARCH_INDEX = ${JSON.stringify(index, null, 1)};`,
  '',
].join('\n');
put(join(DOCS, 'search-index.js'), searchJs, 'the search index (search-index.js)');

// ── report ──────────────────────────────────────────────────────────────────

if (problems.length > 0) {
  process.stderr.write('\n⛔ THE DOCS SITE IS OUT OF DATE\n');
  const shown = problems.slice(0, 60);
  for (const problem of shown) process.stderr.write(`  · ${problem}\n`);
  if (problems.length > shown.length) {
    process.stderr.write(`  · …and ${problems.length - shown.length} more\n`);
  }
  process.stderr.write('\nRun `npm run site:build` and commit the result.\n');
  process.exit(1);
}

if (CHECK) {
  process.stdout.write(
    `docs site: generated parts are current — ${codes.length} locales, ` +
      `${changelog.english.size} changelog blocks, ${manual.english.size} manual blocks, ` +
      `${index.length} indexed sections\n`,
  );
} else if (written.length === 0) {
  process.stdout.write('docs site: nothing changed\n');
} else {
  process.stdout.write(`docs site: wrote ${written.length} —\n`);
  for (const what of written) process.stdout.write(`  · ${what}\n`);
}
