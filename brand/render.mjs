// Renders brand/*.svg into every icon the app and website need. Run: node brand/render.mjs
import { createRequire } from "node:module";
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
const require = createRequire(import.meta.url);
const { chromium } = require("playwright");
const root = new URL("..", import.meta.url).pathname;
const svg = (n) => readFileSync(`${root}brand/${n}.svg`, "utf8");
const browser = await chromium.launch();
const page = await browser.newPage();
async function png(name, size) {
  await page.setViewportSize({ width: size, height: size });
  await page.setContent(`<style>*{margin:0}svg{display:block;width:${size}px;height:${size}px}</style>${svg(name)}`);
  return page.screenshot({ omitBackground: true, type: "png" });
}
const icons = `${root}src-tauri/icons/`;
mkdirSync(icons, { recursive: true });
const at = {};
for (const s of [16, 32, 64, 128, 256, 512, 1024]) at[s] = await png(s <= 32 ? "icon-small" : "icon", s);
writeFileSync(icons + "32x32.png", at[32]);
writeFileSync(icons + "128x128.png", at[128]);
writeFileSync(icons + "128x128@2x.png", at[256]);
writeFileSync(icons + "icon.png", at[512]);
writeFileSync(icons + "tray.png", await png("tray", 36));
// An .icns file is a list of PNGs with four-letter names.
const chunks = [["icp4", 16], ["icp5", 32], ["ic11", 32], ["ic12", 64], ["ic07", 128], ["ic13", 256], ["ic08", 256], ["ic14", 512], ["ic09", 512], ["ic10", 1024]].map(([type, s]) => {
  const head = Buffer.alloc(8);
  head.write(type, 0, "latin1");
  head.writeUInt32BE(at[s].length + 8, 4);
  return Buffer.concat([head, at[s]]);
});
const body = Buffer.concat(chunks), head = Buffer.alloc(8);
head.write("icns", 0, "latin1");
head.writeUInt32BE(body.length + 8, 4);
writeFileSync(icons + "icon.icns", Buffer.concat([head, body]));
writeFileSync(`${root}site/public/favicon.svg`, svg("icon-small"));
writeFileSync(`${root}site/public/icon.png`, at[256]);
writeFileSync(`${root}site/public/apple-touch-icon.png`, await png("icon-small", 180));
// Disk image background, twice the window size for sharp text on Retina displays.
const p2 = await browser.newPage({ viewport: { width: 640, height: 420 }, deviceScaleFactor: 1 });
await p2.setContent(`<style>*{margin:0}body{width:640px;height:420px;background:#ECECEE;font:500 15px Inter,sans-serif;color:#2B2D33;position:relative}
p{position:absolute;left:0;right:0;text-align:center}svg{position:absolute;left:0;top:0}</style>
<svg width="640" height="420" fill="none" stroke="#F2512E" stroke-width="5" stroke-linecap="round" stroke-linejoin="round"><path d="M256 214c36-13 78-14 124-3M362 196c8 6 14 10 21 15-8 5-15 10-20 17"/></svg>
<p style="top:52px;font-size:20px;font-weight:600;letter-spacing:-.01em">Drag Selects into Applications</p>
<p style="top:344px;font-size:12.5px;color:#5b5e66;line-height:1.5">The first time you open it, macOS will ask you to confirm in<br>System Settings, under Privacy &amp; Security.</p>`);
mkdirSync(`${root}src-tauri/dmg`, { recursive: true });
await p2.screenshot({ path: `${root}src-tauri/dmg/background.png` });
// Contact sheet for checking by eye.
if (process.argv[2]) {
  await page.setViewportSize({ width: 900, height: 420 });
  const b = (s) => `<img src="data:image/png;base64,${at[s].toString("base64")}" width="${s}">`;
  await page.setContent(`<body style="margin:20px;background:linear-gradient(90deg,#fff 50%,#1b1c1f 50%);display:flex;gap:18px;align-items:center;flex-wrap:wrap">${[256, 128, 64, 32, 16].map(b).join("")}${[256, 128, 64, 32, 16].reverse().map(b).join("")}<div style="width:120px;color:#222">${svg("mark")}</div><div style="width:22px;background:#fff">${svg("tray")}</div></body>`);
  await page.screenshot({ path: process.argv[2] });
}
await browser.close();
