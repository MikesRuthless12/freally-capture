/**
 * NOTHING MOVES WHILE IDLE (the fleet's rule, owner 2026-11-22; Gemini's review, O-3).
 *  - visibleInterval stops while the window is hidden and reads at once when it is shown again;
 *  - the panels that stay mounted (the preview, the controls dock, the recorder, the settings
 *    and the pickers) poll through it, never a bare setInterval;
 *  - the preview's region follows layout through a ResizeObserver, not a 150 ms timer;
 *  - the virtual camera's status stops being polled once the camera is known unavailable;
 *  - no stylesheet or component of the app's own holds an endless CSS animation.
 */
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, resolve } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { visibleInterval } from "../visibleInterval";

const SRC = resolve(process.cwd(), "src");
const KITS = new Set(["intro-kit", "cursor-kit", "plot-kit", "eula-kit", "ui-kit"]);

function setHidden(hidden: boolean) {
  Object.defineProperty(document, "visibilityState", {
    configurable: true,
    get: () => (hidden ? "hidden" : "visible"),
  });
  document.dispatchEvent(new Event("visibilitychange"));
}

afterEach(() => {
  setHidden(false);
  vi.useRealTimers();
});

describe("visibleInterval", () => {
  it("polls while visible, stops while hidden, and reads at once when shown again", () => {
    vi.useFakeTimers();
    const fn = vi.fn();
    const stop = visibleInterval(fn, 1000);
    vi.advanceTimersByTime(3000);
    expect(fn).toHaveBeenCalledTimes(3);
    setHidden(true);
    vi.advanceTimersByTime(10_000);
    expect(fn).toHaveBeenCalledTimes(3);
    setHidden(false);
    expect(fn).toHaveBeenCalledTimes(4);
    vi.advanceTimersByTime(1000);
    expect(fn).toHaveBeenCalledTimes(5);
    stop();
    vi.advanceTimersByTime(5000);
    expect(fn).toHaveBeenCalledTimes(5);
  });

  it("starts paused when the window is already hidden", () => {
    vi.useFakeTimers();
    setHidden(true);
    const fn = vi.fn();
    const stop = visibleInterval(fn, 500);
    vi.advanceTimersByTime(5000);
    expect(fn).not.toHaveBeenCalled();
    stop();
  });
});

function files(dir: string, out: string[] = []): string[] {
  for (const name of readdirSync(dir)) {
    if (KITS.has(name) || name === "__tests__") continue;
    const path = join(dir, name);
    if (statSync(path).isDirectory()) files(path, out);
    else if (/\.(css|tsx?)$/.test(name) && !/\.test\./.test(name)) out.push(path);
  }
  return out;
}

describe("the app is still while idle", () => {
  const read = (p: string) => readFileSync(join(SRC, p), "utf8");

  it("the always-mounted panels poll only while visible", () => {
    for (const p of [
      "panels/PreviewPanel.tsx",
      "panels/ControlsDock.tsx",
      "panels/Recordings.tsx",
      "panels/SettingsPanel.tsx",
      "panels/ScenesRail.tsx",
      "panels/SourcesRail.tsx",
    ]) {
      expect(read(p), p).not.toMatch(/\bsetInterval\(/);
      expect(read(p), p).toMatch(/visibleInterval\(/);
    }
  });

  it("the preview's region follows layout without a 150 ms timer", () => {
    const panel = read("panels/PreviewPanel.tsx");
    expect(panel).not.toMatch(/visibleInterval\(report, 150\)|setInterval\(report, 150\)/);
    expect(panel).toMatch(/new ResizeObserver\(report\)/);
  });

  it("the virtual camera stops being polled once it is known unavailable", () => {
    expect(read("panels/ControlsDock.tsx")).toMatch(/next\.available === false\) stopPolling\(\)/);
  });

  it("no endless CSS animation in the app's own code", () => {
    const loops = files(SRC).filter((f) =>
      /animation[^;{}]*\binfinite\b|animation-iteration-count\s*:\s*infinite|iterations:\s*Infinity/.test(
        readFileSync(f, "utf8"),
      ),
    );
    expect(loops).toEqual([]);
  });
});
