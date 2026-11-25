import { commands, type SubtitleFolder, type HiRules_Serialize } from "@/bindings";
import { useBackendValue } from "./use-backend-value";

/**
 * Settings › Subtitle files (D66): where subtitles saved from a track go, and what the HI removal
 * removes; each saved on its change. The default rules come from the backend, for "Reset"; a
 * failed read of any of them is shown (audit rules 2–15, point 5).
 */
export function useSubtitleFiles() {
  const folder = useBackendValue(commands.subtitleFolder, "The subtitle folder");
  const rules = useBackendValue(commands.hiRules, "The HI rules");
  const defaults = useBackendValue(commands.defaultHiRules, "The default HI rules");
  return {
    folder: folder.value,
    rules: rules.value,
    defaults: defaults.value,
    error: folder.error ?? rules.error ?? defaults.error,
    busy: folder.busy || rules.busy,
    setFolder: (next: SubtitleFolder) => folder.save(() => commands.setSubtitleFolder(next)),
    setRules: (next: HiRules_Serialize) => rules.save(() => commands.setHiRules(next)),
  };
}
