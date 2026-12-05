import { expect, pastFirstRun, test } from "./fixtures";

test("every top-level menu opens with its items and closes again @app.menus", async ({ app }) => {
  await pastFirstRun(app);
  const bar = app.getByRole("menubar", { name: "Application menu" });
  const tops = bar.getByRole("menuitem");
  const count = await tops.count();
  expect(count).toBeGreaterThan(2);
  for (let i = 0; i < count; i++) {
    await tops.nth(i).click();
    const menu = app.getByRole("menu").last();
    await expect(menu).toBeVisible();
    expect(await menu.getByRole("menuitem").count()).toBeGreaterThan(0);
    await app.keyboard.press("Escape");
    await expect(app.getByRole("menu")).toHaveCount(0);
  }
});

test("Settings opens from File, with OK, Cancel and Apply; Cancel and OK close it @app.settings", async ({
  app,
}) => {
  await pastFirstRun(app);
  const openSettings = async () => {
    await app
      .getByRole("menubar", { name: "Application menu" })
      .getByRole("menuitem", { name: "File", exact: true })
      .click();
    await app.getByRole("menuitem", { name: "Settings…" }).click();
    await expect(app.getByRole("dialog")).toBeVisible();
  };
  await openSettings();
  for (const name of ["OK", "Cancel", "Apply"])
    await expect(app.getByRole("button", { name, exact: true })).toBeVisible();
  await app.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(app.getByRole("dialog")).toHaveCount(0);
  await openSettings();
  await app.getByRole("button", { name: "OK", exact: true }).click();
  await expect(app.getByRole("dialog")).toHaveCount(0);
});

test("the page wears a theme the window was told @app.theme", async ({ app }) => {
  await pastFirstRun(app);
  const theme = await app.evaluate(() => document.documentElement.getAttribute("data-theme"));
  expect(["dark", "light"]).toContain(theme);
});
