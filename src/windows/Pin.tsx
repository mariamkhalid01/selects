import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect, useState } from "react";
import { fullUrl } from "../lib/bridge";
import { popup } from "../lib/contextMenu";
import * as act from "../state/actions";
import { useShot } from "../state/store";
import { Icon } from "../components/icons";

export function Pin({ id }: { id: number }) {
  const shot = useShot(id);
  const [faded, setFaded] = useState(false);
  const close = () => void getCurrentWindow().close();
  useEffect(() => {
    const key = (e: KeyboardEvent) => {
      if (e.key === "Escape" || (e.metaKey && e.key === "w")) close();
      else if (e.metaKey && e.key === "c") void act.copy([id]);
    };
    addEventListener("keydown", key);
    return () => removeEventListener("keydown", key);
  }, [id]);
  return (
    <div className={"pin" + (faded ? " faded" : "")} data-tauri-drag-region onDoubleClick={close}
      onContextMenu={(e) => {
        e.preventDefault();
        void popup([
          { label: "Copy", run: () => void act.copy([id]) },
          { label: "Show in Finder", run: () => act.reveal([id]) },
          { label: "See Through", checked: faded, run: () => setFaded(!faded) },
          "-",
          { label: "Unpin", run: close },
        ], { x: e.clientX, y: e.clientY });
      }}>
      {shot && <img src={fullUrl(shot)} alt={shot.name} draggable={false} />}
      <button onClick={close} aria-label="Unpin"><Icon name="close" size={11} /></button>
    </div>
  );
}
