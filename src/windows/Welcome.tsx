import { useState } from "react";
import { call, chooseFolder } from "../lib/bridge";
import { folderName, keys } from "../lib/format";
import type { Bootstrap } from "../lib/types";
import { fail, refresh, useStore } from "../state/store";
import { Logo } from "../components/Mark";

export function Welcome({ boot }: { boot: Bootstrap }) {
  const [dir, setDir] = useState(boot.saveDir);
  const system = useStore((s) => s.system);
  const [instant, setInstant] = useState(true);
  const [busy, setBusy] = useState(false);
  const begin = async () => {
    setBusy(true);
    try {
      if (!boot.folders.some((f) => f.path === dir)) await call("add_folder", { path: dir, recursive: false, onlyShots: true });
      if (system?.macos && system.floatingThumbnail && instant) await call("floating_thumbnail", { on: false });
      const saveDir = dir === boot.saveDir ? null : dir;
      await call("save_settings", { ...boot.settings, saveDir, onboarded: true });
      await refresh();
    } catch (e) {
      fail(e);
      setBusy(false);
    }
  };
  const k = boot.settings.shortcuts.captureArea;
  return (
    <div className="welcome" data-tauri-drag-region>
      <div className="card">
        <Logo size={56} />
        <h1>Welcome to Selects</h1>
        <p>Take a screenshot and it’s on your clipboard, ready to paste. Selects keeps the file, so you can find it later or let it go.</p>
        <div className="choice">
          <div><strong>Your screenshots are in {folderName(dir)}</strong><span title={dir}>{dir}</span></div>
          <button onClick={() => void chooseFolder("Where are your screenshots?").then((p) => p && setDir(p), fail)}>Change</button>
        </div>
        {system?.macos && system.floatingThumbnail && (
          <label className="choice">
            <div><strong>Make Apple’s screenshots instant too</strong><span>Turns off the small preview macOS shows in the corner. While it’s on, screenshots taken with ⇧⌘4 reach Selects a few seconds late.</span></div>
            <input type="checkbox" className="switch" checked={instant} onChange={(e) => setInstant(e.target.checked)} />
          </label>
        )}
        <button className="primary big" disabled={busy} onClick={() => void begin()}>Open my library</button>
        <p className="sub">Nothing leaves this Mac. {k && <>Capture an area any time with {keys(k)}.</>}</p>
      </div>
      <Problem />
    </div>
  );
}

function Problem() {
  const t = useStore((s) => s.toast);
  return <div className="toaster" role="status">{t && <div className="toast error"><p>{t.message}</p></div>}</div>;
}
