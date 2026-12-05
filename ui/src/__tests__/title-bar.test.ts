import { readFileSync } from "node:fs";
import { join } from "node:path";

import { afterEach, describe, expect, it, vi } from "vitest";

/**
 * ⛔⛔ THE NAME IN THE TITLE BAR (the owner, 2026-12-04, a fleet rule): the title
 * bar changes colour with the app and carries the app's name as plain text,
 * like any desktop app (*"keep the titlebar that changes color with the app and
 * keep the name inside the titlebar"*, *"Plain text"*). Capture keeps the
 * system's bar, which draws the window's title; it was never told the app's
 * theme, so a light studio sat under a dark bar. Now every theme applied tells
 * the window too (Tauri's `setTheme`), and a test pins it.
 */

const setTheme = vi.fn<(theme: string | null) => Promise<void>>(async () => {});
vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({ setTheme }),
}));

const { applyTheme, captionTheme, DARK_PALETTE } = await import("../theme/theme");

const TAURI = join(__dirname, "..", "..", "..", "src-tauri");

afterEach(() => setTheme.mockClear());

describe("the title bar", () => {
  it("carries the name: the main window's title, drawn by the system's bar", () => {
    const conf = JSON.parse(readFileSync(join(TAURI, "tauri.conf.json"), "utf8")) as {
      app: { windows: { label?: string; title?: string; decorations?: boolean }[] };
    };
    const main = conf.app.windows.find((w) => (w.label ?? "main") === "main")!;
    expect(main.title).toBe("Freally Capture");
    expect(main.decorations ?? true).toBe(true);
  });

  it("follows the theme: light, dark, and a custom palette by its ground", () => {
    expect(captionTheme({ mode: "dark", accent: "#4a9eff" })).toBe("dark");
    expect(captionTheme({ mode: "light", accent: "#4a9eff" })).toBe("light");
    expect(captionTheme({ mode: "custom", accent: "#4a9eff", palette: DARK_PALETTE })).toBe("dark");
    const paper = { ...DARK_PALETTE, bg: "#f6f1e7", panel: "#ffffff", text: "#1b1b1b" };
    expect(captionTheme({ mode: "custom", accent: "#4a9eff", palette: paper })).toBe("light");
    expect(captionTheme({ mode: "custom", accent: "#4a9eff" })).toBe("dark");
  });

  it("is told on every theme applied", () => {
    applyTheme({ mode: "light", accent: "#4a9eff" }, document.documentElement);
    expect(setTheme).toHaveBeenLastCalledWith("light");
    applyTheme({ mode: "dark", accent: "#4a9eff" }, document.documentElement);
    expect(setTheme).toHaveBeenLastCalledWith("dark");
  });

  it("may be told: the main window's capability allows it", () => {
    const cap = JSON.parse(readFileSync(join(TAURI, "capabilities", "default.json"), "utf8")) as {
      permissions: string[];
    };
    expect(cap.permissions).toContain("core:window:allow-set-theme");
  });
});
