import { useState } from "react";
import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent, { type UserEvent } from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { commands, type Profile_Serialize, type RuleSet_Serialize } from "@/bindings";
import { profileAnchor } from "@/lib/reason-source";
import { ProfilesEditor } from "./profiles-editor";

// The folded profiles live in the backend: what the editor saves, it reads on its next visit.
const { store } = vi.hoisted(() => ({ store: { folded: [] as string[] } }));

vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  return {
    ...actual,
    commands: {
      ...actual.commands,
      collapsedProfiles: vi.fn(() => Promise.resolve({ status: "ok", data: [...store.folded] })),
      setCollapsedProfiles: vi.fn((names: string[]) => {
        store.folded = [...names];
        return Promise.resolve({ status: "ok", data: [...names] });
      }),
    },
  };
});

beforeEach(() => {
  store.folded = [];
  vi.clearAllMocks();
});

const NAME = "English original";
const OTHER = "German original";

/**
 * "English original": audio "Original" (Default) and "de"; subtitles: SDH with a condition, Full
 * (Default) without, Full "en" without. With `second`, a second profile follows.
 */
function rules(second = false): RuleSet_Serialize {
  const profile: Profile_Serialize = {
    name: NAME,
    preset: null,
    originalLanguages: ["en"],
    audio: [
      { language: "original", default: true, conditions: [], enabled: true, bestOnly: false },
      { language: { code: "de" }, default: false, conditions: [], enabled: true, bestOnly: false },
    ],
    subtitles: [
      {
        language: "original",
        kind: "sdh",
        default: false,
        conditions: [{ language: { code: "de" }, kind: "full" }],
        enabled: true,
      },
      { language: "original", kind: "full", default: true, conditions: [], enabled: true },
      { language: { code: "en" }, kind: "full", default: false, conditions: [], enabled: true },
    ],
  };
  const other: Profile_Serialize = {
    name: OTHER,
    preset: null,
    originalLanguages: ["de"],
    audio: [{ language: "original", default: true, conditions: [], enabled: true, bestOnly: false }],
    subtitles: [],
  };
  return {
    profiles: second ? [profile, other] : [profile],
    unlisted: "remove",
    keywords: { forced: [], sdh: [], commentary: [] },
    forcedByCues: { enabled: true, maxPercent: 20, minReference: 100 },
    naming: {
      video: "fileName",
      audio: "",
      subtitles: { forced: "", full: "", sdh: "", commentary: "" },
      channels: [],
      videoCodecs: [],
      audioCodecs: [],
      regionsOnlyWhenNeeded: true,
      regionsAlways: [],
    },
    languageCorrections: [],
    languageMappings: [],
    subtitleDuplicates: { dubKeywords: [], formats: [] },
    audioFormats: [],
  };
}

/** The editor as Settings shows it, keeping what it changes. */
function Editor({
  second = false,
  defaults = null,
  anchor = null,
}: {
  second?: boolean;
  defaults?: RuleSet_Serialize | null;
  anchor?: string | null;
}) {
  const [shown, setShown] = useState(() => rules(second));
  return (
    <ProfilesEditor
      rules={shown}
      defaults={defaults}
      disabled={false}
      anchor={anchor}
      onChange={(update) => setShown(update)}
    />
  );
}

const slot = (n: number, off = false) => `subtitle slot ${n} of ${NAME}${off ? " (off)" : ""}`;
const audio = (n: number, off = false) => `audio slot ${n} of ${NAME}${off ? " (off)" : ""}`;

/** The button with a slot's condition chips; its name lists them ("…: no de Full" or "…: none"). */
const conditionsOf = (label: string) =>
  screen.getByRole("button", { name: (name) => name.startsWith(`Conditions of ${label}: `) });

/**
 * Opens or closes a slot's conditions. Which slots are open outlives a test (module state, kept
 * until Muxo restarts), so this looks before it clicks.
 */
async function showConditions(user: UserEvent, label: string, open = true) {
  const button = conditionsOf(label);
  if (button.getAttribute("aria-expanded") !== String(open)) await user.click(button);
  const list = document.getElementById(button.getAttribute("aria-controls") ?? "");
  return open && list ? within(list) : null;
}

async function shown() {
  const user = userEvent.setup();
  const view = render(<Editor />);
  await screen.findByRole("checkbox", { name: `${slot(1)}: active` });
  return { user, view };
}

async function openConditions(n: number) {
  const { user } = await shown();
  await showConditions(user, slot(n));
  return user;
}

// D183: a slot that is off takes no tracks, so the sentence over its conditions says they change
// nothing; a met condition always removes, there is no choice.
describe("ProfilesEditor: the sentence over a slot's conditions", () => {
  it("follows Active, and offers no choice for a met condition", async () => {
    const user = await openConditions(1);
    expect(screen.getByText("Keep the tracks only if the file keeps none of these:")).toBeTruthy();
    expect(screen.queryByRole("radiogroup", { name: `${slot(1)}: if one is kept` })).toBeNull();

    await user.click(screen.getByRole("checkbox", { name: `${slot(1)}: active` }));
    expect(
      screen.getByText(
        "The slot is off and takes no tracks, so these conditions change nothing. Switch it on to use them.",
      ),
    ).toBeTruthy();
  });

  it("says so for a slot without conditions", async () => {
    const user = await openConditions(2);
    expect(screen.getByText("No conditions: the slot always keeps its tracks.")).toBeTruthy();
    await user.click(screen.getByRole("checkbox", { name: `${slot(2)}: active` }));
    expect(screen.getByText("The slot is off and takes no tracks.")).toBeTruthy();
  });

  it("tells over both lists what a slot that is off does", async () => {
    await shown();
    expect(document.body.innerHTML.match(/with Active off takes no (tracks|subtitles): they count as tracks no slot takes/g)).toHaveLength(2);
    expect(document.body.innerHTML).not.toMatch(/switches them off/);
  });

  it("keeps two sentences over each list and the rest behind More (D225)", async () => {
    const { user } = await shown();
    const audio = document.querySelector<HTMLElement>('[data-setting="Audio, in this order"]');
    if (audio === null) throw new Error("no audio row");
    const details = audio.querySelector("details");
    expect(details?.open).toBe(false);
    expect(details?.textContent).toMatch(/^More.*With Best only, a worse copy.*One audio track always stays\.$/);
    expect(details?.parentElement?.firstChild?.textContent).toMatch(/^Each slot keeps .* or none\.\s*$/);
    await user.click(within(audio).getByText("More"));
    expect(details?.open).toBe(true);
  });
});

// D79: each profile folds, by name, kept by the backend; folded, its header sums it up.
describe("ProfilesEditor: folding a profile", () => {
  const SUMMARY = "en · Audio: Original (default), de · 3 subtitle slots, default Original Full";

  it("folds with the arrow, sums the profile up and stays folded on the next visit", async () => {
    const { user, view } = await shown();
    await user.click(screen.getByRole("button", { name: `Collapse profile ${NAME}` }));

    expect(screen.getByText(SUMMARY)).toBeTruthy();
    expect(screen.queryByRole("checkbox", { name: `${slot(1)}: active` })).toBeNull();
    expect(screen.getByRole("button", { name: `Expand profile ${NAME}` }).getAttribute("aria-expanded")).toBe("false");
    expect(commands.setCollapsedProfiles).toHaveBeenLastCalledWith([NAME]);

    // Another settings page and back: the editor is built anew and reads the folded names.
    view.unmount();
    render(<Editor />);
    expect(await screen.findByRole("button", { name: `Expand profile ${NAME}` })).toBeTruthy();
    expect(screen.getByText(SUMMARY)).toBeTruthy();
  });

  it("keeps a folded profile folded under its new name", async () => {
    const { user } = await shown();
    await user.click(screen.getByRole("button", { name: `Collapse profile ${NAME}` }));
    await user.type(screen.getByRole("textbox", { name: "Name of profile 1" }), " 2");

    expect(screen.getByRole("button", { name: `Expand profile ${NAME} 2` })).toBeTruthy();
    await waitFor(() => expect(store.folded).toEqual([`${NAME} 2`]));
  });

  it("folds all and opens all with one button", async () => {
    const user = userEvent.setup();
    render(<Editor second />);
    await user.click(await screen.findByRole("button", { name: "Collapse all" }));
    expect(screen.getByRole("button", { name: `Expand profile ${NAME}` })).toBeTruthy();
    expect(screen.getByRole("button", { name: `Expand profile ${OTHER}` })).toBeTruthy();

    await user.click(screen.getByRole("button", { name: "Expand all" }));
    expect(screen.getByRole("button", { name: `Collapse profile ${NAME}` })).toBeTruthy();
    expect(screen.getByRole("button", { name: `Collapse profile ${OTHER}` })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Collapse all" })).toBeTruthy();
  });

  it("opens a folded profile a reason in the track table links to", async () => {
    store.folded = [OTHER];
    render(<Editor second anchor={profileAnchor(1)} />);
    expect(await screen.findByRole("button", { name: `Collapse profile ${OTHER}` })).toBeTruthy();
    await waitFor(() => expect(store.folded).toEqual([]));
  });

  it("folds and opens from the keyboard", async () => {
    const { user } = await shown();
    const arrow = screen.getByRole("button", { name: `Collapse profile ${NAME}` });
    arrow.focus();
    await user.keyboard("{Enter}");
    expect(arrow.getAttribute("aria-expanded")).toBe("false");
    await user.keyboard(" ");
    expect(arrow.getAttribute("aria-expanded")).toBe("true");
  });
});

// D79, D139, D183: one Default slot per list; a slot that is off is never it.
describe("ProfilesEditor: Default and Active of a slot", () => {
  const box = (label: string, which: "active" | "default") =>
    screen.getByRole<HTMLInputElement>("checkbox", { name: `${label}: ${which}` });

  it("keeps one Default slot per list, or none", async () => {
    const { user } = await shown();
    await user.click(box(audio(2), "default"));
    expect(box(audio(1), "default").checked).toBe(false);
    expect(box(audio(2), "default").checked).toBe(true);
    await user.click(box(audio(2), "default"));
    expect(box(audio(1), "default").checked).toBe(false);
    expect(box(audio(2), "default").checked).toBe(false);

    await user.click(box(slot(3), "default"));
    expect(box(slot(2), "default").checked).toBe(false);
    expect(box(slot(3), "default").checked).toBe(true);
  });

  it("clears and locks Default while a slot is off, and says why", async () => {
    const { user } = await shown();
    expect(box(audio(1), "active").closest("label")?.title).toBe(
      "Off: the slot takes no tracks; they count as tracks no slot takes",
    );
    await user.click(box(audio(1), "active"));

    const locked = box(audio(1, true), "default");
    expect(locked.checked).toBe(false);
    expect(locked.disabled).toBe(true);
    expect(locked.closest("label")?.title).toBe("A slot that is off is never the Default slot");

    // On again from the keyboard: Default stays off, but can be set again.
    box(audio(1, true), "active").focus();
    await user.keyboard(" ");
    expect(box(audio(1), "active").checked).toBe(true);
    expect(box(audio(1), "default").checked).toBe(false);
    expect(box(audio(1), "default").disabled).toBe(false);
  });

  it("marks switched-off slots in the folded header", async () => {
    const { user } = await shown();
    await user.click(box(audio(2), "active"));
    await user.click(box(slot(1), "active"));
    await user.click(screen.getByRole("button", { name: `Collapse profile ${NAME}` }));
    expect(
      screen.getByText("en · Audio: Original (default), de (off) · 3 subtitle slots (1 off), default Original Full"),
    ).toBeTruthy();
  });
});

// D137: a slot's conditions as chips on one button that opens the list to edit them.
describe("ProfilesEditor: the conditions of a slot", () => {
  it("opens and closes the list with the chip button", async () => {
    const { user } = await shown();
    await showConditions(user, slot(3), false);
    const button = conditionsOf(slot(3));
    const list = () => document.getElementById(button.getAttribute("aria-controls") ?? "");

    await user.click(button);
    expect(button.getAttribute("aria-expanded")).toBe("true");
    expect(list()).not.toBeNull();
    await user.click(button);
    expect(button.getAttribute("aria-expanded")).toBe("false");
    expect(list()).toBeNull();
  });

  it("starts a subtitle condition empty with Full or SDH, and the chip follows its fields", async () => {
    const { user } = await shown();
    const list = await showConditions(user, slot(3));
    await user.click(list!.getByRole("button", { name: "Add condition" }));

    const what = `condition 1 of ${slot(3)}`;
    const code = screen.getByRole<HTMLInputElement>("textbox", { name: `${what}: language code` });
    const kind = screen.getByRole<HTMLSelectElement>("combobox", { name: `${what}: kind` });
    expect(code.value).toBe("");
    expect(kind.value).toBe("fullOrSdh");
    expect(conditionsOf(slot(3)).getAttribute("aria-label")).toBe(`Conditions of ${slot(3)}: no ? Full/SDH`);

    await user.type(code, "de");
    expect(conditionsOf(slot(3)).getAttribute("aria-label")).toBe(`Conditions of ${slot(3)}: no de Full/SDH`);
    await user.selectOptions(kind, "Full");
    expect(conditionsOf(slot(3)).getAttribute("aria-label")).toBe(`Conditions of ${slot(3)}: no de Full`);

    const language = screen.getByRole("combobox", { name: `${what}: language` });
    await user.selectOptions(language, "Same language");
    expect(conditionsOf(slot(3)).getAttribute("aria-label")).toBe(`Conditions of ${slot(3)}: no en Full`);
    await user.selectOptions(language, "Original language");
    expect(conditionsOf(slot(3)).getAttribute("aria-label")).toBe(`Conditions of ${slot(3)}: no original Full`);

    await user.click(screen.getByRole("button", { name: `Remove ${what}` }));
    expect(conditionsOf(slot(3)).getAttribute("aria-label")).toBe(`Conditions of ${slot(3)}: none`);
  });

  it("gives an audio condition no kind", async () => {
    const { user } = await shown();
    const list = await showConditions(user, audio(2));
    await user.click(list!.getByRole("button", { name: "Add condition" }));

    const what = `condition 1 of ${audio(2)}`;
    expect(screen.queryByRole("combobox", { name: `${what}: kind` })).toBeNull();
    await user.type(screen.getByRole("textbox", { name: `${what}: language code` }), "de");
    expect(conditionsOf(audio(2)).getAttribute("aria-label")).toBe(`Conditions of ${audio(2)}: no de`);
  });

  it("adds no Full in its own language when a slot becomes SDH, and keeps it", async () => {
    const { user } = await shown();
    const kind = screen.getByRole("combobox", { name: `${slot(3)}: kind` });
    await user.selectOptions(kind, "SDH");
    expect(conditionsOf(slot(3)).getAttribute("aria-label")).toBe(`Conditions of ${slot(3)}: no en Full`);
    await user.selectOptions(kind, "Full");
    expect(conditionsOf(slot(3)).getAttribute("aria-label")).toBe(`Conditions of ${slot(3)}: no en Full`);
  });

  it("keeps open conditions open on the next visit", async () => {
    const { user, view } = await shown();
    await showConditions(user, audio(1));
    view.unmount();
    render(<Editor />);
    await screen.findByRole("checkbox", { name: `${slot(1)}: active` });
    expect(conditionsOf(audio(1)).getAttribute("aria-expanded")).toBe("true");
  });
});

// D138, D183: what happens to tracks no slot takes, for all profiles: Keep or Remove.
describe("ProfilesEditor: tracks no slot takes", () => {
  const HINTS = {
    keep: "Audio and subtitle tracks that match no slot of the profile, or only a slot that is off, stay, after the tracks the slots take.",
    remove:
      "Audio and subtitle tracks that match no slot of the profile, or only a slot that is off, leave the file. One audio track always stays.",
  };
  const choice = () => screen.getByRole("radiogroup", { name: "Tracks no slot takes" });
  const reset = () => screen.queryByRole("button", { name: "Reset Tracks no slot takes to default" });

  it("says what the choice does and resets it to the default", async () => {
    const user = userEvent.setup();
    render(<Editor defaults={rules()} />);
    await screen.findByRole("checkbox", { name: `${slot(1)}: active` });
    expect(screen.getByText(HINTS.remove)).toBeTruthy();
    expect(reset()).toBeNull();

    await user.click(within(choice()).getByRole("radio", { name: "Keep" }));
    expect(screen.getByText(HINTS.keep)).toBeTruthy();
    await user.click(reset()!);
    expect(within(choice()).getByRole("radio", { name: "Remove" }).getAttribute("aria-checked")).toBe("true");
    expect(screen.getByText(HINTS.remove)).toBeTruthy();
    expect(reset()).toBeNull();
  });

  it("moves the choice with the arrow keys", async () => {
    const { user } = await shown();
    const radio = (name: string) => within(choice()).getByRole("radio", { name });
    expect(within(choice()).getAllByRole("radio").map((r) => r.textContent)).toEqual(["Keep", "Remove"]);
    radio("Remove").focus();
    await user.keyboard("{ArrowLeft}");
    expect(radio("Keep").getAttribute("aria-checked")).toBe("true");
    expect(document.activeElement).toBe(radio("Keep"));
    await user.keyboard("{ArrowRight}");
    expect(radio("Remove").getAttribute("aria-checked")).toBe("true");
  });
});

describe("ProfilesEditor: Best only (D181)", () => {
  it("is a box of each audio slot, off until ticked", async () => {
    const user = userEvent.setup();
    render(<Editor />);
    const box = await screen.findByRole("checkbox", { name: `${audio(2)}: best only` });
    expect((box as HTMLInputElement).checked).toBe(false);
    expect((screen.getByRole("checkbox", { name: `${audio(1)}: best only` }) as HTMLInputElement).checked).toBe(false);
    await user.click(box);
    expect((screen.getByRole("checkbox", { name: `${audio(2)}: best only` }) as HTMLInputElement).checked).toBe(true);
    expect((screen.getByRole("checkbox", { name: `${audio(1)}: best only` }) as HTMLInputElement).checked).toBe(false);
    // Subtitle slots have no such box: their duplicates follow Subtitle formats (D25).
    expect(screen.queryByRole("checkbox", { name: `${slot(1)}: best only` })).toBeNull();
  });
});
