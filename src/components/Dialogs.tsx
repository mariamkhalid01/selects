import { useEffect, useRef, useState } from "react";
import { call } from "../lib/bridge";
import { FIELDS, toQuery, toRules, type Rule } from "../lib/rules";
import { count } from "../lib/format";
import type { Shot } from "../lib/types";
import * as act from "../state/actions";
import { fail, row, set, toast, useStore, type Dialog } from "../state/store";
import { Icon } from "./icons";
import { TagEditor } from "./Inspector";

const close = () => set({ dialog: null });

function Sheet({ title, children, submit, action, wide }: { title: string; children: React.ReactNode; submit?: () => void; action?: string; wide?: boolean }) {
  const form = useRef<HTMLFormElement>(null);
  useEffect(() => {
    const before = document.activeElement as HTMLElement | null;
    form.current?.querySelector<HTMLElement>("input:not([type=checkbox]),select,button.primary")?.focus();
    return () => before?.focus?.();
  }, []);
  return (
    <div className="veil" onMouseDown={(e) => e.target === e.currentTarget && close()}>
      <form ref={form} className={"sheet" + (wide ? " wide" : "")} role="dialog" aria-modal="true" aria-label={title}
        onSubmit={(e) => {
          e.preventDefault();
          submit?.();
        }}
        onKeyDown={(e) => {
          e.stopPropagation();
          if (e.key === "Escape") close();
          if (e.key === "Tab") {
            // Keep focus inside.
            const all = [...form.current!.querySelectorAll<HTMLElement>("input,select,button:not(:disabled)")];
            const edge = e.shiftKey ? all[0] : all[all.length - 1];
            if (document.activeElement === edge) {
              e.preventDefault();
              (e.shiftKey ? all[all.length - 1] : all[0])?.focus();
            }
          }
        }}>
        <h2>{title}</h2>
        {children}
        <div className="buttons">
          <button type="button" onClick={close}>{action ? "Cancel" : "Done"}</button>
          {action && <button className="primary">{action}</button>}
        </div>
      </form>
    </div>
  );
}

export function Dialogs() {
  const d = useStore((s) => s.dialog);
  if (!d) return null;
  switch (d.kind) {
    case "collection": return <NewCollection ids={d.ids} />;
    case "smart": return <Smart d={d} />;
    case "renameCollection": return <RenameCollection id={d.id} name={d.name} />;
    case "tag": return <Tags ids={d.ids} />;
    case "dates": return <Dates />;
    case "confirm": return (
      <Sheet title={d.title} action={d.action} submit={() => { close(); d.run(); }}><p>{d.body}</p></Sheet>
    );
  }
}

function NewCollection({ ids }: { ids: number[] }) {
  const [name, setName] = useState("");
  const save = async () => {
    try {
      const id = await call<number>("create_collection", { name, ids });
      close();
      if (ids.length) toast(`Added ${count(ids.length, "screenshot")} to ${name.trim()}`);
      else act.go({ kind: "collection", id });
    } catch (e) { fail(e); }
  };
  return (
    <Sheet title={ids.length ? `New collection with ${count(ids.length, "screenshot")}` : "New collection"} action="Create" submit={() => void save()}>
      <input value={name} onChange={(e) => setName(e.target.value)} placeholder="Name" aria-label="Name" />
    </Sheet>
  );
}

function RenameCollection({ id, name: old }: { id: number; name: string }) {
  const [name, setName] = useState(old);
  return (
    <Sheet title="Rename collection" action="Rename" submit={() => void call("edit_collection", { id, name, query: null }).then(close, fail)}>
      <input value={name} onChange={(e) => setName(e.target.value)} aria-label="Name" onFocus={(e) => e.target.select()} />
    </Sheet>
  );
}

function Tags({ ids }: { ids: number[] }) {
  // Re-render when the library changes, so added tags show up.
  useStore((s) => s.boot);
  const loaded = ids.map(row).filter((s): s is Shot => !!s);
  const shared = loaded.length ? loaded[0]!.tags.filter((t) => loaded.every((s) => s.tags.includes(t))) : [];
  return (
    <Sheet title={ids.length === 1 ? "Tags" : `Tag ${count(ids.length, "screenshot")}`}>
      <TagEditor ids={ids} tags={shared} autoFocus onDone={close} />
    </Sheet>
  );
}

function Dates() {
  const today = new Date().toLocaleDateString("sv");
  const [from, setFrom] = useState(new Date(Date.now() - 30 * 864e5).toLocaleDateString("sv"));
  const [to, setTo] = useState(today);
  const apply = () => {
    if (!from || !to || from > to) return toast("The first date has to come before the second.", { error: true });
    // Both chosen days are included; the search words mean "strictly before" and "strictly after".
    const shift = (d: string, n: number) => { const x = new Date(`${d}T12:00`); x.setDate(x.getDate() + n); return x.toLocaleDateString("sv"); };
    close();
    act.addFilter(`after:${shift(from, -1)}`);
    act.addFilter(`before:${shift(to, 1)}`);
  };
  return (
    <Sheet title="Taken between" action="Show" submit={apply}>
      <div className="pair">
        <label>From<input type="date" value={from} max={today} onChange={(e) => setFrom(e.target.value)} /></label>
        <label>To<input type="date" value={to} max={today} onChange={(e) => setTo(e.target.value)} /></label>
      </div>
    </Sheet>
  );
}

function Smart({ d }: { d: Extract<Dialog, { kind: "smart" }> }) {
  const [name, setName] = useState(d.name);
  const [rules, setRules] = useState<Rule[]>(d.query ? toRules(d.query) : [{ field: "date", value: "week" }]);
  const [matches, setMatches] = useState<number | null>(null);
  const query = toQuery(rules);
  useEffect(() => {
    let live = true;
    if (query) void call<{ ids: number[]; problems: string[] }>("query", { view: { kind: "all" }, q: query, sort: "newest" }).then((r) => live && setMatches(r.problems.length ? null : r.ids.length), () => {});
    return () => void (live = false);
  }, [query]);
  const edit = (i: number, r: Partial<Rule>) => setRules(rules.map((x, k) => (k === i ? { ...x, ...r } : x)));
  const save = async () => {
    try {
      if (d.id !== undefined) await call("edit_collection", { id: d.id, name, query });
      else act.go({ kind: "collection", id: await call<number>("create_collection", { name, query }) });
      close();
    } catch (e) { fail(e); }
  };
  return (
    <Sheet title={d.id !== undefined ? "Edit smart collection" : "New smart collection"} action={d.id !== undefined ? "Save" : "Create"} submit={() => void save()} wide>
      <input value={name} onChange={(e) => setName(e.target.value)} placeholder="Name" aria-label="Name" />
      <p>Shows every screenshot that matches all of these:</p>
      <div className="rules">
        {rules.map((r, i) => {
          const f = FIELDS.find((f) => f.id === r.field) ?? FIELDS[0]!;
          return (
            <div className="rule" key={i}>
              <select value={r.field} aria-label="Rule" onChange={(e) => {
                const n = FIELDS.find((f) => f.id === e.target.value)!;
                edit(i, { field: n.id, value: n.choices?.[0]?.value ?? (n.id === "size" ? "5" : "") });
              }}>{FIELDS.map((f) => <option key={f.id} value={f.id}>{f.label}</option>)}</select>
              <span>{f.verb}</span>
              {f.kind === "choice" ? (
                <select value={r.value} aria-label={f.label} onChange={(e) => edit(i, { value: e.target.value })}>
                  {f.choices!.map((c) => <option key={c.value} value={c.value}>{c.label}</option>)}
                  {!f.choices!.some((c) => c.value === r.value) && <option value={r.value}>{r.value}</option>}
                </select>
              ) : f.kind === "none" ? <i /> : (
                <input value={r.value} aria-label={f.label} inputMode={f.kind === "number" ? "decimal" : undefined} onChange={(e) => edit(i, { value: e.target.value })} />
              )}
              {f.unit && <span>{f.unit}</span>}
              <button type="button" className="ghost" onClick={() => setRules(rules.filter((_, k) => k !== i))} disabled={rules.length === 1} aria-label="Remove rule"><Icon name="close" size={12} /></button>
            </div>
          );
        })}
        <button type="button" className="link" onClick={() => setRules([...rules, { field: "name", value: "" }])}>Add a rule</button>
      </div>
      <p className="sub" role="status">{matches === null ? " " : count(matches, "match", "matches")}</p>
    </Sheet>
  );
}
