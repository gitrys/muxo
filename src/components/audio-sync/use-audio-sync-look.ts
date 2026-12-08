import { useRef, useState } from "react";
import { commands, type AudioSyncLook_Serialize } from "@/bindings";
import { useBackendValue } from "@/hooks/use-backend-value";
import { messageOf, unwrap } from "@/lib/backend";
import { DEFAULT_LOOK } from "@/lib/audio-view";

/** How long the look of the dock waits after the last change before it is saved (D148). */
export const LOOK_SAVE_DELAY_MS = 500;

/**
 * The look of the dock, what is heard and on which ear (D155), whether a mark loops (D146), and
 * the zoom: kept for the next measurement and start (D148). A change counts at once; it is saved
 * half a second after the last one, not at each step of a slider. `error`: reading or saving failed.
 */
export function useAudioSyncLook(): {
  look: AudioSyncLook_Serialize;
  keepLook: (change: Partial<AudioSyncLook_Serialize>) => void;
  error: string | null;
} {
  const storedLook = useBackendValue(commands.audioSyncLook, "The look of the waveforms");
  const [changedLook, setChangedLook] = useState<AudioSyncLook_Serialize | null>(null);
  const [lookError, setLookError] = useState<string | null>(null);
  const lookSave = useRef<number | undefined>(undefined);
  const look = changedLook ?? storedLook.value ?? DEFAULT_LOOK;
  const keepLook = (change: Partial<AudioSyncLook_Serialize>) => {
    const next = { ...look, ...change };
    setChangedLook(next);
    window.clearTimeout(lookSave.current);
    lookSave.current = window.setTimeout(() => {
      unwrap(() => commands.setAudioSyncLook(next), "The look of the waveforms could not be saved")
        .then(() => setLookError(null))
        .catch((e: unknown) => setLookError(messageOf(e)));
    }, LOOK_SAVE_DELAY_MS);
  };
  return { look, keepLook, error: lookError ?? storedLook.error };
}
