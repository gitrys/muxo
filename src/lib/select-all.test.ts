import { describe, expect, it } from "vitest";
import { selectsText } from "./select-all";

describe("selectsText", () => {
  it("lets Ctrl+A select the text of fields", () => {
    expect(selectsText({ tagName: "INPUT", type: "text" })).toBe(true);
    expect(selectsText({ tagName: "input", type: "search" })).toBe(true);
    expect(selectsText({ tagName: "INPUT" })).toBe(true);
    expect(selectsText({ tagName: "TEXTAREA" })).toBe(true);
    expect(selectsText({ tagName: "DIV", isContentEditable: true })).toBe(true);
  });

  it("selects no page text anywhere else", () => {
    expect(selectsText({ tagName: "BUTTON" })).toBe(false);
    expect(selectsText({ tagName: "DIV" })).toBe(false);
    expect(selectsText({ tagName: "INPUT", type: "checkbox" })).toBe(false);
    expect(selectsText({ tagName: "BODY" })).toBe(false);
    expect(selectsText(null)).toBe(false);
  });
});
