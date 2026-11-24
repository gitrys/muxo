import { useEffect, useState } from "react";
import { commands, type HiRules_Serialize, type SubtitleFolder } from "@/bindings";
import { useBackendValue } from "./use-backend-value";

/**
 * Settings › Subtitle files (D66): where subtitles saved from a track go, and what the HI removal
 * removes; each saved on its change. The default rules come from the backend, for "Reset".
 */
export function useSubtitleFiles() {
  const folder = useBackendValue(commands.subtitleFolder, "The subtitle folder");
  const rules = useBackendValue(commands.hiRules, "The HI rules");
  const [defaults, setDefaults] = useState<HiRules_Serialize | null>(null);
  useEffect(() => {
    let active = true;
    void commands
      .defaultHiRules()
      .then((data) => {
        if (active) setDefaults(data);
      })
      .catch(() => {});
    return () => {
      active = false;
    };
  }, []);
  return {
    folder: folder.value,
    rules: rules.value,
    defaults,
    error: folder.error ?? rules.error,
    busy: folder.busy || rules.busy,
    setFolder: (next: SubtitleFolder) => folder.save(() => commands.setSubtitleFolder(next)),
    setRules: (next: HiRules_Serialize) => rules.save(() => commands.setHiRules(next)),
  };
}
