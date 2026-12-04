/**
 * Gemini's review, S-27: a pack's network sources (a Browser page, a Freally
 * Link, a LAN ingest) arrive held, each waiting for its Retry. The import's
 * summary says so, in the person's language, only when there are some.
 */
import { describe, expect, it } from "vitest";

import type { PackImportReport } from "../api/commands";
import { t } from "../i18n/t";
import { packImportSummary } from "../lib/packImportSummary";

const REPORT: PackImportReport = {
  collectionName: "Show",
  sceneCount: 2,
  sourceCount: 5,
  relinked: 1,
  external: 0,
  attribution: 0,
  held: 0,
};

describe("the pack import summary", () => {
  it("says nothing about held sources when none arrived held", () => {
    const summary = packImportSummary(t, REPORT);
    expect(summary).toContain("Show");
    expect(summary).not.toContain("Retry");
  });

  it("says how many network sources wait for their Retry", () => {
    const summary = packImportSummary(t, { ...REPORT, held: 3 });
    expect(summary).toContain("3");
    expect(summary).toContain("Retry");
  });
});
