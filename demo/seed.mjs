// Renders the demo screens and files them through the real engine.
//   node demo/seed.mjs <images folder> [engine url]
import { createRequire } from "node:module";
import { copyFileSync, existsSync, mkdirSync, utimesSync } from "node:fs";
import { join } from "node:path";
import { screens } from "./screens.mjs";
const [dir, engine = "http://127.0.0.1:1421"] = process.argv.slice(2);
mkdirSync(dir, { recursive: true });
if (!screens.every((_, i) => existsSync(join(dir, `${i}.png`)))) {
  const { chromium } = createRequire(import.meta.url)("@playwright/test");
  const b = await chromium.launch();
  await Promise.all(screens.map(async (s, i) => {
    const p = await b.newPage({ viewport: { width: s.w, height: s.h }, deviceScaleFactor: 2 });
    await p.setContent(s.html);
    await p.screenshot({ path: join(dir, `${i}.png`) });
    await p.close();
  }));
  await b.close();
}
const call = async (cmd, args = {}) => {
  const r = await (await fetch(engine, { method: "POST", body: JSON.stringify({ cmd, args }) })).json();
  if (r.error) throw new Error(`${cmd}: ${r.error.message}`);
  return r.ok;
};
const pad = (n) => String(n).padStart(2, "0");
const groups = {};
for (const [i, s] of [...screens.entries()].reverse()) {
  const at = new Date(Date.now() - s.ago);
  const tmp = join(dir, `import-${i}.png`);
  copyFileSync(join(dir, `${i}.png`), tmp);
  utimesSync(tmp, at, at);
  const id = await call("dev_capture", { path: tmp, app: s.app });
  const stamp = `Screenshot ${at.getFullYear()}-${pad(at.getMonth() + 1)}-${pad(at.getDate())} at ${pad(at.getHours())}.${pad(at.getMinutes())}.${pad(at.getSeconds())}`;
  await call("rename", { id, name: s.name ?? stamp });
  for (const name of s.tags ?? []) (await call("tag", { ids: [id], name }), (groups[name] ??= []).push(id));
  if (s.keep || s.star) await call("set_flags", { ids: [id], ...(s.keep ? { state: "kept" } : {}), ...(s.star ? { favorite: true } : {}) });
}
await call("create_collection", { name: "Lisbon trip", ids: groups.travel });
await call("create_collection", { name: "Website ideas", ids: groups.inspiration });
