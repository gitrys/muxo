import { describe, expect, it } from "vitest";
import type { PowerOffers, Server } from "@/bindings";
import {
  afterJobsLabel,
  afterJobsSummary,
  countdownTitle,
  nowLabel,
  offerNote,
  offerOf,
  secondsLeft,
  serverName,
  serverNote,
} from "./power";

function server(id: number, name: string, sshReady: boolean): Server {
  return {
    id,
    name,
    address: "192.168.178.3",
    mac: "AA:BB:CC:DD:EE:FF",
    broadcast: "192.168.178.255",
    wolPort: 9,
    checkPort: 445,
    sshUser: sshReady ? "muxo" : "",
    sshPort: 22,
    suspendVia: "polkit",
    sshReady,
    suspendPermission: "unknown",
    keepOn: [],
  };
}

describe("power", () => {
  it("counts whole seconds up and stops at 0", () => {
    expect(secondsLeft(60_000, 0)).toBe(60);
    expect(secondsLeft(60_000, 100)).toBe(60);
    expect(secondsLeft(60_000, 59_001)).toBe(1);
    expect(secondsLeft(60_000, 60_000)).toBe(0);
    expect(secondsLeft(60_000, 70_000)).toBe(0);
  });

  it("names each action", () => {
    expect(afterJobsLabel("shutDown")).toBe("Shut down");
    expect(countdownTitle("shutDown", 42)).toBe("Shutting down in 42 s");
    expect(countdownTitle("hibernate", 1)).toBe("Hibernating in 1 s");
    expect(countdownTitle("sleep", 5)).toBe("Going to sleep in 5 s");
  });

  it("names a server put to sleep first (D162)", () => {
    expect(countdownTitle("nothing", 42, "NAS")).toBe("NAS goes to sleep in 42 s");
    expect(countdownTitle("shutDown", 42, "NAS")).toBe("NAS goes to sleep in 42 s, then the PC shuts down");
    expect(countdownTitle("sleep", 3, "NAS")).toBe("NAS goes to sleep in 3 s, then the PC goes to sleep");
    expect(nowLabel("hibernate", null)).toBe("Hibernate now");
    expect(nowLabel("nothing", "NAS")).toBe("Sleep NAS now");
    expect(nowLabel("shutDown", "NAS")).toBe("Do both now");
    expect(afterJobsSummary("nothing", null)).toBe("nothing");
    expect(afterJobsSummary("shutDown", null)).toBe("Shut down");
    expect(afterJobsSummary("nothing", "NAS")).toBe("sleep NAS");
    expect(afterJobsSummary("shutDown", "NAS")).toBe("sleep NAS · Shut down");
  });

  it("tells when the chosen server cannot sleep (D162)", () => {
    const servers = [server(1, "NAS", true), server(2, "Backup box", false)];
    expect(serverName(servers, 1)).toBe("NAS");
    expect(serverName(servers, 9)).toBe("server 9");
    expect(serverName(null, null)).toBeNull();
    expect(serverNote(servers, null)).toBeNull();
    expect(serverNote(null, 1)).toBeNull();
    expect(serverNote(servers, 1)).toBeNull();
    expect(serverNote(servers, 2)).toBe("Suspend is not set up for Backup box (Settings › Servers).");
    expect(serverNote(servers, 9)).toBe("This server no longer exists.");
  });

  it("tells what the system does not offer", () => {
    const offers: PowerOffers = {
      shutDown: { state: "available" },
      hibernate: { state: "unavailable", reason: "Hibernation is turned off" },
      sleep: { state: "askFirst" },
    };
    expect(offerOf(offers, "nothing")).toBeNull();
    expect(offerOf(null, "sleep")).toBeNull();
    expect(offerNote(offerOf(offers, "shutDown"))).toBeNull();
    expect(offerNote(offerOf(offers, "hibernate"))).toEqual({ blocked: true, text: "Hibernation is turned off" });
    expect(offerNote(offerOf(offers, "sleep"))?.blocked).toBe(false);
    expect(offerNote({ state: "unknown", reason: "no busctl" })).toEqual({
      blocked: false,
      text: "Muxo could not ask the system: no busctl",
    });
  });
});
