import { commands, type OnlineSubtitles_Serialize } from "@/bindings";
import { useBackendValue } from "./use-backend-value";

/**
 * The service the Online subtitles tab searches and whether OpenSubtitles gets the video's hash
 * (D187), saved on each change.
 */
export function useOnlineSubtitlesSetting() {
  const setting = useBackendValue(commands.onlineSubtitlesSettings, "The online subtitles setting");
  const change = (patch: Partial<OnlineSubtitles_Serialize>) => {
    const current = setting.value;
    if (current === null) return Promise.resolve(false);
    return setting.save(() => commands.setOnlineSubtitlesSettings({ ...current, ...patch }));
  };
  return { value: setting.value, error: setting.error, busy: setting.busy, change, reload: setting.reload };
}
