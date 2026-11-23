import { describe, expect, it } from "vitest";
import { APP_VERSION } from "@/bindings";
import packageJson from "../package.json";
import tauriConfig from "../src-tauri/tauri.conf.json";

describe("APP_VERSION", () => {
  // The header shows it at the first paint, from the bindings (Cargo.toml), not from a command.
  it("is in the bindings and matches package.json and tauri.conf.json", () => {
    expect(APP_VERSION).toBe(packageJson.version);
    expect(APP_VERSION).toBe(tauriConfig.version);
  });
});
