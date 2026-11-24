import js from "@eslint/js";
import { defineConfig, globalIgnores } from "eslint/config";
import reactHooks from "eslint-plugin-react-hooks";
import globals from "globals";
import tseslint from "typescript-eslint";

export default defineConfig([
  // Build output, Rust code, test media, external programs (tools/, e.g. Muxo's Python, D69),
  // Claude's folder (.claude/, also other checkouts in worktrees/), and src/bindings.ts (generated
  // by tauri-specta, not edited by hand).
  globalIgnores(["dist", "target", "src-tauri", "core", "tests/fixtures", "tools", ".claude", "src/bindings.ts"]),
  {
    files: ["**/*.{ts,tsx}"],
    extends: [js.configs.recommended, tseslint.configs.recommended, reactHooks.configs.flat.recommended],
    languageOptions: { globals: globals.browser },
    rules: {
      "@typescript-eslint/no-explicit-any": "error",
    },
  },
  {
    files: ["vite.config.ts", "eslint.config.js"],
    languageOptions: { globals: globals.node },
  },
]);
