import { describe, expect, it } from "vitest";
import { RULE_PAGES } from "@/lib/rule-draft";
import { searchSettings, SETTINGS_TERMS } from "./settings-index";
import type { SettingsPage } from "./settings-view";

const SOURCES = import.meta.glob<string>("./*.tsx", { query: "?raw", import: "default", eager: true });

/** The page each file with sections or rows is shown on; several for a shared section. */
const PAGE_OF: Record<string, SettingsPage | SettingsPage[]> = {
  "about-settings": "about",
  "appearance-settings": "appearance",
  "custom-look-settings": "appearance",
  "audio-sync-settings": "audio-sync",
  "backup-settings": "backup",
  "duplicates-editor": "duplicates",
  "exclusions-settings": "exclusions",
  "file-names-settings": "file-names",
  "jimaku-settings": "jimaku",
  "language-correction-editor": "language-correction",
  "language-mapping-editor": "language-correction",
  "language-in-names": "track-names",
  "logging-settings": "logging",
  "opensubtitles-settings": "opensubtitles",
  "power-settings": "power",
  "profiles-editor": "profiles",
  "servers-settings": "servers",
  "service-key-section": ["tmdb", "subdl", "subsource", "jimaku", "opensubtitles"],
  "subdl-settings": "subdl",
  "subsource-settings": "subsource",
  "subtitle-files-settings": "subtitle-files",
  "sync-settings": "subtitle-files",
  "subtitle-kinds-editor": "subtitle-kinds",
  "tmdb-settings": "tmdb",
  "tools-settings": "tools",
  "track-names-editor": "track-names",
};

function titlesIn(source: string): string[] {
  const sections = [...source.matchAll(/<SettingsSection[^>]*?\btitle="([^"]+)"/gs)].map((m) => m[1]);
  const rows = [...source.matchAll(/<SettingRow[^>]*?\bname="([^"]+)"/gs)].map((m) => m[1]);
  return [...sections, ...rows];
}

describe("settings index (W9, D207)", () => {
  it("has every section and row title of a page file under its page", () => {
    const missing: string[] = [];
    for (const [path, source] of Object.entries(SOURCES)) {
      if (path.includes(".test.")) continue;
      const titles = titlesIn(source);
      if (titles.length === 0) continue;
      const file = path.replace(/^\.\//, "").replace(/\.tsx$/, "");
      const shown = PAGE_OF[file];
      if (shown === undefined) {
        missing.push(`${file}: not in PAGE_OF`);
        continue;
      }
      for (const page of [shown].flat()) {
        for (const title of titles) if (!SETTINGS_TERMS[page].includes(title)) missing.push(`${page}: “${title}”`);
      }
    }
    expect(missing).toEqual([]);
  });

  it("finds a page by a row name and by a word it does not spell out, case ignored", () => {
    const pages = [
      ...RULE_PAGES,
      { id: "servers" as const, title: "Servers", description: "Servers to wake." },
      { id: "power" as const, title: "Power", description: "What the PC does." },
    ];
    expect(searchSettings("wake on lan", pages).map((h) => h.page)).toEqual(["servers"]);
    expect(searchSettings("keep the pc", pages)).toEqual([{ page: "power", terms: ["Keep the PC awake"] }]);
    expect(searchSettings("forced cue", pages).map((h) => h.page)).toEqual(["subtitle-kinds"]);
    expect(searchSettings("  ", pages)).toEqual([]);
  });
});
