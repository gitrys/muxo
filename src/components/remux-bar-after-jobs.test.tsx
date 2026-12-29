import { useState } from "react";
import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { AfterJobs, PowerOffers } from "@/bindings";
import type { FooterRow } from "@/lib/activity";
import type { RemuxChoice } from "@/lib/remux-jobs";
import { RemuxBar } from "./remux-status";

const IDLE: FooterRow = { value: 0, tone: "idle", text: "", actions: [] };
const ALL_OFFERED: PowerOffers = {
  shutDown: { state: "available" },
  hibernate: { state: "available" },
  sleep: { state: "available" },
};
const NO_HIBERNATION = "Hibernation is turned off on this PC (powercfg /h on turns it on).";

const spies = { onRemux: vi.fn(), onAfterJobs: vi.fn(), onPowerMenu: vi.fn(), onPowerSettings: vi.fn() };

/**
 * The bottom bar of Main with the menu "Then: …" (D134 addendum), keeping the choice like the
 * backend does; the spies see what the menu sends.
 */
function Bar({
  start = "nothing",
  offers = ALL_OFFERED,
  onMenu,
  remuxOf = { paths: ["/a.mkv"], review: 0, left: { done: 0, busy: 0, notAnalysed: 0 } },
}: {
  start?: AfterJobs;
  offers?: PowerOffers | null;
  /** The menu opens; the system is asked again. */
  onMenu?: () => void;
  /** What the remux button takes (D221). */
  remuxOf?: RemuxChoice;
}) {
  const [afterJobs, setAfterJobs] = useState<AfterJobs>(start);
  return (
    <RemuxBar
      remux={{
        outputDir: "D:\\Out",
        choice: remuxOf,
        scope: "ready",
        onChooseOutputDir: vi.fn(),
        onOpenOutputDir: vi.fn(),
        onRemux: spies.onRemux,
      }}
      footer={{ job: IDLE, batch: IDLE, more: [] }}
      afterJobs={afterJobs}
      powerOffers={offers}
      onAfterJobs={(action) => {
        spies.onAfterJobs(action);
        setAfterJobs(action);
      }}
      afterJobsServer={null}
      servers={[]}
      onAfterJobsServer={vi.fn()}
      onPowerMenu={() => {
        spies.onPowerMenu();
        onMenu?.();
      }}
      onPowerSettings={spies.onPowerSettings}
      onCancel={vi.fn()}
      onRetry={vi.fn()}
      onReveal={vi.fn()}
    />
  );
}

function renderBar(props: Parameters<typeof Bar>[0] = {}) {
  for (const spy of Object.values(spies)) spy.mockClear();
  const user = userEvent.setup();
  render(<Bar {...props} />);
  return { user };
}

const thenButton = (name: RegExp | string = /^When all jobs are done:/) => screen.getByRole("button", { name });
const menu = () => screen.getByRole("menu");
const choice = (name: string) => within(menu()).getByRole("menuitemradio", { name: new RegExp(`^${name}`) });

describe("the menu “Then: …” in the bottom bar (D134 addendum)", () => {
  it("says “Then: nothing” and opens with Nothing checked", async () => {
    const { user } = renderBar();
    expect(thenButton("When all jobs are done: nothing").textContent).toBe("Then: nothing");

    await user.click(thenButton());
    expect(within(menu()).getByText("When all jobs are done")).toBeTruthy();
    expect(choice("Nothing").getAttribute("aria-checked")).toBe("true");
    expect(choice("Shut down").getAttribute("aria-checked")).toBe("false");
    // Each opening asks the system again (D134 addendum 2).
    expect(spies.onPowerMenu).toHaveBeenCalledTimes(1);
  });

  it("switches the action and shows it on the button", async () => {
    const { user } = renderBar();
    await user.click(thenButton());
    await user.click(choice("Shut down"));

    expect(spies.onAfterJobs).toHaveBeenCalledWith("shutDown");
    expect(screen.queryByRole("menu")).toBeNull();
    expect(thenButton("When all jobs are done: Shut down").textContent).toBe("Then: Shut down");
    expect(thenButton().getAttribute("title")).toContain("after a 60 s countdown");
  });

  it("works by keyboard: Enter opens, arrows and Enter choose, Esc closes with the focus back", async () => {
    const { user } = renderBar();
    thenButton().focus();
    await user.keyboard("{Enter}");
    expect(menu()).toBeTruthy();
    // Down from the first item (Nothing) to Shut down, then Hibernate.
    await user.keyboard("{ArrowDown}{ArrowDown}");
    expect(document.activeElement).toBe(choice("Hibernate"));
    await user.keyboard("{Enter}");
    expect(spies.onAfterJobs).toHaveBeenCalledWith("hibernate");
    expect(screen.queryByRole("menu")).toBeNull();
    expect(document.activeElement).toBe(thenButton("When all jobs are done: Hibernate"));

    await user.keyboard("{Enter}");
    expect(menu()).toBeTruthy();
    await user.keyboard("{Escape}");
    expect(screen.queryByRole("menu")).toBeNull();
    expect(document.activeElement).toBe(thenButton());
    expect(spies.onAfterJobs).toHaveBeenCalledTimes(1);
  });

  it("opens Settings › Power from “Power settings…”", async () => {
    const { user } = renderBar();
    await user.click(thenButton());
    await user.click(within(menu()).getByRole("menuitem", { name: "Power settings…" }));
    expect(spies.onPowerSettings).toHaveBeenCalledTimes(1);
    expect(spies.onAfterJobs).not.toHaveBeenCalled();
  });
});

describe("actions the system does not offer (D134 addendum 2)", () => {
  const noHibernation: PowerOffers = { ...ALL_OFFERED, hibernate: { state: "unavailable", reason: NO_HIBERNATION } };

  it("greys out Hibernate with its reason, and the arrows skip it", async () => {
    const { user } = renderBar({ offers: noHibernation });
    await user.click(thenButton());

    const hibernate = choice("Hibernate");
    expect(hibernate.getAttribute("aria-disabled")).toBe("true");
    expect(within(hibernate).getByText(NO_HIBERNATION)).toBeTruthy();
    await user.click(hibernate);
    expect(spies.onAfterJobs).not.toHaveBeenCalled();

    // From Shut down the next arrow goes past Hibernate to Sleep.
    choice("Shut down").focus();
    await user.keyboard("{ArrowDown}");
    expect(document.activeElement).toBe(choice("Sleep"));
  });

  it("keeps a saved choice that is no longer offered, with a warning on the button", async () => {
    const { user } = renderBar({ start: "hibernate", offers: noHibernation });
    const button = thenButton();
    expect(button.getAttribute("aria-label")).toBe(`When all jobs are done: Hibernate (${NO_HIBERNATION})`);
    expect(button.getAttribute("title")).toContain(NO_HIBERNATION);

    // The saved choice stays checked and is not greyed out.
    await user.click(button);
    expect(choice("Hibernate").getAttribute("aria-checked")).toBe("true");
    expect(choice("Hibernate").getAttribute("aria-disabled")).toBeNull();
  });

  it("warns but lets choose an action that asks for a password first", async () => {
    const { user } = renderBar({ offers: { ...ALL_OFFERED, sleep: { state: "askFirst" } } });
    await user.click(thenButton());
    const sleep = choice("Sleep");
    expect(within(sleep).getByText(/asks for a password first/)).toBeTruthy();
    await user.click(sleep);
    expect(spies.onAfterJobs).toHaveBeenCalledWith("sleep");
  });

  it("shows Hibernate as choosable again once the system offers it", async () => {
    // Hibernation was turned on again while Muxo ran: the next question says so.
    function Changing() {
      const [offers, setOffers] = useState<PowerOffers>(noHibernation);
      return <Bar offers={offers} onMenu={() => setOffers(ALL_OFFERED)} />;
    }
    for (const spy of Object.values(spies)) spy.mockClear();
    const user = userEvent.setup();
    render(<Changing />);

    // The first opening asks, and the answer comes while the menu is open.
    await user.click(thenButton());
    expect(spies.onPowerMenu).toHaveBeenCalledTimes(1);
    expect(choice("Hibernate").getAttribute("aria-disabled")).toBeNull();
    expect(within(choice("Hibernate")).queryByText(NO_HIBERNATION)).toBeNull();
  });
});

describe("the remux button (D221)", () => {
  it("says how many files need review and starts the remux", async () => {
    const { user } = renderBar({
      remuxOf: { paths: ["/a.mkv", "/b.mkv"], review: 1, left: { done: 0, busy: 0, notAnalysed: 0 } },
    });
    await user.click(screen.getByRole("button", { name: "Remux 2 (1 to review)" }));
    expect(spies.onRemux).toHaveBeenCalledTimes(1);
  });

  it("does nothing without a file and says why", async () => {
    const { user } = renderBar({ remuxOf: { paths: [], review: 0, left: { done: 5, busy: 0, notAnalysed: 0 } } });
    const button = screen.getByRole("button", { name: /^Nothing to remux: not possible/ });
    expect(button.getAttribute("title")).toBe(
      "Left out: 5 done. To write a done file again, right-click it and choose Remux.",
    );
    await user.click(button);
    expect(spies.onRemux).not.toHaveBeenCalled();
  });
});
