import { describe, expect, it } from "vitest";
import type { PackageStatus_Serialize, ToolUpdate_Serialize } from "@/bindings";
import { describeUpdateCheck } from "./tool-updates";

// Which update is pending is the backend's (D84, `tool_install.rs` tests); here only the words.
function pkg(name: "alass" | "mkvtoolnix", pendingUpdate: string | null = null): PackageStatus_Serialize {
  return {
    package: name,
    displayName: name === "alass" ? "alass" : "MKVToolNix",
    ready: true,
    programs: [],
    hint: null,
    warning: null,
    installable: true,
    optional: name === "alass",
    folder: null,
    pendingUpdate,
  };
}

const update = (name: "alass" | "mkvtoolnix", latest: string | null, newer: boolean, error: string | null = null) =>
  ({ package: name, latest, installed: null, newer, error }) satisfies ToolUpdate_Serialize;

describe("tool updates", () => {
  it("sums up a check", () => {
    expect(
      describeUpdateCheck(
        [update("alass", "2.0.0", true), update("mkvtoolnix", "103.0", false)],
        [pkg("alass", "2.0.0"), pkg("mkvtoolnix")],
      ),
    ).toBe("Updates available: alass.");
    expect(
      describeUpdateCheck(
        [update("alass", "1.0.2", false), update("mkvtoolnix", null, false, "HTTP 404")],
        [pkg("alass"), pkg("mkvtoolnix")],
      ),
    ).toBe("Everything is up to date. Could not check: MKVToolNix.");
  });
});
