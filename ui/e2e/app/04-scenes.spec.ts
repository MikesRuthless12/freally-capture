import { expect, pastFirstRun, test } from "./fixtures";

test("a scene is added, renamed and removed from the scenes rail @scenes.add-rename-remove", async ({
  app,
}) => {
  await pastFirstRun(app);
  // The row's own buttons show for the keyboard as for the mouse: a scene
  // focused shows its Move, Backdrop and Remove (found by this leg, 2026-12-05).
  const scenes = app.getByRole("region", { name: "Scenes" });
  const rows = scenes.getByRole("list").first().getByRole("listitem");
  const rowsBefore = await rows.count();
  await app.getByRole("button", { name: "Add a scene" }).click();
  await expect(rows).toHaveCount(rowsBefore + 1);
  const added = rows.last().getByRole("button").first();
  const name = ((await added.textContent()) ?? "").trim();
  await added.focus();
  await expect(rows.last().getByRole("button", { name: /^Remove / })).toBeVisible();
  await app.getByRole("button", { name, exact: true }).dblclick();
  const field = app.getByRole("textbox", { name: `Rename ${name}` });
  await field.fill("Leg scene");
  await field.press("Enter");
  await expect(app.getByRole("button", { name: "Leg scene", exact: true })).toBeVisible();

  await app.getByRole("button", { name: "Remove Leg scene" }).click();
  await expect(app.getByRole("button", { name: "Leg scene", exact: true })).toHaveCount(0);
  await expect(rows).toHaveCount(rowsBefore);
});
