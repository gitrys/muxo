import { useState } from "react";
import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { Profile_Serialize, RuleSet_Serialize } from "@/bindings";
import { ProfilesEditor } from "./profiles-editor";

// The editor reads which profiles are folded from the backend before it shows them.
vi.mock("@/bindings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/bindings")>();
  return {
    ...actual,
    commands: {
      ...actual.commands,
      collapsedProfiles: vi.fn(() => Promise.resolve({ status: "ok", data: [] })),
      setCollapsedProfiles: vi.fn(() => Promise.resolve({ status: "ok", data: null })),
    },
  };
});

const NAME = "English original";

/** One profile with two subtitle slots: the first with a condition, the second without. */
function rules(): RuleSet_Serialize {
  const profile: Profile_Serialize = {
    name: NAME,
    preset: null,
    originalLanguages: [],
    audio: [],
    subtitles: [
      {
        language: "original",
        kind: "sdh",
        default: false,
        conditions: [{ language: { code: "de" }, kind: "full" }],
        enabled: true,
        whenMet: "remove",
      },
      { language: "original", kind: "full", default: false, conditions: [], enabled: true, whenMet: "remove" },
    ],
  };
  return {
    profiles: [profile],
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
    },
    languageCorrections: [],
    languageMappings: [],
    subtitleDuplicates: { dubKeywords: [], formats: [] },
  };
}

/** The editor as Settings shows it, keeping what it changes. */
function Editor() {
  const [shown, setShown] = useState(rules);
  return <ProfilesEditor rules={shown} defaults={null} disabled={false} onChange={(update) => setShown(update)} />;
}

const slot = (n: number, off = false) => `subtitle slot ${n} of ${NAME}${off ? " (switched off)" : ""}`;

async function openConditions(n: number) {
  const user = userEvent.setup();
  render(<Editor />);
  await user.click(await screen.findByRole("button", { name: new RegExp(`^Conditions of ${slot(n)}:`) }));
  return user;
}

// D139 addendum: Enabled off always holds, so the sentence over the conditions says what they
// still do. The slots' "open" state outlives a test (module state), so each test opens its own.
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

  it("says so for a slot without conditions", async () => {
    const user = await openConditions(2);
    expect(screen.getByText("No conditions: the slot always keeps its tracks.")).toBeTruthy();
    await user.click(screen.getByRole("checkbox", { name: `${slot(2)}: enabled` }));
    expect(screen.getByText("No conditions: the slot keeps its tracks, switched off.")).toBeTruthy();
  });

  it("tells over both lists that conditions never switch tracks on", async () => {
    render(<Editor />);
    await screen.findByRole("checkbox", { name: `${slot(1)}: enabled` });
    expect(document.body.innerHTML.match(/Conditions can only switch tracks off or remove them, never on\./g)).toHaveLength(2);
  });
});
