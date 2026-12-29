import { render, screen } from "@testing-library/react";
import { expect, it } from "vitest";
import { ErrorLine } from "./error-line";

it("is announced, and its text can be selected; Copy only where asked for", () => {
  const { rerender } = render(<ErrorLine message="The keyring is locked." />);
  expect(screen.getByRole("alert").textContent).toBe("The keyring is locked.");
  // Muxo's page is not selectable otherwise (lib/browser-menu.ts, index.css).
  expect(screen.getByText("The keyring is locked.").className).toContain("select-text");
  expect(screen.queryByRole("button")).toBeNull();

  rerender(<ErrorLine message="The keyring is locked." copy />);
  expect(screen.getByRole("button", { name: "Copy the message" })).toBeTruthy();
});
