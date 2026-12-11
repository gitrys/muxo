import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { AppBanner } from "./app-banner";

function Banners({ text }: { text: string | null }) {
  return <>{text && <AppBanner key={text} tone="destructive" text={text} />}</>;
}

describe("AppBanner (G28, D208)", () => {
  it("closes, and shows again for a new message or the same one coming back", async () => {
    const user = userEvent.setup();
    const { rerender } = render(<Banners text="Moving the track failed" />);
    await user.click(screen.getByRole("button", { name: "Close the message" }));
    expect(screen.queryByRole("alert")).toBeNull();

    rerender(<Banners text="Export failed" />);
    expect(screen.getByRole("alert").textContent).toContain("Export failed");
    await user.click(screen.getByRole("button", { name: "Close the message" }));
    rerender(<Banners text={null} />);
    rerender(<Banners text="Export failed" />);
    expect(screen.getByRole("alert")).toBeTruthy();
  });
});
