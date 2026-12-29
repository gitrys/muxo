import { act, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { commands, type FileNaming_Serialize, type HiRules_Serialize } from "@/bindings";
import { useSubtitleFiles } from "@/hooks/use-subtitle-files";
import { AudioSyncSettings } from "./audio-sync-settings";
import { FileNamesSettings } from "./file-names-settings";
import { HiRulesSections } from "./subtitle-files-settings";

vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  return {
    ...actual,
    commands: {
      ...actual.commands,
      fileNaming: vi.fn(),
      defaultFileNaming: vi.fn(),
      setFileNaming: vi.fn(),
      previewFileNames: vi.fn(),
      hiRules: vi.fn(),
      defaultHiRules: vi.fn(),
      setHiRules: vi.fn(),
      decodedAudioLimit: vi.fn(),
      setDecodedAudioLimit: vi.fn(),
    },
  };
});
vi.mock("@/lib/toasts", () => ({ showToast: vi.fn(() => 1), dismissToast: vi.fn() }));

const ok = <T,>(data: T) => ({ status: "ok" as const, data });

const NAMING: FileNaming_Serialize = {
  rename: true,
  films: "{title}",
  episodes: "{series}",
  leadingZero: true,
  titleFrom: "tmdb",
  titleLanguage: "en",
  withoutMatch: "fileName",
};
const HI = { betweenSquare: false, betweenRound: false, customOpen: "#", customClose: "#", containsFragments: "" };

/** A command that answers when told to, with what it was given. */
function slow<T>(command: (value: never) => unknown) {
  const answers: (() => void)[] = [];
  vi.mocked(command as (value: T) => Promise<unknown>)
    .mockReset()
    .mockImplementation((value: T) => new Promise((resolve) => answers.push(() => resolve(ok(value)))));
  return answers;
}

beforeEach(() => {
  vi.mocked(commands.fileNaming).mockResolvedValue(ok(NAMING));
  vi.mocked(commands.defaultFileNaming).mockResolvedValue(ok(NAMING));
  vi.mocked(commands.previewFileNames).mockResolvedValue(ok([]));
  vi.mocked(commands.hiRules).mockResolvedValue(ok(HI as unknown as HiRules_Serialize));
  vi.mocked(commands.defaultHiRules).mockResolvedValue(ok(HI as unknown as HiRules_Serialize));
  vi.mocked(commands.decodedAudioLimit).mockResolvedValue(ok(20));
});

describe("Settings that save by themselves keep the focus", () => {
  it("typing goes on in a file name template while and after it is saved", async () => {
    const answers = slow(commands.setFileNaming);
    render(<FileNamesSettings />);
    const field = await screen.findByRole<HTMLInputElement>("textbox", { name: "Film template" });
    await userEvent.type(field, " a");
    await waitFor(() => expect(commands.setFileNaming).toHaveBeenCalledTimes(1), { timeout: 2000 });
    expect(document.activeElement).toBe(field);
    await userEvent.keyboard("b");
    await act(async () => answers[0]());
    await userEvent.keyboard("c");
    expect(document.activeElement).toBe(field);
    expect(field.value).toBe("{title} abc");
  });

  it("Enter in a number field saves it and stays in the field", async () => {
    const answers = slow(commands.setDecodedAudioLimit);
    render(<AudioSyncSettings />);
    const field = await screen.findByRole<HTMLInputElement>("textbox", { name: /Largest size/ });
    await userEvent.clear(field);
    await userEvent.type(field, "30{Enter}");
    await waitFor(() => expect(commands.setDecodedAudioLimit).toHaveBeenCalledWith(30));
    await act(async () => answers[0]());
    expect(document.activeElement).toBe(field);
    expect(field.isConnected).toBe(true);
    expect(field.value).toBe("30");
  });

  it("keeps both of two quick switches", async () => {
    const answers = slow(commands.setHiRules);
    function Page() {
      return <HiRulesSections files={useSubtitleFiles()} />;
    }
    render(<Page />);
    await userEvent.click(await screen.findByRole("switch", { name: "Brackets [ ]" }));
    await userEvent.click(screen.getByRole("switch", { name: "Parentheses ( )" }));
    await act(async () => answers[0]());
    await waitFor(() => expect(commands.setHiRules).toHaveBeenCalledTimes(2));
    expect(vi.mocked(commands.setHiRules).mock.lastCall?.[0]).toMatchObject({ betweenSquare: true, betweenRound: true });
    await act(async () => answers[1]());
    expect(screen.getByRole("switch", { name: "Brackets [ ]" }).getAttribute("aria-checked")).toBe("true");
  });
});
