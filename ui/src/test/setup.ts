import "@testing-library/jest-dom/vitest";

import { cleanup } from "@testing-library/react";
import { afterEach } from "vitest";

// Vitest runs without injected globals, so Testing Library cannot register
// its automatic cleanup hook — do it explicitly.
afterEach(() => {
  cleanup();
});

// jsdom ships no ResizeObserver; the preview panel sizes its canvas with one.
// A no-op stand-in is enough — layout geometry isn't asserted in jsdom.
if (typeof globalThis.ResizeObserver === "undefined") {
  class ResizeObserverStub {
    observe() {}
    unobserve() {}
    disconnect() {}
  }
  globalThis.ResizeObserver = ResizeObserverStub as unknown as typeof ResizeObserver;
}

// Node 25+ defines its own global `localStorage`, undefined unless Node is
// given a storage file, and it hides jsdom's: on this machine nothing a test
// saved was kept, while GitHub's runners (Node 22) kept it, so a test could
// pass here and fail there (2026-12-04). Every run gets a working storage.
if (typeof window !== "undefined" && !window.localStorage) {
  class MemoryStorage implements Storage {
    private items = new Map<string, string>();
    get length(): number {
      return this.items.size;
    }
    key(index: number): string | null {
      return [...this.items.keys()][index] ?? null;
    }
    getItem(key: string): string | null {
      return this.items.has(key) ? (this.items.get(key) as string) : null;
    }
    setItem(key: string, value: string): void {
      this.items.set(key, String(value));
    }
    removeItem(key: string): void {
      this.items.delete(key);
    }
    clear(): void {
      this.items.clear();
    }
  }
  const storage = new MemoryStorage();
  Object.defineProperty(window, "localStorage", { value: storage, configurable: true });
  Object.defineProperty(globalThis, "localStorage", { value: storage, configurable: true });
}
