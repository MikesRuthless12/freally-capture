/**
 * Settings ▸ Accessibility, applied (the owner, 2026-12-04: really good
 * accessibility in every app). The logic is the UI kit's (`ui-kit/a11y.js`,
 * synced, never edited here): `data-color-vision`, `data-contrast` and
 * `data-reduce-motion` on `<html>`, and the text size as the page's zoom.
 * App applies the kept settings whenever they change (load, Apply or OK, a
 * backup restored). "system" follows the OS, live.
 */
import {
  applyAccessibility,
  resolveAccessibility,
  watchSystemAccessibility,
} from "../ui-kit/a11y.js";
import type { AccessibilitySettings as KitSettings } from "../ui-kit/a11y";
import type { AccessibilitySettings } from "../api/types";

let current: Partial<KitSettings> = {};
let stopWatching: (() => void) | null = null;

export function applyAccessibilitySettings(settings: AccessibilitySettings | undefined): void {
  if (typeof document === "undefined" || !settings) return;
  current = {
    colorVision: settings.colorVision,
    contrast: settings.contrast,
    reduceMotion: settings.reduceMotion,
    textScale: (settings.textSize ?? 100) / 100,
  };
  applyAccessibility(resolveAccessibility(current));
  if (!stopWatching && typeof window !== "undefined" && typeof window.matchMedia === "function") {
    stopWatching = watchSystemAccessibility(() =>
      applyAccessibility(resolveAccessibility(current)),
    );
  }
}
