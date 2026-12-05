/**
 * Every control reachable from the keyboard (the owner's accessibility rule,
 * 2026-12-04: "the whole app works from the keyboard alone"). Found 2026-12-05
 * by the app leg: each scene's Backdrop, Move and Remove buttons were
 * `hidden group-hover:flex`, shown only while the mouse was over the row, so a
 * keyboard never reached them. Anything shown on hover is shown on focus too.
 */
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const SRC = join(__dirname, "..");

function sources(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) return /__tests__|kit$/.test(name) ? [] : sources(path);
    return /\.tsx$/.test(name) ? [path] : [];
  });
}

describe("nothing is shown only to the mouse", () => {
  it("every group-hover reveal is a group-focus-within reveal too", () => {
    const missing: string[] = [];
    for (const file of sources(SRC)) {
      readFileSync(file, "utf8")
        .split("\n")
        .forEach((line, index) => {
          const reveal = line.match(/group-hover:(flex|block|inline-flex|opacity-100|visible)\b/);
          if (reveal && !line.includes(`group-focus-within:${reveal[1]}`))
            missing.push(`${file.slice(SRC.length + 1)}:${index + 1}`);
        });
    }
    expect(missing).toEqual([]);
  });
});
