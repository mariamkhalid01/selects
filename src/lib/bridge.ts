/** The one place that knows whether we run inside the Mac app or a browser during development. */
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import type { LibraryEvent } from "./types";

export const inApp = "__TAURI_INTERNALS__" in window;

export class Failure extends Error {
  constructor(public kind: string, message: string) {
    super(message);
  }
}

export async function call<T = unknown>(cmd: string, args: object = {}): Promise<T> {
  if (inApp) {
    try {
      return await invoke<T>("call", { cmd, args });
    } catch (e) {
      const f = e as { kind?: string; message?: string };
      throw new Failure(f.kind ?? "internal", f.message ?? String(e));
    }
  }
  const r = await fetch("/api/call", { method: "POST", body: JSON.stringify({ cmd, args }) });
  const out = (await r.json()) as { ok?: T; error?: { kind: string; message: string } };
  if (out.error) throw new Failure(out.error.kind, out.error.message);
  return out.ok as T;
}

const root = inApp ? "shot://localhost/" : "/api/";
export const thumbUrl = (s: { id: number; mtime: number }) => `${root}thumb/${s.id}?v=${s.mtime}`;
export const fullUrl = (s: { id: number; mtime: number }) => `${root}full/${s.id}?v=${s.mtime}`;

/** Library events. Returns a function that stops listening. */
export function onLibrary(fn: (e: LibraryEvent) => void): () => void {
  if (inApp) {
    const off = listen<LibraryEvent>("library", (e) => fn(e.payload));
    return () => void off.then((f) => f());
  }
  let live = true;
  const poll = async () => {
    while (live) {
      try {
        const r = await fetch("/api/events");
        for (const e of (await r.json()) as LibraryEvent[]) if (live) fn(e);
      } catch {
        // The engine is restarting; try again shortly.
      }
      await new Promise((r) => setTimeout(r, 150));
    }
  };
  void poll();
  return () => {
    live = false;
  };
}

export function onApp<T>(event: string, fn: (payload: T) => void): () => void {
  if (!inApp) return () => {};
  const off = listen<T>(event, (e) => fn(e.payload));
  return () => void off.then((f) => f());
}

export async function chooseFolder(title: string): Promise<string | null> {
  if (inApp) return openDialog({ directory: true, multiple: false, title });
  return window.prompt(title);
}
