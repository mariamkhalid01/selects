import { useEffect, useMemo, useRef, useState } from "react";
import { popup, type Item } from "../lib/contextMenu";
import { keys, number } from "../lib/format";
import { DATES, quote, TYPES } from "../lib/rules";
import type { Sort } from "../lib/types";
import * as act from "../state/actions";
import { get, set, useStore } from "../state/store";
import { Icon } from "./icons";

const SORTS: [Sort, string][] = [["newest", "Newest First"], ["oldest", "Oldest First"], ["name", "Name"], ["size", "Largest First"]];

export function title(s: ReturnType<typeof get>): string {
  const v = s.view;
  switch (v.kind) {
    case "all": return "All Screenshots";
    case "inbox": return "Inbox";
    case "recent": return "Recently Added";
    case "favorites": return "Favorites";
    case "expiring": return "Expiring";
    case "tag": return v.name;
    case "collection": return s.boot?.collections.find((c) => c.id === v.id)?.name ?? "Collection";
  }
}

export function Toolbar() {
  const heading = useStore(title);
  const total = useStore((s) => s.ids.length);
  const chosen = useStore((s) => s.selected.size);
  const layout = useStore((s) => s.layout);
  const sidebar = useStore((s) => s.sidebar);
  const inspector = useStore((s) => s.inspector);
  const inbox = useStore((s) => s.view.kind === "inbox" && s.ids.length > 0 && !s.q);
  const below = (e: React.MouseEvent) => {
    const r = e.currentTarget.getBoundingClientRect();
    return { x: r.left, y: r.bottom + 4 };
  };
  const sort = (e: React.MouseEvent) =>
    void popup(SORTS.map(([id, label]) => ({ label, checked: get().sort === id, run: () => act.sortBy(id) })), below(e));
  const filter = (e: React.MouseEvent) => {
    const b = get().boot;
    const list = (label: string, prefix: string, all: string[]): Item => ({
      label, disabled: !all.length, items: all.slice(0, 25).map((v) => ({ label: v, run: () => act.addFilter(quote(prefix + v)) })),
    });
    void popup([
      { label: "Date", items: [...DATES.map((d) => ({ label: d.label, run: () => act.addFilter(`date:${d.value}`) })), "-", { label: "Between Dates…", run: () => set({ dialog: { kind: "dates" } }) }] },
      { label: "File Type", items: TYPES.map((t) => ({ label: t.label, run: () => act.addFilter(`type:${t.value}`) })) },
      { label: "File Size", items: [1, 5, 20].map((n) => ({ label: `Over ${n} MB`, run: () => act.addFilter(`size>${n}mb`) })) },
      list("App", "app:", b?.apps ?? []),
      list("Tag", "tag:", b?.tags.map((t) => t.name) ?? []),
      list("Folder", "folder:", [...new Set(b?.folders.map((f) => f.path.split("/").pop() ?? ""))]),
      "-",
      { label: "Untagged", run: () => act.addFilter("is:untagged") },
      { label: "Favorites", run: () => act.addFilter("is:favorite") },
    ], below(e));
  };
  const shoot = (e: React.MouseEvent) => {
    const k = get().boot?.settings.shortcuts ?? {};
    const it = (id: string, mode: string, label: string): Item => ({ label: k[id] ? `${label}   ${keys(k[id])}` : label, run: () => act.capture(mode) });
    void popup([
      it("captureArea", "area", "Capture Area"), it("captureWindow", "window", "Capture Window"), it("captureScreen", "screen", "Capture Screen"),
      it("repeatArea", "repeat", "Repeat Last Area"), "-", it("copyText", "text", "Copy Text from Screen"), "-",
      { label: get().stack.active ? "Stop Paste Stack" : "Start Paste Stack", run: act.toggleStack },
    ], below(e));
  };
  return (
    <header className={"toolbar" + (sidebar ? "" : " flush")} data-tauri-drag-region>
      <button className="tool" onClick={() => act.toggle("sidebar")} aria-label="Toggle sidebar" title="Toggle Sidebar  ⌥⌘S"><Icon name="sidebar" /></button>
      <h1 data-tauri-drag-region>
        {heading}
        <span role="status">{chosen > 1 ? `${number(chosen)} selected` : number(total)}</span>
      </h1>
      {inbox && <button className="primary" onClick={act.sweep} title="Go through new screenshots one by one  ⇧⌘S">Sweep</button>}
      <div className="grow" data-tauri-drag-region />
      <Search />
      <button className="tool" onClick={filter} aria-label="Filter" title="Filter"><Icon name="filter" /></button>
      <button className="tool" onClick={sort} aria-label="Sort" title="Sort"><Icon name="sort" /></button>
      <div className="segment" role="group" aria-label="Layout">
        <button aria-pressed={layout === "grid"} onClick={() => act.setLayout("grid")} aria-label="Grid" title="Grid  ⌘1"><Icon name="grid" /></button>
        <button aria-pressed={layout === "list"} onClick={() => act.setLayout("list")} aria-label="List" title="List  ⌘2"><Icon name="list" /></button>
      </div>
      <button className="tool" onClick={shoot} aria-label="Capture" title="Capture"><Icon name="capture" /></button>
      <button className="tool" aria-pressed={inspector} onClick={() => act.toggle("inspector")} aria-label="Toggle inspector" title="Toggle Inspector  ⌥⌘I"><Icon name="inspector" /></button>
    </header>
  );
}

interface Suggestion { insert: string; label: string; hint: string }

function Search() {
  const q = useStore((s) => s.q);
  const boot = useStore((s) => s.boot);
  const problems = useStore((s) => s.problems);
  const [text, setText] = useState(q);
  const [open, setOpen] = useState(false);
  const [at, setAt] = useState(-1);
  const input = useRef<HTMLInputElement>(null);
  // Filters and navigation change the search from outside.
  useEffect(() => {
    if (q !== text) setText(q);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [q]);

  const word = /(?:^|\s)(\S*)$/.exec(text)?.[1] ?? "";
  const suggestions = useMemo<Suggestion[]>(() => {
    if (!boot || !open) return [];
    const all: Suggestion[] = [
      ...boot.tags.map((t) => ({ insert: quote(`tag:${t.name}`), label: t.name, hint: "Tag" })),
      ...boot.apps.map((a) => ({ insert: quote(`app:${a}`), label: a, hint: "App" })),
      ...DATES.map((d) => ({ insert: `date:${d.value}`, label: d.label, hint: "Date" })),
      ...boot.folders.map((f) => f.path.split("/").pop() ?? "").map((f) => ({ insert: quote(`folder:${f}`), label: f, hint: "Folder" })),
      ...TYPES.map((t) => ({ insert: `type:${t.value}`, label: t.label, hint: "File type" })),
      { insert: "is:favorite", label: "Favorites", hint: "Only" },
      { insert: "is:untagged", label: "Untagged", hint: "Only" },
      { insert: "size>5mb", label: "Larger than 5 MB", hint: "File size" },
      { insert: "1920x1080", label: "1920 × 1080", hint: "Dimensions" },
    ];
    if (!text.trim()) return ["date:today", "date:week", "is:untagged", "size>5mb", "1920x1080"].map((i) => all.find((s) => s.insert === i)!);
    if (word.length < 2) return [];
    const w = word.toLowerCase();
    return all.filter((s) => s.insert !== word && (s.label.toLowerCase().startsWith(w) || s.insert.replace('"', "").toLowerCase().startsWith(w))).slice(0, 6);
  }, [boot, open, text, word]);
  useEffect(() => setAt(-1), [text]);

  const change = (v: string) => {
    setText(v);
    act.search(v);
  };
  const accept = (s: Suggestion) => {
    change(text.slice(0, text.length - word.length) + s.insert + " ");
    input.current?.focus();
  };
  return (
    <div className={"search" + (text ? " full" : "")}>
      <Icon name="search" size={14} />
      <input ref={input} id="search" value={text} placeholder="Search names, text, tags" aria-label="Search" spellCheck={false} autoComplete="off" role="combobox" aria-expanded={suggestions.length > 0} aria-controls="suggestions"
        onChange={(e) => change(e.target.value)} onFocus={() => setOpen(true)} onBlur={() => setOpen(false)}
        onKeyDown={(e) => {
          e.stopPropagation();
          if (e.key === "ArrowDown" && suggestions.length) setAt((at + 1) % suggestions.length);
          else if (e.key === "ArrowUp" && at >= 0) setAt(at - 1);
          else if ((e.key === "Enter" || e.key === "Tab") && at >= 0) accept(suggestions[at]!);
          else if (e.key === "Enter" || (e.key === "ArrowDown" && !suggestions.length)) {
            // On to the results.
            e.currentTarget.blur();
            const first = get().ids[0];
            if (first !== undefined) act.select(first);
          } else if (e.key === "Escape") {
            if (text) change("");
            else e.currentTarget.blur();
          } else return;
          e.preventDefault();
        }} />
      {text && <button className="ghost" onClick={() => change("")} aria-label="Clear search"><Icon name="close" size={12} /></button>}
      {(suggestions.length > 0 || (open && problems.length > 0)) && (
        <ul id="suggestions" role="listbox" onMouseDown={(e) => e.preventDefault()}>
          {problems.map((p) => <li key={p} className="problem">Selects doesn’t understand “{p}”</li>)}
          {suggestions.map((s, i) => (
            <li key={s.insert} role="option" aria-selected={i === at} onClick={() => accept(s)} onMouseMove={() => setAt(i)}>
              {s.label}<span>{s.hint}</span>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
