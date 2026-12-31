import { StrictMode, useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import { inApp } from "./lib/bridge";
import { useStore } from "./state/store";
import { Hud } from "./windows/Hud";
import { Main } from "./windows/Main";
import { Pin } from "./windows/Pin";
import { Settings } from "./windows/Settings";
import "./styles/tokens.css";
import "./styles/app.css";

document.documentElement.classList.toggle("in-app", inApp);
if (inApp) addEventListener("contextmenu", (e) => !(e.target instanceof HTMLInputElement) && e.preventDefault());

function Root() {
  const [hash, setHash] = useState(location.hash);
  useEffect(() => {
    const f = () => setHash(location.hash);
    addEventListener("hashchange", f);
    return () => removeEventListener("hashchange", f);
  }, []);
  // In the app the native window decides; in a browser the setting is applied here.
  const appearance = useStore((s) => s.boot?.settings.appearance ?? "system");
  useEffect(() => {
    if (!inApp) document.documentElement.style.colorScheme = appearance === "system" ? "light dark" : appearance;
  }, [appearance]);
  const [, route, id] = hash.split("/");
  document.body.dataset.window = route || "main";
  if (route === "settings") return <Settings />;
  if (route === "pin") return <Pin id={Number(id)} />;
  if (route === "hud") return <Hud />;
  return <Main />;
}

createRoot(document.getElementById("root")!).render(<StrictMode><Root /></StrictMode>);
