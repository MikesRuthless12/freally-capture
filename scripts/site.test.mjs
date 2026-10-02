/**
 * ⛔ The docs site's gate — ported from Freally Flipcopy's `scripts/site.test.mjs`
 * (there it runs under Vitest; here under Node's own test runner, so the site
 * needs no dependency at all: `node --test scripts/site.test.mjs`).
 *
 *  - every relative link and source on every page resolves;
 *  - nothing is requested from a third party (no CDN, analytics, tracker or
 *    embedded font) — the only absolute URLs are links a reader clicks;
 *  - dark only, in the family's tokens, with the owner's green icon;
 *  - the owner's words: free today (never "free forever"), no report-a-bug link
 *    in the footer, none of the scrubbed pack names;
 *  - the 18 catalogs pass the locale rules (`scripts/lib/locales.mjs`), English
 *    is exactly what the markup and the join page's script say, and the long
 *    pages (changelog, manual) are translated whole in every language;
 *  - the changelog has a section for every rung the ladder calls done;
 *  - the guest's join page reads the token the app puts in the fragment.
 *
 * That the generated parts are current is `npm run site:check`'s; that there
 * is no download anywhere is `npm run check:downloads`'s.
 */

import assert from 'node:assert/strict';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, it } from 'node:test';

import { ROOT, SITE as DOCS, walk } from './lib/common.mjs';
import { CODES, problems } from './lib/locales.mjs';
import { textOf } from './lib/markdown.mjs';

const PAGES = ['index.html', 'features.html', 'documentation.html', 'changelog.html', 'join.html'];
const html = Object.fromEntries(PAGES.map((p) => [p, readFileSync(join(DOCS, p), 'utf8')]));
const SITE_JS = readFileSync(join(DOCS, 'site.js'), 'utf8');
const SEARCH_JS = readFileSync(join(DOCS, 'search.js'), 'utf8');
const CSS = readFileSync(join(DOCS, 'styles.css'), 'utf8');
const JOIN_SCRIPT = /<script>([\s\S]*?)<\/script>/.exec(html['join.html'])?.[1] ?? '';

/** Words that are the same in every language on purpose: names and standards. */
const INVARIANT = [
  'Freally Capture',
  'Freally',
  'Capture',
  'Windows',
  'macOS',
  'Linux',
  'RTMP',
  'RTMPS',
  'SRT',
  'WHIP',
  'NVENC',
  'Quick Sync',
  'AMF',
  'VAAPI',
  'VideoToolbox',
  'OBS',
  'Twitch',
  'YouTube',
  'Kick',
  'Facebook',
  'Trovo',
  'MIDI',
  'OSC',
  'PTZ',
  'WGSL',
  'CUE',
  // The join page's time units (`{{n}} s`, `{{n}} min`, `{{n}} h`) are the same in many
  // languages. Only a value that is nothing but these may equal English.
  'min',
  'h',
  's',
];

/**
 * Strings that are correctly the same as English in one language, each with
 * its reason — per locale and per key, never a blanket word list, and the
 * locale rules fail when an excuse outlives the match it excuses.
 */
const SAME_AS_ENGLISH = {
  de: { 'ladder.version': '"Version" is the German word.' },
  fr: {
    'ladder.version': '"Version" is the French word.',
    'nav.site': '"Site" is the French word.',
    'nav.documentation': '"Documentation" is the French word.',
    'docs.title': '"Documentation" is the French word.',
  },
  it: { 'featuresPage.compare.note.beta': '"in beta" is the Italian phrase.' },
  'pt-BR': { 'nav.site': '"Site" is the Brazilian Portuguese word.' },
  tr: { 'nav.site': '"Site" is the Turkish word.' },
};

/** `data-i18n-attr="placeholder:search.placeholder"` as `[[attribute, key]]`, as site.js reads it. */
const attrPairs = (value) =>
  value.split(',').map((pair) => {
    const [attr, key] = pair.split(':');
    return [attr.trim(), key.trim()];
  });

/** Every `data-i18n` key on the pages and in the join page's script, with its English. */
function markupEnglish() {
  const out = new Map();
  const set = (key, value, where) => {
    if (out.has(key)) assert.equal(value, out.get(key), `${key} has two Englishes (${where})`);
    out.set(key, value);
  };
  for (const [page, source] of Object.entries(html)) {
    for (const m of source.matchAll(/<(\w+)[^>]*?\sdata-i18n="([^"]+)"[^>]*>([\s\S]*?)<\/\1\s*>/g)) {
      set(m[2], textOf(m[3]), page);
    }
    for (const m of source.matchAll(/<\w+[^>]*data-i18n-attr="([^"]+)"[^>]*>/g)) {
      for (const [attr, key] of attrPairs(m[1])) {
        const value = new RegExp(`\\s${attr}="([^"]*)"`).exec(m[0])?.[1] ?? '';
        set(key, textOf(value), page);
      }
    }
  }
  for (const m of JOIN_SCRIPT.matchAll(/\bT\(\s*"([\w.]+)",\s*"((?:[^"\\]|\\.)*)"/g)) {
    set(m[1], JSON.parse(`"${m[2]}"`), 'join.html script');
  }
  return out;
}

const catalog = (code) => JSON.parse(readFileSync(join(DOCS, 'i18n', `${code}.json`), 'utf8'));

describe('the docs site: files and requests', () => {
  for (const page of PAGES) {
    it(`${page} links only files that exist`, () => {
      const local = [...html[page].matchAll(/\b(?:href|src|poster)="([^"]+)"/g)]
        .map((m) => m[1])
        .filter((url) => !/^[a-z]+:|^\/\/|^#/i.test(url))
        .map((url) => url.replace(/[?#].*$/, ''));
      assert.ok(local.length > 3, `${page} links almost nothing`);
      for (const url of local) assert.ok(existsSync(join(DOCS, url)), `${page}: ${url} is missing`);
    });

    it(`${page} loads nothing from a third party`, () => {
      const loads = [...html[page].matchAll(/<(?:script|img|video|source|iframe|link)\b[^>]*>/g)].map(
        (m) => m[0],
      );
      const remote = loads.filter((tag) => /\b(?:src|href|poster)="(?:[a-z]+:)?\/\//i.test(tag));
      assert.deepEqual(remote, []);
    });
  }

  it('the scripts build no absolute URL to load and fetch nothing', () => {
    for (const [name, source] of [
      ['site.js', SITE_JS],
      ['search.js', SEARCH_JS],
    ]) {
      const code = source.replace(/\/\*[\s\S]*?\*\/|^\s*\/\/.*$/gm, '');
      assert.doesNotMatch(code, /(?:[a-z]+:)?\/\/[\w.-]+\.[a-z]{2,}/i, name);
      assert.doesNotMatch(code, /\bfetch\s*\(|XMLHttpRequest|sendBeacon|WebSocket/, name);
    }
  });

  it('the stylesheet imports nothing and embeds no font', () => {
    const css = CSS.replace(/\/\*[\s\S]*?\*\//g, '');
    assert.doesNotMatch(css, /@import|@font-face|url\(\s*['"]?(?:https?:)?\/\//);
  });

  it('is published as-is (no Jekyll)', () => {
    assert.ok(existsSync(join(DOCS, '.nojekyll')));
  });
});

describe('the docs site: the family look', () => {
  it('is dark only: no light palette, no theme switch, no light media query', () => {
    const css = CSS.replace(/\/\*[\s\S]*?\*\//g, '');
    assert.match(css, /color-scheme:\s*dark/);
    assert.doesNotMatch(css, /prefers-color-scheme/);
    assert.doesNotMatch(css, /\[data-theme|\.light\b|theme-toggle/);
    for (const [page, source] of Object.entries(html)) {
      assert.match(source, /<meta name="color-scheme" content="dark" \/>/, page);
      assert.doesNotMatch(source, /data-theme|theme-toggle|prefers-color-scheme/, page);
    }
    assert.doesNotMatch(SITE_JS.replace(/\/\*[\s\S]*?\*\//g, ''), /theme/i);
  });

  it("uses the Freally family's token values (Flipcopy's site)", () => {
    const FAMILY = {
      '--color-bg': '#090c09',
      '--color-surface': '#131813',
      '--color-surface-2': '#1a211a',
      '--color-border': '#27302a',
      '--color-primary': '#79d920',
      '--color-primary-hot': '#8cf523',
      '--color-on-primary': '#090c09',
      '--color-signal': '#22d3ee',
      '--color-text': '#e8eaf0',
      '--color-text-2': '#9aa3b2',
      '--color-text-3': '#858fa0',
      '--color-success': '#4ade80',
      '--color-warning': '#fbbf24',
      '--color-error': '#f87171',
    };
    for (const [name, value] of Object.entries(FAMILY)) {
      assert.equal(new RegExp(`${name}:\\s*(#[0-9a-f]{6})`, 'i').exec(CSS)?.[1], value, name);
    }
  });

  it('lets the manual contents scroll away on a phone (the static rule comes after the sticky one)', () => {
    const sticky = CSS.indexOf('.manual-toc {\n  position: sticky;');
    const phone = CSS.indexOf('@media (max-width: 860px)');
    assert.ok(sticky !== -1 && phone !== -1, 'both rules exist');
    assert.ok(phone > sticky, 'the one-column rule must follow the sticky rule, or the contents slide over the manual');
    assert.match(CSS.slice(phone), /\.manual-toc \{\s*position: static;/);
  });

  it("wears the owner's green Capture icon, 96px in the hero, and never the old one", () => {
    for (const name of [
      'capture-icon.png',
      'favicon.ico',
      'favicon-32.png',
      'favicon-48.png',
      'favicon-96.png',
      'favicon-192.png',
      'apple-touch-icon.png',
    ]) {
      assert.ok(existsSync(join(DOCS, name)), name);
    }
    assert.ok(!existsSync(join(DOCS, 'freally-icon.png')), 'the old icon is gone');
    for (const [page, source] of Object.entries(html)) {
      assert.match(source, /class="wordmark"[\s\S]*?<img src="capture-icon\.png"/, page);
      assert.doesNotMatch(source, /freally-icon\.png/, page);
    }
    assert.match(html['index.html'], /<img class="mark" src="capture-icon\.png" alt="" width="96" height="96" \/>/);
  });

  it('has the header and footer on every page, and the footer has no link (no report-a-bug)', () => {
    for (const [page, source] of Object.entries(html)) {
      assert.match(source, /<select class="locale"/, `${page}: the language picker`);
      for (const nav of ['index.html', 'features.html', 'documentation.html', 'changelog.html']) {
        assert.match(source, new RegExp(`<nav class="site-nav"[\\s\\S]*href="${nav}"`), `${page}: ${nav}`);
      }
      const footer = /<footer class="site-footer">([\s\S]*?)<\/footer>/.exec(source)?.[1];
      assert.ok(footer, `${page} has the footer`);
      assert.doesNotMatch(footer, /<a\b/, `${page}: a link in the footer`);
      assert.doesNotMatch(footer, /report/i, `${page}: a report link in the footer`);
    }
  });
});

describe("the docs site: the owner's words", () => {
  const files = [...walk(DOCS, { skipDirs: new Set(['vendor']), ext: new Set(['.html', '.js', '.json', '.md', '.css']) })];

  it('never says "free forever"; says free today and that future versions may be sold', () => {
    for (const file of files) {
      // The family's own sentence denies the promise ("it might not be free
      // forever"); only a promise fails.
      const text = readFileSync(file, 'utf8').replace(
        /\b(?:might|may|will)\s+not\s+(?:be\s+|stay\s+|remain\s+)?free\s+forever/gi,
        '',
      );
      assert.doesNotMatch(text, /free\s+forever|forever\s+free|always\s+(?:be\s+)?free|free\s+for\s+ever/i, file);
    }
    const en = catalog('en');
    assert.match(en['notice.price'], /free today/);
    assert.match(en['notice.price'], /future versions may be sold/);
    for (const page of ['index.html', 'features.html']) assert.match(html[page], /data-i18n="notice.price"/, page);
  });

  it('never writes the scrubbed pack names', () => {
    // ⛔ The names are never written in this repository, this test included:
    // they are spelled backwards here and turned round at run time. The one
    // permitted use is the instrument's own name (`<word> Piano`).
    const [one, two, three] = ['scitamyc', 'ozneb', 'thgilrats'].map((w) => [...w].reverse().join(''));
    const scrubbed = new RegExp(`${one}|${two}|${three}`, 'i');
    const instrument = new RegExp(`${three} piano`, 'gi');
    for (const file of files) {
      const text = readFileSync(file, 'utf8').replace(instrument, '');
      assert.doesNotMatch(text, scrubbed, file);
    }
  });
});

describe('the docs site: 18 languages', () => {
  const english = markupEnglish();
  const catalogs = Object.fromEntries(
    readdirSync(join(DOCS, 'i18n'))
      .filter((f) => f.endsWith('.json'))
      .map((f) => f.replace(/\.json$/, ''))
      .map((code) => [code, catalog(code)]),
  );

  it('the picker offers exactly the 18, English first, Arabic right to left', () => {
    const picker = [...SITE_JS.matchAll(/\{ code: '([\w-]+)'/g)].map((m) => m[1]);
    assert.deepEqual(picker, CODES);
    assert.match(SITE_JS, /\{ code: 'ar', name: 'العربية', rtl: true \}/);
    assert.match(SITE_JS, /document\.documentElement\.dir = locale\.rtl === true \? 'rtl' : 'ltr'/);
  });

  it('en.json is exactly the English on the pages', () => {
    for (const [key, value] of english) assert.equal(catalogs.en?.[key], value, key);
  });

  it('the 18 catalogs pass the locale rules: same keys, translated, no mojibake', () => {
    const used = new Set([
      ...english.keys(),
      ...Object.keys(catalogs.en ?? {}).filter((key) => SEARCH_JS.includes(`'${key}'`)),
    ]);
    assert.deepEqual(problems(catalogs, used, { preserved: INVARIANT, sameAsEnglish: SAME_AS_ENGLISH }), []);
  });

  it('each language but English has its catalogue script, and each long page its bundle', () => {
    assert.ok(SITE_JS.includes("'i18n/' + code + '.js'"));
    assert.ok(SITE_JS.includes("'i18n/' + named[b] + '/' + code + '.js'"));
    for (const code of CODES.filter((c) => c !== 'en')) {
      for (const path of [`${code}.js`, `changelog/${code}.js`, `manual/${code}.js`]) {
        assert.ok(existsSync(join(DOCS, 'i18n', path)), `i18n/${path}`);
      }
    }
    assert.ok(!existsSync(join(DOCS, 'i18n', 'en.js')), 'English is the markup');
    assert.match(html['changelog.html'], /<html lang="en" dir="ltr" data-i18n-bundles="changelog">/);
    assert.match(html['documentation.html'], /<html lang="en" dir="ltr" data-i18n-bundles="manual">/);
  });

  it('every rung of the ladder carries its "Done" pill, translated', () => {
    const rows = [...html['index.html'].matchAll(/<tr>\s*<td><code>(v[\d.]+)<\/code><\/td>\s*<td>(<span[^>]*>[^<]*<\/span>)/g)];
    assert.ok(rows.length >= 20, 'the ladder is on the home page');
    for (const [, version, pill] of rows) {
      assert.match(pill, /class="state state-done" data-i18n="ladder.state.done">Done</, version);
    }
  });
});

/** The long pages, each keyed block by block and translated whole. */
for (const [bundle, page] of [
  ['changelog', 'changelog.html'],
  ['manual', 'documentation.html'],
]) {
  describe(`the ${bundle}, in every language`, () => {
    const folder = join(DOCS, 'i18n', bundle);
    const blocks = JSON.parse(readFileSync(join(folder, 'en.json'), 'utf8'));
    const marker = bundle === 'changelog' ? 'CHANGELOG' : 'MANUAL';

    it('keys every heading, paragraph and item on the page, and en.json is exactly those', () => {
      const source = html[page];
      const body = source.slice(source.indexOf(`<!-- ${marker}:START`), source.indexOf(`<!-- ${marker}:END`));
      const unkeyed = [...body.matchAll(/<(h[2-6]|p|li)(\s[^>]*)?>/g)]
        .filter((m) => !/\sdata-i18n-html="/.test(m[2] ?? ''))
        .map((m) => m[0]);
      assert.deepEqual(unkeyed, []);
      const keys = new Set([...source.matchAll(/data-i18n-html="([^"]+)"/g)].map((m) => m[1]));
      assert.deepEqual([...keys].sort(), Object.keys(blocks).sort());
    });

    it('is translated whole in every language, keeping its code, link targets and bold', () => {
      const spans = (s) => (s.match(/`[^`]+`/g) ?? []).sort();
      const targets = (s) => [...s.matchAll(/\]\(([^)\s]+)\)/g)].map((m) => m[1]).sort();
      const bolds = (s) => (s.match(/\*\*/g) ?? []).length;
      for (const code of CODES.filter((c) => c !== 'en')) {
        const translated = JSON.parse(readFileSync(join(folder, `${code}.json`), 'utf8'));
        assert.deepEqual(Object.keys(translated), Object.keys(blocks), `${code}: the keys of en.json, in order`);
        for (const [key, englishText] of Object.entries(blocks)) {
          const text = translated[key];
          assert.equal(typeof text, 'string', `${code} ${key}`);
          assert.ok(text.trim() !== '' && text !== englishText, `${code} ${key} is translated`);
          assert.deepEqual(spans(text), spans(englishText), `${code} ${key}: code spans`);
          assert.deepEqual(targets(text), targets(englishText), `${code} ${key}: link targets`);
          assert.equal(bolds(text), bolds(englishText), `${code} ${key}: bold`);
        }
      }
    });
  });
}

describe('the changelog', () => {
  const changelog = readFileSync(join(ROOT, 'CHANGELOG.md'), 'utf8');
  const headings = [...changelog.matchAll(/^## \[(\d[^\]]*)\]/gm)].map((m) => `v${m[1]}`);
  const done = JSON.parse(readFileSync(join(DOCS, 'ladder.json'), 'utf8'))
    .rungs.filter((rung) => rung.state === 'done')
    .map((rung) => rung.version);

  it('has a section of its own for every rung the ladder calls done', () => {
    for (const version of done) assert.ok(headings.includes(version), `CHANGELOG.md has no ${version}`);
  });

  it('lists each version once, newest first', () => {
    assert.equal(new Set(headings).size, headings.length);
    const order = (v) => v.slice(1).split(/[.-]/).map((n) => Number.parseInt(n, 10) || 0);
    const sorted = [...headings].sort((a, b) => {
      const [x, y] = [order(a), order(b)];
      for (let i = 0; i < 3; i += 1) if (x[i] !== y[i]) return y[i] - x[i];
      return 0;
    });
    assert.deepEqual(headings, sorted);
  });

  it('is filled by site.js as HTML, and given back its English', () => {
    assert.ok(SITE_JS.includes("root.querySelectorAll('[data-i18n-html]')"));
    assert.match(SITE_JS, /strings === null \? englishMarkup :/);
    assert.match(SITE_JS, /\.innerHTML = markup;/);
  });
});

describe("the guest's join page", () => {
  // eslint-disable-next-line no-new-func
  const parseToken = new Function(
    `${/function parseToken\(input\) \{[\s\S]*?\n {6}\}/.exec(JOIN_SCRIPT)?.[0]}; return parseToken;`,
  )();

  it("reads the token the app puts in the fragment, and the older query form", () => {
    // ui/src/remote/invite.ts `webJoinLink`: `join.html#token=…`.
    assert.equal(parseToken('#token=abc_-123'), 'abc_-123');
    assert.equal(parseToken('?token=abc'), 'abc');
    assert.equal(parseToken('?x=1&token=abc'), 'abc');
    assert.equal(parseToken(''), null);
  });

  it('still speaks the app\'s protocol and offers the app link', () => {
    for (const piece of ['t === "host"', 't === "cue"', 't === "greenRoom"', 't === "bye"', 'kind: "screen"', 'freally://join?token=']) {
      assert.ok(JOIN_SCRIPT.includes(piece), piece);
    }
    assert.match(html['join.html'], /<script src="vendor\/peerjs\.min\.js"><\/script>/);
  });
});
