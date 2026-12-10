import { useState } from "react";
import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { CenterAction, CenterEntry, StripItem } from "@/lib/activity-center";
import { ActivityCenter } from "./activity-center";

function entry(key: string, extra: Partial<CenterEntry> = {}): CenterEntry {
  return { key, tag: null, tone: "done", title: key, detail: null, atMs: null, progress: null, actions: [], ...extra };
}

const RUNNING = [entry("Remux b.mkv", { tone: "running", progress: 0.5, actions: [{ kind: "cancel", job: 7 }] })];
const NEEDS = [
  entry("Remux a.mkv", {
    tag: "Job failed",
    tone: "failed",
    detail: "not enough free space",
    actions: [
      { kind: "retry", job: 3 },
      { kind: "copy", text: "not enough free space" },
    ],
  }),
  entry("TMDB match uncertain: Dark (2017)", { tag: "Check match", tone: "warning", actions: [{ kind: "confirmMatch", paths: ["/s/a.mkv"] }] }),
];
const FINISHED = [entry("Remuxed c.mkv", { actions: [{ kind: "openOutput" }] })];
const STRIP: StripItem[] = [{ key: "tmdb", label: "TMDB", value: "ready", tone: "ok" }];

/** The center as the bar holds it, with its open state kept like App does. */
function Harness({
  onAction,
  onDismiss,
  needs = NEEDS,
}: {
  onAction: (entry: CenterEntry, action: CenterAction) => void;
  onDismiss: (key: string) => void;
  needs?: CenterEntry[];
}) {
  const [open, setOpen] = useState(false);
  return (
    <>
      <button type="button">before</button>
      <ActivityCenter
        counts={{ active: 1, needsYou: needs.length, failed: needs.filter((e) => e.tone === "failed").length, doneToday: 1 }}
        running={RUNNING}
        needs={needs}
        finished={FINISHED}
        strip={STRIP}
        open={open}
        onOpenChange={setOpen}
        onAction={onAction}
        onDismiss={onDismiss}
      />
    </>
  );
}

function setup(needs?: CenterEntry[]) {
  const onAction = vi.fn();
  const onDismiss = vi.fn();
  render(<Harness onAction={onAction} onDismiss={onDismiss} needs={needs} />);
  return { onAction, onDismiss, user: userEvent.setup() };
}

const toggle = () => screen.getByRole("button", { name: /^Activity:/ });

describe("ActivityCenter (D193)", () => {
  it("is closed at first and names the counters on its button", () => {
    setup();
    expect(toggle().getAttribute("aria-expanded")).toBe("false");
    expect(toggle().getAttribute("aria-label")).toBe(
      "Activity: 1 running or waiting, 2 need you, 1 failed, 1 done today",
    );
    expect(screen.queryByRole("region", { name: "Activity" })).toBeNull();
  });

  it("marks the button while something needs the user, and not otherwise", () => {
    setup();
    expect(toggle().className).toContain("border-warning");
  });

  it("stays unmarked with nothing that needs the user", () => {
    setup([]);
    expect(toggle().className).not.toContain("border-warning");
  });

  it("opens with the system strip and the three columns, and closes with its button", async () => {
    const { user } = setup();
    await user.click(toggle());
    const panel = screen.getByRole("region", { name: "Activity" });
    expect(toggle().getAttribute("aria-expanded")).toBe("true");
    expect(within(panel).getByRole("list", { name: "System" }).textContent).toContain("TMDB");
    for (const name of [/^Running/, /^Needs you/, /^Finished today/]) {
      expect(within(panel).getByRole("region", { name })).toBeTruthy();
    }
    expect(within(panel).getByRole("progressbar", { name: "Remux b.mkv progress" }).getAttribute("aria-valuenow")).toBe("50");
    await user.click(toggle());
    expect(screen.queryByRole("region", { name: "Activity" })).toBeNull();
  });

  it("closes on Esc and gives the focus back to its button", async () => {
    const { user } = setup();
    await user.click(toggle());
    await user.click(screen.getByRole("button", { name: "Retry: Remux a.mkv" }));
    await user.keyboard("{Escape}");
    expect(screen.queryByRole("region", { name: "Activity" })).toBeNull();
    expect(document.activeElement).toBe(toggle());
  });

  it("leaves Esc to a dialog above it", async () => {
    const { user } = setup();
    await user.click(toggle());
    const dialog = document.createElement("div");
    dialog.setAttribute("role", "dialog");
    document.body.appendChild(dialog);
    await user.keyboard("{Escape}");
    expect(screen.getByRole("region", { name: "Activity" })).toBeTruthy();
    dialog.remove();
  });

  it("closes with its × button", async () => {
    const { user } = setup();
    await user.click(toggle());
    await user.click(screen.getByRole("button", { name: "Close the activity" }));
    expect(screen.queryByRole("region", { name: "Activity" })).toBeNull();
  });

  it("goes by Tab from its button into the panel, column by column", async () => {
    const { user } = setup();
    await user.click(toggle());
    const order: (string | null)[] = [];
    for (let i = 0; i < 6; i++) {
      await user.tab();
      order.push(document.activeElement?.getAttribute("aria-label") ?? document.activeElement?.textContent ?? null);
    }
    expect(order).toEqual([
      "Close the activity",
      "Cancel: Remux b.mkv",
      "Retry: Remux a.mkv",
      "Copy the error of Remux a.mkv",
      "Dismiss: Remux a.mkv",
      "Match is right: TMDB match uncertain: Dark (2017)",
    ]);
  });

  it("hands the card's actions and Dismiss to the window", async () => {
    const { user, onAction, onDismiss } = setup();
    await user.click(toggle());
    await user.click(screen.getByRole("button", { name: "Retry: Remux a.mkv" }));
    expect(onAction).toHaveBeenLastCalledWith(NEEDS[0], { kind: "retry", job: 3 });
    await user.click(screen.getByRole("button", { name: "Match is right: TMDB match uncertain: Dark (2017)" }));
    expect(onAction).toHaveBeenLastCalledWith(NEEDS[1], { kind: "confirmMatch", paths: ["/s/a.mkv"] });
    await user.click(screen.getByRole("button", { name: "Open folder: Remuxed c.mkv" }));
    expect(onAction).toHaveBeenLastCalledWith(FINISHED[0], { kind: "openOutput" });
    await user.click(screen.getByRole("button", { name: "Dismiss: Remux a.mkv" }));
    expect(onDismiss).toHaveBeenCalledWith("Remux a.mkv");
  });

  it("says when a column is empty", async () => {
    const { user } = setup([]);
    await user.click(toggle());
    expect(screen.getByText("Nothing needs you.")).toBeTruthy();
  });
});
