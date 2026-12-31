import { call, chooseFolder, inApp } from "../lib/bridge";
import { count } from "../lib/format";
import type { Item } from "../lib/contextMenu";
import { popup } from "../lib/contextMenu";
import type { Sort, View } from "../lib/types";
import { fail, get, load, refresh, row, set, toast } from "./store";

/** Run something against the library, showing what went wrong if it fails. */
async function attempt<T>(fn: () => Promise<T>): Promise<T | undefined> {
  try {
    return await fn();
  } catch (e) {
    fail(e);
    return undefined;
  }
}

export const chosen = (): number[] => {
  const s = get();
  if (s.viewer !== null) return [s.viewer];
  return s.ids.filter((i) => s.selected.has(i));
};

export function go(view: View) {
  set({ view, q: "", selected: new Set(), cursor: null, anchor: null, viewer: null, renaming: null, ready: false });
  void refresh();
}
export function search(q: string) {
  set({ q, viewer: null });
  void refresh();
}
export function addFilter(token: string) {
  const field = token.match(/^[a-z]+[:<>]/)?.[0];
  // One date, type or size at a time; tags and words add up.
  const kept = get().q.split(/\s+/).filter((t) => !(field && !["tag:", "is:"].includes(field) && t.startsWith(field)));
  search([...kept, token].filter(Boolean).join(" ") + " ");
}
export function sortBy(sort: Sort) {
  localStorage.setItem("selects.sort", sort);
  set({ sort });
  void refresh();
}
export function setLayout(layout: "grid" | "list") {
  localStorage.setItem("selects.layout", layout);
  set({ layout });
}
export function toggle(part: "sidebar" | "inspector") {
  localStorage.setItem(`selects.${part}`, get()[part] ? "off" : "on");
  set({ [part]: !get()[part] });
}

// ---- Selecting ----

export function select(id: number, how: "one" | "toggle" | "range" = "one") {
  const s = get();
  if (how === "toggle") {
    const next = new Set(s.selected);
    if (!next.delete(id)) next.add(id);
    set({ selected: next, cursor: id, anchor: id });
  } else if (how === "range" && s.anchor !== null) {
    const [a, b] = [s.ids.indexOf(s.anchor), s.ids.indexOf(id)].sort((x, y) => x - y) as [number, number];
    set({ selected: new Set(s.ids.slice(Math.max(a, 0), b + 1)), cursor: id });
  } else {
    set({ selected: new Set([id]), cursor: id, anchor: id });
  }
}
export const selectAll = () => set({ selected: new Set(get().ids) });
export const selectNone = () => set({ selected: new Set(), anchor: null });

// ---- Acting on screenshots ----

/** The shot to land on once `ids` leave the current list. */
function neighbour(ids: number[]): number | null {
  const s = get();
  const leaving = new Set(ids);
  const last = Math.max(...ids.map((i) => s.ids.indexOf(i)));
  return s.ids.slice(last + 1).find((i) => !leaving.has(i)) ?? s.ids.slice(0, last + 1).findLast((i) => !leaving.has(i)) ?? null;
}

const MANY = 10;
export function trash(ids = chosen()) {
  if (!ids.length) return;
  const run = async () => {
    const next = neighbour(ids);
    const n = await attempt(() => call<number>("trash", { ids }));
    if (n === undefined) return;
    const viewing = get().viewer !== null;
    set({ viewer: viewing ? next : null, selected: new Set(next === null ? [] : [next]), cursor: next, anchor: next });
    if (n) toast(`${count(n, "screenshot")} moved to the Trash`, { undo: true });
  };
  if (ids.length < MANY) return void run();
  set({
    dialog: {
      kind: "confirm",
      title: `Move ${count(ids.length, "screenshot")} to the Trash?`,
      body: "You can undo this, or put the files back from the Trash in Finder.",
      action: "Move to Trash",
      run: () => void run(),
    },
  });
}

export async function undo() {
  const label = await attempt(() => call<string | null>("undo"));
  if (label) toast(`Undid “${label}”`);
  else if (label === null) toast("Nothing to undo");
}

export async function copy(ids = chosen()) {
  if (!ids.length) return;
  const n = await attempt(() => call<number>("copy", { ids }));
  if (n) toast(n === 1 ? "Copied" : `Copied ${n} files`);
}
export async function copyText(id: number) {
  if ((await attempt(() => call("copy_text", { id }))) !== undefined) toast("Text copied");
}
export const openFiles = (ids = chosen()) => ids.length && void attempt(() => call("open", { ids }));
export const reveal = (ids = chosen()) => ids.length && void attempt(() => call("reveal", { ids }));
export const pin = (ids = chosen()) => ids.slice(0, 8).forEach((id) => void attempt(() => call("pin", { id })));
export const favorite = (ids = chosen()) => {
  if (!ids.length) return;
  const on = !ids.every((i) => row(i)?.favorite);
  void attempt(() => call("set_flags", { ids, favorite: on }));
};
export const keep = (ids = chosen()) => void attempt(() => call("set_flags", { ids, state: "kept" }));
export const toInbox = (ids = chosen()) => void attempt(() => call("set_flags", { ids, state: "inbox" }));
export async function expire(ids: number[], days: number) {
  const r = await attempt(() => call("set_flags", { ids, expireDays: days, state: "kept" }));
  if (r === undefined) return;
  toast(days ? `Will move to the Trash in ${days === 1 ? "a day" : days === 7 ? "a week" : `${days} days`}` : "Kept for good", { undo: true });
}
export async function rename(id: number, name: string): Promise<boolean> {
  return (await attempt(async () => (await call("rename", { id, name }), true))) ?? false;
}
export async function tag(ids: number[], name: string) {
  return (await attempt(async () => (await call("tag", { ids, name }), true))) ?? false;
}
export const untag = (ids: number[], name: string) => void attempt(() => call("untag", { ids, name }));
export async function moveTo(ids: number[], dir?: string) {
  const to = dir ?? (await chooseFolder("Move to"));
  if (!to || !ids.length) return;
  const n = await attempt(() => call<number>("move", { ids, dir: to }));
  if (n) toast(`Moved ${count(n, "file")} to ${to.split("/").pop()}`, { undo: true });
}
export async function collect(id: number, ids: number[]) {
  const name = get().boot?.collections.find((c) => c.id === id)?.name ?? "the collection";
  const n = await attempt(() => call<number>("collect", { id, ids }));
  if (n === undefined) return;
  toast(n ? `Added ${n === 1 ? "" : `${n} `}to ${name}` : `Already in ${name}`, { undo: n > 0 });
}
export const uncollect = (id: number, ids: number[]) => void attempt(() => call("uncollect", { id, ids }));
export async function deleteCollection(id: number) {
  const name = get().boot?.collections.find((c) => c.id === id)?.name;
  if ((await attempt(() => call("delete_collection", { id }))) !== undefined) toast(`Deleted “${name}”. Its screenshots are untouched.`, { undo: true });
}
export async function importFiles(paths: string[]) {
  const r = await attempt(() => call<{ added: number; duplicates: number; unsupported: number }>("import", { paths }));
  if (!r) return;
  const parts = [
    r.added && `Added ${count(r.added, "image")}`,
    r.duplicates && `${count(r.duplicates, "image")} already in your library`,
    r.unsupported && `skipped ${count(r.unsupported, "file")} that ${r.unsupported === 1 ? "isn’t an image" : "aren’t images"}`,
  ].filter(Boolean);
  const text = parts.join(", ");
  toast(text.charAt(0).toUpperCase() + text.slice(1));
}
export async function addFolder() {
  const path = await chooseFolder("Choose a folder to watch");
  if (path) await attempt(() => call("add_folder", { path, recursive: false, onlyShots: false }));
}

// ---- Capturing ----

export const capture = (mode: string) => void attempt(() => call("capture", { mode }));
export const showSettings = () => {
  if (inApp) void attempt(() => call("show_settings"));
  else location.hash = "#/settings";
};
export const toggleStack = () => void attempt(() => call("stack_toggle"));
export const stackAdd = (ids = chosen()) => void attempt(() => call("stack_add", { ids }));
export const pasteNext = () => void attempt(() => call("paste_next"));

export function sweep() {
  set({ sweeping: true, viewer: null });
}

// ---- Menus ----

export async function shotMenu(e: { clientX: number; clientY: number; preventDefault(): void }, id: number) {
  e.preventDefault();
  if (get().viewer === null && !get().selected.has(id)) select(id);
  const ids = get().viewer !== null ? [id] : chosen();
  const shots = await load(ids);
  const s = get();
  const one = ids.length === 1;
  const manual = s.boot?.collections.filter((c) => c.query === null) ?? [];
  const here = s.view.kind === "collection" ? manual.find((c) => s.view.kind === "collection" && c.id === s.view.id) : undefined;
  const items: Item[] = [
    ...(one && s.viewer === null ? [{ label: "Quick Look", run: () => set({ viewer: id }) } as Item] : []),
    { label: "Open in Default App", run: () => openFiles(ids) },
    { label: "Show in Finder", run: () => reveal(ids) },
    "-",
    { label: one ? "Copy" : `Copy ${ids.length} Files`, run: () => void copy(ids) },
    { label: "Copy Text", disabled: !one || !shots[0]?.hasText, run: () => void copyText(id) },
    { label: "Add to Paste Stack", run: () => stackAdd(ids) },
    { label: "Pin to Screen", run: () => pin(ids) },
    "-",
    { label: shots.every((s) => s.favorite) ? "Remove from Favorites" : "Favorite", run: () => favorite(ids) },
    { label: "Add Tag…", run: () => set({ dialog: { kind: "tag", ids } }) },
    {
      label: "Add to Collection",
      items: [
        ...manual.map((c): Item => ({ label: c.name, run: () => void collect(c.id, ids) })),
        ...(manual.length ? ["-" as const] : []),
        { label: "New Collection…", run: () => set({ dialog: { kind: "collection", ids } }) },
      ],
    },
    ...(here ? [{ label: `Remove from ${here.name}`, run: () => uncollect(here.id, ids) } as Item] : []),
    {
      label: "Keep for",
      items: [
        { label: "A Day", run: () => void expire(ids, 1) },
        { label: "A Week", run: () => void expire(ids, 7) },
        { label: "A Month", run: () => void expire(ids, 30) },
        "-",
        { label: "For Good", run: () => void expire(ids, 0) },
      ],
    },
    ...(shots.some((s) => s.state === "inbox")
      ? [{ label: "Mark as Kept", run: () => keep(ids) } as Item]
      : [{ label: "Return to Inbox", run: () => toInbox(ids) } as Item]),
    "-",
    { label: "Rename…", disabled: !one, run: () => set({ renaming: id, viewer: null }) },
    { label: "Move to Folder…", run: () => void moveTo(ids) },
    { label: "Move to Trash", run: () => trash(ids) },
  ];
  await popup(items, { x: e.clientX, y: e.clientY });
}
