/**
 * A small, deliberately limited Markdown renderer for the docs site — ported
 * from Freally Flipcopy's `scripts/lib/markdown.mjs`.
 *
 * ⛔⛔ **NOT A LIBRARY, AND THAT IS THE POINT.** The site carries no
 * third-party script and no CDN, and the generator has no dependency at all.
 * This covers exactly what `CHANGELOG.md` and `docs/manual.md` use.
 *
 * ⛔ **Everything is escaped first and markup is produced second.** There is no
 * raw-HTML passthrough: a `<script>` written into a source renders as the text
 * `<script>`.
 *
 * ▶ Three things Capture's sources need that Flipcopy's did not:
 *   · **block quotes** — `CHANGELOG.md` opens each release with one, and the
 *     manual's tips and notes are one. A quote is paragraphs only (no list or
 *     heading inside it): `> + all 74 …` is a sentence, not a list;
 *   · **a `+` bullet only at the start of a line** — inside a list item an
 *     indented `+ hold` is the middle of a sentence ("hysteresis + hold"),
 *     never a nested list;
 *   · **an explicit heading id**, `## Game capture {#game-capture}`, so the
 *     manual's anchors stay where the app and old links point.
 *
 * ⚠ **What it does NOT support, on purpose:** raw HTML, images, footnotes,
 * nested lists (they flatten), reference links (their definitions are dropped,
 * as Markdown does), setext headings.
 */

/** ⛔ First, always, and before anything else looks at the text. */
export function escapeHtml(text) {
  return String(text)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

/** A heading's `id`, so every section is linkable. */
function slug(text) {
  return String(text)
    .toLowerCase()
    .replace(/[^\p{L}\p{N}]+/gu, '-')
    .replace(/^-+|-+$/g, '')
    .slice(0, 80);
}

/**
 * Inline spans: code, bold, italic, and links.
 *
 * ⚠ **Code first**, so a backtick span containing an asterisk is not also
 * italicised. The span is lifted out, the rest is processed, and it is put
 * back. ⛔ U+0000 is the sentinel, and it is removed from the input first, so
 * it cannot collide with the source.
 */
function inline(text) {
  const held = [];
  let work = escapeHtml(text)
    .split('\u0000')
    .join('')
    .replace(/`([^`]+)`/g, (_match, code) => {
      held.push(`<code>${code}</code>`);
      return `\u0000${held.length - 1}\u0000`;
    });

  work = work
    // ⚠ `**` before `*`, or every bold becomes two empty italics.
    .replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>')
    .replace(/(^|[^*\w])\*([^*\s][^*]*)\*/g, '$1<em>$2</em>')
    // ⚠ Only `http(s)` and relative links. A `javascript:` href written into a
    // markdown file would otherwise become a live one.
    .replace(/\[([^\]]+)\]\((https?:\/\/[^\s)]+|[^\s):]+)\)/g, '<a href="$2">$1</a>');

  // eslint-disable-next-line no-control-regex
  return work.replace(/\u0000(\d+)\u0000/g, (_match, index) => held[Number(index)] ?? '');
}

/** One line of inline Markdown as HTML — the spans a translated block is written in. */
export const renderInline = inline;

/**
 * Renders a whole Markdown document.
 *
 * @param {string} source
 * @param {{
 *   skipFirstHeading?: boolean,
 *   blockKey?: (text: string) => string,
 *   headings?: Array<{ level: number, id: string, text: string, key: string | null }>,
 * }} [options]
 *   `skipFirstHeading` drops the document's own title when the page already has
 *   one. `blockKey` names each heading, paragraph and list item for
 *   translation: it is given the block's own Markdown and its answer becomes
 *   the element's `data-i18n-html`. `headings`, when given, collects every
 *   rendered heading (the manual's table of contents is built from it).
 * @returns {string} HTML
 */
export function renderMarkdown(source, options = {}) {
  const lines = String(source).replace(/\r\n/g, '\n').split('\n');
  const out = [];

  let paragraph = [];
  let list = null;
  let quote = null;
  let seenHeading = false;

  // ⛔⛔ **EVERY ID ON THE PAGE IS UNIQUE.** A changelog repeats its section
  // names by design (`Added`, `Fixed`), so a sub-heading is always named after
  // its release — `1-2-1-…-fixed` — and `-2` is the last resort.
  const usedIds = new Map();
  let section = null;
  const uniqueId = (text, level, explicit) => {
    const own = explicit ?? slug(text);
    const base = explicit === null && level > 2 && section !== null ? `${section}-${own}` : own;
    const seen = usedIds.get(base) ?? 0;
    usedIds.set(base, seen + 1);
    const id = seen === 0 ? base : `${base}-${seen + 1}`;
    if (seen > 0) usedIds.set(id, (usedIds.get(id) ?? 0) + 1);
    if (level === 2) section = id;
    if (level === 1) section = null;
    return id;
  };

  const keyOf = (text) => (options.blockKey ? options.blockKey(text) : null);
  const keyed = (key) => (key === null ? '' : ` data-i18n-html="${escapeHtml(key)}"`);

  const flushParagraph = () => {
    if (paragraph.length === 0) return;
    const text = paragraph.join(' ');
    out.push(`<p${keyed(keyOf(text))}>${inline(text)}</p>`);
    paragraph = [];
  };
  const flushList = () => {
    if (list === null) return;
    out.push(`<${list.tag}>`);
    for (const item of list.items) out.push(`<li${keyed(keyOf(item))}>${inline(item)}</li>`);
    out.push(`</${list.tag}>`);
    list = null;
  };
  const flushQuote = () => {
    if (quote === null) return;
    const paragraphs = quote.filter((p) => p.length > 0).map((p) => p.join(' '));
    out.push('<blockquote>');
    for (const text of paragraphs) out.push(`<p${keyed(keyOf(text))}>${inline(text)}</p>`);
    out.push('</blockquote>');
    quote = null;
  };
  const flush = () => {
    flushParagraph();
    flushList();
    flushQuote();
  };

  for (let i = 0; i < lines.length; i += 1) {
    const line = lines[i];

    // ── block quote ────────────────────────────────────────────────────────
    const quoted = /^\s*>\s?(.*)$/.exec(line);
    if (quoted !== null) {
      if (quote === null) {
        flush();
        quote = [[]];
      }
      if (quoted[1].trim() === '') quote.push([]);
      else quote[quote.length - 1].push(quoted[1].trim());
      continue;
    }
    if (quote !== null) flushQuote();

    // ── blank ──────────────────────────────────────────────────────────────
    if (line.trim() === '') {
      flush();
      continue;
    }

    // ── a link reference definition ────────────────────────────────────────
    // `[0.56.0]: https://…` renders as nothing in Markdown, and the renderer
    // has no reference links to resolve, so the definition is dropped — never
    // printed as a paragraph of bare URLs (they name a private repository's
    // release pages, which the site must not link).
    if (/^\s{0,3}\[[^\]]+\]:\s+\S+/.test(line)) {
      flush();
      continue;
    }

    // ── heading ────────────────────────────────────────────────────────────
    const heading = /^(#{1,6})\s+(.*)$/.exec(line);
    if (heading !== null) {
      flush();
      const isFirst = !seenHeading;
      seenHeading = true;
      if (isFirst && options.skipFirstHeading === true) continue;
      const level = heading[1].length;
      let text = heading[2].replace(/\s+#+\s*$/, '');
      let explicit = null;
      const pinned = /\s*\{#([a-z0-9-]+)\}\s*$/.exec(text);
      if (pinned !== null) {
        explicit = pinned[1];
        text = text.slice(0, pinned.index);
      }
      const id = uniqueId(text, level, explicit);
      const key = keyOf(text);
      options.headings?.push({ level, id, text, key });
      out.push(`<h${level} id="${escapeHtml(id)}"${keyed(key)}>${inline(text)}</h${level}>`);
      continue;
    }

    // ── horizontal rule ────────────────────────────────────────────────────
    if (/^\s*(?:---+|\*\*\*+|___+)\s*$/.test(line)) {
      flush();
      out.push('<hr />');
      continue;
    }

    // ── list ───────────────────────────────────────────────────────────────
    // ⚠ `+` starts an item only in the first column (see the header note).
    const bullet = /^(?:\s*[-*]|[+])\s+(.*)$/.exec(line);
    const numbered = /^\s*\d+[.)]\s+(.*)$/.exec(line);
    if (bullet !== null || numbered !== null) {
      flushParagraph();
      const tag = bullet !== null ? 'ul' : 'ol';
      const text = (bullet ?? numbered)[1];
      if (list === null || list.tag !== tag) {
        flushList();
        list = { tag, items: [] };
      }
      list.items.push(text);
      continue;
    }

    // ── a continuation of the item or paragraph above ──────────────────────
    if (list !== null) {
      list.items[list.items.length - 1] += ` ${line.trim()}`;
      continue;
    }
    paragraph.push(line.trim());
  }

  flush();
  return out.join('\n');
}

/**
 * The visible text of an HTML fragment, for the search index and the tests.
 * Tags out, entities back, whitespace collapsed.
 */
export function textOf(html) {
  return String(html)
    .replace(/<(script|style)[\s\S]*?<\/\1>/gi, ' ')
    .replace(/<[^>]+>/g, ' ')
    .replace(/&amp;/g, '&')
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&quot;/g, '"')
    .replace(/&#39;/g, "'")
    .replace(/&nbsp;/g, ' ')
    .replace(/\s+/g, ' ')
    .trim();
}
