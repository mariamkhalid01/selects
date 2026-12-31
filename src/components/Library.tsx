import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { bytes, dimensions, shortDate, until } from "../lib/format";
import { beginDrag } from "../lib/drag";
import type { Shot } from "../lib/types";
import * as act from "../state/actions";
import { get, set, useShot, useStore, want } from "../state/store";
import { Icon } from "./icons";
import { Thumb } from "./Thumb";

type Line =
  | { kind: "header"; top: number; height: number; label: string; count: number }
  | { kind: "cells"; top: number; height: number; from: number; to: number };

const GAP = 20;
const PAD = 24;
const HEADER = 40;
const ROW = 44;

function build(total: number, groups: { label: string; count: number }[], cols: number, height: number): { lines: Line[]; height: number } {
  const lines: Line[] = [];
  let top = 0;
  let at = 0;
  for (const g of groups.length ? groups : [{ label: "", count: total }]) {
    if (g.label) {
      lines.push({ kind: "header", top, height: HEADER, label: g.label, count: g.count });
      top += HEADER;
    }
    for (let i = 0; i < g.count; i += cols) {
      lines.push({ kind: "cells", top, height, from: at + i, to: at + Math.min(i + cols, g.count) });
      top += height;
    }
    at += g.count;
  }
  return { lines, height: top + PAD };
}

/** First line whose bottom edge is below `y`. */
function firstAt(lines: Line[], y: number): number {
  let lo = 0;
  let hi = lines.length;
  while (lo < hi) {
    const mid = (lo + hi) >> 1;
    const l = lines[mid]!;
    if (l.top + l.height <= y) lo = mid + 1;
    else hi = mid;
  }
  return lo;
}

export const view = { cols: 1 };

export function Library() {
  const ids = useStore((s) => s.ids);
  const groups = useStore((s) => s.groups);
  const layout = useStore((s) => s.layout);
  const cursor = useStore((s) => s.cursor);
  const size = useStore((s) => s.boot?.settings.thumbSize ?? 200);
  const names = useStore((s) => s.boot?.settings.showNames ?? true);
  const box = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState(0);
  const [port, setPort] = useState({ top: 0, height: 800 });

  useLayoutEffect(() => {
    const el = box.current!;
    const measure = () => {
      setWidth(el.clientWidth);
      setPort({ top: el.scrollTop, height: el.clientHeight });
    };
    measure();
    const ro = new ResizeObserver(measure);
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  const inner = Math.max(0, width - PAD * 2);
  const cols = layout === "list" ? 1 : Math.max(1, Math.floor((inner + GAP) / (size + GAP)));
  const cell = (inner - GAP * (cols - 1)) / cols;
  const frame = Math.round(cell * 0.68);
  const height = layout === "list" ? ROW : frame + (names ? 46 : 0) + GAP;
  view.cols = cols;
  const plan = useMemo(() => build(ids.length, groups, cols, height), [ids, groups, cols, height]);

  const first = Math.max(0, firstAt(plan.lines, port.top - 400));
  const last = firstAt(plan.lines, port.top + port.height + 400);
  const visible = plan.lines.slice(first, last + 1);
  useEffect(() => {
    for (const l of visible) if (l.kind === "cells") want(ids.slice(l.from, l.to));
  });

  // Keep the shot reached with the arrow keys on screen.
  useEffect(() => {
    if (cursor === null) return;
    const i = ids.indexOf(cursor);
    const l = plan.lines.find((l) => l.kind === "cells" && l.from <= i && i < l.to);
    const el = box.current;
    if (!l || !el || i < 0) return;
    if (l.top - HEADER < el.scrollTop) el.scrollTop = Math.max(0, l.top - HEADER);
    else if (l.top + l.height > el.scrollTop + el.clientHeight) el.scrollTop = l.top + l.height - el.clientHeight;
  }, [cursor, plan, ids]);

  // A new view starts at the top.
  const viewKey = useStore((s) => JSON.stringify([s.view, s.sort]) + s.q);
  useEffect(() => {
    if (box.current) box.current.scrollTop = 0;
  }, [viewKey]);

  const [lasso, setLasso] = useState<{ x: number; y: number; w: number; h: number } | null>(null);
  const startLasso = (e: React.MouseEvent) => {
    if (e.button !== 0 || (e.target as HTMLElement).closest("[data-shot],input,button")) return;
    const el = box.current!;
    const r = el.getBoundingClientRect();
    if (e.clientX > r.left + el.clientWidth) return; // on the scroll bar
    const add = e.metaKey || e.shiftKey ? new Set(get().selected) : new Set<number>();
    set({ selected: add, renaming: null });
    const at = (ev: MouseEvent) => ({ x: ev.clientX - r.left, y: ev.clientY - r.top + el.scrollTop });
    const from = at(e.nativeEvent);
    const move = (ev: MouseEvent) => {
      const to = at(ev);
      const b = { x: Math.min(from.x, to.x), y: Math.min(from.y, to.y), w: Math.abs(to.x - from.x), h: Math.abs(to.y - from.y) };
      if (b.w + b.h < 6) return;
      setLasso(b);
      const hit = new Set(add);
      for (let k = firstAt(plan.lines, b.y); k < plan.lines.length; k++) {
        const l = plan.lines[k]!;
        if (l.top > b.y + b.h) break;
        if (l.kind !== "cells") continue;
        for (let i = l.from; i < l.to; i++) {
          const left = PAD + (i - l.from) * (cell + GAP);
          if (layout === "list" || (left < b.x + b.w && left + cell > b.x)) hit.add(ids[i]!);
        }
      }
      set({ selected: hit });
    };
    const up = () => {
      setLasso(null);
      removeEventListener("mousemove", move);
      removeEventListener("mouseup", up);
    };
    addEventListener("mousemove", move);
    addEventListener("mouseup", up);
  };

  return (
    <div className={`library ${layout}`} ref={box} onMouseDown={startLasso} role="listbox" aria-label="Screenshots" aria-multiselectable="true" tabIndex={-1}
      onScroll={(e) => setPort({ top: e.currentTarget.scrollTop, height: e.currentTarget.clientHeight })}>
      <div className="canvas" style={{ height: plan.height }}>
        {width > 0 && visible.map((l) =>
          l.kind === "header" ? (
            <h2 key={"h" + l.label + l.top} style={{ top: l.top, height: l.height }}>
              {l.label} <span>{l.count}</span>
            </h2>
          ) : (
            ids.slice(l.from, l.to).map((id, k) =>
              layout === "list" ? (
                <ListRow key={id} id={id} top={l.top} />
              ) : (
                <Cell key={id} id={id} names={names} frame={frame} style={{ top: l.top, left: PAD + k * (cell + GAP), width: cell, height: height - GAP }} />
              ),
            )
          ),
        )}
        {lasso && <div className="lasso" style={{ left: lasso.x, top: lasso.y, width: lasso.w, height: lasso.h }} />}
      </div>
    </div>
  );
}

function handlers(id: number, selected: boolean) {
  return {
    "data-shot": id,
    role: "option" as const,
    "aria-selected": selected,
    onMouseDown: (e: React.MouseEvent) => {
      if (e.button !== 0) return;
      if (e.shiftKey) act.select(id, "range");
      else if (e.metaKey || e.ctrlKey) act.select(id, "toggle");
      else if (!selected) act.select(id);
      beginDrag(e, id, () => {
        // A plain click on one of several selected shots narrows to it, once it isn't a drag.
        if (selected && !e.shiftKey && !e.metaKey && !e.ctrlKey) act.select(id);
      });
    },
    onDoubleClick: () => set({ viewer: id }),
    onContextMenu: (e: React.MouseEvent) => void act.shotMenu(e, id),
  };
}

function Cell({ id, names, frame, style }: { id: number; names: boolean; frame: number; style: React.CSSProperties }) {
  const shot = useShot(id);
  const selected = useStore((s) => s.selected.has(id));
  const renaming = useStore((s) => s.renaming === id);
  return (
    <div className={"cell" + (selected ? " selected" : "")} style={style} {...handlers(id, selected)} aria-label={shot?.name}>
      <div className="frame" style={{ height: frame }}>
        <Thumb shot={shot} />
        {shot?.favorite && <span className="badge star"><Icon name="star" size={13} fill /></span>}
        {shot?.expires && <span className="badge expires" title={`Moves to the Trash ${until(shot.expires)}`}><Icon name="hourglass" size={12} /></span>}
      </div>
      {names && shot && (
        <div className="caption">
          {renaming ? <Rename shot={shot} /> : (
            <strong title={`${shot.name}.${shot.ext}`}>
              {shot.state === "inbox" && <i className="new" title="New" />}
              {shot.name}
            </strong>
          )}
          <span>{shortDate(shot.created)}{shot.app ? `, ${shot.app}` : ""}</span>
        </div>
      )}
    </div>
  );
}

function ListRow({ id, top }: { id: number; top: number }) {
  const shot = useShot(id);
  const selected = useStore((s) => s.selected.has(id));
  const renaming = useStore((s) => s.renaming === id);
  return (
    <div className={"row" + (selected ? " selected" : "")} style={{ top, height: ROW }} {...handlers(id, selected)} aria-label={shot?.name}>
      <div className="frame"><Thumb shot={shot} /></div>
      {shot && (
        <>
          <div className="name">{renaming ? <Rename shot={shot} /> : <strong>{shot.state === "inbox" && <i className="new" />}{shot.name}</strong>}
            {shot.favorite && <Icon name="star" size={12} fill />}
            {shot.tags.slice(0, 2).map((t) => <em key={t}>{t}</em>)}
          </div>
          <span>{shortDate(shot.created)}</span>
          <span className="wide">{dimensions(shot.width, shot.height)}</span>
          <span>{bytes(shot.size)}</span>
          <span className="wide">{shot.ext.toUpperCase()}</span>
        </>
      )}
    </div>
  );
}

export function Rename({ shot, onDone }: { shot: Shot; onDone?: () => void }) {
  const [name, setName] = useState(shot.name);
  const input = useRef<HTMLInputElement>(null);
  const closed = useRef(false);
  useEffect(() => {
    input.current?.focus();
    input.current?.select();
  }, []);
  const finish = async (save: boolean) => {
    if (closed.current) return;
    closed.current = true;
    if (save && name.trim() !== shot.name && !(await act.rename(shot.id, name))) {
      // Leave the field open so the name can be corrected.
      closed.current = false;
      input.current?.focus();
      return;
    }
    set({ renaming: null });
    onDone?.();
  };
  return (
    <input ref={input} className="rename" value={name} aria-label="Name" spellCheck={false} onChange={(e) => setName(e.target.value)}
      onMouseDown={(e) => e.stopPropagation()} onDoubleClick={(e) => e.stopPropagation()} onBlur={() => void finish(true)}
      onKeyDown={(e) => {
        e.stopPropagation();
        if (e.key === "Enter") void finish(true);
        if (e.key === "Escape") void finish(false);
      }} />
  );
}
