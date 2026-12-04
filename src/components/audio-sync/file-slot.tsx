import { CircleAlert, FolderOpen, LoaderCircle } from "lucide-react";
import { SettingRow, SettingsSection } from "@/components/settings/settings-form";
import { SELECT } from "@/components/sync-dialog";
import { Button } from "@/components/ui/button";
import type { TrackOption } from "@/lib/audio-sync";
import { cn } from "@/lib/utils";

/**
 * One file of the Audio sync tab (D142): the reference or the track to add, with "Choose…" and
 * the choice of its audio track. `next`: the next single drop lands here, which the title says.
 */
export function FileSlot({
  title,
  empty,
  path,
  loading,
  error,
  options,
  track,
  next,
  disabled,
  onPick,
  onTrack,
}: {
  title: string;
  /** The line while no file is chosen. */
  empty: string;
  path: string | null;
  loading: boolean;
  error: string | null;
  options: readonly TrackOption[];
  track: number | null;
  next: boolean;
  /** While a job uses the file: it stays as it is. */
  disabled: boolean;
  onPick: () => void;
  onTrack: (id: number) => void;
}) {
  const readTracks = path !== null && !loading && error === null;
  return (
    <SettingsSection
      title={title}
      actions={next ? <span className="text-2xs text-muted-foreground">The next dropped file goes here</span> : undefined}
    >
      <SettingRow
        name="File"
        hint={
          path === null ? (
            empty
          ) : (
            <span className="font-mono break-all text-foreground select-text">{path}</span>
          )
        }
      >
        <Button size="sm" variant="outline" disabled={disabled} onClick={onPick}>
          <FolderOpen aria-hidden />
          Choose…
        </Button>
      </SettingRow>
      {path !== null && (
        <SettingRow name="Audio track">
          {loading ? (
            <span role="status" className="flex items-center gap-2 text-xs text-muted-foreground">
              <LoaderCircle className="h-3.5 w-3.5 animate-spin text-primary" aria-hidden />
              Reading the tracks…
            </span>
          ) : error !== null ? (
            <span role="alert" className="flex max-w-md items-start gap-1.5 text-xs text-destructive">
              <CircleAlert className="mt-px h-3.5 w-3.5 shrink-0" aria-hidden />
              <span className="select-text">{error}</span>
            </span>
          ) : readTracks && options.length === 0 ? (
            <span role="alert" className="flex items-center gap-1.5 text-xs text-destructive">
              <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
              This file has no audio track.
            </span>
          ) : (
            <select
              aria-label={`Audio track of the ${title.toLowerCase()}`}
              className={cn(SELECT, "w-[26rem] max-w-full")}
              disabled={disabled}
              value={track ?? ""}
              onChange={(event) => onTrack(Number(event.target.value))}
            >
              {options.map((option) => (
                <option key={option.id} value={option.id}>
                  {option.label}
                </option>
              ))}
            </select>
          )}
        </SettingRow>
      )}
    </SettingsSection>
  );
}
