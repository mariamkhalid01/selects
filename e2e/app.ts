import { test as base, expect, type Page } from "@playwright/test";
import { spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, readdirSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { deflateSync } from "node:zlib";

/** A small PNG with a pattern derived from `seed`, so different seeds look different. */
export function png(seed: number, w = 320, h = 200): Buffer {
  const crc = (b: Buffer) => {
    let c = ~0;
    for (const x of b) {
      c ^= x;
      for (let k = 0; k < 8; k++) c = (c >>> 1) ^ (c & 1 ? 0xedb88320 : 0);
    }
    return ~c >>> 0;
  };
  const chunk = (type: string, data: Buffer) => {
    const body = Buffer.concat([Buffer.from(type), data]);
    const out = Buffer.alloc(body.length + 8);
    out.writeUInt32BE(data.length, 0);
    body.copy(out, 4);
    out.writeUInt32BE(crc(body), body.length + 4);
    return out;
  };
  const head = Buffer.alloc(13);
  head.writeUInt32BE(w, 0);
  head.writeUInt32BE(h, 4);
  head.set([8, 2, 0, 0, 0], 8);
  const px = Buffer.alloc((w * 3 + 1) * h);
  const block = (x: number, y: number) => Math.abs(Math.imul((x >> 5) * 73856093 ^ (y >> 5) * 19349663 ^ seed * 83492791, 2654435761)) % 200;
  for (let y = 0; y < h; y++)
    for (let x = 0; x < w; x++) {
      const v = block(x, y);
      px.set([v, (v * 3 + seed * 40) % 256, 255 - v], y * (w * 3 + 1) + 1 + x * 3);
    }
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", head), chunk("IDAT", deflateSync(px)), chunk("IEND", Buffer.alloc(0))]);
}

export interface Engine {
  url: string;
  shots: string;
  home: string;
  call: <T = unknown>(cmd: string, args?: object) => Promise<T>;
  /** Files a capture the way the app does, and returns its id. */
  capture: (seed: number, app?: string) => Promise<number>;
}

let next = 0;

export const test = base.extend<{ engine: Engine; lib: Page }>({
  engine: async ({}, use, info) => {
    const n = info.workerIndex * 40 + next++ % 40;
    const port = 23100 + n;
    const home = mkdtempSync(join(tmpdir(), "selects-e2e-"));
    const shots = join(home, "shots");
    mkdirSync(shots);
    const engine = spawn("target/debug/selects-devserver", [join(home, "lib"), shots], { env: { ...process.env, PORT: String(port), DIST: ".dev/e2e" }, stdio: "ignore" });
    const url = `http://localhost:${port}`;
    const call = async <T,>(cmd: string, args: object = {}) => {
      const r = (await (await fetch(`http://127.0.0.1:${port}`, { method: "POST", body: JSON.stringify({ cmd, args }) })).json()) as { ok: T; error?: { message: string } };
      if (r.error) throw new Error(r.error.message);
      return r.ok;
    };
    const capture = async (seed: number, app = "Safari") => {
      const path = join(home, `cap-${seed}-${Math.random()}.png`);
      writeFileSync(path, png(seed));
      return call<number>("dev_capture", { path, app });
    };
    try {
      await expect(async () => {
        await call("bootstrap");
        expect((await fetch(url)).ok).toBe(true);
      }).toPass({ timeout: 15_000 });
      await use({ url, shots, home, call, capture });
    } finally {
      engine.kill();
    }
  },
  /** A library of six named shots, already past the welcome screen. */
  lib: async ({ engine, page }, use) => {
    const errors: string[] = [];
    page.on("pageerror", (e) => errors.push(String(e)));
    await engine.call("add_folder", { path: engine.shots, recursive: false, onlyShots: true });
    for (const [i, name] of ["Alpha", "Bravo", "Charlie", "Delta", "Echo", "Foxtrot"].entries()) {
      const id = await engine.capture(i + 1, i % 2 ? "Figma" : "Safari");
      await engine.call("rename", { id, name });
    }
    const boot = await engine.call<{ settings: object }>("bootstrap");
    await engine.call("save_settings", { ...boot.settings, onboarded: true });
    await page.goto(engine.url);
    await expect(page.getByRole("option")).toHaveCount(6);
    await use(page);
    expect(errors).toEqual([]);
  },
});
export { expect };
export const files = (dir: string) => readdirSync(dir).sort();
export const shot = (p: Page, name: string) => p.getByRole("option", { name, exact: true });
export const side = (p: Page, name: string) => p.getByRole("navigation", { name: "Library" }).getByRole("button", { name });
