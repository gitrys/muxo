import { open } from "@tauri-apps/plugin-dialog";
import { commands } from "@/bindings";
import { useBackendValue } from "@/hooks/use-backend-value";
import { withItem, type Slot, type SpeechChoice } from "@/lib/audio-sync";
import { type PairFacts } from "@/lib/audio-batch";
import { messageOf } from "@/lib/backend";
import { type SpeechPick } from "./file-slot";
import { type AudioPairs } from "./use-audio-pairs";

/**
 * "Speech from" of the open pair (D144): the subtitles that tell where someone speaks in each file,
 * and which of the two is unfolded (D145).
 */
export function useSpeechPicks(id: number, facts: PairFacts, { patch, setPickError }: AudioPairs): (slot: Slot) => SpeechPick {
  const { speechTracks, speechNow } = facts;
  /** Which "Speech from" is unfolded, kept for the next start (D145); folded in until read. */
  const speechOpen = useBackendValue(commands.speechFromOpen, "Whether “Speech from” is open");

  /** Changes the subtitles chosen for the file in `slot`. */
  function changeSpeech(slot: Slot, change: (choice: SpeechChoice) => SpeechChoice) {
    const now = speechNow[slot];
    if (now !== null) patch(id, (state) => ({ speechChoice: { ...state.speechChoice, [slot]: change(now) } }));
  }

  /** Adds SRT files timed to the file in `slot` to where someone speaks in it. */
  async function addSpeechFiles(slot: Slot) {
    setPickError(null);
    let selected: string | string[] | null;
    try {
      selected = await open({
        multiple: true,
        directory: false,
        title: slot === "reference" ? "Subtitles of the reference" : "Subtitles of the other release",
        filters: [{ name: "SRT subtitles", extensions: ["srt"] }],
      });
    } catch (e: unknown) {
      setPickError(`The dialog could not be opened: ${messageOf(e)}`);
      return;
    }
    if (selected === null) return;
    const paths = typeof selected === "string" ? [selected] : selected;
    changeSpeech(slot, (choice) => ({ ...choice, files: paths.reduce((files, path) => withItem(files, path, true), choice.files) }));
  }

  /** What "Speech from" of `slot` shows and changes. */
  function speechPick(slot: Slot): SpeechPick {
    return {
      options: speechTracks[slot],
      tracks: speechNow[slot]?.tracks ?? [],
      files: speechNow[slot]?.files ?? [],
      onTrack: (id, on) => changeSpeech(slot, (choice) => ({ ...choice, tracks: withItem(choice.tracks, id, on) })),
      onAddFile: () => void addSpeechFiles(slot),
      onRemoveFile: (path) => changeSpeech(slot, (choice) => ({ ...choice, files: withItem(choice.files, path, false) })),
      open: speechOpen.value?.[slot] ?? false,
      openError: speechOpen.error,
      onOpen: (open) => {
        const now = speechOpen.value ?? { reference: false, other: false };
        void speechOpen.save(() => commands.setSpeechFromOpen({ ...now, [slot]: open }));
      },
    };
  }

  return speechPick;
}
