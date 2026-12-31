import * as act from "../state/actions";
import { view } from "../components/Library";
import { get, set } from "../state/store";
import { inApp, onApp } from "./bridge";

const typing = () => {
  const el = document.activeElement;
  return el instanceof HTMLInputElement || el instanceof HTMLTextAreaElement || el instanceof HTMLSelectElement;
};
const field = () => {
  const el = document.activeElement;
  return el instanceof HTMLInputElement && el.type !== "date" ? el : null;
};

/** Everything reachable from both the menu bar and the keyboard. */
const commands: Record<string, () => void> = {
  undo: () => (field() ? document.execCommand("undo") : void act.undo()),
  copy: () => (field() || !getSelection()?.isCollapsed ? document.execCommand("copy") : void act.copy()),
  selectAll: () => (field() ? field()!.select() : act.selectAll()),
  find: () => {
    if (get().sweeping) return;
    set({ viewer: null });
    const el = document.querySelector<HTMLInputElement>("#search");
    el?.focus();
    el?.select();
  },
  grid: () => act.setLayout("grid"),
  list: () => act.setLayout("list"),
  sidebar: () => act.toggle("sidebar"),
  inspector: () => act.toggle("inspector"),
  sweep: () => act.sweep(),
  newCollection: () => set({ dialog: { kind: "collection", ids: act.chosen() } }),
  newSmart: () => set({ dialog: { kind: "smart", name: "", query: get().q } }),
  addFolder: () => void act.addFolder(),
  open: () => void act.openFiles(),
  reveal: () => void act.reveal(),
  pin: () => act.pin(),
  tag: () => {
    const ids = act.chosen();
    if (ids.length) set({ dialog: { kind: "tag", ids } });
  },
  trash: () => (field() ? undefined : act.trash()),
  settings: act.showSettings,
};

let last = { id: "", at: 0 };
function run(id: string) {
  // A shortcut can reach us twice: from the page and from the native menu.
  const now = performance.now();
  if (last.id === id && now - last.at < 120) return;
  last = { id, at: now };
  if (get().dialog && !["undo", "copy", "selectAll"].includes(id)) return;
  if (get().sweeping && !["copy", "selectAll", "settings"].includes(id)) return;
  commands[id]?.();
}

const CHORDS: Record<string, string> = {
  "cmd+z": "undo", "cmd+c": "copy", "cmd+a": "selectAll", "cmd+f": "find", "cmd+1": "grid", "cmd+2": "list",
  "alt+cmd+s": "sidebar", "alt+cmd+i": "inspector", "shift+cmd+s": "sweep", "cmd+n": "newCollection", "alt+cmd+n": "newSmart",
  "shift+cmd+o": "addFolder", "cmd+o": "open", "shift+cmd+r": "reveal", "cmd+p": "pin", "cmd+t": "tag", "cmd+backspace": "trash", "cmd+,": "settings",
};

function move(dx: number, dy: number, extend: boolean) {
  const { ids, cursor } = get();
  if (!ids.length) return;
  const at = cursor === null ? -1 : ids.indexOf(cursor);
  let to = at < 0 ? 0 : at + dx + dy * view.cols;
  if (dy && at >= 0) {
    // Follow what's drawn: rows end early where a date group ends.
    const here = document.querySelector(`[data-shot="${cursor}"]`)?.getBoundingClientRect();
    const other = [...document.querySelectorAll<HTMLElement>("[data-shot]")].map((el) => ({ id: Number(el.dataset.shot), r: el.getBoundingClientRect() }));
    if (here) {
      const beyond = other.filter((o) => (dy > 0 ? o.r.top > here.top + 5 : o.r.top < here.top - 5));
      const near = beyond.length ? (dy > 0 ? Math.min : Math.max)(...beyond.map((o) => o.r.top)) : null;
      const line = beyond.filter((o) => near !== null && Math.abs(o.r.top - near) < 5).sort((a, b) => Math.abs(a.r.left - here.left) - Math.abs(b.r.left - here.left));
      to = line[0] ? ids.indexOf(line[0].id) : at;
    }
  }
  const id = ids[Math.max(0, Math.min(ids.length - 1, to))];
  if (id !== undefined) act.select(id, extend ? "range" : "one");
}

export function installKeyboard(): () => void {
  const key = (e: KeyboardEvent) => {
    if (e.defaultPrevented) return;
    const cmd = e.metaKey || (!inApp && e.ctrlKey);
    if (cmd) {
      const k = /^(Key|Digit)/.test(e.code) ? e.code.replace(/^(Key|Digit)/, "").toLowerCase() : e.key.toLowerCase();
      const id = CHORDS[(e.altKey ? "alt+" : "") + (e.shiftKey ? "shift+" : "") + "cmd+" + k];
      if (!id || (typing() && ["undo", "copy", "selectAll", "trash"].includes(id))) return;
      e.preventDefault();
      run(id);
      return;
    }
    const s = get();
    if (typing() || s.dialog || s.sweeping || e.altKey) return;
    // A focused button keeps Space and Enter for itself.
    const onButton = document.activeElement instanceof HTMLButtonElement;
    switch (e.key) {
      case "ArrowRight": if (s.viewer === null) move(1, 0, e.shiftKey); break;
      case "ArrowLeft": if (s.viewer === null) move(-1, 0, e.shiftKey); break;
      case "ArrowDown": if (s.viewer === null) move(0, 1, e.shiftKey); break;
      case "ArrowUp": if (s.viewer === null) move(0, -1, e.shiftKey); break;
      case " ": if (onButton && !document.activeElement?.closest(".sidebar")) return; if (s.cursor !== null && s.selected.size) set({ viewer: s.cursor }); break;
      case "Enter": if (onButton || s.selected.size !== 1 || s.viewer !== null) return; set({ renaming: [...s.selected][0]! }); break;
      case "Backspace": case "Delete": act.trash(); break;
      case "Escape": act.selectNone(); break;
      case "f": act.favorite(); break;
      case "t": commands.tag!(); break;
      case "k": if (act.chosen().length) act.keep(); break;
      case "/": commands.find!(); break;
      default: return;
    }
    e.preventDefault();
  };
  addEventListener("keydown", key);
  const off = onApp<string>("menu", (id) => document.hasFocus() && run(id));
  return () => {
    removeEventListener("keydown", key);
    off();
  };
}
