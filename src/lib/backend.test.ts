import { describe, expect, it } from "vitest";
import { inTurn, messageOf, unwrap } from "./backend";

describe("unwrap", () => {
  it("gives the data of a command that worked", async () => {
    await expect(unwrap(() => Promise.resolve({ status: "ok" as const, data: 7 }), "Reading failed")).resolves.toBe(7);
  });

  it("throws the backend's own message", async () => {
    const answer = { status: "error" as const, error: { message: "The folder does not exist." } };
    await expect(unwrap(() => Promise.resolve(answer), "Saving failed")).rejects.toThrow("The folder does not exist.");
  });

  it("names what failed when the backend was not reached", async () => {
    await expect(unwrap(() => Promise.reject(new Error("no window")), "The log settings could not be read")).rejects.toThrow(
      "The log settings could not be read: Error: no window",
    );
  });
});

describe("messageOf", () => {
  it("reads errors and anything else", () => {
    expect(messageOf(new Error("gone"))).toBe("gone");
    expect(messageOf("plain")).toBe("plain");
  });
});

describe("inTurn", () => {
  it("calls one after the other and keeps every failure (D117)", async () => {
    const order: string[] = [];
    const call = async (item: string) => {
      order.push(`start ${item}`);
      await Promise.resolve();
      order.push(`end ${item}`);
      if (item === "b") return { status: "error" as const, error: { message: "b is busy." } };
      if (item === "c") throw new Error("no window");
      return { status: "ok" as const, data: null };
    };
    const result = await inTurn(["a", "b", "c", "d"], call, "Removing failed");
    expect(order).toEqual(["start a", "end a", "start b", "end b", "start c", "end c", "start d", "end d"]);
    expect(result.done).toEqual(["a", "d"]);
    expect(result.failed).toEqual([
      { item: "b", message: "b is busy." },
      { item: "c", message: "Removing failed: Error: no window" },
    ]);
  });
});
