import { expect, files, shot, side, test } from "./app";

test("a capture is copied, and appears in the Inbox", async ({ lib, engine }) => {
  const id = await engine.capture(50, "Maps");
  expect(JSON.stringify(await engine.call("dev_clipboard"))).toContain(".png");
  await side(lib, "Inbox").click();
  await expect(lib.locator("[data-shot]")).toHaveCount(7);
  await lib.locator(`[data-shot="${id}"]`).click();
  await expect(lib.locator(".inspector")).toContainText("Maps");
});

test("sweep: keep, trash, expire, go back", async ({ lib, engine }) => {
  await side(lib, "Inbox").click();
  await lib.getByRole("button", { name: "Sweep" }).click();
  const s = lib.getByRole("dialog", { name: "Sweep Inbox" });
  await expect(s).toContainText("1 of 6");
  await lib.keyboard.press("x");
  await expect(s).toContainText("2 of 6");
  expect(files(engine.shots)).toHaveLength(5);
  await s.getByRole("button", { name: "Go back" }).click();
  await expect(s).toContainText("1 of 6");
  expect(files(engine.shots)).toHaveLength(6);
  for (const [key, n] of [["k", 2], ["d", 3], ["w", 4], ["x", 5], ["Space", 6]] as const) {
    await lib.keyboard.press(key);
    await expect(s).toContainText(`${n} of 6`);
  }
  await lib.keyboard.press("k");
  await expect(s).toContainText("You kept 4 screenshots and let go of 1");
  await lib.keyboard.press("Enter");
  await expect(side(lib, "Expiring")).toContainText("2");
  await expect(side(lib, "Inbox")).toContainText("1");
});

test("sweep shows look-alikes together and keeps the chosen one", async ({ lib, engine }) => {
  await engine.capture(70);
  await engine.capture(70);
  await side(lib, "Inbox").click();
  await lib.getByRole("button", { name: "Sweep" }).click();
  const s = lib.getByRole("dialog", { name: "Sweep Inbox" });
  await expect(s).toContainText("These 2 look nearly the same");
  await lib.keyboard.press("ArrowRight");
  await lib.keyboard.press("k");
  await expect(s).toContainText("2 of 7");
  expect(files(engine.shots)).toHaveLength(7);
});

test("sweep only trashes look-alikes it showed", async ({ lib, engine }) => {
  for (let n = 0; n < 12; n++) await engine.capture(70);
  await side(lib, "Inbox").click();
  await lib.getByRole("button", { name: "Sweep" }).click();
  const s = lib.getByRole("dialog", { name: "Sweep Inbox" });
  await expect(s).toContainText("These 9 look nearly the same");
  const frames = s.getByRole("figure");
  await expect(frames).toHaveCount(9);
  for (const f of await frames.all()) await expect(f).toBeInViewport({ ratio: 1 });
  await lib.keyboard.press("9");
  await expect(frames.nth(8)).toHaveClass(/picked/);
  await lib.keyboard.press("k");
  await expect(s).toContainText("These 3 look nearly the same");
  expect(files(engine.shots)).toHaveLength(10);
  await s.getByRole("button", { name: "Go back" }).click();
  await expect(frames).toHaveCount(9);
  expect(files(engine.shots)).toHaveLength(18);
});

test("the paste stack hands captures out in order", async ({ lib, engine }) => {
  await lib.getByRole("button", { name: "Capture" }).click();
  await lib.getByRole("menuitem", { name: "Start Paste Stack" }).click();
  const bar = lib.getByRole("region", { name: "Paste Stack" });
  await expect(bar).toContainText("New captures line up here");
  await engine.capture(80);
  await engine.capture(81);
  await expect(bar.getByRole("listitem")).toHaveCount(2);
  await engine.call("paste_next");
  await expect(bar.getByRole("listitem")).toHaveCount(1);
  await bar.getByRole("button", { name: "Stop Paste Stack" }).click();
  await expect(bar).toHaveCount(0);
});

test("settings are saved, shortcuts can't clash", async ({ lib, engine }) => {
  await lib.goto(engine.url + "/#/settings");
  await lib.getByLabel("Copy new screenshots").uncheck();
  await expect.poll(async () => (await engine.call<{ settings: { autoCopy: boolean } }>("bootstrap")).settings.autoCopy).toBe(false);
  await lib.getByRole("tab", { name: "Shortcuts" }).click();
  await lib.getByRole("button", { name: "⌥⌘4" }).click();
  await lib.keyboard.press("Alt+Meta+5");
  await expect(lib.getByRole("alert")).toContainText("already used");
  await lib.keyboard.press("Alt+Meta+8");
  await expect(lib.getByRole("button", { name: "⌥⌘8" })).toBeVisible();
  await lib.goto(engine.url + "/#/");
  await expect(shot(lib, "Alpha")).toBeVisible();
});
