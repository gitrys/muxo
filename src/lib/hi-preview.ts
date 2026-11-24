import type { HiRules_Serialize } from "@/bindings";

/**
 * The live preview of Settings › Subtitle files (D66): sample cues as subtitles for the hearing
 * impaired write them, each shown before and after the rules as they stand.
 */
export const EXAMPLE_CUES: readonly string[] = [
  "[door creaks] Hello there.",
  "JOHN: Where were you?",
  "- (sighs) I don't know.\n- Tell me.",
  "♪ la la la ♪",
  "♪",
  "Meet me at 10:30 tonight.",
  "SCREAMING",
  "{laughs}",
];

/** The user's own cues: blocks of text separated by an empty line. */
export function ownCues(text: string): string[] {
  return text
    .replace(/\r\n?/g, "\n")
    .split(/\n\s*\n/)
    .map((cue) => cue.trim())
    .filter((cue) => cue !== "");
}

/** True if the rules differ from the defaults, for "Reset". */
export function rulesChanged(rules: HiRules_Serialize, defaults: HiRules_Serialize | null): boolean {
  if (defaults === null) return false;
  return (Object.keys(defaults) as (keyof HiRules_Serialize)[]).some((key) => rules[key] !== defaults[key]);
}

/** What happens to a cue: removed entirely, changed, or kept as it was. */
export function cueOutcome(before: string, after: string): "removed" | "changed" | "kept" {
  if (after.trim() === "") return "removed";
  return after === before ? "kept" : "changed";
}
