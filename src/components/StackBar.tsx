import * as act from "../state/actions";
import { useShot, useStore } from "../state/store";
import { call } from "../lib/bridge";
import { keys } from "../lib/format";
import { Icon } from "./icons";
import { Thumb } from "./Thumb";

function Item({ id, n }: { id: number; n: number }) {
  const shot = useShot(id);
  return (
    <li title={shot?.name}>
      <Thumb shot={shot} /><b>{n}</b>
      <button onClick={() => void call("stack_remove", { ids: [id] })} aria-label={`Remove ${shot?.name ?? ""} from the stack`}><Icon name="close" size={9} /></button>
    </li>
  );
}

export function StackBar() {
  const { active, items } = useStore((s) => s.stack);
  const k = useStore((s) => s.boot?.settings.shortcuts.pasteNext);
  if (!active && !items.length) return null;
  return (
    <div className="stackbar" data-drop="stack" role="region" aria-label="Paste Stack">
      <Icon name="stack" />
      {items.length ? <ol>{items.slice(0, 8).map((id, i) => <Item key={id} id={id} n={i + 1} />)}{items.length > 8 && <li className="more">+{items.length - 8}</li>}</ol>
        : <p>New captures line up here.</p>}
      <p>{items.length > 0 && k ? <>Paste the next one anywhere with <kbd>{keys(k)}</kbd></> : null}</p>
      {items.length > 0 && <button onClick={() => void act.copy(items)}>Copy all</button>}
      <button className="ghost" onClick={act.toggleStack} aria-label="Stop Paste Stack" title="Stop Paste Stack"><Icon name="close" size={12} /></button>
    </div>
  );
}
