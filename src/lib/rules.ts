/** Smart collection rules. Stored as search strings, edited as rows. */
export interface Field {
  id: string;
  label: string;
  verb: string;
  kind: "text" | "number" | "choice" | "none";
  unit?: string;
  choices?: { value: string; label: string }[];
  prefix: string;
}

export const DATES = [
  { value: "today", label: "Today" },
  { value: "yesterday", label: "Yesterday" },
  { value: "week", label: "Last 7 days" },
  { value: "month", label: "Last 30 days" },
  { value: "year", label: "Last 12 months" },
];
export const TYPES = ["png", "jpg", "heic", "gif", "webp", "tiff"].map((t) => ({ value: t, label: t.toUpperCase() }));

export const FIELDS: Field[] = [
  { id: "date", label: "Taken", verb: "in", kind: "choice", choices: DATES, prefix: "date:" },
  { id: "added", label: "Added", verb: "in", kind: "choice", choices: DATES, prefix: "added:" },
  { id: "name", label: "Name", verb: "contains", kind: "text", prefix: "name:" },
  { id: "text", label: "Text in image", verb: "contains", kind: "text", prefix: "text:" },
  { id: "tag", label: "Tag", verb: "is", kind: "text", prefix: "tag:" },
  { id: "app", label: "App", verb: "is", kind: "text", prefix: "app:" },
  { id: "folder", label: "Folder", verb: "contains", kind: "text", prefix: "folder:" },
  { id: "type", label: "File type", verb: "is", kind: "choice", choices: TYPES, prefix: "type:" },
  { id: "size", label: "File size", verb: "is over", kind: "number", unit: "MB", prefix: "size>" },
  { id: "width", label: "Width", verb: "is over", kind: "number", unit: "pixels", prefix: "width>" },
  { id: "favorite", label: "Is a favorite", verb: "", kind: "none", prefix: "is:favorite" },
  { id: "untagged", label: "Has no tags", verb: "", kind: "none", prefix: "is:untagged" },
  { id: "any", label: "Anything", verb: "contains", kind: "text", prefix: "" },
];

export interface Rule {
  field: string;
  value: string;
}

export const quote = (v: string) => (/\s/.test(v) ? `"${v}"` : v);

export function toQuery(rules: Rule[]): string {
  return rules
    .map((r) => {
      const f = FIELDS.find((f) => f.id === r.field);
      const v = r.value.trim().replaceAll('"', "");
      if (!f) return "";
      if (f.kind === "none") return f.prefix;
      if (!v) return "";
      if (f.id === "any") return quote(v);
      return quote(`${f.prefix}${v}${f.id === "size" ? "mb" : ""}`);
    })
    .filter(Boolean)
    .join(" ");
}

export function tokens(query: string): string[] {
  return [...query.matchAll(/(?:[^\s"]|"[^"]*")+/g)].map((m) => m[0].replaceAll('"', ""));
}

export function toRules(query: string): Rule[] {
  return tokens(query).map((t) => {
    const none = FIELDS.find((f) => f.kind === "none" && f.prefix === t);
    if (none) return { field: none.id, value: "" };
    const f = FIELDS.find((f) => f.kind !== "none" && f.prefix && t.startsWith(f.prefix));
    if (!f) return { field: "any", value: t };
    const v = t.slice(f.prefix.length);
    return { field: f.id, value: f.id === "size" ? v.replace(/mb$/i, "") : v };
  });
}
