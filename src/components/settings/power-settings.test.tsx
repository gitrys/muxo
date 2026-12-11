import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { type AfterJobs, commands, type PowerOffers, type PowerState_Serialize } from "@/bindings";
import { PowerSettings } from "./power-settings";

const NO_HIBERNATION = "Hibernation is turned off on this PC (powercfg /h on turns it on).";

// What the backend keeps and what the system offers; `setAfterJobs` answers with the new state.
const { backend } = vi.hoisted(() => ({
  backend: {
    state: null as PowerState_Serialize | null,
    offers: null as PowerOffers | null,
  },
}));

vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  const ok = <T,>(data: T) => Promise.resolve({ status: "ok" as const, data });
  return {
    ...actual,
    events: {
      ...actual.events,
      powerChanged: { listen: vi.fn(() => Promise.resolve(() => {})) },
    },
    commands: {
      ...actual.commands,
      powerState: vi.fn(() => ok(backend.state)),
      powerOffers: vi.fn(() => ok(backend.offers)),
      servers: vi.fn(() => ok([])),
      finishAttention: vi.fn(() => ok(true)),
      setFinishAttention: vi.fn((on: boolean) => ok(on)),
      setAfterJobs: vi.fn((action: AfterJobs) => {
        backend.state = backend.state && { ...backend.state, afterJobs: action };
        return ok(backend.state);
      }),
    },
  };
});

const offered: PowerOffers = {
  shutDown: { state: "available" },
  hibernate: { state: "available" },
  sleep: { state: "available" },
};

beforeEach(() => {
  backend.state = {
    keepAwake: true,
    held: false,
    error: null,
    afterJobs: "nothing",
    afterJobsServer: null,
    countdown: null,
    afterError: null,
  };
  backend.offers = offered;
  vi.clearAllMocks();
});

const choices = () => screen.findByRole("radiogroup", { name: "When all jobs are done" });

describe("Settings › Power › When all jobs are done (D134)", () => {
  it("saves the chosen action", async () => {
    const user = userEvent.setup();
    render(<PowerSettings />);
    const group = await choices();
    expect(within(group).getByRole("radio", { name: "Nothing" }).getAttribute("aria-checked")).toBe("true");

    await user.click(within(group).getByRole("radio", { name: "Sleep" }));
    expect(commands.setAfterJobs).toHaveBeenCalledWith("sleep");
    expect(within(group).getByRole("radio", { name: "Sleep" }).getAttribute("aria-checked")).toBe("true");
  });

  it("asks the system again each time the page opens (D134 addendum 2)", async () => {
    const { unmount } = render(<PowerSettings />);
    await choices();
    const asked = vi.mocked(commands.powerOffers).mock.calls.length;
    unmount();

    // Hibernation was turned off in the meantime.
    backend.offers = { ...offered, hibernate: { state: "unavailable", reason: NO_HIBERNATION } };
    render(<PowerSettings />);
    const group = await choices();
    expect(vi.mocked(commands.powerOffers).mock.calls.length).toBeGreaterThan(asked);
    expect(within(group).getByRole("radio", { name: "Hibernate" }).hasAttribute("disabled")).toBe(true);
  });

  it("shows the last failure under the setting", async () => {
    backend.state = backend.state && { ...backend.state, afterJobs: "hibernate", afterError: "Hibernation failed." };
    render(<PowerSettings />);
    expect(await screen.findByText("Last time: Hibernation failed.")).toBeTruthy();
  });
});

describe("actions the system does not offer (D134 addendum 2)", () => {
  it("greys out Hibernate with the reason as tooltip and as a line below", async () => {
    backend.offers = { ...offered, hibernate: { state: "unavailable", reason: NO_HIBERNATION } };
    const user = userEvent.setup();
    render(<PowerSettings />);
    const group = await choices();

    const hibernate = within(group).getByRole("radio", { name: "Hibernate" });
    expect(hibernate.hasAttribute("disabled")).toBe(true);
    expect(hibernate.getAttribute("title")).toBe(NO_HIBERNATION);
    expect(screen.getByText(`Hibernate is not available: ${NO_HIBERNATION}`)).toBeTruthy();

    // The arrows go past it: from Shut down straight to Sleep.
    await user.click(within(group).getByRole("radio", { name: "Shut down" }));
    await user.keyboard("{ArrowRight}");
    expect(commands.setAfterJobs).toHaveBeenLastCalledWith("sleep");
    expect(commands.setAfterJobs).not.toHaveBeenCalledWith("hibernate");
  });

  it("keeps a saved choice that is no longer offered, with its warning", async () => {
    backend.state = backend.state && { ...backend.state, afterJobs: "hibernate" };
    backend.offers = { ...offered, hibernate: { state: "unavailable", reason: NO_HIBERNATION } };
    render(<PowerSettings />);
    const group = await choices();

    const hibernate = within(group).getByRole("radio", { name: "Hibernate" });
    expect(hibernate.getAttribute("aria-checked")).toBe("true");
    expect(hibernate.hasAttribute("disabled")).toBe(false);
    expect(screen.getByText(`Hibernate is not available: ${NO_HIBERNATION}`)).toBeTruthy();
  });

  it("warns but lets choose an action that asks for a password first", async () => {
    backend.offers = { ...offered, sleep: { state: "askFirst" } };
    const user = userEvent.setup();
    render(<PowerSettings />);
    const group = await choices();

    expect(screen.getByText(/^Sleep may fail: The system asks for a password first/)).toBeTruthy();
    await user.click(within(group).getByRole("radio", { name: "Sleep" }));
    expect(commands.setAfterJobs).toHaveBeenCalledWith("sleep");
  });
});

describe("Power: flash the taskbar (W10, D210)", () => {
  it("is on, and the switch saves it off", async () => {
    const user = userEvent.setup();
    render(<PowerSettings />);
    const toggle = await screen.findByRole("switch", { name: "Flash the taskbar when the jobs are done" });
    expect(toggle.getAttribute("aria-checked")).toBe("true");
    await user.click(toggle);
    expect(commands.setFinishAttention).toHaveBeenCalledWith(false);
  });
});
