import { execSync } from "node:child_process";
export default function setup() {
  execSync("cargo build -q -p selects-devserver", { stdio: "inherit" });
  execSync("npx vite build --outDir .dev/e2e --emptyOutDir --logLevel error", { stdio: "inherit" });
}
