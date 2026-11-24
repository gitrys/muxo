/** The Custom look (D71): what a setting shows, what the first-paint cache reads back, and what lands on <html>. */
import { describe, expect, it } from "vitest";
import type { CustomLook } from "@/bindings";
import { FONT_OPTIONS, PILLS_OPTIONS, RADIUS_OPTIONS, applyLookTo, parseLook, resolveLook } from "./index";

const custom = (change: Partial<CustomLook>): CustomLook => ({
  on: true,
  base: "default",
  font: "system",
  radius: "scheme",
  pills: "round",
  ...change,
});

describe("resolveLook", () => {
  it("shows the scheme alone while Custom is off, whatever its choices", () => {
    expect(
      resolveLook({ scheme: "nord", custom: custom({ on: false, base: "warm", font: "verdana", radius: "square" }) }),
    ).toEqual({ scheme: "nord" });
  });

  it("shows the base scheme with the chosen overrides while Custom is on", () => {
    expect(
      resolveLook({ scheme: "nord", custom: custom({ base: "graphite", font: "verdana", radius: "square", pills: "corners" }) }),
    ).toEqual({ scheme: "graphite", font: "verdana", radius: "square", pills: "corners" });
  });

  it("sets no attribute for a default choice, so Custom with defaults looks like its base", () => {
    expect(resolveLook({ scheme: "nord", custom: custom({ base: "catppuccin" }) })).toEqual({ scheme: "catppuccin" });
  });

  it("takes the first option of each list as the default", () => {
    expect([FONT_OPTIONS[0].id, RADIUS_OPTIONS[0].id, PILLS_OPTIONS[0].id]).toEqual(["system", "scheme", "round"]);
  });
});

describe("parseLook (first-paint cache)", () => {
  it("reads back what was stored", () => {
    const look = { scheme: "tokyo-night", font: "consolas", radius: "round", pills: "corners" } as const;
    expect(parseLook(JSON.parse(JSON.stringify(look)))).toEqual(look);
  });

  it("drops what it does not know, field by field, and keeps the rest", () => {
    expect(parseLook({ scheme: "sepia", font: "Comic Sans", radius: 7, pills: "corners" })).toEqual({
      scheme: "default",
      pills: "corners",
    });
    expect(parseLook({ scheme: "toString", font: "hasOwnProperty" })).toEqual({ scheme: "default" });
  });

  it("shows the default for nothing or no object", () => {
    for (const value of [null, undefined, "nord", 3, []]) expect(parseLook(value)).toEqual({ scheme: "default" });
  });

  it("drops a default choice, as resolveLook does", () => {
    expect(parseLook({ scheme: "warm", font: "system", radius: "scheme", pills: "round" })).toEqual({ scheme: "warm" });
  });
});

/** The parts of <html> applyLookTo touches; the tests run without a DOM. */
function fakeRoot(classes: string[], attributes: Record<string, string>) {
  const classSet = new Set(classes);
  const attrs = new Map(Object.entries(attributes));
  const element = {
    classList: {
      [Symbol.iterator]: () => classSet.values(),
      add: (name: string) => void classSet.add(name),
      remove: (name: string) => void classSet.delete(name),
    },
    setAttribute: (name: string, value: string) => void attrs.set(name, value),
    removeAttribute: (name: string) => void attrs.delete(name),
  };
  return { element: element as unknown as HTMLElement, classSet, attrs };
}

describe("applyLookTo", () => {
  it("sets the base scheme's class and the attributes of the chosen overrides", () => {
    const root = fakeRoot(["dark", "theme-nord"], {});
    applyLookTo(root.element, { scheme: "graphite", font: "arial", pills: "corners" });
    expect([...root.classSet]).toEqual(["dark", "theme-graphite"]);
    expect(Object.fromEntries(root.attrs)).toEqual({ "data-font": "arial", "data-pills": "corners" });
  });

  it("leaves nothing behind when Custom is turned off", () => {
    const root = fakeRoot(["theme-graphite"], { "data-font": "arial", "data-radius": "square", "data-pills": "corners", lang: "en" });
    applyLookTo(root.element, { scheme: "default" });
    expect([...root.classSet]).toEqual([]);
    expect(Object.fromEntries(root.attrs)).toEqual({ lang: "en" });
  });
});
