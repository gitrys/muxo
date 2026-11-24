import { commands } from "@/bindings";
import { useBackendValue } from "./use-backend-value";

/** mpv's playback speed for "Play with this subtitle" (D64), saved on each change; 1 is normal. */
export function usePlaybackSpeed() {
  const setting = useBackendValue(commands.playbackSpeed, "The playback speed");
  return {
    // The backend sends a number; `null` only stands for a value JSON cannot hold.
    speed: setting.value === null ? null : (setting.value ?? 1),
    error: setting.error,
    busy: setting.busy,
    set: (speed: number) => setting.save(() => commands.setPlaybackSpeed(speed)),
  };
}

/** The speeds offered in the settings, as in the usual players. */
export const PLAYBACK_SPEEDS = ["0.5", "0.75", "1", "1.25", "1.5", "2"] as const;
