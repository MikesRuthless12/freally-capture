/**
 * Settings ▸ Accessibility's colour vision repaints every colour that carries a
 * meaning in Capture (2026-12-05). Capture paints with Tailwind's palette
 * (red for live, stop and errors; green for preview and good; amber for
 * warnings), so each mode remaps those families at their source, and the
 * text shades stay readable on the studio's ground (WCAG AA, 4.5:1).
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { contrastRatio } from "../../ui-kit/a11y.js";

const css = readFileSync(join(__dirname, "..", "..", "styles", "a11y.css"), "utf8");
const GROUND = "#0a0a0b"; // --color-havoc-bg, the dark studio

function block(selector: string): Record<string, string> {
  const start = css.indexOf(`${selector} {`);
  expect(start, `no rule for ${selector}`).toBeGreaterThan(-1);
  const body = css.slice(css.indexOf("{", start) + 1, css.indexOf("}", start));
  return Object.fromEntries(
    body
      .split(";")
      .map((line) => line.trim().match(/^(--[\w-]+):\s*(#[0-9a-f]{6})/i))
      .filter((m): m is RegExpMatchArray => m !== null)
      .map((m) => [m[1], m[2]]),
  );
}

describe("colour vision in Capture", () => {
  for (const mode of ["red-green", "blue-yellow", "mono"]) {
    it(`${mode}: live, good and warning are repainted, and their text reads on the studio`, () => {
      const vars = block(`:root[data-color-vision="${mode}"]`);
      for (const family of ["red", "emerald", "green", "amber"]) {
        for (const shade of [200, 300, 400, 500]) {
          expect(vars[`--color-${family}-${shade}`], `${mode} ${family}-${shade}`).toBeDefined();
        }
        for (const shade of [200, 300, 400]) {
          expect(contrastRatio(vars[`--color-${family}-${shade}`], GROUND)).toBeGreaterThanOrEqual(
            4.5,
          );
        }
      }
      // red and green, the pair red-green vision loses, are never the same colour
      expect(vars["--color-red-400"]).not.toBe(vars["--color-emerald-400"]);
    });
  }

  it("high contrast wins over the theme's own colours, written on <html>", () => {
    expect(css).toMatch(
      /:root\[data-contrast="high"\] \{[^}]*--color-havoc-bg: #000000 !important/,
    );
    expect(css).toMatch(
      /:root\[data-contrast="high"\] \{[^}]*--color-havoc-text: #ffffff !important/,
    );
  });
});
