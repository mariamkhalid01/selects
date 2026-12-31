import { count, number } from "../lib/format";
import { popup } from "../lib/contextMenu";
import type { Collection, View } from "../lib/types";
import * as act from "../state/actions";
import { set, useStore } from "../state/store";
import { Icon, type IconName } from "./icons";

const same = (a: View, b: View) => JSON.stringify(a) === JSON.stringify(b);

function Entry({ view, icon, label, n, drop, menu, accent }: { view: View; icon: IconName; label: string; n?: number; drop?: string; accent?: boolean; menu?: (e: React.MouseEvent) => void }) {
  const on = useStore((s) => same(s.view, view));
  return (
    <button className={"entry" + (on ? " on" : "")} aria-current={on ? "page" : undefined} data-drop={drop} onClick={() => act.go(view)}
      onContextMenu={(e) => {
        e.preventDefault();
        menu?.(e);
      }}>
      <Icon name={icon} />
      <span>{label}</span>
      {n ? <b className={accent ? "accent" : ""}>{number(n)}</b> : null}
    </button>
  );
}

function Section({ title, add, addLabel, children, drop }: { title: string; add?: () => void; addLabel?: string; drop?: string; children: React.ReactNode }) {
  return (
    <section data-drop={drop}>
      <h3>
        {title}
        {add && <button className="ghost" onClick={add} aria-label={addLabel} title={addLabel}><Icon name="plus" size={13} /></button>}
      </h3>
      {children}
    </section>
  );
}

export function Sidebar() {
  const boot = useStore((s) => s.boot);
  const pending = useStore((s) => s.pending);
  if (!boot) return <nav className="sidebar" />;
  const c = boot.counts;
  const manual = boot.collections.filter((c) => c.query === null);
  const smart = boot.collections.filter((c) => c.query !== null);
  const menu = (c: Collection) => (e: React.MouseEvent) =>
    void popup(
      [
        c.query === null
          ? { label: "Rename…", run: () => set({ dialog: { kind: "renameCollection", id: c.id, name: c.name } }) }
          : { label: "Edit…", run: () => set({ dialog: { kind: "smart", id: c.id, name: c.name, query: c.query ?? "" } }) },
        "-",
        { label: "Delete Collection", run: () => void act.deleteCollection(c.id) },
      ],
      { x: e.clientX, y: e.clientY },
    );
  const trouble = boot.folders.filter((f) => f.status === "denied" || f.status === "unavailable");
  const busy = pending.thumbs > 0 ? `Preparing ${count(pending.thumbs, "preview")}` : pending.text > 0 ? `Reading text in ${count(pending.text, "image")}` : "";
  return (
    <nav className="sidebar" aria-label="Library">
      <div className="titlebar" data-tauri-drag-region />
      <div className="scroll">
        <section>
          <Entry view={{ kind: "inbox" }} icon="inbox" label="Inbox" n={c.inbox} accent />
          <Entry view={{ kind: "all" }} icon="all" label="All Screenshots" n={c.all} />
          <Entry view={{ kind: "recent" }} icon="recent" label="Recently Added" n={c.recent} />
          <Entry view={{ kind: "favorites" }} icon="star" label="Favorites" n={c.favorites} drop="favorites" />
          {c.expiring > 0 && <Entry view={{ kind: "expiring" }} icon="hourglass" label="Expiring" n={c.expiring} />}
        </section>
        <Section title="Collections" add={() => set({ dialog: { kind: "collection", ids: [] } })} addLabel="New collection" drop="new-collection">
          {manual.map((c) => <Entry key={c.id} view={{ kind: "collection", id: c.id }} icon="collection" label={c.name} n={c.count} drop={`collection:${c.id}`} menu={menu(c)} />)}
          {!manual.length && <p className="hint">Drag screenshots here to group them.</p>}
        </Section>
        <Section title="Smart Collections" add={() => set({ dialog: { kind: "smart", name: "", query: "" } })} addLabel="New smart collection">
          {smart.map((c) => <Entry key={c.id} view={{ kind: "collection", id: c.id }} icon="smart" label={c.name} n={c.count} menu={menu(c)} />)}
        </Section>
        {boot.tags.length > 0 && (
          <Section title="Tags">
            {boot.tags.map((t) => <Entry key={t.name} view={{ kind: "tag", name: t.name }} icon="tag" label={t.name} n={t.count} drop={`tag:${t.name}`} />)}
          </Section>
        )}
      </div>
      {trouble.length > 0 && (
        <button className="trouble" onClick={act.showSettings}>
          <Icon name="alert" />
          <span>{trouble.length === 1 ? `Can’t read “${trouble[0]!.path.split("/").pop()}”` : `Can’t read ${trouble.length} folders`}</span>
        </button>
      )}
      <footer>
        {busy ? <span className="busy" role="status"><i />{busy}</span> : <span>{count(c.all, "screenshot")}</span>}
        <button className="ghost" onClick={act.showSettings} aria-label="Settings" title="Settings"><Icon name="gear" /></button>
      </footer>
    </nav>
  );
}
