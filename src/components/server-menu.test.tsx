import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { commands, type Server } from "@/bindings";
import { useServers } from "@/hooks/use-servers";
import { ServerMenu } from "./server-menu";

const { NAS } = vi.hoisted(() => {
  const NAS: Server = {
    id: 1,
    name: "NAS",
    address: "192.168.1.5",
    mac: "AA:BB:CC:DD:EE:FF",
    broadcast: "192.168.1.255",
    wolPort: 9,
    checkPort: 445,
    sshUser: "muxo",
    sshPort: 22,
    suspendVia: "polkit",
    sshReady: true,
    suspendPermission: "ok",
    keepOn: [],
  };
  return { NAS };
});

// One NAS, online and set up for suspend; suspending it is confirmed.
vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  const ok = <T,>(data: T) => vi.fn(() => Promise.resolve({ status: "ok" as const, data }));
  return {
    ...actual,
    events: {
      ...actual.events,
      serverStatusChanged: { listen: vi.fn(() => Promise.resolve(() => {})) },
    },
    commands: {
      ...actual.commands,
      servers: ok([NAS]),
      serverStatuses: ok([{ id: NAS.id, state: "online" }]),
      suspendServer: ok("confirmed"),
      wakeServer: ok(null),
    },
  };
});

beforeEach(() => vi.clearAllMocks());

/** The header's server button with the real server state, and `writing` jobs that write files. */
function Menu({ writing }: { writing: number }) {
  const servers = useServers();
  return <ServerMenu servers={servers} writing={writing} onOpenSettings={vi.fn()} />;
}

async function chooseSuspend(writing: number) {
  const user = userEvent.setup();
  render(<Menu writing={writing} />);
  await user.click(await screen.findByRole("button", { name: /^NAS/ }));
  const suspend = await screen.findByRole("menuitem", { name: "Suspend" });
  // The status arrives after the list: Suspend is open once the NAS shows as online.
  await vi.waitFor(() => expect(suspend.getAttribute("aria-disabled")).toBeNull());
  await user.click(suspend);
  return user;
}

describe("Suspend while files are being written (D51 addendum)", () => {
  it("asks first while a job that writes files waits or runs", async () => {
    await chooseSuspend(1);
    const dialog = screen.getByRole("dialog", { name: "Suspend NAS?" });
    expect(
      within(dialog).getByText(
        "A job that writes files is running or waiting (remux, Quick-Edit, adding audio, saving a subtitle). If they write to NAS, they fail when it falls asleep.",
      ),
    ).toBeTruthy();
    expect(commands.suspendServer).not.toHaveBeenCalled();
    expect(document.activeElement).toBe(within(dialog).getByRole("button", { name: "Cancel" }));
  });

  it("counts several jobs", async () => {
    await chooseSuspend(3);
    expect(screen.getByText(/^3 jobs that write files are running or waiting/)).toBeTruthy();
  });

  it("leaves the NAS on with Cancel", async () => {
    const user = await chooseSuspend(1);
    await user.click(screen.getByRole("button", { name: "Cancel" }));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(commands.suspendServer).not.toHaveBeenCalled();
  });

  it("leaves the NAS on with Esc", async () => {
    const user = await chooseSuspend(1);
    await user.keyboard("{Escape}");
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(commands.suspendServer).not.toHaveBeenCalled();
  });

  it("suspends with “Suspend anyway”", async () => {
    const user = await chooseSuspend(1);
    await user.click(screen.getByRole("button", { name: "Suspend anyway" }));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(commands.suspendServer).toHaveBeenCalledWith(NAS.id);
  });

  it("suspends at once when nothing writes", async () => {
    await chooseSuspend(0);
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(commands.suspendServer).toHaveBeenCalledWith(NAS.id);
  });
});
