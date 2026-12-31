import { useSyncExternalStore } from "react";
import { call, Failure, onLibrary } from "../lib/bridge";
import type { Bootstrap, Group, LibraryEvent, Shot, Sort, Stack, System, View } from "../lib/types";

export type Dialog =
  | { kind: "collection"; ids: number[] }
  | { kind: "smart"; id?: number; name: string; query: string }
  | { kind: "renameCollection"; id: number; name: string }
  | { kind: "tag"; ids: number[] }
  | { kind: "dates" }
  | { kind: "confirm"; title: string; body: string; action: string; run: () => void };

export interface Toast {
  key: number;
  message: string;
  undo: boolean;
  error: boolean;
}

export interface State {
  boot: Bootstrap | null;
  system: System | null;
  view: View;
  q: string;
  sort: Sort;
  ids: number[];
  groups: Group[];
  problems: string[];
  /** False until the first result for the current view arrives. */
  ready: boolean;
  selected: ReadonlySet<number>;
  /** The shot arrow keys move from, and where a ⇧ selection starts. */
  cursor: number | null;
  anchor: number | null;
  layout: "grid" | "list";
  sidebar: boolean;
  inspector: boolean;
  viewer: number | null;
  sweeping: boolean;
  renaming: number | null;
  dialog: Dialog | null;
  toast: Toast | null;
  stack: Stack;
  pending: { thumbs: number; text: number };
  fatal: string | null;
}

const saved = (k: string) => localStorage.getItem(`selects.${k}`);

let state: State = {
  boot: null,
  system: null,
  view: { kind: "all" },
  q: "",
  sort: (saved("sort") as Sort) || "newest",
  ids: [],
  groups: [],
  problems: [],
  ready: false,
  selected: new Set(),
  cursor: null,
  anchor: null,
  layout: saved("layout") === "list" ? "list" : "grid",
  sidebar: saved("sidebar") !== "off",
  inspector: saved("inspector") !== "off",
  viewer: null,
  sweeping: false,
  renaming: null,
  dialog: null,
  toast: null,
  stack: { active: false, items: [] },
  pending: { thumbs: 0, text: 0 },
  fatal: null,
};

const listeners = new Set<() => void>();
const subscribe = (fn: () => void) => {
  listeners.add(fn);
  return () => listeners.delete(fn);
};

export const get = () => state;
export function set(patch: Partial<State>) {
  state = { ...state, ...patch };
  for (const fn of listeners) fn();
}
export function useStore<T>(pick: (s: State) => T): T {
  return useSyncExternalStore(subscribe, () => pick(state));
}

// ---- Rows: only what's on screen is loaded, in batches ----

const rows = new Map<number, Shot>();
const rowListeners = new Map<number, Set<() => void>>();
const wanted = new Set<number>();
let fetching = false;

function announce(id: number) {
  rowListeners.get(id)?.forEach((fn) => fn());
}

async function fetchRows() {
  if (fetching) return;
  fetching = true;
  try {
    while (wanted.size) {
      const ids = [...wanted].slice(0, 300);
      ids.forEach((i) => wanted.delete(i));
      for (const s of await call<Shot[]>("rows", { ids })) {
        const old = rows.get(s.id);
        if (!old || JSON.stringify(old) !== JSON.stringify(s)) {
          rows.set(s.id, s);
          announce(s.id);
        }
      }
    }
  } catch (e) {
    fail(e);
  } finally {
    fetching = false;
  }
}

export function want(ids: Iterable<number>, fresh = false) {
  for (const id of ids) if (fresh || !rows.has(id)) wanted.add(id);
  if (wanted.size) queueMicrotask(fetchRows);
}

export const row = (id: number) => rows.get(id);

export function useShot(id: number | null): Shot | undefined {
  return useSyncExternalStore(
    (fn) => {
      if (id === null) return () => {};
      let l = rowListeners.get(id);
      if (!l) rowListeners.set(id, (l = new Set()));
      l.add(fn);
      want([id]);
      return () => {
        l.delete(fn);
        if (!l.size) rowListeners.delete(id);
      };
    },
    () => (id === null ? undefined : rows.get(id)),
  );
}

export async function load(ids: number[]): Promise<Shot[]> {
  const missing = ids.filter((i) => !rows.has(i));
  if (missing.length) for (const s of await call<Shot[]>("rows", { ids: missing })) rows.set(s.id, s);
  return ids.map((i) => rows.get(i)).filter((s): s is Shot => !!s);
}

// ---- Refreshing ----

let ticket = 0;
export async function refresh() {
  const mine = ++ticket;
  const { view, q, sort } = state;
  try {
    const [boot, r] = await Promise.all([
      call<Bootstrap>("bootstrap"),
      call<{ ids: number[]; groups: Group[]; problems: string[] }>("query", { view, q, sort }),
    ]);
    if (mine !== ticket) return; // A newer request is already on its way.
    const present = new Set(r.ids);
    const selected = new Set([...state.selected].filter((i) => present.has(i)));
    // Leave the view of a collection or tag that no longer exists.
    const gone =
      (view.kind === "collection" && !boot.collections.some((c) => c.id === view.id)) ||
      (view.kind === "tag" && !boot.tags.some((t) => t.name === view.name));
    set({
      boot,
      ...r,
      ready: true,
      selected,
      cursor: state.cursor !== null && present.has(state.cursor) ? state.cursor : ([...selected][0] ?? null),
      ...(gone ? { view: { kind: "all" as const } } : {}),
    });
    if (gone) void refresh();
  } catch (e) {
    if (!state.boot) set({ fatal: e instanceof Error ? e.message : String(e) });
    else fail(e);
  }
}

let timer: ReturnType<typeof setTimeout> | undefined;
export function refreshSoon(ms = 40) {
  clearTimeout(timer);
  timer = setTimeout(() => {
    void refresh();
    // Anything on screen may have changed; rows that didn't are left alone.
    want(rowListeners.keys(), true);
  }, ms);
}

export async function loadSystem() {
  set({ system: await call<System>("system") });
}

async function checkPending() {
  try {
    set({ pending: await call("pending") });
  } catch {
    // Only a progress indicator; the next event tries again.
  }
}

export function start() {
  let pendingTimer: ReturnType<typeof setTimeout> | undefined;
  const progress = () => {
    pendingTimer ??= setTimeout(() => {
      pendingTimer = undefined;
      void checkPending();
    }, 400);
  };
  const off = onLibrary((e: LibraryEvent) => {
    switch (e.type) {
      case "changed":
        refreshSoon();
        progress();
        break;
      case "thumbs":
        want(e.ids.filter((i) => rowListeners.has(i)), true);
        progress();
        break;
      case "text":
        if (rowListeners.has(e.id)) want([e.id], true);
        progress();
        break;
      case "settings":
        refreshSoon();
        void loadSystem();
        break;
      case "stack":
        void call<Stack>("stack").then((stack) => set({ stack }));
        break;
      case "notice":
        toast(e.message, { undo: e.undo });
        break;
      case "captured":
        refreshSoon();
        break;
    }
  });
  void refresh();
  void loadSystem().catch(fail);
  void call<Stack>("stack").then((stack) => set({ stack }), fail);
  progress();
  return off;
}

// ---- Messages ----

let toastTimer: ReturnType<typeof setTimeout> | undefined;
export function toast(message: string, o: { undo?: boolean; error?: boolean } = {}) {
  clearTimeout(toastTimer);
  set({ toast: { key: Date.now(), message, undo: !!o.undo, error: !!o.error } });
  toastTimer = setTimeout(() => set({ toast: null }), o.error ? 7000 : 5000);
}

export function fail(e: unknown) {
  toast(e instanceof Failure || e instanceof Error ? e.message : String(e), { error: true });
}
