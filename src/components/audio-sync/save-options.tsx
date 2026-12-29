import { FolderOpen } from "lucide-react";
import { type MergeTarget, type PitchMode, type StretchFormat } from "@/bindings";
import { SegmentedControl } from "@/components/settings/settings-form";
import { Button } from "@/components/ui/button";
import { type FolderChoice } from "@/lib/audio-sync";
import { type Shared } from "@/lib/audio-batch";
import { SELECT } from "@/components/sync-dialog";
import { cn } from "@/lib/utils";
import { type SaveTarget } from "./use-save-target";

/** How a track at another speed is stretched (D174): the same for every row, in an episode and in the list. */
export function StretchChoice({
  shared,
  disabled,
  onShared,
}: {
  shared: Shared;
  disabled: boolean;
  onShared: (next: Shared) => void;
}) {
  return (
    <>
      <SegmentedControl<PitchMode>
        label="Pitch of a stretched track"
        value={shared.pitch}
        disabled={disabled}
        options={[
          {
            value: "resample",
            label: "Resample",
            title: "Speed and pitch change together: undoes the PAL speed-up, which raised the pitch. Right for most releases.",
          },
          {
            value: "keepPitch",
            label: "Keep pitch",
            title: "Only the speed changes (Rubber Band): for a release whose pitch was already corrected. Play hears it resampled; the timing is the same.",
          },
        ]}
        onChange={(pitch) => onShared({ ...shared, pitch })}
      />
      <label className="flex items-center gap-1.5 text-xs text-muted-foreground" title="Stretching re-encodes the track">
        Format
        <select
          aria-label="Format of a stretched track"
          className={cn(SELECT, "h-7 w-auto text-xs")}
          disabled={disabled}
          value={shared.format}
          onChange={(event) => onShared({ ...shared, format: event.target.value as StretchFormat })}
        >
          <option value="flac">FLAC (lossless)</option>
          <option value="ac3">AC-3</option>
          <option value="opus">Opus</option>
        </select>
      </label>
    </>
  );
}

/** "Save as" and the folder of a new file: the same for every row, in an episode and in the list (D151). */
export function SaveAs({
  save,
  shown,
  blocked,
  disabled,
  nearFile,
  onTarget,
  onError,
}: {
  save: SaveTarget;
  /** The target that counts here; why the reference cannot be replaced, if so. */
  shown: MergeTarget;
  blocked: string | null;
  disabled: boolean;
  /** Where the dialog for the output folder starts. */
  nearFile: string | null;
  onTarget: () => void;
  /** A dialog that did not open; `null` when a new one is asked for. */
  onError: (message: string | null) => void;
}) {
  return (
    <>
      <SegmentedControl
        label="Save as"
        value={shown}
        disabled={disabled}
        options={[
          { value: "newFile", label: "New file" },
          {
            value: "replaceSource",
            label: "Replace source",
            disabled: blocked !== null,
            title: blocked ?? undefined,
          },
        ]}
        onChange={(value) => {
          save.setTarget(value);
          onTarget();
        }}
      />
      {shown === "newFile" && (
        <div className="flex flex-wrap items-center gap-2">
          <SegmentedControl<FolderChoice>
            label="Folder of the new file"
            // A chosen folder shows as chosen only once there is one.
            value={save.folder?.kind ?? "chosen"}
            disabled={disabled}
            options={[
              {
                value: "outputFolder",
                label: "Output folder",
                title: save.outputDir === null ? "Choose the output folder (also used by Remux)" : save.outputDir,
              },
              { value: "besideReference", label: "Beside the reference" },
              { value: "chosen", label: "Other folder…" },
            ]}
            onChange={(value) => {
              if (value === "chosen" && save.chosenFolder === null) void save.pickFolder(onError);
              else if (value === "outputFolder" && save.outputDir === null) void save.pickOutputFolder(nearFile);
              else save.setFolderChoice(value);
            }}
          />
          {save.folderChoice === "chosen" && (
            <Button size="sm" variant="outline" className="h-7 px-2 text-xs" disabled={disabled} onClick={() => void save.pickFolder(onError)}>
              <FolderOpen aria-hidden />
              Choose…
            </Button>
          )}
        </div>
      )}
    </>
  );
}
