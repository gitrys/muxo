import { describe, expect, it } from "vitest";
import { blockedProps } from "./blocked";

describe("blockedProps", () => {
  it("keeps a blocked button reachable and says why (a disabled one never showed its tooltip)", () => {
    const props = blockedProps("No sync engine is available.", "Process 3", "Process the rows", "default");
    expect(props["aria-disabled"]).toBe(true);
    expect(props).not.toHaveProperty("disabled");
    expect(props.title).toBe("No sync engine is available.");
    expect(props["aria-label"]).toBe("Process 3: not possible. No sync engine is available.");
    expect(props.className).toContain("opacity-50");
    expect(props.className).toContain("hover:bg-primary");
  });

  it("keeps an outline button's background when hovered while blocked", () => {
    expect(blockedProps("Busy", "Restore original", undefined, "outline").className).toContain("hover:bg-background");
  });

  it("keeps a ghost button plain when hovered while blocked (G5)", () => {
    expect(blockedProps("mpv was not found", "Play", undefined, "ghost").className).toContain("hover:bg-transparent");
  });

  it("is an ordinary button with its usual tooltip when nothing blocks it", () => {
    expect(blockedProps(null, "Search", "Search SubDL", "default")).toEqual({
      "aria-disabled": undefined,
      title: "Search SubDL",
      "aria-label": undefined,
      className: undefined,
    });
  });
});
