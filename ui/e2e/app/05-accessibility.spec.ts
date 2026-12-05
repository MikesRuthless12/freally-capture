import { expect, pastFirstRun, test } from "./fixtures";

const openSettings = async (app: import("@playwright/test").Page) => {
  await app
    .getByRole("menubar", { name: "Application menu" })
    .getByRole("menuitem", { name: "File", exact: true })
    .click();
  await app.getByRole("menuitem", { name: "Settings…" }).click();
  await app.getByRole("tab", { name: "Accessibility" }).click();
};

test("Settings ▸ Accessibility puts colour vision, contrast and text size on the window, and back @app.accessibility", async ({
  app,
}) => {
  await pastFirstRun(app);
  const attrs = () =>
    app.evaluate(() => ({
      cv: document.documentElement.getAttribute("data-color-vision"),
      contrast: document.documentElement.getAttribute("data-contrast"),
      zoom: document.documentElement.style.zoom,
    }));
  await openSettings(app);
  await app.getByLabel("Colour vision").selectOption("red-green");
  await app.getByLabel("Contrast").selectOption("high");
  await app.getByLabel("Text size").selectOption("125");
  // a draft never shows: nothing on the window until OK
  expect((await attrs()).cv).toBe(null);
  await app.getByRole("button", { name: "OK", exact: true }).click();
  await expect.poll(attrs).toEqual({ cv: "red-green", contrast: "high", zoom: "1.25" });
  // red, the colour red-green vision loses, is repainted at its source
  const red = await app.evaluate(() =>
    getComputedStyle(document.documentElement).getPropertyValue("--color-red-500").trim(),
  );
  expect(red.toLowerCase()).toBe("#d55e00");

  await openSettings(app);
  await app.getByLabel("Colour vision").selectOption("none");
  await app.getByLabel("Contrast").selectOption("system");
  await app.getByLabel("Text size").selectOption("100");
  await app.getByRole("button", { name: "OK", exact: true }).click();
  await expect.poll(async () => (await attrs()).cv).toBe(null);
});
