import { useEffect } from "react";
import { call } from "../lib/bridge";
import { listenForDrops } from "../lib/drag";
import { installKeyboard } from "../lib/keyboard";
import { Dialogs } from "../components/Dialogs";
import { Icon } from "../components/icons";
import { Inspector } from "../components/Inspector";
import { Library } from "../components/Library";
import { Logo, Loop } from "../components/Mark";
import { Sidebar } from "../components/Sidebar";
import { StackBar } from "../components/StackBar";
import { Sweep } from "../components/Sweep";
import { Toolbar } from "../components/Toolbar";
import { Viewer } from "../components/Viewer";
import { keys } from "../lib/format";
import * as act from "../state/actions";
import { fail, refresh, set, start, useStore } from "../state/store";
import { Welcome } from "./Welcome";

export function Main() {
  const fatal = useStore((s) => s.fatal);
  const boot = useStore((s) => s.boot);
  const sidebar = useStore((s) => s.sidebar);
  const inspector = useStore((s) => s.inspector);
  const viewer = useStore((s) => s.viewer);
  const sweeping = useStore((s) => s.sweeping);
  useEffect(() => {
    const stops = [start(), installKeyboard(), listenForDrops()];
    return () => stops.forEach((f) => f());
  }, []);
  if (fatal)
    return (
      <div className="fatal" data-tauri-drag-region>
        <Logo size={44} />
        <h1>Selects couldn’t open its library</h1>
        <p>{fatal} Your screenshots are not affected.</p>
        <button className="primary" onClick={() => { set({ fatal: null }); void refresh(); }}>Try again</button>
      </div>
    );
  if (!boot) return <div className="app"><div className="content" /></div>;
  if (!boot.settings.onboarded) return <Welcome boot={boot} />;
  // Overlays cover the whole window, so what's underneath must not be reachable by keyboard.
  const covered = viewer !== null || sweeping;
  return (
    <div className={"app" + (sidebar ? "" : " no-sidebar")}>
      {sidebar && <div className="side" inert={covered}><Sidebar /></div>}
      <main className="content" inert={covered}>
        <Toolbar />
        {boot.recovery && (
          <div className="banner" role="alert">
            <Icon name="alert" /><p>{boot.recovery}</p>
            <button onClick={() => void call("dismiss_recovery").then(refresh, fail)}>OK</button>
          </div>
        )}
        <div className="columns"><Body />{inspector && <Inspector />}</div>
        <StackBar />
      </main>
      {viewer !== null && <Viewer id={viewer} />}
      {sweeping && <Sweep />}
      <Dialogs />
      <Toaster />
      <div className="dropzone"><p>Drop to add to your library</p></div>
    </div>
  );
}

function Body() {
  const empty = useStore((s) => s.ready && s.ids.length === 0);
  return empty ? <Empty /> : <Library />;
}

function Empty() {
  const view = useStore((s) => s.view.kind);
  const q = useStore((s) => s.q.trim());
  const boot = useStore((s) => s.boot)!;
  const area = boot.settings.shortcuts.captureArea;
  if (q)
    return (
      <div className="empty">
        <h2>Nothing matches “{q}”</h2>
        <p>{boot.settings.readText && !boot.ocr ? "Selects searched names, tags and apps." : "Selects searched names, tags, apps and the text inside your screenshots."}</p>
        <button onClick={() => act.search("")}>Clear search</button>
      </div>
    );
  const text: Record<string, [string, string]> = {
    inbox: ["Your Inbox is clear", "New screenshots wait here until you keep them or let them go."],
    favorites: ["No favorites yet", "Select a screenshot and press F."],
    expiring: ["Nothing is about to expire", "Right-click a screenshot and choose Keep for."],
    recent: ["Nothing new this week", "Screenshots added in the last seven days show up here."],
    collection: ["This collection is empty", "Drag screenshots onto its name in the sidebar."],
    tag: ["No screenshots with this tag", "Select a screenshot and press T to add one."],
    all: ["No screenshots yet", area ? `Take one with ${keys(area)}, or add a folder that has some.` : "Take one, or add a folder that has some."],
  };
  const [title, body] = text[view]!;
  return (
    <div className="empty">
      {view === "inbox" && <div className="clear"><i /><Loop /></div>}
      <h2>{title}</h2>
      <p>{body}</p>
      {view === "all" && <button onClick={() => void act.addFolder()}>Add a folder</button>}
    </div>
  );
}

function Toaster() {
  const t = useStore((s) => s.toast);
  return (
    <div className="toaster" role="status" aria-live="polite">
      {t && (
        <div className={"toast" + (t.error ? " error" : "")} key={t.key}>
          {t.error && <Icon name="alert" />}
          <p>{t.message}</p>
          {t.undo && <button onClick={() => { set({ toast: null }); void act.undo(); }}>Undo</button>}
        </div>
      )}
    </div>
  );
}
