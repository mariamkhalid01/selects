import { useCallback, useEffect, useRef, useState } from "react";
import { call, fullUrl, thumbUrl } from "../lib/bridge";
import { bytes, count, dimensions, shortDate } from "../lib/format";
import type { Shot } from "../lib/types";
import * as act from "../state/actions";
import { fail, get, load, set, useShot } from "../state/store";
import { Icon } from "./icons";
import { Cross, Loop } from "./Mark";

type Verdict = "keep" | "trash" | "day" | "week";
interface Done { at: number; kept: number; trashed: number; freed: number; steps: number }

/**
 * Going through the Inbox one screenshot at a time. Shots that look nearly the same are shown side
 * by side; picking one keeps it and discards its twins.
 */
export function Sweep() {
  const [groups, setGroups] = useState<number[][] | null>(null);
  const [at, setAt] = useState(0);
  const [pick, setPick] = useState(0);
  const [verdict, setVerdict] = useState<{ kind: Verdict; keep: number | null } | null>(null);
  const [tally, setTally] = useState({ kept: 0, trashed: 0, freed: 0 });
  const past = useRef<Done[]>([]);
  const busy = useRef(false);
  const group = groups?.[at];

  useEffect(() => {
    void call<number[][]>("sweep").then(setGroups, (e) => {
      fail(e);
      set({ sweeping: false });
    });
  }, []);
  useEffect(() => {
    setPick(0);
    // Load what's next ahead of time so there's never a wait between shots.
    const next = groups?.slice(at + 1, at + 4).flat() ?? [];
    void load(next).then((s) => s.forEach((s) => (new Image().src = fullUrl(s))), () => {});
  }, [at, groups]);

  const decide = useCallback(async (kind: Verdict) => {
    if (!group || busy.current) return;
    busy.current = true;
    const chosen = group[pick] ?? group[0]!;
    const twins = group.filter((i) => i !== chosen);
    // With several versions on screen, X discards all of them and the others keep the marked one.
    const out = kind === "trash" ? group : twins;
    setVerdict({ kind, keep: kind === "trash" ? null : chosen });
    const calm = matchMedia("(prefers-reduced-motion: reduce)").matches;
    const drawn = new Promise((r) => setTimeout(r, calm ? 60 : 340));
    try {
      const sizes = (await load(out)).reduce((n, s) => n + s.size, 0);
      let steps = 0;
      if (kind !== "trash") {
        await call("set_flags", { ids: [chosen], state: "kept", ...(kind === "day" ? { expireDays: 1 } : kind === "week" ? { expireDays: 7 } : {}) });
        steps++;
      }
      if (out.length) {
        await call("trash", { ids: out });
        steps++;
      }
      await drawn;
      past.current.push({ at, ...tally, steps });
      setTally({ kept: tally.kept + (kind === "trash" ? 0 : 1), trashed: tally.trashed + out.length, freed: tally.freed + sizes });
      setAt(at + 1);
    } catch (e) {
      fail(e);
    } finally {
      setVerdict(null);
      busy.current = false;
    }
  }, [group, pick, at, tally]);

  const back = useCallback(async () => {
    const last = past.current.pop();
    if (!last || busy.current) return;
    busy.current = true;
    try {
      for (let i = 0; i < last.steps; i++) await call("undo");
      setAt(last.at);
      setTally({ kept: last.kept, trashed: last.trashed, freed: last.freed });
    } catch (e) {
      fail(e);
    } finally {
      busy.current = false;
    }
  }, []);
  const skip = useCallback(() => {
    if (busy.current || !group) return;
    past.current.push({ at, ...tally, steps: 0 });
    setAt(at + 1);
  }, [at, group, tally]);
  const close = () => set({ sweeping: false });

  useEffect(() => {
    const key = (e: KeyboardEvent) => {
      if (get().dialog || (e.target as HTMLElement).tagName === "INPUT") return;
      const k = e.key.toLowerCase();
      const cmd = e.metaKey || e.ctrlKey;
      if (k === "escape") close();
      else if (cmd && k === "z") void back();
      else if (cmd) return;
      else if (!group) {
        if (k === "enter") close();
        else return;
      } else if (k === "k" || k === "enter") void decide("keep");
      else if (k === "x" || k === "backspace" || k === "delete") void decide("trash");
      else if (k === "d") void decide("day");
      else if (k === "w") void decide("week");
      else if (k === " ") skip();
      else if (k === "f") act.favorite([group[pick] ?? group[0]!]);
      else if (k === "t") set({ dialog: { kind: "tag", ids: [group[pick] ?? group[0]!] } });
      else if (k === "arrowright" && group.length > 1) setPick((pick + 1) % group.length);
      else if (k === "arrowleft" && group.length > 1) setPick((pick + group.length - 1) % group.length);
      else if (/^[1-9]$/.test(k) && Number(k) <= group.length) setPick(Number(k) - 1);
      else return;
      e.preventDefault();
      e.stopImmediatePropagation();
    };
    addEventListener("keydown", key, true);
    return () => removeEventListener("keydown", key, true);
  });

  const total = groups?.length ?? 0;
  const key = (label: string, k: string, run: () => void, cls = "") => (
    <button className={cls} onClick={run}><kbd>{k}</kbd>{label}</button>
  );
  return (
    <div className="sweep" role="dialog" aria-label="Sweep Inbox">
      <header data-tauri-drag-region>
        <button className="tool" onClick={close} aria-label="Close" title="Close  Esc"><Icon name="close" /></button>
        <h1 data-tauri-drag-region>Sweep{group && <span>{at + 1} of {total}</span>}</h1>
        <div className="grow" data-tauri-drag-region />
        {past.current.length > 0 && <button className="quiet" onClick={() => void back()}><Icon name="undo" />Go back</button>}
      </header>
      {total > 0 && <div className="progress" style={{ transform: `scaleX(${at / total})` }} />}
      {!groups ? <div className="body" /> : group ? (
        <>
          <div className={"body" + (group.length > 1 ? " many" : "") + (group.length > 4 ? " rows" : "")} key={at}
            style={group.length > 4 ? { gridTemplateColumns: `repeat(${Math.ceil(group.length / 2)}, minmax(0, 1fr))` } : undefined}>
            {/* Every shot in the group is drawn: whatever isn't picked goes to the Trash. */}
            {group.map((id, i) => <Frame key={id} id={id} n={group.length > 1 ? i + 1 : 0} picked={i === pick} verdict={verdict} choose={() => setPick(i)} />)}
          </div>
          <footer>
            {group.length > 1 && <p>These {group.length} look nearly the same. Pick the best with the arrow keys; the rest go to the Trash.</p>}
            <div className="keys">
              {key(group.length > 1 ? "Trash all" : "Trash", "X", () => void decide("trash"))}
              {key("Skip", "Space", skip)}
              {key("Keep a day", "D", () => void decide("day"))}
              {key("Keep a week", "W", () => void decide("week"))}
              {key(group.length > 1 ? "Keep this one" : "Keep", "K", () => void decide("keep"), "yes")}
            </div>
          </footer>
        </>
      ) : (
        <div className="body finished">
          <div className="clear"><i /><Loop draw /></div>
          <h2>{tally.kept + tally.trashed ? "Inbox swept" : "Nothing to sweep"}</h2>
          <p>{tally.kept + tally.trashed
            ? `You kept ${count(tally.kept, "screenshot")} and let go of ${number(tally.trashed)}${tally.freed ? `, freeing ${bytes(tally.freed)} once you empty the Trash` : ""}.`
            : "New screenshots land in the Inbox. Come back when a few have piled up."}</p>
          <button className="primary" onClick={close}>Done</button>
        </div>
      )}
    </div>
  );
}

const number = (n: number) => n.toLocaleString("en");

function Frame({ id, n, picked, verdict, choose }: { id: number; n: number; picked: boolean; verdict: { kind: Verdict; keep: number | null } | null; choose: () => void }) {
  const shot = useShot(id);
  const kept = verdict?.keep === id;
  return (
    <figure className={(n && picked ? "picked " : "") + (verdict ? (kept ? "kept" : "gone") : "")} onClick={n ? choose : undefined}>
      <div className="paper">
        {shot && <Picture shot={shot} />}
        {verdict && (kept ? <Loop draw /> : <Cross />)}
      </div>
      {shot && (
        <figcaption>
          {n > 0 && <b>{n}</b>}
          <strong>{shot.name}</strong>
          <span>{shortDate(shot.created)}{shot.app ? `, ${shot.app}` : ""}{n ? "" : `, ${dimensions(shot.width, shot.height)}`}</span>
          {shot.favorite && <Icon name="star" size={12} fill />}
        </figcaption>
      )}
    </figure>
  );
}

function Picture({ shot }: { shot: Shot }) {
  const [src, setSrc] = useState(shot.thumb === "ready" ? thumbUrl(shot) : fullUrl(shot));
  useEffect(() => {
    const img = new Image();
    img.onload = () => setSrc(img.src);
    img.src = fullUrl(shot);
    return () => void (img.onload = null);
  }, [shot.id, shot.mtime]);
  return <img src={src} alt={shot.name} width={shot.width || undefined} height={shot.height || undefined} draggable={false} />;
}
