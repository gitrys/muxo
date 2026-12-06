import { describe, expect, it } from "vitest";
import type { Outcome } from "./backend";
import { followState } from "./follow-state";

/** A promise to settle by hand. */
function later<T>() {
  let resolve: (value: T) => void = () => undefined;
  let reject: (reason: unknown) => void = () => undefined;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

/** Lets the promise callbacks run. */
const settle = () => new Promise((resolve) => setTimeout(resolve, 0));

function setup() {
  const applied: string[] = [];
  const problems: string[] = [];
  let send: (payload: string) => void = () => undefined;
  let stopped = 0;
  const listening = later<() => void>();
  const loading = later<Outcome<string>>();
  const stop = followState<string>(
    (handler) => {
      send = (payload) => handler({ payload });
      return listening.promise;
    },
    () => loading.promise,
    (state) => applied.push(state),
    { report: (m) => problems.push(m), notHeard: "Not heard", notLoaded: "Not loaded" },
  );
  return { applied, problems, send: (p: string) => send(p), listening, loading, stop, stopped: () => stopped, unlisten: () => () => { stopped += 1; } };
}

describe("followState", () => {
  it("keeps an event that came before the first answer (ta01 B6)", async () => {
    const s = setup();
    s.listening.resolve(s.unlisten());
    await settle();
    s.send("newer");
    s.loading.resolve({ status: "ok", data: "older" });
    await settle();
    expect(s.applied).toEqual(["newer"]);
  });

  it("applies the answer without an event, and events after it", async () => {
    const s = setup();
    s.listening.resolve(s.unlisten());
    s.loading.resolve({ status: "ok", data: "start" });
    await settle();
    s.send("next");
    expect(s.applied).toEqual(["start", "next"]);
    expect(s.problems).toEqual([]);
  });

  it("reports a refused answer and calls that did not reach the backend", async () => {
    const refused = setup();
    refused.loading.resolve({ status: "error", error: { message: "The database is locked." } });
    await settle();
    expect(refused.problems).toEqual(["The database is locked."]);

    const unreached = setup();
    unreached.listening.reject(new Error("no window"));
    unreached.loading.reject(new Error("no window"));
    await settle();
    expect(unreached.problems).toEqual(["Not heard: Error: no window", "Not loaded: Error: no window"]);
  });

  it("applies nothing after it was stopped, and stops a listener that comes late", async () => {
    const s = setup();
    s.stop();
    s.listening.resolve(s.unlisten());
    s.loading.resolve({ status: "ok", data: "late" });
    await settle();
    s.send("late event");
    expect(s.applied).toEqual([]);
    expect(s.stopped()).toBe(1);

    const listening = setup();
    listening.listening.resolve(listening.unlisten());
    await settle();
    listening.stop();
    expect(listening.stopped()).toBe(1);
  });
});
