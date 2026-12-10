import { render, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { commands } from "@/bindings";
import { MpvEditorArea } from "./mpv-editor-area";

vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  const ok = <T,>(data: T) => vi.fn(() => Promise.resolve({ status: "ok" as const, data }));
  return {
    ...actual,
    commands: {
      ...actual.commands,
      mpvInEditor: ok({ on: true, supported: true }),
      mpvPinArea: ok(null),
      mpvCloseOtherVideo: ok(null),
    },
  };
});

function deferred() {
  let resolve = () => {};
  const promise = new Promise<void>((done) => (resolve = done));
  return { promise, resolve };
}

beforeEach(() => {
  vi.mocked(commands.mpvPinArea).mockClear();
  vi.mocked(commands.mpvCloseOtherVideo).mockClear();
});

// D186: film A, paused in mpv when its editor was left, showed in the editor of film B.
describe("MpvEditorArea: another film", () => {
  it("closes an mpv with another video before the place shows", async () => {
    const closed = deferred();
    vi.mocked(commands.mpvCloseOtherVideo).mockImplementationOnce(() =>
      closed.promise.then(() => ({ status: "ok" as const, data: null })),
    );
    render(<MpvEditorArea active video={"D:\\B.mkv"} placeholder="mpv shows here" />);

    await waitFor(() => expect(commands.mpvCloseOtherVideo).toHaveBeenCalledWith("D:\\B.mkv"));
    await new Promise((done) => setTimeout(done, 50));
    expect(commands.mpvPinArea).not.toHaveBeenCalled();

    closed.resolve();
    await waitFor(() => expect(commands.mpvPinArea).toHaveBeenCalled());
  });

  it("asks again when the editor shows another file", async () => {
    const { rerender } = render(<MpvEditorArea active video={"D:\\A.mkv"} placeholder="mpv shows here" />);
    await waitFor(() => expect(commands.mpvCloseOtherVideo).toHaveBeenCalledWith("D:\\A.mkv"));

    rerender(<MpvEditorArea active video={"D:\\B.mkv"} placeholder="mpv shows here" />);
    await waitFor(() => expect(commands.mpvCloseOtherVideo).toHaveBeenLastCalledWith("D:\\B.mkv"));
  });
});
