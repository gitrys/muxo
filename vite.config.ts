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
    // Vitest replaces CSS with an empty string, `?raw` too. The colour scheme tests (src/themes/*.test.ts, D76)
    // read the scheme files and src/index.css as text, so these pass through.
    css: { include: [/src[\\/]themes[\\/][\w-]+\.css/, /src[\\/]index\.css/] },
    // Logic tests run without a DOM; component tests (*.test.tsx) render into jsdom (D171).
    projects: [
      { extends: true, test: { name: "logic", include: ["src/**/*.test.ts"] } },
      {
        extends: true,
        test: {
          name: "dom",
          include: ["src/**/*.test.tsx"],
          environment: "jsdom",
          setupFiles: ["src/test/setup-dom.ts"],
        },
      },
    ],
  },
});
