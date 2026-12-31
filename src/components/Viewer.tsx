import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { fullUrl, thumbUrl } from "../lib/bridge";
import type { Shot } from "../lib/types";
import * as act from "../state/actions";
import { get, row, set, useShot, useStore, want } from "../state/store";
import { Icon } from "./icons";

/** Zoom and pan. `scale` is relative to one image pixel per screen point. */
export function Stage({ shot }: { shot: Shot }) {
  const box = useRef<HTMLDivElement>(null);
  const [space, setSpace] = useState({ w: 0, h: 0 });
  const [zoom, setZoom] = useState<{ scale: number; x: number; y: number } | null>(null); // null: fit
  const [ready, setReady] = useState(false);
  const [bad, setBad] = useState(false);
  useLayoutEffect(() => {
    const el = box.current!;
    const ro = new ResizeObserver(() => setSpace({ w: el.clientWidth, h: el.clientHeight }));
    ro.observe(el);
    return () => ro.disconnect();
  }, []);
  useEffect(() => {
    setZoom(null);
    setReady(false);
    setBad(false);
  }, [shot.id]);

  const { width: w, height: h } = shot;
  // Never blow small captures up beyond their real size when fitting.
  const fit = w && h && space.w ? Math.min(space.w / w, space.h / h, 1) : 1;
  const scale = zoom?.scale ?? fit;
  const clamp = useCallback((z: { scale: number; x: number; y: number }) => {
    const mx = Math.max(0, (w * z.scale - space.w) / 2);
    const my = Math.max(0, (h * z.scale - space.h) / 2);
    return { scale: z.scale, x: Math.min(mx, Math.max(-mx, z.x)), y: Math.min(my, Math.max(-my, z.y)) };
  }, [w, h, space]);
  const zoomTo = useCallback((next: number, cx?: number, cy?: number) => {
    setZoom((z) => {
      const old = z?.scale ?? fit;
      const s = Math.min(8, Math.max(fit, next));
      if (s <= fit * 1.001) return null;
      const r = box.current!.getBoundingClientRect();
      // Keep the point under the pointer still.
      const px = (cx ?? r.left + r.width / 2) - r.left - r.width / 2;
      const py = (cy ?? r.top + r.height / 2) - r.top - r.height / 2;
      return clamp({ scale: s, x: px - ((px - (z?.x ?? 0)) * s) / old, y: py - ((py - (z?.y ?? 0)) * s) / old });
    });
  }, [fit, clamp]);

  useEffect(() => {
    const el = box.current!;
    const wheel = (e: WheelEvent) => {
      e.preventDefault();
      if (e.ctrlKey || e.metaKey) zoomTo(scale * Math.exp(-e.deltaY * 0.01), e.clientX, e.clientY);
      else if (zoom) setZoom(clamp({ ...zoom, x: zoom.x - e.deltaX, y: zoom.y - e.deltaY }));
    };
    // WebKit reports trackpad pinches as gesture events.
    let start = scale;
    const gesture = (e: Event) => {
      e.preventDefault();
      const g = e as Event & { scale: number; clientX: number; clientY: number };
      if (e.type === "gesturestart") start = scale;
      else zoomTo(start * g.scale, g.clientX, g.clientY);
    };
    el.addEventListener("wheel", wheel, { passive: false });
    el.addEventListener("gesturestart", gesture);
    el.addEventListener("gesturechange", gesture);
    return () => {
      el.removeEventListener("wheel", wheel);
      el.removeEventListener("gesturestart", gesture);
      el.removeEventListener("gesturechange", gesture);
    };
  });
  useEffect(() => {
    const key = (e: KeyboardEvent) => {
      if (e.key === "=" || e.key === "+") zoomTo(scale * 1.25);
      else if (e.key === "-") zoomTo(scale / 1.25);
      else if (e.key === "0") setZoom(null);
      else if (e.key === "z" && !e.metaKey) zoom ? setZoom(null) : zoomTo(1);
      else return;
      e.preventDefault();
    };
    addEventListener("keydown", key);
    return () => removeEventListener("keydown", key);
  });
  const pan = (e: React.MouseEvent) => {
    if (!zoom || e.button !== 0) return;
    e.preventDefault();
    const from = { x: e.clientX - zoom.x, y: e.clientY - zoom.y };
    const move = (ev: MouseEvent) => setZoom((z) => z && clamp({ ...z, x: ev.clientX - from.x, y: ev.clientY - from.y }));
    const up = () => {
      removeEventListener("mousemove", move);
      removeEventListener("mouseup", up);
    };
    addEventListener("mousemove", move);
    addEventListener("mouseup", up);
  };
  const style = { width: w * scale, height: h * scale, transform: `translate(-50%,-50%) translate(${zoom?.x ?? 0}px,${zoom?.y ?? 0}px)` };
  return (
    <div className={"stage" + (zoom ? " zoomed" : "")} ref={box} onMouseDown={pan} onDoubleClick={(e) => (zoom ? setZoom(null) : zoomTo(Math.max(1, fit * 2), e.clientX, e.clientY))}>
      {bad ? <p className="nothing">Selects couldn’t show this image. It may be damaged, or have been moved.</p> : (
        <>
          {!ready && shot.thumb === "ready" && <img src={thumbUrl(shot)} style={style} alt="" draggable={false} />}
          <img key={shot.id} src={fullUrl(shot)} style={{ ...style, opacity: ready ? 1 : 0 }} alt={shot.name} draggable={false} onLoad={() => setReady(true)} onError={() => setBad(true)} />
        </>
      )}
      <output>{Math.round(scale * 100)}%</output>
    </div>
  );
}

export function Viewer({ id }: { id: number }) {
  const shot = useShot(id);
  const ids = useStore((s) => s.ids);
  const at = ids.indexOf(id);
  const step = (d: number) => {
    const next = get().ids[at + d];
    if (next !== undefined) set({ viewer: next, selected: new Set([next]), cursor: next, anchor: next });
  };
  useEffect(() => {
    // Have the neighbours ready.
    const near = [ids[at + 1], ids[at - 1]].filter((i): i is number => i !== undefined);
    want(near);
    const t = setTimeout(() => near.forEach((i) => {
      const s = row(i);
      if (s) new Image().src = fullUrl(s);
    }), 200);
    return () => clearTimeout(t);
  }, [at, ids]);
  useEffect(() => {
    const key = (e: KeyboardEvent) => {
      if (get().dialog || (e.target as HTMLElement).tagName === "INPUT") return;
      if (e.key === "ArrowRight" || e.key === "ArrowDown") step(1);
      else if (e.key === "ArrowLeft" || e.key === "ArrowUp") step(-1);
      else if (e.key === "Escape" || e.key === " ") set({ viewer: null });
      else return;
      e.preventDefault();
      e.stopImmediatePropagation();
    };
    addEventListener("keydown", key, true);
    return () => removeEventListener("keydown", key, true);
  });
  return (
    <div className="viewer" role="dialog" aria-label={shot?.name ?? "Screenshot"}>
      <header data-tauri-drag-region>
        <button className="tool" onClick={() => set({ viewer: null })} aria-label="Close" title="Close  Space"><Icon name="close" /></button>
        <h1 data-tauri-drag-region>{shot?.name}<span>{at + 1} of {ids.length}</span></h1>
        <div className="grow" data-tauri-drag-region />
        <button className="tool" onClick={() => void act.copy([id])} aria-label="Copy" title="Copy  ⌘C"><Icon name="copy" /></button>
        {shot?.hasText && <button className="tool" onClick={() => void act.copyText(id)} aria-label="Copy text" title="Copy Text"><Icon name="text" /></button>}
        <button className={"tool" + (shot?.favorite ? " lit" : "")} onClick={() => act.favorite([id])} aria-label="Favorite" title="Favorite  F"><Icon name="star" fill={shot?.favorite} /></button>
        <button className="tool" onClick={() => set({ dialog: { kind: "tag", ids: [id] } })} aria-label="Add tag" title="Add Tag  T"><Icon name="tag" /></button>
        <button className="tool" onClick={() => act.pin([id])} aria-label="Pin to screen" title="Pin to Screen  ⌘P"><Icon name="pin" /></button>
        <button className="tool" onClick={() => act.openFiles([id])} aria-label="Open in default app" title="Open in Default App  ⌘O"><Icon name="open" /></button>
        <button className="tool" onClick={() => act.reveal([id])} aria-label="Show in Finder" title="Show in Finder  ⇧⌘R"><Icon name="finder" /></button>
        <button className="tool" onClick={() => act.trash([id])} aria-label="Move to Trash" title="Move to Trash  ⌘⌫"><Icon name="trash" /></button>
      </header>
      <div className="body" onContextMenu={(e) => void act.shotMenu(e, id)}>
        <button className="nav prev" onClick={() => step(-1)} disabled={at <= 0} aria-label="Previous"><Icon name="left" size={20} /></button>
        {shot && <Stage shot={shot} />}
        <button className="nav next" onClick={() => step(1)} disabled={at >= ids.length - 1} aria-label="Next"><Icon name="right" size={20} /></button>
      </div>
    </div>
  );
}
