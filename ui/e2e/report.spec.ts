import fs from "node:fs";

import { expect, test, type Page } from "@playwright/test";

// The bug report (owner, 2026-10-01), end to end against the mocked IPC: a
// Report button only beside an error the app made, the crash banner only after
// the EULA, and every report page asked for — never sent from the app. The mock
// answers as a build WITH a report key (`e2e/tauri-mock.js`); it opens nothing,
// it records what the UI asked for in `window.__reports`.
const DIR = "e2e/screenshots";
fs.mkdirSync(DIR, { recursive: true });

type Reports = {
  opened: Array<{ report: number; lang: string }>;
  crashes: Array<{ send: boolean; lang: string }>;
};

const FAULT = "could not start the recording writer: the OS refused a thread (gallery)";
const REFUSAL = "stop the audio-only recording before starting a video one";

async function boot(page: Page, query = "") {
  await page.addInitScript({ path: "e2e/tauri-mock.js" });
  await page.goto("/" + query);
}

async function studioReady(page: Page) {
  await page.getByRole("button", { name: "Add a source" }).waitFor({ timeout: 15_000 });
  await page.waitForTimeout(400);
}

const reports = (page: Page) =>
  page.evaluate(() => (window as unknown as { __reports: Reports }).__reports);

async function startRecording(page: Page) {
  await page
    .getByRole("button", { name: /Start Recording/ })
    .first()
    .click();
}

test("22 — a fault the app made offers Report, which opens its page", async ({ page }) => {
  await boot(page, `?fault=${encodeURIComponent(FAULT)}`);
  await studioReady(page);
  await startRecording(page);

  const line = page.getByRole("alert").filter({ hasText: FAULT });
  await expect(line).toBeVisible();
  const report = line.getByTestId("report");
  await expect(report).toHaveText("Report");
  await page.screenshot({ path: `${DIR}/22-report-beside-a-fault.png` });

  await report.click();
  await expect.poll(async () => (await reports(page)).opened).toEqual([{ report: 7, lang: "en" }]);
});

test("a refusal offers no Report", async ({ page }) => {
  await boot(page, `?refusal=${encodeURIComponent(REFUSAL)}`);
  await studioReady(page);
  await startRecording(page);

  await expect(page.getByRole("alert").filter({ hasText: REFUSAL })).toBeVisible();
  await page.waitForTimeout(300);
  await expect(page.getByTestId("report")).toHaveCount(0);
  expect((await reports(page)).opened).toEqual([]);
});

test("23 — the crash kept from the last run: Report opens it, then it is gone", async ({
  page,
}) => {
  await boot(page, "?crash=1");
  await studioReady(page);

  const banner = page.getByTestId("crash-banner");
  await expect(banner).toContainText("Freally Capture stopped unexpectedly last time.");
  await page.screenshot({ path: `${DIR}/23-crash-banner.png` });

  await banner.getByRole("button", { name: "Report" }).click();
  await expect(banner).toHaveCount(0);
  expect((await reports(page)).crashes).toEqual([{ send: true, lang: "en" }]);
});

test("Dismiss forgets the kept crash without opening a page", async ({ page }) => {
  await boot(page, "?crash=1");
  await studioReady(page);

  await page.getByTestId("crash-dismiss").click();
  await expect(page.getByTestId("crash-banner")).toHaveCount(0);
  await expect.poll(async () => (await reports(page)).crashes).toEqual([
    { send: false, lang: "en" },
  ]);
});

test("nothing is offered over the EULA gate", async ({ page }) => {
  await boot(page, "?eula=0&crash=1");
  await page.getByRole("button", { name: /I Agree/ }).waitFor({ timeout: 15_000 });
  await page.waitForTimeout(400);
  await expect(page.getByTestId("crash-banner")).toHaveCount(0);
});
