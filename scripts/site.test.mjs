/**
 * ⛔ The docs site's gate, run on the Freally site kit's output under Node's own
 * test runner, so the site needs no dependency at all:
 * `node --test scripts/site.test.mjs`.
 *
 * Every page but one is built by the kit (`docs/kit/build.mjs`, from
 * `docs/site.json` and `docs/src/`); `docs/join.html`, the guest's join page,
 * is its own (with `site.js`, `styles.css` and `i18n/join/`). This holds both
 * to the owner's rules:
 *
 *  - every relative link, source and in-page anchor resolves;
 *  - nothing is requested from a third party (no CDN, analytics, tracker or
 *    remote font) — the only absolute URLs are links a reader clicks;
 *  - dark only, in the Freally lime, with the owner's green Capture icon;
 *  - the owner's words: free, forever (2026-11-30), never "free today" or
 *    "may be sold"; free software under the GPL-3.0 (2026-12-01); no
 *    downloads, no report-a-bug link in the footer, none of the scrubbed
 *    pack names, no private repository's URL;
 *  - 18 languages: the site's own catalogues and the join page's pass the
 *    locale rules (`scripts/lib/locales.mjs`), and the long pages (changelog,
 *    manual) are translated whole in every language;
 *  - the version ladder wears its "Done" pills, and the changelog has a
 *    section for every rung the ladder calls done;
 *  - the guest's join page reads the token the app puts in the fragment.
 *
 * That the generated parts are current (and the kit untouched) is
 * `npm run site:check`'s; that there is no download link anywhere is
 * `npm run check:downloads`'s.
 */

import assert from 'node:assert/strict';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, it } from 'node:test';

import { textOf } from '../docs/kit/markdown.mjs';
import { joinEnglish } from './build-join-i18n.mjs';
import { ROOT, SITE as DOCS, VERSION, walk } from './lib/common.mjs';
import { CODES, problems } from './lib/locales.mjs';

const SITE_JSON = JSON.parse(readFileSync(join(DOCS, 'site.json'), 'utf8'));
const KIT_PAGES = ['index.html', 'features.html', 'documentation.html', 'changelog.html'];
const PAGES = [...KIT_PAGES, 'join.html'];
const html = Object.fromEntries(PAGES.map((p) => [p, readFileSync(join(DOCS, p), 'utf8')]));
const KIT_JS = readFileSync(join(DOCS, 'kit', 'kit.js'), 'utf8');
const KIT_CSS = readFileSync(join(DOCS, 'kit', 'kit.css'), 'utf8');
const SITE_JS = readFileSync(join(DOCS, 'site.js'), 'utf8');
const JOIN_CSS = readFileSync(join(DOCS, 'styles.css'), 'utf8');
const JOIN_SCRIPT = /<script>([\s\S]*?)<\/script>/.exec(html['join.html'])?.[1] ?? '';
const readJson = (...path) => JSON.parse(readFileSync(join(DOCS, ...path), 'utf8'));
const OTHERS = CODES.filter((c) => c !== 'en');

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
 * its reason — per catalogue, locale and key, never a blanket word list; the
 * locale rules fail when an excuse outlives the match it excuses.
 */
const SAME_AS_ENGLISH = {
  site: {
    it: { 'featuresPage.compare.note.beta': '"in beta" is the Italian phrase.' },
  },
  join: {
    fr: {
      'nav.site': '"Site" is the French word.',
      'nav.documentation': '"Documentation" is the French word.',
    },
    'pt-BR': { 'nav.site': '"Site" is the Brazilian Portuguese word.' },
    tr: { 'nav.site': '"Site" is the Turkish word.' },
  },
};

/** Every `data-i18n`/`data-i18n-html`/`data-i18n-attr`/`data-cycle` key on a page. */
function keysOn(source) {
  const keys = new Set();
  for (const m of source.matchAll(/\sdata-i18n(?:-html)?="([^"]+)"/g)) keys.add(m[1]);
  for (const m of source.matchAll(/\sdata-cycle="([^"]+)"/g)) keys.add(m[1]);
  for (const m of source.matchAll(/\sdata-i18n-attr="([^"]+)"/g)) {
    for (const pair of m[1].split(',')) keys.add(pair.split(':')[1].trim());
  }
  return keys;
}

/** Every element id on a page. */
const idsOn = (source) => new Set([...source.matchAll(/\sid="([^"]+)"/g)].map((m) => m[1]));

describe('the docs site: files and requests', () => {
  for (const page of PAGES) {
    it(`${page} links only files that exist, and anchors that exist`, () => {
      const urls = [...html[page].matchAll(/\b(?:href|src|poster)="([^"]+)"/g)].map((m) => m[1]);
      const local = urls.filter((url) => !/^[a-z]+:|^\/\//i.test(url));
      assert.ok(local.length > 3, `${page} links almost nothing`);
      for (const url of local) {
        const [file, anchor] = url.split('#');
        const target = file === '' ? page : file.replace(/\?.*$/, '');
        assert.ok(existsSync(join(DOCS, target)), `${page}: ${target} is missing`);
        if (anchor && target in html) {
          assert.ok(idsOn(html[target]).has(anchor), `${page}: ${url} — ${target} has no #${anchor}`);
        }
      }
    });

    it(`${page} names every element id once`, () => {
      const ids = [...html[page].matchAll(/\sid="([^"]+)"/g)].map((m) => m[1]);
      assert.deepEqual(ids.filter((id, at) => ids.indexOf(id) !== at), []);
    });

    it(`${page} loads nothing from a third party`, () => {
      const loads = [...html[page].matchAll(/<(?:script|img|video|source|iframe|link)\b[^>]*>/g)].map(
        (m) => m[0],
      );
      const remote = loads.filter((tag) => /\b(?:src|href|poster)="(?:[a-z]+:)?\/\//i.test(tag));
      assert.deepEqual(remote, []);
    });
  }

  it('the only absolute links are https, to the Freally family', () => {
    for (const page of KIT_PAGES) {
      for (const [, url] of html[page].matchAll(/\shref="((?:[a-z]+:)?\/\/[^"]+)"/gi)) {
        assert.match(url, /^https:\/\/freallyproducts\.com\//, `${page}: ${url}`);
      }
    }
  });

  it('the scripts build no absolute URL to load and fetch nothing', () => {
    for (const [name, source] of [
      ['kit/kit.js', KIT_JS],
      ['site.js', SITE_JS],
    ]) {
      const code = source.replace(/\/\*[\s\S]*?\*\/|^\s*\/\/.*$/gm, '');
      assert.doesNotMatch(code, /(?:[a-z]+:)?\/\/[\w.-]+\.[a-z]{2,}/i, name);
      assert.doesNotMatch(code, /\bfetch\s*\(|XMLHttpRequest|sendBeacon|WebSocket/, name);
    }
  });

  it("the stylesheets import nothing, and a font is only ever this site's own file", () => {
    for (const [name, source] of [
      ['kit/kit.css', KIT_CSS],
      ['styles.css', JOIN_CSS],
    ]) {
      const css = source.replace(/\/\*[\s\S]*?\*\//g, '');
      assert.doesNotMatch(css, /@import/, name);
      assert.doesNotMatch(css, /url\(\s*['"]?(?:[a-z]+:)?\/\//i, name);
      for (const [, url] of css.matchAll(/@font-face\s*\{[^}]*?url\(\s*['"]?([^'")]+)/g)) {
        assert.ok(existsSync(join(DOCS, 'kit', url)), `${name}: the font ${url} is not on the site`);
      }
    }
  });

  it('is published as-is (no Jekyll), with nothing left that the kit replaced', () => {
    assert.ok(existsSync(join(DOCS, '.nojekyll')));
    assert.ok(!existsSync(join(DOCS, 'search.js')), "search.js is the kit's now");
    for (const bundle of ['changelog', 'manual']) {
      const scripts = readdirSync(join(DOCS, 'i18n', bundle)).filter((n) => n.endsWith('.js'));
      assert.deepEqual(scripts, [], `i18n/${bundle}/*.js: the kit folds the long pages into i18n/<code>.js`);
    }
  });

  it('every kit page has no inline script; the join page keeps its own', () => {
    for (const page of KIT_PAGES) assert.doesNotMatch(html[page], /<script(?![^>]*\ssrc=)[^>]*>/, page);
    assert.ok(JOIN_SCRIPT.length > 1000, 'the join page still carries its guest script');
  });
});

describe('the docs site: the family look', () => {
  it('is dark only: no light palette, no theme switch, no light media query', () => {
    for (const [name, source] of [
      ['kit/kit.css', KIT_CSS],
      ['styles.css', JOIN_CSS],
    ]) {
      const css = source.replace(/\/\*[\s\S]*?\*\//g, '');
      assert.match(css, /color-scheme:\s*dark/, name);
      assert.doesNotMatch(css, /prefers-color-scheme/, name);
      assert.doesNotMatch(css, /\[data-theme|\.light\b|theme-toggle/, name);
    }
    for (const [page, source] of Object.entries(html)) {
      assert.match(source, /<meta name="color-scheme" content="dark" \/>/, page);
      assert.doesNotMatch(source, /data-theme|theme-toggle|prefers-color-scheme/, page);
    }
    for (const [name, source] of [
      ['kit/kit.js', KIT_JS],
      ['site.js', SITE_JS],
    ]) {
      assert.doesNotMatch(source.replace(/\/\*[\s\S]*?\*\//g, ''), /data-theme|prefers-color-scheme/, name);
    }
  });

  it('stands on the Freally ground in the Freally lime', () => {
    assert.equal(/--bg-base:\s*(#[0-9a-f]{6})/i.exec(KIT_CSS)?.[1], '#090c09');
    assert.equal(/--accent:\s*(#[0-9a-f]{6})/i.exec(KIT_CSS)?.[1], '#79d920');
    assert.equal(/--color-bg:\s*(#[0-9a-f]{6})/i.exec(JOIN_CSS)?.[1], '#090c09', 'the join page too');
    assert.equal(/--color-primary:\s*(#[0-9a-f]{6})/i.exec(JOIN_CSS)?.[1], '#79d920', 'the join page too');
    for (const page of KIT_PAGES) {
      assert.match(html[page], /<meta name="theme-color" content="#090c09" \/>/, page);
    }
  });

  it("is the kit's Capture site, locked to its own origin", () => {
    assert.equal(SITE_JSON.product, 'capture');
    assert.equal(SITE_JSON.name, 'Freally Capture');
    for (const page of KIT_PAGES) {
      assert.match(
        html[page],
        /<html lang="en" dir="ltr" class="no-js" data-page="\w+" data-product="capture" data-name="Freally Capture"/,
        page,
      );
      assert.match(html[page], /<meta http-equiv="Content-Security-Policy" content="default-src 'self'; script-src 'self';/, page);
      assert.match(html[page], /<link rel="stylesheet" href="kit\/kit\.css" \/>/, page);
      assert.match(html[page], /<script src="kit\/kit\.js"><\/script>/, page);
    }
  });

  it('names the released version in every footer — the one the app reports', () => {
    assert.equal(SITE_JSON.version, VERSION, 'site.json "version" is package.json\'s');
    assert.equal(SITE_JSON.status, 'kit.status.version');
    for (const page of KIT_PAGES) {
      assert.ok(html[page].includes(`<span class="status" data-i18n="kit.status.version">Version ${VERSION}</span>`), page);
    }
  });

  it("wears the owner's green Capture icon, large in the hero, and never the old one", () => {
    assert.equal(SITE_JSON.icon, 'capture-icon.png');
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
    for (const [page, source] of Object.entries(html)) assert.doesNotMatch(source, /freally-icon\.png/, page);
    for (const page of KIT_PAGES) {
      assert.match(html[page], /<a class="nav__brand" href="index\.html"><img src="capture-icon\.png"/, page);
    }
    assert.match(
      html['index.html'],
      /<div class="hero__core"><img src="capture-icon\.png" alt="" width="200" height="200" \/>/,
    );
    assert.match(html['join.html'], /<img class="mark" src="capture-icon\.png" alt="" width="96" height="96" \/>/);
  });

  it('has the navigation and the language picker on every page, and no report-a-bug link in the footer', () => {
    for (const [page, source] of Object.entries(html)) {
      assert.match(source, /<select class="locale"/, `${page}: the language picker`);
      for (const nav of KIT_PAGES) {
        assert.match(source, new RegExp(`<nav class="site-nav"[\\s\\S]*?href="${nav}"`), `${page}: ${nav}`);
      }
      const footer = /<footer\b[^>]*>([\s\S]*?)<\/footer>/.exec(source)?.[1];
      assert.ok(footer, `${page} has the footer`);
      assert.doesNotMatch(footer, /href="[^"]*report/i, `${page}: a report link in the footer`);
      assert.doesNotMatch(textOf(footer), /report a (?:bug|problem)/i, `${page}: report-a-bug in the footer`);
    }
  });
});

describe("the docs site: the owner's words", () => {
  const files = [
    ...walk(DOCS, {
      skipDirs: new Set(['vendor', 'fonts']),
      ext: new Set(['.html', '.js', '.json', '.md', '.css']),
    }),
    join(ROOT, 'CHANGELOG.md'),
  ];

  /** ⛔ Owner (2026-11-30): free, forever — never "free today" or "may be sold". */
  const ONLY_TODAY = /free today|price today|free to use today|may be sold|might not be free/i;
  /** AGPL-3.0-only since 2026-12-04 (GPL-3.0-only from 2026-12-01): never proprietary or "not open source" about Capture itself. */
  const CLOSED = /all rights reserved|not open source|source-available/i;
  const FOOTER = 'Free software under the GNU AGPL, version 3. © Mike Weaver. Free to use, forever.';

  it('says free, forever and AGPL-3.0, and never that it is free only today', () => {
    for (const file of files) {
      const text = readFileSync(file, 'utf8');
      assert.doesNotMatch(text, ONLY_TODAY, file);
    }
    const price = 'Freally Capture is free, forever: no paid tiers, no ads, nothing to buy.';
    for (const page of ['index.html', 'features.html']) {
      assert.ok(html[page].includes(`<p class="fineprint" data-i18n="kit.price">${price}</p>`), page);
    }
    for (const page of PAGES) {
      assert.ok(textOf(html[page]).includes(FOOTER), `${page}: the AGPL footer`);
      assert.doesNotMatch(textOf(html[page]), CLOSED, page);
    }
    assert.equal(SITE_JSON.strings['footer.licence'], FOOTER);
    assert.doesNotMatch(SITE_JSON.strings['site.description'], ONLY_TODAY);
    for (const code of OTHERS) {
      for (const catalogue of [readJson('i18n', `${code}.json`), readJson('i18n', 'join', `${code}.json`)]) {
        const footer = catalogue['footer.licence'];
        assert.ok(footer.includes('GNU AGPL') && footer.includes('Mike Weaver'), `${code} footer.licence`);
      }
    }
  });

  it('offers no download, and the home page says so', () => {
    assert.match(html['index.html'], /<strong data-i18n="kit.noDownloads">There are no downloads yet/);
    for (const page of PAGES) assert.doesNotMatch(html[page], /<a\b[^>]*\sdownload(?=[\s=>])/i, page);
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

  it("names no private repository's URL (the changelog keeps no reference links)", () => {
    for (const page of PAGES) assert.doesNotMatch(html[page], /github\.com\/MikesRuthless12/i, page);
    // ⚠ The kit renders a reference-link definition (`[1.0.0]: https://…`) as
    // a paragraph, so the changelog carries none.
    assert.doesNotMatch(readFileSync(join(ROOT, 'CHANGELOG.md'), 'utf8'), /^\s{0,3}\[[^\]]+\]:\s+\S+/m);
  });
});

describe('the docs site: 18 languages', () => {
  const english = readJson('i18n', 'en.json');
  const siteCatalogs = Object.fromEntries(CODES.map((code) => [code, readJson('i18n', `${code}.json`)]));

  it("the kit's picker offers exactly the 18, English first, Arabic right to left", () => {
    const picker = [...KIT_JS.matchAll(/\{ code: '([\w-]+)'/g)].map((m) => m[1]);
    assert.deepEqual(picker, CODES);
    assert.match(KIT_JS, /\{ code: 'ar', name: 'العربية', rtl: true \}/);
    const joinPicker = [...SITE_JS.matchAll(/\{ code: '([\w-]+)'/g)].map((m) => m[1]);
    assert.deepEqual(joinPicker, CODES, 'the join page offers the same 18');
    assert.match(SITE_JS, /document\.documentElement\.dir = locale\.rtl === true \? 'rtl' : 'ltr'/);
  });

  it('one language choice holds on every page, the join page included', () => {
    const kitKey = /var STORE_LOCALE = '([^']+)'/.exec(KIT_JS)?.[1];
    assert.ok(kitKey, 'the kit stores the choice');
    assert.equal(/var STORE_LOCALE = '([^']+)'/.exec(SITE_JS)?.[1], kitKey);
  });

  it("en.json is exactly the site's own keys on the kit's pages", () => {
    const used = new Set();
    for (const page of KIT_PAGES) {
      for (const key of keysOn(html[page])) {
        if (!/^(?:kit|changelog|manual)\./.test(key)) used.add(key);
      }
    }
    assert.deepEqual([...used].sort(), Object.keys(english).sort());
  });

  it("the site's 18 catalogues pass the locale rules: same keys, translated, no mojibake", () => {
    assert.deepEqual(
      problems(siteCatalogs, new Set(Object.keys(english)), {
        preserved: INVARIANT,
        sameAsEnglish: SAME_AS_ENGLISH.site,
      }),
      [],
    );
  });

  it('each language but English has its catalogue scripts; English is the markup', () => {
    for (const code of OTHERS) {
      assert.ok(existsSync(join(DOCS, 'i18n', `${code}.js`)), `i18n/${code}.js`);
      assert.ok(existsSync(join(DOCS, 'i18n', 'join', `${code}.js`)), `i18n/join/${code}.js`);
    }
    assert.ok(!existsSync(join(DOCS, 'i18n', 'en.js')), 'English is the markup');
    assert.ok(!existsSync(join(DOCS, 'i18n', 'join', 'en.js')), 'English is the markup');
  });

  it('a translated headline keeps its two colours and its cycling phrases', () => {
    for (const code of OTHERS) {
      const headline = siteCatalogs[code]['hero.headline'];
      assert.match(
        headline,
        /^<span class="hl-muted">[^<]+<\/span> ?<span class="cycle" data-cycle="hero.cycle">[^<]+<\/span>$/,
        code,
      );
      const phrases = siteCatalogs[code]['hero.cycle'].split('|');
      assert.equal(phrases.length, 3, `${code}: three cycling phrases`);
      assert.ok(headline.includes(`>${phrases[0]}</span>`), `${code}: the headline shows the first phrase`);
    }
  });

  it("the join page's 18 catalogues are exactly its English, and pass the locale rules", () => {
    const joinEn = Object.fromEntries(joinEnglish(html['join.html']));
    assert.deepEqual(readJson('i18n', 'join', 'en.json'), joinEn);
    const catalogs = Object.fromEntries(CODES.map((code) => [code, readJson('i18n', 'join', `${code}.json`)]));
    assert.deepEqual(
      problems(catalogs, new Set(Object.keys(joinEn)), {
        preserved: INVARIANT,
        sameAsEnglish: SAME_AS_ENGLISH.join,
      }),
      [],
    );
    assert.ok(SITE_JS.includes("script.src = 'i18n/join/' + code + '.js';"));
  });

  it('every rung of the ladder carries its "Done" pill, translated by the kit', () => {
    const rungs = [
      ...html['index.html'].matchAll(
        /<li class="rung rung--(\w+)[^"]*"><code class="rung__ver">(v[\d.]+)<\/code>(<span[^>]*>[^<]*<\/span>)/g,
      ),
    ];
    const ladder = readJson('ladder.json').rungs;
    assert.equal(rungs.length, ladder.length, 'the whole ladder is on the home page');
    assert.ok(rungs.length >= 20);
    for (const [, state, version, pill] of rungs) {
      assert.equal(state, 'done', version);
      assert.match(pill, /class="state state-done" data-i18n="kit.ladder.done">Done</, version);
    }
    for (const code of OTHERS) {
      const done = readJson('kit', 'i18n', `${code}.json`)['kit.ladder.done'];
      assert.ok(typeof done === 'string' && done !== '' && done !== 'Done', `${code}: "Done" translated`);
    }
  });
});

/** The long pages, each keyed block by block and translated whole. */
for (const [bundle, page, start] of [
  ['changelog', 'changelog.html', '<div class="releases">'],
  ['manual', 'documentation.html', '<div class="manual-body">'],
]) {
  describe(`the ${bundle}, in every language`, () => {
    const blocks = readJson('i18n', bundle, 'en.json');
    const source = html[page];
    const body = source.slice(source.indexOf(start), source.indexOf('</main>'));

    it('keys every heading, paragraph and item on the page, and en.json is exactly those', () => {
      assert.ok(source.includes(start), `${page} has its ${bundle}`);
      assert.ok(Object.keys(blocks).length > 250, `${bundle}: the whole of it`);
      const unkeyed = [...body.matchAll(/<(h[2-6]|p|li)(\s[^>]*)?>/g)]
        .filter((m) => !/\sdata-i18n-html="/.test(m[2] ?? ''))
        .map((m) => m[0]);
      assert.deepEqual(unkeyed, []);
      const keys = new Set([...body.matchAll(/data-i18n-html="([^"]+)"/g)].map((m) => m[1]));
      assert.deepEqual([...keys].sort(), Object.keys(blocks).sort());
    });

    it('is translated whole in every language, keeping its code, link targets and bold', () => {
      const spans = (s) => (s.match(/`[^`]+`/g) ?? []).sort();
      const targets = (s) => [...s.matchAll(/\]\(([^)\s]+)\)/g)].map((m) => m[1]).sort();
      const bolds = (s) => (s.match(/\*\*/g) ?? []).length;
      for (const code of OTHERS) {
        const translated = readJson('i18n', bundle, `${code}.json`);
        assert.deepEqual(
          Object.keys(translated).sort(),
          Object.keys(blocks).sort(),
          `${code}: the keys of en.json`,
        );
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

describe('the manual', () => {
  it('is docs/manual.md, chapter by chapter, with a contents entry for each', () => {
    const chapters = [...readFileSync(join(DOCS, 'manual.md'), 'utf8').matchAll(/^## (.+)$/gm)].map((m) => m[1]);
    assert.ok(chapters.length >= 20);
    for (const chapter of chapters) {
      assert.doesNotMatch(chapter, /\{#/, `"${chapter}": the kit takes no explicit heading ids`);
    }
    const toc = /<nav class="manual-toc"[\s\S]*?<\/nav>/.exec(html['documentation.html'])?.[0] ?? '';
    const entries = [...toc.matchAll(/<li><a href="#([^"]+)"/g)].map((m) => m[1]);
    assert.equal(entries.length, chapters.length);
    const ids = idsOn(html['documentation.html']);
    for (const id of entries) assert.ok(ids.has(id), `#${id}`);
  });
});

describe('the changelog', () => {
  const changelog = readFileSync(join(ROOT, 'CHANGELOG.md'), 'utf8');
  const headings = [...changelog.matchAll(/^## \[(\d[^\]]*)\]/gm)].map((m) => `v${m[1]}`);
  const done = readJson('ladder.json')
    .rungs.filter((rung) => rung.state === 'done')
    .map((rung) => rung.version);

  it('has a section of its own for every rung the ladder calls done', () => {
    for (const version of done) assert.ok(headings.includes(version), `CHANGELOG.md has no ${version}`);
  });

  it('lists each version once, newest first, and the page has no empty release', () => {
    assert.equal(new Set(headings).size, headings.length);
    const order = (v) => v.slice(1).split(/[.-]/).map((n) => Number.parseInt(n, 10) || 0);
    const sorted = [...headings].sort((a, b) => {
      const [x, y] = [order(a), order(b)];
      for (let i = 0; i < 3; i += 1) if (x[i] !== y[i]) return y[i] - x[i];
      return 0;
    });
    assert.deepEqual(headings, sorted);
    // ⚠ The kit renders every `##` as a release card: an empty `## [Unreleased]`
    // between releases would be a card with nothing in it.
    for (const card of html['changelog.html'].matchAll(/<article class="release[^"]*"[^>]*>([\s\S]*?)<\/article>/g)) {
      assert.match(card[1], /<\/h2>\s*\S/, 'a release card with nothing in it');
    }
  });

  it("is the site's changelog page, one card per version", () => {
    assert.equal(SITE_JSON.changelog, '../CHANGELOG.md');
    const cards = [...html['changelog.html'].matchAll(/<article class="release/g)].length;
    assert.equal(cards, [...changelog.matchAll(/^## /gm)].length);
  });
});

describe("the guest's join page", () => {
  // eslint-disable-next-line no-new-func
  const parseToken = new Function(
    `${/function parseToken\(input\) \{[\s\S]*?\n {6}\}/.exec(JOIN_SCRIPT)?.[0]}; return parseToken;`,
  )();

  // eslint-disable-next-line no-new-func
  const resolveInvite = new Function(
    `${/function resolveInvite\(token, now\) \{[\s\S]*?\n {6}\}/.exec(JOIN_SCRIPT)?.[0]}; return resolveInvite;`,
  )();
  const b64 = (json) => Buffer.from(JSON.stringify(json)).toString('base64url');
  const KEY = 'Q2FwdHVyZS1pbnZpdGUta2V5';

  // Gemini's review, S-28: the host admits a caller only with the invite's key,
  // so the page reads it (version 2) and sends it with its connection and calls.
  it("reads the invite's key, and refuses a version-1 invite as no longer valid", () => {
    const exp = Date.now() + 60_000;
    assert.deepEqual(resolveInvite(b64({ v: 2, p: 'host', exp, k: KEY }), Date.now()), {
      ok: true,
      peerId: 'host',
      exp,
      key: KEY,
    });
    assert.deepEqual(resolveInvite(b64({ v: 1, p: 'host', exp }), Date.now()), { ok: false, reason: 'expired' });
    assert.equal(resolveInvite(b64({ v: 2, p: 'host', exp }), Date.now()).ok, false);
    assert.equal(resolveInvite(b64({ v: 2, p: 'host', exp, k: 'short' }), Date.now()).ok, false);
  });

  it("sends the invite's key with its connection, its camera call and its screen share", () => {
    assert.match(JOIN_SCRIPT, /peer\.connect\(hostId, \{ metadata: \{ inv: invite\.key \} \}\)/);
    assert.match(JOIN_SCRIPT, /peer\.call\(hostId, camStream, \{\s*metadata: \{ kind: "cam", inv: invite\.key \},?\s*\}\)/);
    assert.match(JOIN_SCRIPT, /metadata: \{ kind: "screen", inv: invite\.key \}/);
  });

  it('reads the token the app puts in the fragment, and the older query form', () => {
    // ui/src/remote/invite.ts `webJoinLink`: `join.html#token=…`.
    assert.equal(parseToken('#token=abc_-123'), 'abc_-123');
    assert.equal(parseToken('?token=abc'), 'abc');
    assert.equal(parseToken('?x=1&token=abc'), 'abc');
    assert.equal(parseToken(''), null);
  });

  it('offers the app link only for an invite that reads and has not expired', () => {
    // S-45 (Gemini, 2026-12-01): the freally:// link was shown for any token,
    // malformed or expired, before the invite was checked.
    const offer = /if \((.*?)\) \{\s*const appLink = \$\("appLink"\);/.exec(JOIN_SCRIPT);
    assert.ok(offer, 'the app link is offered under a condition');
    assert.equal(offer[1], 'inviteNow().ok');
  });

  it('reads no token from a malformed escape, instead of stopping the page', () => {
    // B-42 (Gemini, 2026-12-01): decodeURIComponent threw on `%ZZ` before any
    // listener was attached, and the page was dead.
    assert.equal(parseToken('#token=%ZZ'), null);
  });

  it('keeps a session-ending message on screen', () => {
    // B-42: after Leave, a removal, a ban, the host ending it or giving up on
    // reconnecting, describeInvite() overwrote the message with "You're
    // invited". settleInvite() only re-enables Join while the invite is good.
    for (const key of ['join.status.left', 'join.status.ended', 'join.status.noReconnect']) {
      const at = JOIN_SCRIPT.indexOf(`"${key}"`);
      const next = /(settleInvite|describeInvite)\(\)/.exec(JOIN_SCRIPT.slice(at, at + 400));
      assert.ok(at >= 0, key);
      assert.equal(next?.[1], 'settleInvite', key);
    }
  });

  it('clears the cue and the green-room banner when a session ends', () => {
    // B-42: teardown() left the cue countdown running and both banners up.
    const teardown = /function teardown\(\) \{[\s\S]*?\n {6}\}/.exec(JOIN_SCRIPT)?.[0] ?? '';
    for (const piece of ['clearInterval(cueTimer)', '$("cueBanner").hidden = true', '$("greenBanner").hidden = true']) {
      assert.ok(teardown.includes(piece), piece);
    }
  });

  it("still speaks the app's protocol and offers the app link", () => {
    for (const piece of [
      't === "host"',
      't === "cue"',
      't === "greenRoom"',
      't === "bye"',
      'kind: "screen"',
      'freally://join?token=',
    ]) {
      assert.ok(JOIN_SCRIPT.includes(piece), piece);
    }
    assert.match(html['join.html'], /<script src="vendor\/peerjs\.min\.js"><\/script>/);
    assert.match(html['join.html'], /<script src="site\.js"><\/script>/);
    assert.match(html['join.html'], /<link rel="stylesheet" href="styles\.css" \/>/);
  });

  it('gets its strings from site.js, in the language on the page', () => {
    assert.ok(SITE_JS.includes('window.CAPTURE_T = function (key, english, values)'));
    assert.ok(SITE_JS.includes("new CustomEvent('capture:locale'"));
    assert.ok(JOIN_SCRIPT.includes('window.CAPTURE_T(key, english, values)'));
    assert.ok(JOIN_SCRIPT.includes('document.addEventListener("capture:locale"'));
  });
});
