import { render } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { RowMotion } from "./row-motion";

/** Rows are 20 px high, one below the other in page order; a hidden one has no box and measures 0. */
const ROW_HEIGHT = 20;
const animate = vi.fn(() => ({ cancel: vi.fn() }));
const restore: (() => void)[] = [];

function stub(name: "getClientRects" | "getBoundingClientRect" | "animate", value: unknown) {
  const own = Object.getOwnPropertyDescriptor(HTMLElement.prototype, name);
  Object.defineProperty(HTMLElement.prototype, name, { configurable: true, writable: true, value });
  restore.push(() => {
    if (own) Object.defineProperty(HTMLElement.prototype, name, own);
    else Reflect.deleteProperty(HTMLElement.prototype, name);
  });
}

beforeEach(() => {
  animate.mockClear();
  // jsdom lays nothing out: a box exists unless the element is inside a `hidden` one.
  stub("getClientRects", function (this: HTMLElement) {
    return (this.closest("[hidden]") ? [] : [{}]) as unknown as DOMRectList;
  });
  stub("getBoundingClientRect", function (this: HTMLElement) {
    const index = this.parentElement ? [...this.parentElement.children].indexOf(this) : 0;
    const top = this.closest("[hidden]") ? 0 : 100 + index * ROW_HEIGHT;
    return { top, height: this.closest("[hidden]") ? 0 : ROW_HEIGHT } as DOMRect;
  });
  stub("animate", animate);
});

afterEach(() => {
  for (const undo of restore.splice(0).reverse()) undo();
});

/** The rows `keys` in this order, in a page that is `hidden` or shown. */
function Rows({ keys, hidden }: { keys: string[]; hidden: boolean }) {
  return (
    <div hidden={hidden}>
      <RowMotion animate>
        <div>
          {keys.map((key) => (
            <div key={key} data-motion={key}>
              {key}
            </div>
          ))}
        </div>
      </RowMotion>
    </div>
  );
}

describe("RowMotion", () => {
  it("lets rows glide to their new place on a shown page", () => {
    const { rerender } = render(<Rows keys={["a", "b"]} hidden={false} />);
    rerender(<Rows keys={["b", "a"]} hidden={false} />);
    expect(animate).toHaveBeenCalled();
  });

  it("moves nothing when a hidden page is shown again", () => {
    // Behind Online subtitles and Audio sync the details stay mounted but hidden: each row
    // measured 0 there, and showing them let every row glide in from the top of the window.
    const { rerender } = render(<Rows keys={["a", "b", "c"]} hidden={false} />);
    rerender(<Rows keys={["a", "b", "c"]} hidden />);
    rerender(<Rows keys={["a", "b", "c"]} hidden={false} />);
    expect(animate).not.toHaveBeenCalled();
  });

  it("moves nothing for a change while the page is hidden", () => {
    const { rerender } = render(<Rows keys={["a", "b"]} hidden />);
    rerender(<Rows keys={["b", "a", "c"]} hidden />);
    expect(animate).not.toHaveBeenCalled();
  });
});
