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
    watch: { ignored: ["**/src-tauri/**", "**/core/**", "**/target*/**"] },
  },

  build: {
    // One bundle on purpose (audit ta07 P3-b, D212): it loads from disk through Tauri's protocol,
    // compiles in ~17 ms, and the tabs are mounted at start (D71, D108, D142), so splitting gains
    // nothing. The limit sits above today's ~1.2 MB, so a jump well past it still warns.
    chunkSizeWarningLimit: 1600,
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
