const nf = new Intl.NumberFormat("en");
export const number = (n: number) => nf.format(n);

export const count = (n: number, one: string, many = one + "s") => `${number(n)} ${n === 1 ? one : many}`;

export function bytes(n: number): string {
  if (n < 1000) return `${n} bytes`;
  const units = ["KB", "MB", "GB", "TB"];
  let v = n / 1000;
  let i = 0;
  while (v >= 999.5 && i < units.length - 1) {
    v /= 1000;
    i++;
  }
  return `${v < 10 && i > 0 ? v.toFixed(1) : Math.round(v)} ${units[i]}`;
}

const time = new Intl.DateTimeFormat("en", { hour: "numeric", minute: "2-digit" });
const day = new Intl.DateTimeFormat("en", { day: "numeric", month: "short" });
const dayYear = new Intl.DateTimeFormat("en", { day: "numeric", month: "short", year: "numeric" });
const full = new Intl.DateTimeFormat("en", { weekday: "short", day: "numeric", month: "long", year: "numeric", hour: "numeric", minute: "2-digit" });

export function shortDate(seconds: number): string {
  const d = new Date(seconds * 1000);
  const now = new Date();
  if (d.toDateString() === now.toDateString()) return time.format(d);
  return (d.getFullYear() === now.getFullYear() ? day : dayYear).format(d);
}

export const fullDate = (seconds: number) => full.format(new Date(seconds * 1000));

export function until(seconds: number): string {
  const left = seconds - Date.now() / 1000;
  if (left <= 60) return "any moment";
  if (left < 3600) return `in ${Math.round(left / 60)} min`;
  if (left < 36 * 3600) return `in ${count(Math.round(left / 3600), "hour")}`;
  return `in ${count(Math.round(left / 86400), "day")}`;
}

/** Screenshots are often twice the size they appeared; say so when it looks that way. */
export const dimensions = (w: number, h: number) => (w && h ? `${number(w)} × ${number(h)}` : "Unknown");

export const folderName = (path: string) => path.split("/").filter(Boolean).pop() ?? path;

/** "Alt+Cmd+4" → "⌥⌘4", in the order macOS shows modifier keys. */
export function keys(shortcut: string): string {
  const parts = shortcut.split("+");
  const key = parts.pop() ?? "";
  const symbols: [string, string][] = [["Ctrl", "⌃"], ["Alt", "⌥"], ["Shift", "⇧"], ["Cmd", "⌘"]];
  return symbols.filter(([n]) => parts.includes(n)).map(([, s]) => s).join("") + key;
}
