import { useEffect, useRef, useState } from "react";
import { call, chooseFolder, inApp } from "../lib/bridge";
import { bytes, count, folderName, keys } from "../lib/format";
import type { Folder, Settings as Prefs } from "../lib/types";
import { fail, loadSystem, refresh, start, useStore } from "../state/store";
import { Icon } from "../components/icons";
import { Logo } from "../components/Mark";

const TABS = ["General", "Folders", "Shortcuts", "Privacy", "About"] as const;
type Tab = (typeof TABS)[number];

export function Settings() {
  const [tab, setTab] = useState<Tab>("General");
  const boot = useStore((s) => s.boot);
  const system = useStore((s) => s.system);
  const toast = useStore((s) => s.toast);
  const draft = useRef<Partial<Prefs>>({});
  const saving = useRef<Promise<void>>(Promise.resolve());
  const [, redraw] = useState(0);
  useEffect(() => {
    const stop = start();
    // Permissions change in System Settings, behind our back.
    const check = () => void loadSystem().catch(fail);
    addEventListener("focus", check);
    return () => {
      stop();
      removeEventListener("focus", check);
    };
  }, []);
  if (!boot || !system) return <div className="settings" />;
  // Changes show at once and are saved in order. Until the last one is stored they are kept apart
  // from what the engine reports, so a refresh that is already on its way can't bring old values back.
  const settings = { ...boot.settings, ...draft.current };
  const save = (patch: Partial<Prefs>) => {
    draft.current = { ...draft.current, ...patch };
    const next = { ...boot.settings, ...draft.current };
    redraw((n) => n + 1);
    const mine = (saving.current = saving.current.then(() => call("save_settings", next)).then(() => {}, fail).then(refresh).then(() => {
      if (saving.current !== mine) return;
      draft.current = {};
      redraw((n) => n + 1);
    }));
  };
  return (
    <div className="settings">
      <nav role="tablist" aria-label="Settings">
        {TABS.map((t) => <button key={t} role="tab" aria-selected={t === tab} onClick={() => setTab(t)}>{t}</button>)}
        {!inApp && <button onClick={() => (location.hash = "")}>Close</button>}
      </nav>
      <div className="pane" role="tabpanel" aria-label={tab}>
        {tab === "General" && <General s={settings} save={save} />}
        {tab === "Folders" && <Folders s={settings} save={save} />}
        {tab === "Shortcuts" && <Shortcuts s={settings} save={save} />}
        {tab === "Privacy" && <Privacy s={settings} save={save} />}
        {tab === "About" && <About />}
      </div>
      <div className="toaster" role="status">{toast && <div className={"toast" + (toast.error ? " error" : "")}><p>{toast.message}</p></div>}</div>
    </div>
  );
}

type Props = { s: Prefs; save: (p: Partial<Prefs>) => void };

function Row({ title, note, children }: { title: string; note?: React.ReactNode; children: React.ReactNode }) {
  return <label className="setting"><div><strong>{title}</strong>{note && <span>{note}</span>}</div>{children}</label>;
}
const Switch = ({ on, set, disabled }: { on: boolean; set: (v: boolean) => void; disabled?: boolean }) => (
  <input type="checkbox" className="switch" checked={on} disabled={disabled} onChange={(e) => set(e.target.checked)} />
);

function General({ s, save }: Props) {
  const system = useStore((s) => s.system)!;
  const [cache, setCache] = useState<number | null>(null);
  const [size, setSize] = useState(s.thumbSize);
  const measure = () => void call<number>("thumbnail_bytes").then(setCache, () => {});
  useEffect(measure, []);
  return (
    <>
      <Row title="Appearance">
        <select value={s.appearance} onChange={(e) => save({ appearance: e.target.value as Prefs["appearance"] })}>
          <option value="system">Match system</option><option value="light">Light</option><option value="dark">Dark</option>
        </select>
      </Row>
      <Row title="Open at login" note="Selects waits in the menu bar.">
        <Switch on={system.launchAtLogin} disabled={!inApp} set={(on) => void call("launch_at_login", { on }).then(loadSystem, fail)} />
      </Row>
      <Row title="Menu bar only" note="Keeps Selects out of the Dock while its windows are closed. Open it from the menu bar icon.">
        <Switch on={s.menuBarOnly} disabled={!system.macos} set={(menuBarOnly) => save({ menuBarOnly })} />
      </Row>
      <hr />
      <Row title="Copy new screenshots" note="Every capture goes straight to your clipboard. This replaces whatever you copied before.">
        <Switch on={s.autoCopy} set={(autoCopy) => save({ autoCopy })} />
      </Row>
      <Row title="Copy the file as well" note="Lets you paste into Finder. Some apps then attach the file instead of showing the picture.">
        <Switch on={s.copyFileToo} set={(copyFileToo) => save({ copyFileToo })} />
      </Row>
      <Row title="Instant ⇧⌘3 and ⇧⌘4" note="Turns off the small corner preview in macOS, which holds screenshots back for a few seconds.">
        <Switch on={!system.floatingThumbnail} disabled={!system.macos} set={(on) => void call("floating_thumbnail", { on: !on }).then(loadSystem, fail)} />
      </Row>
      <Row title="Play a sound when capturing"><Switch on={s.captureSound} set={(captureSound) => save({ captureSound })} /></Row>
      <hr />
      <Row title="Thumbnail size">
        <input type="range" min={120} max={360} step={20} value={size} onChange={(e) => setSize(Number(e.target.value))} onPointerUp={() => save({ thumbSize: size })} onKeyUp={() => save({ thumbSize: size })} />
      </Row>
      <Row title="Show names under thumbnails"><Switch on={s.showNames} set={(showNames) => save({ showNames })} /></Row>
      <div className="setting">
        <div><strong>Thumbnail cache</strong><span>{cache === null ? "Measuring" : `${bytes(cache)} on disk. It’s rebuilt automatically.`}</span></div>
        <button onClick={() => void call("clear_thumbnails").then(measure, fail)}>Rebuild</button>
      </div>
    </>
  );
}

function Folders({ s, save }: Props) {
  const boot = useStore((s) => s.boot)!;
  const [removing, setRemoving] = useState<number | null>(null);
  const add = async () => {
    const path = await chooseFolder("Choose a folder to watch");
    if (path) await call("add_folder", { path, recursive: false, onlyShots: false });
  };
  const edit = (f: Folder, p: Partial<Folder>) => void call("edit_folder", { ...f, ...p }).catch(fail);
  return (
    <>
      <div className="setting">
        <div><strong>Save captures to {folderName(boot.saveDir)}</strong><span>{s.saveDir ? boot.saveDir : "The same place macOS saves screenshots."}</span></div>
        <span className="pairs">
          {s.saveDir && <button onClick={() => save({ saveDir: null })}>Use macOS default</button>}
          <button onClick={() => void chooseFolder("Save captures to").then((saveDir) => saveDir && save({ saveDir }), fail)}>Change</button>
        </span>
      </div>
      <h2>Watched folders <button onClick={() => void add().catch(fail)}>Add folder</button></h2>
      {!boot.folders.length && <p className="sub">Selects isn’t watching any folder, so only its own captures appear in the library.</p>}
      {boot.folders.map((f) => (
        <div className="folder" key={f.id}>
          <header>
            <Icon name="finder" />
            <div><strong>{folderName(f.path)}</strong><span title={f.path}>{f.path}</span></div>
            <span>{count(f.count, "image")}</span>
          </header>
          {f.status === "denied" && <p className="warn">macOS is blocking this folder. <button className="link" onClick={() => void call("open_privacy", { pane: "files" }).catch(fail)}>Open Privacy settings</button> and allow Selects.</p>}
          {f.status === "unavailable" && <p className="warn">This folder can’t be found. If it’s on another disk, connect it.</p>}
          <label><input type="checkbox" checked={f.onlyShots} onChange={(e) => edit(f, { onlyShots: e.target.checked })} />Only screenshots, not other images</label>
          <label><input type="checkbox" checked={f.recursive} onChange={(e) => edit(f, { recursive: e.target.checked })} />Include folders inside it</label>
          {removing === f.id ? (
            <p className="warn">Its files stay on disk, but their tags and collections are forgotten. <button className="link" onClick={() => void call("remove_folder", { id: f.id }).catch(fail)}>Stop watching</button> <button className="link" onClick={() => setRemoving(null)}>Cancel</button></p>
          ) : <button className="link" onClick={() => setRemoving(f.id)}>Stop watching</button>}
        </div>
      ))}
    </>
  );
}

const ACTIONS: [string, string][] = [
  ["captureArea", "Capture area"], ["captureWindow", "Capture window"], ["captureScreen", "Capture screen"], ["repeatArea", "Repeat last area"],
  ["copyText", "Copy text from screen"], ["toggleStack", "Start or stop Paste Stack"], ["pasteNext", "Paste next from stack"],
];
const IN_APP: [string, string][] = [
  ["Space", "Quick Look"], ["↩", "Rename"], ["F", "Favorite"], ["T", "Add a tag"], ["K", "Mark as kept"], ["⌫", "Move to Trash"], ["⌘Z", "Undo"], ["⌘F", "Search"], ["⇧⌘S", "Sweep the Inbox"],
];

function Shortcuts({ s, save }: Props) {
  const system = useStore((s) => s.system)!;
  const [recording, setRecording] = useState<string | null>(null);
  const [note, setNote] = useState("");
  useEffect(() => {
    if (!recording) return;
    void call("pause_shortcuts", { on: true });
    const key = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();
      if (e.key === "Escape") return setRecording(null);
      if (["Meta", "Alt", "Shift", "Control"].includes(e.key)) return;
      const clear = e.key === "Backspace" && !e.metaKey && !e.altKey && !e.ctrlKey;
      const name = e.code.replace(/^(Key|Digit)/, "");
      const mods = [e.ctrlKey && "Ctrl", e.altKey && "Alt", e.shiftKey && "Shift", e.metaKey && "Cmd"].filter(Boolean);
      if (!clear && !mods.some((m) => m !== "Shift") && !/^F\d+$/.test(name)) return setNote("Hold ⌘, ⌥ or ⌃ as well, so ordinary typing doesn’t trigger it.");
      const value = clear ? "" : [...mods, name].join("+");
      const taken = ACTIONS.find(([id]) => id !== recording && value && s.shortcuts[id] === value);
      if (taken) return setNote(`${keys(value)} is already used for “${taken[1]}”.`);
      setNote("");
      save({ shortcuts: { ...s.shortcuts, [recording]: value } });
      setRecording(null);
    };
    addEventListener("keydown", key, true);
    return () => {
      removeEventListener("keydown", key, true);
      void call("pause_shortcuts", { on: false });
    };
  }, [recording, s, save]);
  return (
    <>
      <p className="sub">These work in every app. Click one to change it, or press ⌫ to turn it off.</p>
      {ACTIONS.map(([id, label]) => (
        <div className="setting" key={id}>
          <div><strong>{label}</strong>{system.shortcutProblems.includes(id) && <span className="warn">Another app is using this one.</span>}{id === "pasteNext" && inApp && !system.canPaste && (
            <span>Selects can press ⌘V for you if you allow it. <button className="link" onClick={() => void call("request_paste").then(loadSystem, fail)}>Allow</button></span>
          )}</div>
          <button className={"recorder" + (recording === id ? " on" : "")} onClick={() => { setNote(""); setRecording(recording === id ? null : id); }}>
            {recording === id ? "Type a shortcut" : keys(s.shortcuts[id] ?? "") || "None"}
          </button>
        </div>
      ))}
      {note && <p className="warn" role="alert">{note}</p>}
      <h2>In the library</h2>
      <dl className="cheats">{IN_APP.map(([k, l]) => <div key={l}><dt><kbd>{k}</kbd></dt><dd>{l}</dd></div>)}</dl>
    </>
  );
}

function Privacy({ s, save }: Props) {
  const system = useStore((s) => s.system)!;
  return (
    <>
      <div className="prose">
        <p>Selects has no accounts, no analytics and no cloud. It never connects to the internet. “Check for Updates” opens a page in your browser.</p>
        <p>Your screenshots stay in their folders. Tags, collections and recognized text are kept in a database in your Library folder.</p>
      </div>
      <Row title="Read text in screenshots" note="Uses the text recognition built into macOS, on this Mac, so you can search for words in an image. Turning this off also removes the text already found.">
        <Switch on={s.readText} set={(readText) => save({ readText })} />
      </Row>
      {system.macos && (
        <>
          <h2>Permissions</h2>
          <Permission title="Screen recording" on={system.canCapture} note="Needed to capture with Selects. Apple’s own shortcuts work without it." pane="capture" />
          {!system.canCapture && (
            <div className="setting">
              <div><strong>Already allowed it?</strong><span>It counts once Selects restarts. If capturing still doesn’t work, macOS may be holding on to an older version. Reset it, take a screenshot, and allow Selects when macOS asks.</span></div>
              <div className="pairs">
                <button onClick={() => void call("restart").catch(fail)}>Restart</button>
                <button onClick={() => void call("restart", { resetCapture: true }).catch(fail)}>Reset and restart</button>
              </div>
            </div>
          )}
          <Permission title="Accessibility" on={system.canPaste} note="Optional. Lets the Paste Stack press ⌘V for you." pane="paste" />
        </>
      )}
    </>
  );
}

const Permission = ({ title, on, note, pane }: { title: string; on: boolean; note: string; pane: string }) => (
  <div className="setting"><div><strong>{title}</strong><span>{note}</span></div>
    {on ? <span className="ok"><Icon name="check" />Allowed</span> : <button onClick={() => void call("open_privacy", { pane }).catch(fail)}>Open settings</button>}</div>
);

function About() {
  const system = useStore((s) => s.system)!;
  const link = (page: string) => () => void call("open_link", { page }).catch(fail);
  return (
    <div className="about">
      <Logo size={64} />
      <h1>Selects</h1>
      <p>Version {system.version}</p>
      <p className="sub">Free and open source, under the MIT License. On a photographer’s contact sheet, the selects are the frames worth keeping.</p>
      <div className="pairs"><button onClick={link("releases")}>Check for updates</button><button onClick={link("home")}>Source code</button><button onClick={link("issues")}>Report a problem</button></div>
    </div>
  );
}
