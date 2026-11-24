import { describe, expect, it } from "vitest";
import type { PackageStatus_Serialize, ToolUpdate_Serialize } from "@/bindings";
import { describeUpdateCheck, pendingUpdate } from "./tool-updates";

function pkg(name: "alass" | "mkvtoolnix", version: string | null, installable = true): PackageStatus_Serialize {
  return {
    package: name,
    displayName: name === "alass" ? "alass" : "MKVToolNix",
    ready: version !== null,
    programs: [
      {
        name: "x",
        state: version === null ? { kind: "missing" } : { kind: "found", path: "x", source: "toolsFolder", version },
      },
    ],
    hint: null,
    warning: null,
    installable,
    optional: name === "alass",
    folder: null,
  };
}

const update = (name: "alass" | "mkvtoolnix", latest: string | null, newer: boolean, error: string | null = null) =>
  ({ package: name, latest, installed: null, newer, error }) satisfies ToolUpdate_Serialize;

describe("tool updates", () => {
  it("offers a newer release until the package has it", () => {
    const updates = [update("alass", "2.0.0", true)];
    expect(pendingUpdate(pkg("alass", "1.0.2"), updates)).toBe("2.0.0");
    // After the update the check is stale, the status is not.
    expect(pendingUpdate(pkg("alass", "2.0.0"), updates)).toBeNull();
    expect(pendingUpdate(pkg("alass", "1.0.2"), null)).toBeNull();
    // Not Muxo's to update (a folder is chosen).
    expect(pendingUpdate(pkg("alass", "1.0.2", false), updates)).toBeNull();
  });

  it("sums up a check", () => {
    const packages = [pkg("alass", "1.0.2"), pkg("mkvtoolnix", "103.0")];
    expect(describeUpdateCheck([update("alass", "2.0.0", true), update("mkvtoolnix", "103.0", false)], packages)).toBe(
      "Updates available: alass.",
    );
    expect(
      describeUpdateCheck([update("alass", "1.0.2", false), update("mkvtoolnix", null, false, "HTTP 404")], packages),
    ).toBe("Everything is up to date. Could not check: MKVToolNix.");
  });
});
