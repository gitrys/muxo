import { fireEvent, render, screen } from "@testing-library/react";
import { expect, it, vi } from "vitest";
import { ServiceKeySection } from "./service-key-section";

const texts = { id: "k", none: "No key: no search.", hint: "From your account.", label: "SubDL API key" };

function service(over: Partial<Parameters<typeof ServiceKeySection>[0]["service"]> = {}) {
  return {
    status: { state: "none" as const, note: null },
    error: null,
    busy: false,
    saveKey: vi.fn(() => Promise.resolve(true)),
    removeKey: vi.fn(() => Promise.resolve()),
    ...over,
  };
}

it("saves a typed key and empties the field only when the service took it", async () => {
  const refused = service({ saveKey: vi.fn(() => Promise.resolve(false)) });
  const { rerender } = render(<ServiceKeySection {...texts} service={refused} />);
  expect(screen.getByText("No key: no search.")).toBeTruthy();
  expect(screen.queryByRole("button", { name: "Remove key" })).toBeNull();

  const field = screen.getByLabelText<HTMLInputElement>("SubDL API key");
  fireEvent.change(field, { target: { value: "abc" } });
  fireEvent.click(screen.getByRole("button", { name: "Save" }));
  await vi.waitFor(() => expect(refused.saveKey).toHaveBeenCalledWith("abc"));
  expect(field.value).toBe("abc");

  const taken = service();
  rerender(<ServiceKeySection {...texts} service={taken} />);
  fireEvent.click(screen.getByRole("button", { name: "Save" }));
  await vi.waitFor(() => expect(field.value).toBe(""));
});

it("offers Remove for a kept key and shows why a key was refused", () => {
  const kept = service({ status: { state: "saved", note: null }, error: "SubDL does not know this key." });
  render(<ServiceKeySection {...texts} service={kept} />);
  expect(screen.getByRole("alert").textContent).toContain("SubDL does not know this key.");
  fireEvent.click(screen.getByRole("button", { name: "Remove key" }));
  expect(kept.removeKey).toHaveBeenCalledOnce();
});
