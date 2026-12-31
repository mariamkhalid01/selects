import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: {
    port: Number(process.env.VITE_PORT ?? 1420),
    strictPort: true,
    // In a browser the interface talks to selects-devserver, which runs the same engine as the app.
    proxy: { "/api": `http://127.0.0.1:${process.env.ENGINE_PORT ?? 1421}` },
    watch: { ignored: ["**/target/**", "**/src-tauri/**", "**/.dev/**"] },
  },
  build: { target: "safari16", sourcemap: false },
});
