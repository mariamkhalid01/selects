import { memo, useState } from "react";
import { thumbUrl } from "../lib/bridge";
import type { Shot } from "../lib/types";
import { Icon } from "./icons";

export const Thumb = memo(function Thumb({ shot }: { shot: Shot | undefined }) {
  const [bad, setBad] = useState<string | null>(null);
  if (!shot || shot.thumb === "pending") return <span className="thumb waiting" />;
  const src = thumbUrl(shot);
  if (shot.thumb === "failed" || bad === src)
    return (
      <span className="thumb broken" title="Selects couldn’t read this image">
        <Icon name="alert" size={20} />
        <em>Can’t preview</em>
      </span>
    );
  return <img className="thumb" src={src} alt="" draggable={false} decoding="async" onError={() => setBad(src)} />;
});
