import { useEffect, useState } from "react";
import { call } from "../lib/bridge";
import { bytes, count, dimensions, folderName, fullDate, until } from "../lib/format";
import type { Shot } from "../lib/types";
import * as act from "../state/actions";
import { get, row, set, useShot, useStore } from "../state/store";
import { Icon, type IconName } from "./icons";
import { Rename } from "./Library";
import { Thumb } from "./Thumb";

function Action({ icon, label, run, on }: { icon: IconName; label: string; run: () => void; on?: boolean }) {
  return <button className={"tool" + (on ? " lit" : "")} onClick={run} aria-label={label} title={label} aria-pressed={on}><Icon name={icon} fill={on} /></button>;
}

export function Inspector() {
  const selected = useStore((s) => s.selected);
  const one = selected.size === 1 ? [...selected][0]! : null;
  const shot = useShot(one);
  return (
    <aside className="inspector" aria-label="Details">
      {shot ? <Details key={shot.id} shot={shot} /> : selected.size > 1 ? <Several ids={[...selected]} /> : (
        <p className="nothing">Select a screenshot to see its details.</p>
      )}
    </aside>
  );
}

function Details({ shot }: { shot: Shot }) {
  const [text, setText] = useState("");
  const [naming, setNaming] = useState(false);
  useEffect(() => {
    if (shot.hasText) void call<string>("text", { id: shot.id }).then(setText, () => {});
    else setText("");
  }, [shot.id, shot.hasText, shot.mtime]);
  const ids = [shot.id];
  return (
    <>
      <button className="preview" onClick={() => set({ viewer: shot.id })} aria-label="Quick Look" title="Quick Look  Space"><Thumb shot={shot} /></button>
      <div className="actions">
        <Action icon="copy" label="Copy" run={() => void act.copy(ids)} />
        <Action icon="star" label={shot.favorite ? "Remove from Favorites" : "Favorite"} on={shot.favorite} run={() => act.favorite(ids)} />
        <Action icon="pin" label="Pin to Screen" run={() => act.pin(ids)} />
        <Action icon="open" label="Open in Default App" run={() => act.openFiles(ids)} />
        <Action icon="finder" label="Show in Finder" run={() => act.reveal(ids)} />
        <Action icon="trash" label="Move to Trash" run={() => act.trash(ids)} />
      </div>
      {naming ? <Rename shot={shot} onDone={() => setNaming(false)} /> : <h2 onClick={() => setNaming(true)} title="Click to rename">{shot.name}</h2>}
      <dl>
        <dt>Taken</dt><dd>{fullDate(shot.created)}</dd>
        {shot.app && <><dt>App</dt><dd>{shot.app}</dd></>}
        <dt>Size</dt><dd>{dimensions(shot.width, shot.height)}</dd>
        <dt>File</dt><dd>{shot.ext.toUpperCase()}, {bytes(shot.size)}</dd>
        <dt>Folder</dt><dd title={shot.path}>{folderName(shot.path.slice(0, shot.path.lastIndexOf("/")))}</dd>
        {shot.expires && <><dt>Expires</dt><dd>{until(shot.expires)} <button className="link" onClick={() => void act.expire(ids, 0)}>Keep</button></dd></>}
      </dl>
      <h3>Tags</h3>
      <TagEditor ids={ids} tags={shot.tags} />
      {text && (
        <>
          <h3>Text <button className="link" onClick={() => void act.copyText(shot.id)}>Copy</button></h3>
          <p className="found">{text}</p>
        </>
      )}
    </>
  );
}

function Several({ ids }: { ids: number[] }) {
  // Tags every selected shot has. Rows that aren't loaded yet simply don't count.
  const loaded = ids.map(row).filter((s): s is Shot => !!s);
  const shared = loaded.length ? loaded[0]!.tags.filter((t) => loaded.every((s) => s.tags.includes(t))) : [];
  const size = loaded.reduce((n, s) => n + s.size, 0);
  return (
    <>
      <div className="fan">{ids.slice(0, 3).map((id) => <span key={id}><Thumb shot={row(id)} /></span>)}</div>
      <h2>{count(ids.length, "screenshot")}</h2>
      {loaded.length === ids.length && <p className="sub">{bytes(size)} in total</p>}
      <div className="stacked">
        <button onClick={() => void act.copy(ids)}><Icon name="copy" />Copy files</button>
        <button onClick={() => act.stackAdd(ids)}><Icon name="stack" />Add to Paste Stack</button>
        <button onClick={() => act.favorite(ids)}><Icon name="star" />Favorite</button>
        <button onClick={() => set({ dialog: { kind: "collection", ids } })}><Icon name="collection" />New collection</button>
        <button onClick={() => void act.moveTo(ids)}><Icon name="finder" />Move to folder</button>
        <button onClick={() => act.trash(ids)}><Icon name="trash" />Move to Trash</button>
      </div>
      <h3>Tags on all of them</h3>
      <TagEditor ids={ids} tags={shared} />
    </>
  );
}

export function TagEditor({ ids, tags, autoFocus, onDone }: { ids: number[]; tags: string[]; autoFocus?: boolean; onDone?: () => void }) {
  const [text, setText] = useState("");
  const known = useStore((s) => s.boot?.tags);
  const w = text.trim().toLowerCase();
  const match = w ? known?.find((t) => t.name.toLowerCase().startsWith(w) && !tags.includes(t.name))?.name : undefined;
  const add = async (name: string) => {
    if (name.trim() && (await act.tag(ids, name))) setText("");
  };
  return (
    <div className="tags">
      {tags.map((t) => (
        <span className="chip" key={t}>{t}<button onClick={() => act.untag(ids, t)} aria-label={`Remove tag ${t}`}><Icon name="close" size={9} /></button></span>
      ))}
      <span className="chip-input">
        {match && <i aria-hidden="true">{text}{match.slice(text.length)}</i>}
        <input value={text} placeholder="Add tag" aria-label="Add tag" autoFocus={autoFocus} onChange={(e) => setText(e.target.value)} spellCheck={false}
          onKeyDown={(e) => {
            e.stopPropagation();
            if (e.key === "Enter") {
              if (!text.trim()) onDone?.();
              else void add(match && get().boot ? match : text);
            } else if (e.key === "Tab" && match) {
              e.preventDefault();
              void add(match);
            } else if (e.key === "Escape") {
              e.currentTarget.blur();
              onDone?.();
            } else if (e.key === "Backspace" && !text && tags.length) act.untag(ids, tags[tags.length - 1]!);
          }} />
      </span>
    </div>
  );
}
