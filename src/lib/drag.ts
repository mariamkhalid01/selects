/**
 * Dragging. In the app every drag is a real file drag, so a screenshot can be dropped in Finder,
 * Slack or a browser. Dropping back onto the sidebar arrives as an ordinary file drop, which we
 * match up with the shots being dragged.
 */
import { startDrag } from "@crabnebula/tauri-plugin-drag";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import * as act from "../state/actions";
import { load, set } from "../state/store";
import { call, inApp } from "./bridge";

let dragging: number[] = [];
let over: Element | null = null;

function highlight(el: Element | null) {
  if (el === over) return;
  over?.classList.remove("drop");
  el?.classList.add("drop");
  over = el;
}

const targetAt = (x: number, y: number) => document.elementFromPoint(x, y)?.closest("[data-drop]") ?? null;

function drop(el: Element | null, ids: number[]) {
  const to = el?.getAttribute("data-drop");
  highlight(null);
  if (!to || !ids.length) return;
  const [kind, ...rest] = to.split(":");
  const value = rest.join(":");
  if (kind === "collection") void act.collect(Number(value), ids);
  else if (kind === "tag") void act.tag(ids, value);
  else if (kind === "favorites") act.favorite(ids.filter((i) => i));
  else if (kind === "new-collection") set({ dialog: { kind: "collection", ids } });
  else if (kind === "stack") act.stackAdd(ids);
}

export function beginDrag(e: React.MouseEvent, id: number, onClick: () => void) {
  const from = { x: e.clientX, y: e.clientY };
  const stop = () => {
    removeEventListener("mousemove", move);
    removeEventListener("mouseup", up);
  };
  const move = (ev: MouseEvent) => {
    if (dragging.length && !inApp) return highlight(targetAt(ev.clientX, ev.clientY));
    if (Math.hypot(ev.clientX - from.x, ev.clientY - from.y) < 6) return;
    if (dragging.length) return;
    const chosen = act.chosen();
    dragging = chosen.includes(id) ? chosen : [id];
    if (inApp) {
      stop();
      void nativeDrag(dragging);
    }
  };
  const up = (ev: MouseEvent) => {
    stop();
    if (dragging.length) {
      const ids = dragging;
      dragging = [];
      drop(targetAt(ev.clientX, ev.clientY), ids);
    } else onClick();
  };
  addEventListener("mousemove", move);
  addEventListener("mouseup", up);
}

async function nativeDrag(ids: number[]) {
  const shots = await load(ids);
  const icon = await call<string>("drag_image", { id: ids[0] });
  await startDrag({ item: shots.map((s) => s.path), icon }, () => {
    // The drop on our own window, if any, is handled before this fires.
    setTimeout(() => (dragging = []), 50);
  });
}

/** Files dropped on the window: our own shots go to the target, other images are imported. */
export function listenForDrops(): () => void {
  if (!inApp) return () => {};
  const off = getCurrentWebview().onDragDropEvent(({ payload: p }) => {
    if (p.type === "leave") {
      highlight(null);
      document.body.classList.remove("importing");
      return;
    }
    const scale = window.devicePixelRatio;
    const el = targetAt(p.position.x / scale, p.position.y / scale);
    if (p.type === "drop") {
      document.body.classList.remove("importing");
      const ids = dragging;
      dragging = [];
      if (ids.length) drop(el, ids);
      else if (p.paths.length) void act.importFiles(p.paths);
      highlight(null);
    } else {
      highlight(dragging.length ? el : null);
      document.body.classList.toggle("importing", !dragging.length);
    }
  });
  return () => void off.then((f) => f());
}

