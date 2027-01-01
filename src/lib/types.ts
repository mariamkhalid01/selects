export interface Shot {
  id: number;
  path: string;
  name: string;
  ext: string;
  size: number;
  mtime: number;
  created: number;
  added: number;
  width: number;
  height: number;
  state: "inbox" | "kept";
  favorite: boolean;
  app: string | null;
  expires: number | null;
  thumb: "pending" | "ready" | "failed";
  ocr: "pending" | "done" | "failed";
  hasText: boolean;
  tags: string[];
}

export type View =
  | { kind: "all" | "inbox" | "recent" | "favorites" | "expiring" }
  | { kind: "collection"; id: number }
  | { kind: "tag"; name: string };

export type Sort = "newest" | "oldest" | "name" | "size";

export interface Folder {
  id: number;
  path: string;
  recursive: boolean;
  onlyShots: boolean;
  status: "pending" | "ok" | "denied" | "unavailable";
  count: number;
}

export interface Collection {
  id: number;
  name: string;
  query: string | null;
  count: number;
}

export interface Settings {
  saveDir: string | null;
  autoCopy: boolean;
  copyFileToo: boolean;
  captureSound: boolean;
  appearance: "system" | "light" | "dark";
  menuBarOnly: boolean;
  thumbSize: number;
  showNames: boolean;
  readText: boolean;
  onboarded: boolean;
  shortcuts: Record<string, string>;
}

export interface Bootstrap {
  settings: Settings;
  saveDir: string;
  folders: Folder[];
  collections: Collection[];
  tags: { name: string; count: number }[];
  apps: string[];
  counts: { all: number; inbox: number; favorites: number; expiring: number; recent: number };
  undo: string | null;
  ocr: boolean;
  recovery: string | null;
}

export interface System {
  macos: boolean;
  version: string;
  launchAtLogin: boolean;
  canPaste: boolean;
  canCapture: boolean;
  floatingThumbnail: boolean;
  shortcutProblems: string[];
  repo: string;
}

export interface Group {
  label: string;
  count: number;
}

export interface Stack {
  active: boolean;
  items: number[];
}

export type LibraryEvent =
  | { type: "changed" | "settings" | "stack" }
  | { type: "thumbs"; ids: number[] }
  | { type: "text"; id: number }
  | { type: "notice"; message: string; undo: boolean }
  | { type: "captured"; id: number; copied: boolean };
