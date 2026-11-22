import { commands } from "@/bindings";
import { useBackendValue } from "./use-backend-value";

/** Whether subtitle files next to a video come with it (D34), saved on each change. */
export function useSidecarSetting() {
  const setting = useBackendValue(commands.sidecarSubtitles, "The subtitle setting");
  return {
    on: setting.value,
    error: setting.error,
    busy: setting.busy,
    set: (on: boolean) => setting.save(() => commands.setSidecarSubtitles(on)),
  };
}
