import { existsSync } from "node:fs";
import { join } from "node:path";
import { expect, pastFirstRun, scratch, test } from "./fixtures";

test("the release app starts, past the agreement and the first-run wizard, into the studio @app.start @app.eula", async ({
  app,
}) => {
  await pastFirstRun(app);
  await expect(app.getByRole("button", { name: "Add a scene" })).toBeVisible();
});

test("it runs portable in the leg's scratch folder, never the owner's own @app.portable", async ({
  app,
}) => {
  const status = await app.evaluate(() =>
    (
      window as unknown as {
        __TAURI_INTERNALS__: { invoke: (c: string) => Promise<{ portable: boolean }> };
      }
    ).__TAURI_INTERNALS__.invoke("portable_status"),
  );
  expect(status.portable).toBe(true);
  expect(existsSync(join(scratch, "freally-portable.txt"))).toBe(true);
});

test("the window's title is the app's name, as plain text @app.title-bar", async ({ app }) => {
  await expect(app).toHaveTitle("Freally Capture");
  await expect(app.locator("[class*='wordmark'], .wordmark")).toHaveCount(0);
});

test("the intro played on this first run and recorded it, so it never plays again @app.intro-first-run", async ({
  app,
}) => {
  await pastFirstRun(app);
  await expect
    .poll(() => existsSync(join(scratch, "FreallyData", "data", "splash.json")))
    .toBe(true);
});
