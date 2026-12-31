// Photographs the interface, with demo content, for the website and README.
//   demo/run.sh start && node demo/shoot.mjs && demo/run.sh stop
import { createRequire } from "node:module";
import { execFileSync } from "node:child_process";
import { mkdtempSync, mkdirSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
const { chromium } = createRequire(import.meta.url)("@playwright/test");
const out = "site/public/img", tmp = mkdtempSync(join(tmpdir(), "shoot-")), app = "http://localhost:1420";
mkdirSync(out, { recursive: true });
const b = await chromium.launch();
const engine = async (cmd, args = {}) => (await (await fetch("http://127.0.0.1:1421", { method: "POST", body: JSON.stringify({ cmd, args }) })).json()).ok;
const boot = await engine("bootstrap");
await engine("save_settings", { ...boot.settings, onboarded: true });
const { ids } = await engine("query", { view: { kind: "all" }, q: "", sort: "newest" });
const save = async (page, name, opt = {}) => {
  const png = join(tmp, name + ".png");
  await page.screenshot({ path: png, ...opt });
  execFileSync("convert", [png, "-quality", "86", join(out, name + ".webp")]);
};
await Promise.all(["dark", "light"].map(async (scheme) => {
  const open = async (width, height, path = "") => {
    const p = await b.newPage({ viewport: { width, height }, colorScheme: scheme, deviceScaleFactor: 2 });
    await p.route("**/api/call", async (r) => (r.request().postDataJSON().cmd === "hud_last" ? r.fulfill({ json: { ok: { id: ids[4], copied: true, at: 1 } } }) : r.continue()));
    await p.goto(app + path);
    await p.waitForTimeout(1500);
    return p;
  };
  const p = await open(1240, 780);
  await p.getByRole("option", { name: "Clay studio homepage" }).scrollIntoViewIfNeeded().catch(() => {});
  await p.locator(`[data-shot="${ids[4]}"]`).click();
  await p.waitForTimeout(500);
  await save(p, `library-${scheme}`);
  await p.keyboard.press("Escape");
  await p.locator("#search").fill("harbour");
  await p.waitForTimeout(900);
  await p.locator(`[data-shot="${ids[3]}"]`).click();
  await p.waitForTimeout(500);
  await save(p, `search-${scheme}`);
  const h = await open(332, 92, "/#/hud");
  await save(h, `panel-${scheme}`);
}));
// The three pictures used by the sweep people can try on the website.
for (const [i, n] of [[2, "terminal"], [4, "map"], [8, "pass"], [10, "clay"]]) execFileSync("convert", [`.dev/images/${i}.png`, "-resize", "1100x", "-quality", "84", join(out, `try-${n}.webp`)]);
await b.close();
