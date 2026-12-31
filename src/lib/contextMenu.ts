/** Context menus: native ones in the app, a plain HTML menu when developing in a browser. */
import { Menu } from "@tauri-apps/api/menu";
import { inApp } from "./bridge";

export type Item =
  | "-"
  | { label: string; run?: () => void; keys?: string; disabled?: boolean; checked?: boolean; items?: Item[] };

type NativeItems = NonNullable<NonNullable<Parameters<typeof Menu.new>[0]>["items"]>;

function native(items: Item[]): NativeItems {
  return items.map((i) =>
    i === "-"
      ? { item: "Separator" as const }
      : i.items
        ? { text: i.label, enabled: !i.disabled, items: native(i.items) }
        : i.checked !== undefined
          ? { text: i.label, enabled: !i.disabled, checked: i.checked, action: () => i.run?.() }
          : { text: i.label, enabled: !i.disabled, accelerator: i.keys, action: () => i.run?.() },
  ) as NativeItems;
}

export async function popup(items: Item[], at?: { x: number; y: number }) {
  if (inApp) {
    const menu = await Menu.new({ items: native(items) });
    // Follows the pointer, as context menus do on the Mac.
    await menu.popup();
    return;
  }
  document.querySelector(".dev-menu")?.remove();
  const el = document.createElement("div");
  el.className = "dev-menu";
  el.setAttribute("role", "menu");
  const add = (list: Item[], depth: number) => {
    for (const i of list) {
      if (i === "-") {
        el.append(document.createElement("hr"));
        continue;
      }
      const b = document.createElement("button");
      b.textContent = (i.checked ? "✓ " : "") + i.label;
      b.setAttribute("role", "menuitem");
      b.style.paddingLeft = `${12 + depth * 14}px`;
      b.disabled = !!i.disabled || !!i.items;
      b.onclick = () => {
        el.remove();
        i.run?.();
      };
      el.append(b);
      if (i.items) add(i.items, depth + 1);
    }
  };
  add(items, 0);
  document.body.append(el);
  const r = el.getBoundingClientRect();
  el.style.left = `${Math.min(at?.x ?? 100, innerWidth - r.width - 8)}px`;
  el.style.top = `${Math.max(8, Math.min(at?.y ?? 100, innerHeight - r.height - 8))}px`;
  setTimeout(() => addEventListener("mousedown", (e) => !el.contains(e.target as Node) && el.remove(), { once: true }));
}
