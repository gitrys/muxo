import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { type AfterJobs, commands, type PowerState_Serialize } from "@/bindings";
import { usePower } from "@/hooks/use-power";
import { currentToasts } from "@/lib/toasts";
import { PowerCountdown } from "./power-countdown";
import { RemuxBar } from "./remux-status";
import { PowerSettings } from "./settings/power-settings";

// The backend as D134 describes it: it keeps the state and sends every change as `PowerChanged`
// to all listeners; "Cancel" and "Nothing" stop the countdown, another action applies at once.
const { backend } = vi.hoisted(() => {
  type Listener = (event: { payload: PowerState_Serialize }) => void;
  const backend = {
    state: null as PowerState_Serialize | null,
    listeners: new Set<Listener>(),
    current(): PowerState_Serialize {
      if (backend.state === null) throw new Error("no power state set");
      return backend.state;
    },
    /** Changes the state and sends it, as the backend does. */
    change(next: Partial<PowerState_Serialize>): PowerState_Serialize {
      const state = { ...backend.current(), ...next };
      backend.state = state;
      for (const listener of backend.listeners) listener({ payload: state });
      return state;
    },
  };
  return { backend };
});

vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  const ok = <T,>(data: T) => Promise.resolve({ status: "ok" as const, data });
  return {
    ...actual,
    events: {
      ...actual.events,
      powerChanged: {
        listen: vi.fn((listener: (event: { payload: PowerState_Serialize }) => void) => {
          backend.listeners.add(listener);
          return Promise.resolve(() => backend.listeners.delete(listener));
        }),
      },
    },
    commands: {
      ...actual.commands,
      powerState: vi.fn(() => ok(backend.current())),
      powerOffers: vi.fn(() =>
        ok({ shutDown: { state: "available" }, hibernate: { state: "available" }, sleep: { state: "available" } }),
      ),
      servers: vi.fn(() => ok([])),
      setAfterJobs: vi.fn((action: AfterJobs) => {
        const countdown = backend.current().countdown;
        return ok(
          backend.change({
            afterJobs: action,
            countdown: action === "nothing" || countdown === null ? null : { ...countdown, action },
          }),
        );
      }),
      cancelAfterJobs: vi.fn(() => ok(backend.change({ countdown: null }))),
      afterJobsNow: vi.fn(() => ok(backend.current())),
    },
  };
});

const START = Date.UTC(2026, 11, 7, 12, 0, 0);
const idle: PowerState_Serialize = {
  keepAwake: true,
  held: false,
  error: null,
  afterJobs: "sleep",
  afterJobsServer: null,
  countdown: null,
  afterError: null,
};

beforeEach(() => {
  backend.state = idle;
  backend.listeners.clear();
  vi.clearAllMocks();
});

afterEach(() => {
  vi.useRealTimers();
});

/** The countdown dialog as the window shows it, with the power state of the hook. */
function Countdown() {
  const power = usePower();
  return <PowerCountdown power={power} servers={[]} />;
}

/** Waits until the hook has read the state and listens to changes. */
async function settle() {
  await act(async () => {
    await Promise.resolve();
  });
}

/** The jobs are done: the backend starts its 60 s countdown for `action`. */
function jobsDone(action: AfterJobs = "sleep") {
  act(() => {
    backend.change({ afterJobs: action, countdown: { action, server: null, atMs: Date.now() + 60_000 } });
  });
}

describe("the countdown after the jobs (D134)", () => {
  it("counts down from 60 s with the focus on Cancel", async () => {
    // Only the clock and the dialog's ticker are faked; promises and the focus run as usual.
    vi.useFakeTimers({ toFake: ["Date", "setInterval", "clearInterval"], now: START });
    render(<Countdown />);
    await settle();
    expect(screen.queryByRole("dialog")).toBeNull();

    jobsDone("sleep");
    const dialog = screen.getByRole("dialog", { name: "Going to sleep in 60 s" });
    expect(within(dialog).getByText(/All jobs are done\. Muxo does “Sleep” unless you cancel\./)).toBeTruthy();
    expect(document.activeElement).toBe(within(dialog).getByRole("button", { name: "Cancel" }));

    act(() => vi.advanceTimersByTime(1_000));
    expect(screen.getByRole("dialog", { name: "Going to sleep in 59 s" })).toBeTruthy();
    act(() => vi.advanceTimersByTime(41_000));
    expect(screen.getByRole("dialog", { name: "Going to sleep in 18 s" })).toBeTruthy();
  });

  it("cancels on Esc and closes once the backend has stopped it", async () => {
    const user = userEvent.setup();
    render(<Countdown />);
    await settle();
    jobsDone();

    await user.keyboard("{Escape}");
    expect(commands.cancelAfterJobs).toHaveBeenCalledTimes(1);
    expect(commands.afterJobsNow).not.toHaveBeenCalled();
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("cancels with the Cancel button", async () => {
    const user = userEvent.setup();
    render(<Countdown />);
    await settle();
    jobsDone();

    await user.click(screen.getByRole("button", { name: "Cancel" }));
    expect(commands.cancelAfterJobs).toHaveBeenCalledTimes(1);
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("skips the rest with “Sleep now”", async () => {
    const user = userEvent.setup();
    render(<Countdown />);
    await settle();
    jobsDone("sleep");

    await user.click(screen.getByRole("button", { name: "Sleep now" }));
    expect(commands.afterJobsNow).toHaveBeenCalledTimes(1);
    expect(commands.cancelAfterJobs).not.toHaveBeenCalled();
  });

  it("closes when the backend stops the countdown, e.g. for a new job", async () => {
    render(<Countdown />);
    await settle();
    jobsDone();
    expect(screen.getByRole("dialog")).toBeTruthy();

    act(() => {
      backend.change({ countdown: null });
    });
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(commands.cancelAfterJobs).not.toHaveBeenCalled();
  });

  it("follows another action chosen during the countdown", async () => {
    render(<Countdown />);
    await settle();
    jobsDone("sleep");
    expect(screen.getByRole("dialog", { name: /^Going to sleep in/ })).toBeTruthy();

    // Settings › Power or the bar's menu changed it; the backend applies it to the countdown.
    act(() => {
      const atMs = backend.current().countdown?.atMs ?? null;
      backend.change({ afterJobs: "hibernate", countdown: { action: "hibernate", server: null, atMs } });
    });
    expect(screen.getByRole("dialog", { name: /^Hibernating in \d+ s$/ })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Hibernate now" })).toBeTruthy();
  });

  it("shows a failed action as a notice", async () => {
    render(<Countdown />);
    await settle();
    const reason = "Hibernation is not available: Hibernation is turned off on this PC.";
    act(() => {
      backend.change({ afterError: reason });
    });
    expect(currentToasts().map((toast) => toast.text)).toContain(`The action after the jobs failed: ${reason}`);
  });
});

/** The bottom bar's menu with the power state of the window, as `App` wires it. */
function Footer() {
  const power = usePower();
  return (
    <RemuxBar
      remux={null}
      footer={{
        job: { value: 0, tone: "idle", text: "", actions: [] },
        batch: { value: 0, tone: "idle", text: "", actions: [] },
        more: [],
      }}
      afterJobs={power.state?.afterJobs ?? "nothing"}
      powerOffers={power.offers}
      onAfterJobs={(action) => void power.setAfterJobs(action)}
      afterJobsServer={null}
      servers={[]}
      onAfterJobsServer={vi.fn()}
      onPowerMenu={power.refreshOffers}
      onPowerSettings={vi.fn()}
      onCancel={vi.fn()}
      onRetry={vi.fn()}
      onReveal={vi.fn()}
    />
  );
}

describe("the bottom bar and Settings › Power share the choice (D134 addendum)", () => {
  it("shows in the bar what Settings chose, and in Settings what the bar chose", async () => {
    backend.state = { ...idle, afterJobs: "nothing" };
    const user = userEvent.setup();
    render(
      <>
        <PowerSettings />
        <Footer />
      </>,
    );
    const settings = await screen.findByRole("radiogroup", { name: "When all jobs are done" });
    expect(screen.getByRole("button", { name: "When all jobs are done: nothing" })).toBeTruthy();

    await user.click(within(settings).getByRole("radio", { name: "Sleep" }));
    expect(commands.setAfterJobs).toHaveBeenLastCalledWith("sleep");
    expect(screen.getByRole("button", { name: "When all jobs are done: Sleep" }).textContent).toBe("Then: Sleep");

    await user.click(screen.getByRole("button", { name: "When all jobs are done: Sleep" }));
    await user.click(screen.getByRole("menuitemradio", { name: "Shut down" }));
    expect(within(settings).getByRole("radio", { name: "Shut down" }).getAttribute("aria-checked")).toBe("true");
    expect(screen.getByRole("button", { name: "When all jobs are done: Shut down" })).toBeTruthy();
  });
});
