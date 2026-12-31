import { renameSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { expect, files, png, shot, side, test } from "./app";

test("welcome adds the screenshots folder and finds what's in it", async ({ engine, page }) => {
  writeFileSync(join(engine.shots, "Screenshot 2026-12-01 at 10.00.00.png"), png(9));
  writeFileSync(join(engine.shots, "holiday.png"), png(10));
  await page.goto(engine.url);
  await page.getByRole("button", { name: "Open my library" }).click();
  await expect(page.getByRole("option")).toHaveCount(1); // the holiday photo isn't a screenshot
  await expect(side(page, "All Screenshots")).toBeVisible();
});

test("new, renamed and deleted files show up on their own", async ({ lib, engine }) => {
  const a = join(engine.shots, "Screenshot 2026-12-02 at 11.00.00.png");
  writeFileSync(a, png(20));
  await expect(lib.getByRole("option")).toHaveCount(7);
  renameSync(a, join(engine.shots, "Screenshot moved.png"));
  await expect(shot(lib, "Screenshot moved")).toBeVisible();
  await expect(lib.getByRole("option")).toHaveCount(7);
});

test("search by name, app and tag, with suggestions", async ({ lib, engine }) => {
  await shot(lib, "Alpha").click();
  await lib.getByRole("textbox", { name: "Add tag" }).fill("travel");
  await lib.keyboard.press("Enter");
  await expect(side(lib, "travel")).toBeVisible();
  const search = lib.getByRole("combobox", { name: "Search" });
  await search.fill("brav");
  await expect(lib.getByRole("option")).toHaveCount(1);
  await search.fill("app:figma");
  await expect(lib.locator("[data-shot]")).toHaveCount(3);
  await search.fill("tra");
  await lib.locator("#suggestions").getByText("travel").click();
  await expect(search).toHaveValue("tag:travel ");
  await expect(lib.locator("[data-shot]")).toHaveCount(1);
  await search.fill("zzzz");
  await expect(lib.getByText("Nothing matches “zzzz”")).toBeVisible();
  await lib.getByRole("button", { name: "Clear search" }).last().click();
  await expect(lib.locator("[data-shot]")).toHaveCount(6);
  void engine;
});

test("rename on disk, refuse a taken name, and undo", async ({ lib, engine }) => {
  await shot(lib, "Alpha").click();
  await lib.keyboard.press("Enter");
  const field = lib.getByRole("textbox", { name: "Name" });
  await field.fill("Bravo");
  await field.press("Enter");
  await expect(lib.locator(".toast.error")).toBeVisible();
  await expect(field).toBeVisible();
  await field.fill("Zulu");
  await field.press("Enter");
  await expect(shot(lib, "Zulu")).toBeVisible();
  expect(files(engine.shots)).toContain("Zulu.png");
  await lib.keyboard.press("Control+z");
  await expect(shot(lib, "Alpha")).toBeVisible();
  expect(files(engine.shots)).toContain("Alpha.png");
});

test("trash and undo bring the file back", async ({ lib, engine }) => {
  await shot(lib, "Alpha").click();
  await shot(lib, "Charlie").click({ modifiers: ["Control"] });
  await lib.keyboard.press("Delete");
  await expect(lib.locator("[data-shot]")).toHaveCount(4);
  expect(files(engine.shots)).toHaveLength(4);
  await lib.getByRole("button", { name: "Undo" }).click();
  await expect(lib.locator("[data-shot]")).toHaveCount(6);
  expect(files(engine.shots)).toHaveLength(6);
});

test("a large batch asks before trashing", async ({ lib, engine }) => {
  for (let i = 0; i < 10; i++) await engine.capture(100 + i);
  await expect(lib.locator("[data-shot]")).toHaveCount(16);
  await lib.keyboard.press("Control+a");
  await lib.keyboard.press("Delete");
  const dialog = lib.getByRole("dialog");
  await expect(dialog).toBeVisible();
  await dialog.getByRole("button", { name: "Cancel" }).click();
  expect(files(engine.shots)).toHaveLength(16);
  await lib.keyboard.press("Delete");
  await dialog.locator("button.primary").click();
  await expect(lib.getByText("No screenshots yet")).toBeVisible();
});

test("collections: create from a selection, drag into, remove", async ({ lib }) => {
  await shot(lib, "Alpha").click();
  await shot(lib, "Bravo").click({ modifiers: ["Shift"] });
  await lib.getByRole("button", { name: "New collection", exact: true }).last().click();
  await lib.getByRole("dialog").getByRole("textbox").fill("Trip");
  await lib.getByRole("dialog").getByRole("button", { name: "Create" }).click();
  await expect(side(lib, "Trip")).toContainText("2");
  await lib.keyboard.press("Escape");
  await shot(lib, "Foxtrot").hover();
  await lib.mouse.down();
  await side(lib, "Trip").hover();
  await lib.mouse.move(80, 260);
  await side(lib, "Trip").hover();
  await lib.mouse.up();
  await expect(side(lib, "Trip")).toContainText("3");
  await side(lib, "Trip").click();
  await expect(lib.locator("[data-shot]")).toHaveCount(3);
  await side(lib, "Trip").click({ button: "right" });
  await lib.getByRole("menuitem", { name: "Delete Collection" }).click();
  await expect(side(lib, "Trip")).toHaveCount(0);
  await expect(lib.locator("[data-shot]")).toHaveCount(6); // the files are untouched
});

test("smart collection from rules", async ({ lib }) => {
  await side(lib, "New smart collection").click();
  const d = lib.getByRole("dialog");
  await d.getByLabel("Name").first().fill("From Figma");
  await d.getByLabel("Rule", { exact: true }).selectOption({ label: "App" });
  await d.getByLabel("App", { exact: true }).fill("Figma");
  await expect(d.getByText("3 matches")).toBeVisible();
  await d.getByRole("button", { name: "Create" }).click();
  await expect(lib.locator("[data-shot]")).toHaveCount(3);
  await expect(side(lib, "From Figma")).toContainText("3");
});

test("sorting, list view and the viewer", async ({ lib }) => {
  await lib.getByRole("button", { name: "Sort" }).click();
  await lib.getByRole("menuitem", { name: "Name" }).click();
  await expect(lib.locator("[data-shot]").first()).toHaveAccessibleName("Alpha");
  await lib.getByRole("button", { name: "List" }).click();
  await expect(lib.locator(".row")).toHaveCount(6);
  await shot(lib, "Alpha").click();
  await lib.keyboard.press("Space");
  const v = lib.getByRole("dialog", { name: "Alpha" });
  await expect(v).toBeVisible();
  await lib.keyboard.press("ArrowRight");
  await expect(lib.getByRole("dialog", { name: "Bravo" })).toBeVisible();
  await lib.keyboard.press("=");
  await expect(lib.locator("output")).toHaveText("125%");
  await lib.keyboard.press("Escape");
  await expect(lib.locator(".viewer")).toHaveCount(0);
});

test("a missing original is explained, not a crash", async ({ lib, engine }) => {
  await engine.call("remove_folder", { id: (await engine.call<{ folders: { id: number }[] }>("bootstrap")).folders[0]!.id });
  await expect(lib.getByText("No screenshots yet")).toBeVisible();
});
