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
      { language: "original", default: true, conditions: [], enabled: true, whenMet: "remove", bestOnly: false },
      { language: { code: "de" }, default: false, conditions: [], enabled: true, whenMet: "remove", bestOnly: false },
    ],
    subtitles: [
      {
        language: "original",
        kind: "sdh",
        default: false,
        conditions: [{ language: { code: "de" }, kind: "full" }],
        enabled: true,
        whenMet: "remove",
      },
      { language: "original", kind: "full", default: true, conditions: [], enabled: true, whenMet: "remove" },
      { language: { code: "en" }, kind: "full", default: false, conditions: [], enabled: true, whenMet: "remove" },
    ],
  };
  const other: Profile_Serialize = {
    name: OTHER,
    preset: null,
    originalLanguages: ["de"],
    audio: [{ language: "original", default: true, conditions: [], enabled: true, whenMet: "remove", bestOnly: false }],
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

const slot = (n: number, off = false) => `subtitle slot ${n} of ${NAME}${off ? " (switched off)" : ""}`;
const audio = (n: number, off = false) => `audio slot ${n} of ${NAME}${off ? " (switched off)" : ""}`;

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
  await screen.findByRole("checkbox", { name: `${slot(1)}: enabled` });
  return { user, view };
}

async function openConditions(n: number) {
  const { user } = await shown();
  await showConditions(user, slot(n));
  return user;
}

// D139 addendum: Enabled off always holds, so the sentence over the conditions says what they
// still do.
describe("ProfilesEditor: the sentence over a slot's conditions", () => {
  it("follows Enabled and the choice for a met condition", async () => {
    const user = await openConditions(1);
    expect(screen.getByText("Keep the tracks only if the file keeps none of these:")).toBeTruthy();

    const choice = (off: boolean) => screen.getByRole("radiogroup", { name: `${slot(1, off)}: if one is kept` });
    await user.click(within(choice(false)).getByRole("radio", { name: "Disable" }));
    expect(screen.getByText("Keep the tracks switched on only if the file keeps none of these:")).toBeTruthy();

    await user.click(screen.getByRole("checkbox", { name: `${slot(1)}: enabled` }));
    expect(
      screen.getByText(
        "The slot is switched off, so its tracks stay off and these conditions change nothing. Switch the slot on to use them.",
      ),
    ).toBeTruthy();

    await user.click(within(choice(true)).getByRole("radio", { name: "Remove" }));
    expect(
      screen.getByText("The slot is switched off, so its tracks stay off. If the file keeps one of these, they are removed:"),
    ).toBeTruthy();
  });

  it("says so for a slot without conditions, and offers no choice for a met one", async () => {
    const user = await openConditions(2);
    expect(screen.getByText("No conditions: the slot always keeps its tracks.")).toBeTruthy();
    expect(screen.queryByRole("radiogroup", { name: `${slot(2)}: if one is kept` })).toBeNull();
    await user.click(screen.getByRole("checkbox", { name: `${slot(2)}: enabled` }));
    expect(screen.getByText("No conditions: the slot keeps its tracks, switched off.")).toBeTruthy();
  });

  it("tells over both lists that conditions never switch tracks on", async () => {
    await shown();
    expect(document.body.innerHTML.match(/Conditions can only switch tracks off or remove them, never on\./g)).toHaveLength(2);
  });
});

// D79: each profile folds, by name, kept by the backend; folded, its header sums it up.
describe("ProfilesEditor: folding a profile", () => {
  const SUMMARY = "en · Audio: Original (default), de · 3 subtitle slots, default Original Full";

  it("folds with the arrow, sums the profile up and stays folded on the next visit", async () => {
    const { user, view } = await shown();
    await user.click(screen.getByRole("button", { name: `Collapse profile ${NAME}` }));

    expect(screen.getByText(SUMMARY)).toBeTruthy();
    expect(screen.queryByRole("checkbox", { name: `${slot(1)}: enabled` })).toBeNull();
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

// D79, D139: one Default slot per list; a switched-off slot is never it.
describe("ProfilesEditor: Default and Enabled of a slot", () => {
  const box = (label: string, which: "enabled" | "default") =>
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

  it("clears and locks Default while a slot is switched off, and says why", async () => {
    const { user } = await shown();
    expect(box(audio(1), "enabled").closest("label")?.title).toBe(
      "Off: the slot keeps its tracks in their place, but switched off (Enabled and Default off)",
    );
    await user.click(box(audio(1), "enabled"));

    const locked = box(audio(1, true), "default");
    expect(locked.checked).toBe(false);
    expect(locked.disabled).toBe(true);
    expect(locked.closest("label")?.title).toBe("A switched-off slot is never the Default slot");

    // On again from the keyboard: Default stays off, but can be set again.
    box(audio(1, true), "enabled").focus();
    await user.keyboard(" ");
    expect(box(audio(1), "enabled").checked).toBe(true);
    expect(box(audio(1), "default").checked).toBe(false);
    expect(box(audio(1), "default").disabled).toBe(false);
  });

  it("marks switched-off slots in the folded header", async () => {
    const { user } = await shown();
    await user.click(box(audio(2), "enabled"));
    await user.click(box(slot(1), "enabled"));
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
    await screen.findByRole("checkbox", { name: `${slot(1)}: enabled` });
    expect(conditionsOf(audio(1)).getAttribute("aria-expanded")).toBe("true");
  });
});

// D138: what happens to tracks no slot takes, for all profiles.
describe("ProfilesEditor: tracks no slot takes", () => {
  const HINTS = {
    keep: "Audio and subtitle tracks that match no slot of the profile stay, after the tracks the slots take.",
    remove: "Audio and subtitle tracks that match no slot of the profile leave the file. One audio track always stays.",
  };
  const choice = () => screen.getByRole("radiogroup", { name: "Tracks no slot takes" });
  const reset = () => screen.queryByRole("button", { name: "Reset Tracks no slot takes to default" });

  it("says what the choice does and resets it to the default", async () => {
    const user = userEvent.setup();
    render(<Editor defaults={rules()} />);
    await screen.findByRole("checkbox", { name: `${slot(1)}: enabled` });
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
    radio("Remove").focus();
    await user.keyboard("{ArrowLeft}");
    expect(radio("Disable").getAttribute("aria-checked")).toBe("true");
    expect(document.activeElement).toBe(radio("Disable"));
    await user.keyboard("{ArrowRight}{ArrowRight}");
    expect(radio("Keep").getAttribute("aria-checked")).toBe("true");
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
