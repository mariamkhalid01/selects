import { useCallback, useEffect, useRef, useState } from "react";
import { call, onApp } from "../lib/bridge";
import * as act from "../state/actions";
import { useShot, want } from "../state/store";
import { onLibrary } from "../lib/bridge";
import { Icon } from "../components/icons";
import { Thumb } from "../components/Thumb";

type Message = { id?: number; copied?: boolean; message?: string; at: number } | null;

/** Confirms a capture without taking focus, with the decisions people make right away. */
export function Hud() {
  const [m, setM] = useState<Message>(null);
  const [done, setDone] = useState("");
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
  const shot = useShot(m?.id ?? null);
  const hide = useCallback(() => void call("hide_hud"), []);
  const leave = useCallback((ms: number) => {
    clearTimeout(timer.current);
    timer.current = setTimeout(hide, ms);
  }, [hide]);
  useEffect(() => {
    const show = (p: Message) => {
      if (!p) return;
      setM(p);
      setDone("");
      if (p.id) want([p.id], true);
      leave(p.message ? 3200 : 4500);
    };
    void call<Message>("hud_last").then(show);
    const offs = [onApp<Message>("hud", show), onLibrary((e) => e.type === "thumbs" && want(e.ids, true))];
    return () => offs.forEach((f) => f());
  }, [leave]);
  if (!m) return null;
  const say = (text: string, run: () => void) => () => {
    run();
    setDone(text);
    leave(1100);
  };
  const id = m.id;
  return (
    <div className="hud" onMouseEnter={() => clearTimeout(timer.current)} onMouseLeave={() => leave(1200)}>
      {id === undefined ? <p className="message">{m.message}</p> : (
        <>
          <button className="shot" onClick={() => { void call("show_main"); hide(); }} aria-label="Open Selects"><Thumb shot={shot} /></button>
          <div>
            <strong>{done || (m.copied ? "Copied" : "Saved")}</strong>
            <span>{m.copied ? "Paste it anywhere." : "It’s in your Inbox."}</span>
            <div className="quick">
              <button onClick={say("Keeping for a day", () => void call("set_flags", { ids: [id], state: "kept", expireDays: 1 }))}>For a day</button>
              <button onClick={say("Kept", () => act.keep([id]))}>Keep</button>
              <button onClick={say("Pinned", () => act.pin([id]))} aria-label="Pin to screen"><Icon name="pin" size={13} /></button>
              <button onClick={say("In the Trash", () => void call("trash", { ids: [id] }))} aria-label="Move to Trash"><Icon name="trash" size={13} /></button>
            </div>
          </div>
        </>
      )}
    </div>
  );
}
