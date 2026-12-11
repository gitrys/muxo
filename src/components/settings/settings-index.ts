import type { SettingsPage } from "./settings-view";

/**
 * What the search of the settings finds on each page besides its title and description (W9,
 * D207): the titles of its sections and the names of its rows, plus words people look for that
 * the page does not spell out. `settings-index.test.ts` checks that every section and row title in
 * the page files is here, so a new setting cannot be left out (style guide, section 6).
 */
export const SETTINGS_TERMS: Record<SettingsPage, readonly string[]> = {
  profiles: ["All profiles", "Original languages", "Audio, in this order", "Subtitles, in this order", "Tracks no slot takes", "slot", "keep", "order"],
  "subtitle-kinds": [
    "Keywords in the title",
    "Forced by cue count",
    "Try a title",
    "Detect forced subtitles by cue count",
    "At most this share of the longest subtitle",
    "Longest subtitle has at least",
    "Subtitle title",
    "forced",
    "SDH",
    "commentary",
  ],
  "language-correction": ["Rules, first match wins", "Same language", "language code", "undetermined"],
  duplicates: ["Remove by title", "Subtitle formats", "Audio formats", "Words that remove a subtitle", "dub"],
  "track-names": [
    "Video track",
    "Audio tracks",
    "Subtitles",
    "Channel names",
    "Preview",
    "Name",
    "Template",
    "Language in names",
    "Region only when needed",
    "Always show the region for",
    "codec",
  ],
  exclusions: ["Subtitles", "Add subtitles next to the video", "extras", "sample", "exclusions"],
  "subtitle-files": [
    "Remove text between",
    "Line rules",
    "After removal",
    "Preview",
    "Sync",
    "Visual sync",
    "Cut-out audio",
    "Engine",
    "Reject implausible sync",
    "Keep cut-out audio",
    "Largest size (GB)",
    "HI",
    "hearing impaired",
    "alass",
    "ffsubsync",
  ],
  "audio-sync": ["Decoded audio", "Largest size (GB)", "waveform"],
  "file-names": [
    "Preview",
    "Name",
    "Title",
    "Always",
    "Remuxed files",
    "Films",
    "Episodes",
    "Season and episode",
    "Title from",
    "Title language",
    "Without a TMDB match",
    "template",
  ],
  tmdb: ["API key", "What Muxo sends", "Data source", "Cache and limits", "Status", "requests per second"],
  subdl: ["API key", "What Muxo sends", "Status"],
  opensubtitles: ["API key", "Search", "What Muxo sends", "Account (optional)", "Status", "Send the video’s hash", "login"],
  subsource: ["API key", "What Muxo sends", "Status"],
  jimaku: ["API key", "What Muxo sends", "Status", "anime", "7-Zip"],
  tools: [
    "Status",
    "Folder",
    "Playback speed",
    "Where mpv opens",
    "Show mpv inside Muxo",
    "Keep mpv on top",
    "MKVToolNix",
    "ffmpeg",
    "mpv",
    "7-Zip",
    "install",
    "update",
  ],
  servers: ["Servers", "Wake on LAN", "SSH", "MAC address", "sleep"],
  appearance: [
    "Look",
    "Motion",
    "Links",
    "Questions",
    "Window",
    "Theme",
    "Color scheme",
    "Interface zoom",
    "Removed tracks",
    "Flags",
    "Animate changes",
    "Highlight link targets",
    "Ask before removing",
    "Base colours",
    "Font",
    "Corners",
    "Chips and pills",
    "dark",
    "light",
  ],
  keyboard: ["shortcuts", "keys"],
  power: ["While jobs run", "When all jobs are done", "Keep the PC awake", "Then", "Tell me when jobs are done", "taskbar", "notification", "Server, before that", "shut down", "hibernate", "sleep"],
  logging: ["Log file", "Recent log lines", "Level", "Folder", "debug"],
  backup: ["Back up", "Restore", "Save a backup", "Include keys and logins", "Restore from a backup", "export", "import"],
  about: ["Muxo", "Data sources", "Tools", "Updates", "License", "Check for a new version at start", "Newest version", "version"],
};

/** A page the search found, with the terms that matched (titles of sections and rows). */
export type SettingsHit = { page: SettingsPage; terms: string[] };

/**
 * The pages whose title, description or terms contain every word of `query` (case ignored), in
 * the order given. Empty for an empty query.
 */
export function searchSettings(
  query: string,
  pages: readonly { id: SettingsPage; title: string; description: string }[],
): SettingsHit[] {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  if (words.length === 0) return [];
  const has = (text: string) => words.every((word) => text.toLowerCase().includes(word));
  return pages.flatMap(({ id, title, description }) => {
    const terms = SETTINGS_TERMS[id];
    const all = [title, description, ...terms].join(" ").toLowerCase();
    if (!words.every((word) => all.includes(word))) return [];
    return [{ page: id, terms: [...new Set(terms.filter(has))].slice(0, 3) }];
  });
}
