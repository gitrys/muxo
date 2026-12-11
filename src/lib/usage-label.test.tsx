import { describe, expect, it } from "vitest";
import { controlLabel } from "./usage";

describe("the name of a used control (W2, D211)", () => {
  it("takes data-usage, the accessible name or the text, and only of controls", () => {
    document.body.innerHTML = `<button aria-label="More for Show.S01E02.mkv"><svg></svg></button><div id="plain">text</div><span role="menuitem" data-usage="Compare">x</span>`;
    expect(controlLabel(document.querySelector("svg"))).toBe("More for …");
    expect(controlLabel(document.getElementById("plain"))).toBeNull();
    expect(controlLabel(document.querySelector("[role=menuitem]"))).toBe("Compare");
  });
});
