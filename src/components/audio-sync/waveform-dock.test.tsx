import { fireEvent, render, renderHook, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import type { AudioSyncLook_Serialize } from "@/bindings";
import { useAudioSyncKeys } from "@/hooks/use-audio-sync-keys";
import { DEFAULT_LOOK } from "@/lib/audio-view";
import { LookPopover } from "./waveform-dock";

beforeAll(() => {
  // Radix places the popover with a ResizeObserver, which jsdom lacks.
  globalThis.ResizeObserver ??= class {
    observe() {}
    unobserve() {}
    disconnect() {}
  };
});

/** The popover with the look kept as the tab keeps it, and every change it asked for. */
function renderLook(start: AudioSyncLook_Serialize, changes: Partial<AudioSyncLook_Serialize>[]) {
  function Kept() {
    const [kept, setKept] = useState(start);
    return (
      <LookPopover
        kept={kept}
        off={false}
        noSpeech={false}
        onKeep={(change) => {
          changes.push(change);
          setKept((look) => ({ ...look, ...change }));
        }}
      />
    );
  }
  render(<Kept />);
}

const panel = () => screen.queryByRole("dialog", { name: "Look of the waveforms" });

describe("LookPopover: the look of the waves behind “View” (D176)", () => {
  it("stays open while several things change, and Esc closes it", async () => {
    const changes: Partial<AudioSyncLook_Serialize>[] = [];
    renderLook(DEFAULT_LOOK, changes);
    expect(panel()).toBeNull();

    await userEvent.click(screen.getByRole("button", { name: "View" }));
    fireEvent.change(screen.getByRole("slider", { name: "Height of the waveforms" }), { target: { value: "150" } });
    await userEvent.click(screen.getByRole("radio", { name: "Peaks" }));
    await userEvent.click(screen.getByRole("radio", { name: "Outline" }));

    expect(panel()).not.toBeNull();
    expect(changes).toEqual([{ heightPercent: 150 }, { shape: "peaks" }, { fill: "outline" }]);
    expect(screen.getByText("150%")).toBeTruthy();

    await userEvent.keyboard("{Escape}");
    expect(panel()).toBeNull();
  });

  it("“Reset look” sets back the six values of the look and nothing else", async () => {
    const changes: Partial<AudioSyncLook_Serialize>[] = [];
    renderLook(
      { ...DEFAULT_LOOK, heightPercent: 250, referenceAlpha: 40, otherAlpha: 30, shape: "peaks", fill: "filled", speech: "off" },
      changes,
    );
    await userEvent.click(screen.getByRole("button", { name: "View" }));
    await userEvent.click(screen.getByRole("button", { name: "Reset look" }));
    expect(changes).toEqual([
      {
        heightPercent: DEFAULT_LOOK.heightPercent,
        referenceAlpha: DEFAULT_LOOK.referenceAlpha,
        otherAlpha: DEFAULT_LOOK.otherAlpha,
        shape: DEFAULT_LOOK.shape,
        fill: DEFAULT_LOOK.fill,
        speech: DEFAULT_LOOK.speech,
      },
    ]);
    expect(panel()).not.toBeNull();
  });
});

describe("useAudioSyncKeys with an open panel (D176)", () => {
  afterEach(() => {
    document.body.replaceChildren();
  });

  /** A panel as Radix renders an open popover: `role="dialog"`, marked or not. */
  function openPanel(keepsKeys: boolean) {
    const element = document.createElement("div");
    element.setAttribute("role", "dialog");
    if (keepsKeys) element.setAttribute("data-keeps-keys", "");
    document.body.append(element);
  }

  it("plays with Space while the look panel is open", () => {
    const onKey = vi.fn();
    renderHook(() => useAudioSyncKeys(true, onKey));
    openPanel(true);
    fireEvent.keyDown(document.body, { key: " " });
    expect(onKey).toHaveBeenCalledWith("play");
  });

  it("leaves the keys alone while another dialog is open", () => {
    const onKey = vi.fn();
    renderHook(() => useAudioSyncKeys(true, onKey));
    openPanel(false);
    fireEvent.keyDown(document.body, { key: " " });
    expect(onKey).not.toHaveBeenCalled();
  });
});
