import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it } from "vitest";
import { emptyUsage, recordFlow, recordUse, USAGE_KEY } from "@/lib/usage";
import { UsageView } from "./usage-view";

const TABS = [
  { id: "main", label: "Main" },
  { id: "online", label: "Online subtitles" },
];

beforeEach(() => {
  let store = emptyUsage(0);
  store = recordUse(store, "main", "Remux", "click", 1);
  store = recordUse(store, "main", "Remux", "click", 2);
  store = recordUse(store, "online", "Search", "key", 3);
  store = recordFlow(store, "main", "online");
  localStorage.setItem(USAGE_KEY, JSON.stringify(store));
});

describe("UsageView (W2, D211)", () => {
  it("lists the uses most used first, filters by tab, and shows the moves between tabs", async () => {
    const user = userEvent.setup();
    render(<UsageView tabs={TABS} />);
    const rows = screen.getAllByRole("row");
    expect(rows[1].textContent).toContain("Remux");
    expect(rows[1].textContent).toContain("2");
    await user.click(screen.getByRole("button", { name: /^Online subtitles/ }));
    expect(screen.queryByText("Remux")).toBeNull();
    expect(screen.getByText("Search")).toBeTruthy();
    const flows = screen.getByRole("table", { name: /Moves between tabs/ });
    expect(within(flows).getByRole("rowheader", { name: "Main" }).parentElement?.textContent).toContain("1");
  });

  it("starts anew", async () => {
    const user = userEvent.setup();
    render(<UsageView tabs={TABS} />);
    await user.click(screen.getByRole("button", { name: "Start anew" }));
    expect(screen.getByText(/Nothing used yet/)).toBeTruthy();
  });
});
