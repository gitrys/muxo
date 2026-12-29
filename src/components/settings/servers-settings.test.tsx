import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { commands, type HostKey, type Server, type ServerInput } from "@/bindings";
import { useServers } from "@/hooks/use-servers";
import { ServersSettings } from "./servers-settings";

vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  const saved: Server[] = [];
  const ok = <T,>(data: T) => Promise.resolve({ status: "ok" as const, data });
  const none = { listen: vi.fn(() => Promise.resolve(() => {})) };
  return {
    ...actual,
    events: { ...actual.events, serverStatusChanged: none },
    commands: {
      ...actual.commands,
      servers: vi.fn(() => ok([...saved])),
      serverStatuses: vi.fn(() => ok([])),
      serverGuideOpen: vi.fn(() => ok(false)),
      addServer: vi.fn((server: ServerInput) => {
        saved.push({ ...server, id: saved.length + 1, sshReady: false, suspendPermission: "unknown" } as Server);
        return ok([...saved]);
      }),
      serverSshHostKey: vi.fn(() => ok<HostKey | null>({ fingerprint: "SHA256:test", algorithm: "ssh-ed25519" })),
      setUpServerSsh: vi.fn(() => ok({ servers: [...saved], fingerprint: "SHA256:test" })),
    },
  };
});

function Settings() {
  return <ServersSettings servers={useServers()} confirmRemoval />;
}

/** Fills the form of a new server and saves it. */
async function addServer(name: string, password: string) {
  const user = userEvent.setup();
  render(<Settings />);
  await user.click(await screen.findByRole("button", { name: "Add server" }));
  await user.type(screen.getByLabelText("Name"), name);
  await user.type(screen.getByLabelText("Address"), "nas.local");
  await user.type(screen.getByLabelText("MAC address"), "AA:BB:CC:DD:EE:FF");
  if (password !== "") {
    await user.type(screen.getByLabelText("SSH user"), "media");
    await user.type(screen.getByLabelText("SSH password"), password);
  }
  await user.click(screen.getByRole("button", { name: "Save" }));
  return user;
}

beforeEach(() => vi.clearAllMocks());

// The new server's id was read before React had taken the list over: the server was saved, the form
// stayed open, a second click added it again and the password was never used (D241).
describe("ServersSettings: a new server", () => {
  it("closes the form once it is saved", async () => {
    await addServer("NAS", "");
    await waitFor(() => expect(screen.queryByRole("form", { name: "New server" })).toBeNull());
    expect(commands.addServer).toHaveBeenCalledTimes(1);
    expect(commands.setUpServerSsh).not.toHaveBeenCalled();
  });

  it("sets up suspend with the password entered", async () => {
    const user = await addServer("Backup", "secret");
    // The password waits until the fingerprint is confirmed (D250).
    const dialog = await screen.findByRole("dialog", { name: "Is this Backup?" });
    expect(dialog.textContent).toContain("SHA256:test");
    expect(dialog.textContent).toContain("ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub");
    expect(commands.setUpServerSsh).not.toHaveBeenCalled();
    await user.click(screen.getByRole("button", { name: "It matches" }));
    await waitFor(() => expect(commands.setUpServerSsh).toHaveBeenCalledWith(2, "secret", "SHA256:test"));
    await waitFor(() => expect(screen.queryByRole("form")).toBeNull());
    expect(commands.addServer).toHaveBeenCalledTimes(1);
  });

  it("sends no password when the fingerprint does not match (D250)", async () => {
    const user = await addServer("Attic", "secret");
    await screen.findByRole("dialog", { name: "Is this Attic?" });
    // Enter on the focused button must not confirm.
    await user.keyboard("{Enter}");
    expect((await screen.findByRole("alert")).textContent).toContain("Saved, but suspend is not set up");
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(commands.setUpServerSsh).not.toHaveBeenCalled();
  });

  it("asks nothing for a server whose host key Muxo remembers", async () => {
    vi.mocked(commands.serverSshHostKey).mockResolvedValueOnce({ status: "ok", data: null });
    await addServer("Cellar", "secret");
    await waitFor(() => expect(commands.setUpServerSsh).toHaveBeenCalledWith(expect.any(Number), "secret", null));
    expect(screen.queryByRole("dialog")).toBeNull();
  });
});
