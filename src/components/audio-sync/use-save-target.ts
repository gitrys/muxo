import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { type MergeTarget, type NewFileFolder } from "@/bindings";
import { newFileFolder, type FolderChoice } from "@/lib/audio-sync";
import { messageOf } from "@/lib/backend";

/** Where the tracks added go (D142, D151): the same for every row, in an episode and in the list. */
export type SaveTarget = {
  target: MergeTarget;
  setTarget: (target: MergeTarget) => void;
  /** The folder of a new file (D142 addendum); the one chosen stays while Muxo runs. */
  folderChoice: FolderChoice;
  setFolderChoice: (choice: FolderChoice) => void;
  chosenFolder: string | null;
  /** The output folder of the settings; `null`: none is set. */
  outputDir: string | null;
  /** The folder as "Add track" sends it; `null` while none is chosen. */
  folder: NewFileFolder | null;
  /** Asks for the folder of a new file; it is used once one was chosen. */
  pickFolder: (showError: (message: string | null) => void) => Promise<void>;
  /**
   * "Output folder" while none is set: asks for it here instead of pointing elsewhere (it is chosen
   * in Main's bottom bar otherwise); it then counts for Remux too. Cancelled, the choice stays.
   */
  pickOutputFolder: (nearFile: string | null) => Promise<void>;
};

export function useSaveTarget(
  outputDir: string | null,
  onChooseOutputDir: (nearFile: string | null) => Promise<string | null>,
): SaveTarget {
  const [target, setTarget] = useState<MergeTarget>("newFile");
  const [folderChoice, setFolderChoice] = useState<FolderChoice>("outputFolder");
  const [chosenFolder, setChosenFolder] = useState<string | null>(null);

  async function pickFolder(showError: (message: string | null) => void) {
    showError(null);
    let selected: string | string[] | null;
    try {
      selected = await open({
        directory: true,
        multiple: false,
        title: "Choose the folder for the new file",
        defaultPath: chosenFolder ?? undefined,
      });
    } catch (e: unknown) {
      showError(`The dialog could not be opened: ${messageOf(e)}`);
      return;
    }
    if (typeof selected !== "string") return;
    setChosenFolder(selected);
    setFolderChoice("chosen");
  }

  async function pickOutputFolder(nearFile: string | null) {
    if ((await onChooseOutputDir(nearFile)) !== null) setFolderChoice("outputFolder");
  }

  return {
    target,
    setTarget,
    folderChoice,
    setFolderChoice,
    chosenFolder,
    outputDir,
    folder: newFileFolder(folderChoice, outputDir, chosenFolder),
    pickFolder,
    pickOutputFolder,
  };
}
