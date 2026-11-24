import { fileURLToPath } from "node:url";
import process from "node:process";
import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

const host = process.env.TAURI_DEV_HOST;

// https://vite.dev/config/
export default defineConfig({
  plugins: [react(), tailwindcss()],

  resolve: {
    alias: { "@": fileURLToPath(new URL("./src", import.meta.url)) },
  },

  // Options for Tauri development, only used by `tauri dev` and `tauri build`:
  // 1. keep Rust errors visible
  clearScreen: false,
  // 2. Tauri expects a fixed port; fail if it is taken
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host ? { protocol: "ws", host, port: 1421 } : undefined,
    // 3. the Rust side is watched by Tauri, not by Vite
    watch: { ignored: ["**/src-tauri/**", "**/core/**", "**/target/**"] },
  },

  test: {
    include: ["src/**/*.test.{ts,tsx}"],
    // Vitest replaces CSS with an empty string, `?raw` too. The colour scheme tests (src/themes/*.test.ts, D70)
    // read the scheme files and src/index.css as text, so these pass through.
    css: { include: [/src[\\/]themes[\\/][\w-]+\.css/, /src[\\/]index\.css/] },
  },
});
