import { useId } from "react";
import { ChevronRight, CircleAlert, FileText, FolderOpen, LoaderCircle, Plus, X } from "lucide-react";
import { fileName } from "@/components/season-subtitles-dialog";
import { SettingRow, SettingsSection } from "@/components/settings/settings-form";
import { SELECT } from "@/components/sync-dialog";
import { Button } from "@/components/ui/button";
import { speechSummary, type SpeechOption, type TrackOption } from "@/lib/audio-sync";
import { cn } from "@/lib/utils";

/** The subtitles that tell where someone speaks in the file (D144), and changing them. */
export type SpeechPick = {
  options: readonly SpeechOption[];
  tracks: readonly number[];
  files: readonly string[];
  onTrack: (id: number, on: boolean) => void;
  onAddFile: () => void;
  onRemoveFile: (path: string) => void;
  /** Unfolded; kept for the next start (D145). */
  open: boolean;
  /** Folding in or out could not be read or saved. */
  openError: string | null;
  onOpen: (open: boolean) => void;
};

/**
 * "Speech from": the file's subtitle tracks to tick, and SRT files timed to it. It folds in and
 * out (D145); folded in, it says what is chosen.
 */
function SpeechFrom({ title, speech, disabled }: { title: string; speech: SpeechPick; disabled: boolean }) {
  const bodyId = useId();
  return (
    <div data-setting="Speech from" className="flex flex-col gap-2 py-3">
      <div className="flex min-w-0 flex-col gap-0.5">
        <button
          type="button"
          aria-expanded={speech.open}
          aria-controls={bodyId}
          title={speech.open ? "Collapse" : "Expand"}
          onClick={() => speech.onOpen(!speech.open)}
          className="-mx-1 flex min-w-0 items-center gap-1.5 self-start rounded-md px-1 text-left text-sm font-medium hover:text-foreground/80 focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring"
        >
          <ChevronRight
            className={cn("h-4 w-4 shrink-0 motion-safe:transition-transform", speech.open && "rotate-90")}
            aria-hidden
          />
          Speech from
          {!speech.open && (
            <span className="min-w-0 truncate text-xs font-normal text-muted-foreground">
              · {speechSummary(speech.options, speech.tracks, speech.files)}
            </span>
          )}
        </button>
        {speech.open && (
          <span className="pl-5.5 text-xs text-muted-foreground">
            Subtitles on this file's time that show where someone speaks in the waveforms.
          </span>
        )}
        {speech.openError !== null && (
          <span role="alert" className="flex items-start gap-1.5 pl-5.5 text-xs text-destructive">
            <CircleAlert className="mt-px h-3.5 w-3.5 shrink-0" aria-hidden />
            <span className="select-text">{speech.openError}</span>
          </span>
        )}
      </div>
      <div id={bodyId} hidden={!speech.open} className="flex flex-col gap-1.5 pl-5.5">
        {speech.options.length === 0 && speech.files.length === 0 && (
          <span className="text-xs text-muted-foreground">This file has no subtitle tracks; add an SRT file.</span>
        )}
        {speech.options.map((option) => (
          <label
            key={option.id}
            className={cn("flex items-start gap-2 text-sm", option.blocked !== null && "opacity-60")}
          >
            <input
              type="checkbox"
              className="mt-1 h-3.5 w-3.5 accent-primary"
              checked={option.blocked === null && speech.tracks.includes(option.id)}
              disabled={disabled || option.blocked !== null}
              onChange={(event) => speech.onTrack(option.id, event.target.checked)}
            />
            <span className="flex min-w-0 flex-col">
              <span>Subtitle {option.label}</span>
              {option.blocked !== null && <span className="text-xs text-muted-foreground">{option.blocked}</span>}
            </span>
          </label>
        ))}
        {speech.files.map((path) => (
          <span key={path} className="flex min-w-0 items-center gap-2 text-sm" title={path}>
            <FileText className="h-3.5 w-3.5 shrink-0 text-muted-foreground" aria-hidden />
            <span className="min-w-0 truncate font-mono text-xs select-text">{fileName(path)}</span>
            <Button
              size="sm"
              variant="ghost"
              className="h-6 w-6 shrink-0 p-0"
              disabled={disabled}
              aria-label={`Remove ${fileName(path)} from the speech of the ${title.toLowerCase()}`}
              onClick={() => speech.onRemoveFile(path)}
            >
              <X aria-hidden />
            </Button>
          </span>
        ))}
        <div>
          <Button size="sm" variant="outline" className="h-7 px-2 text-xs" disabled={disabled} onClick={speech.onAddFile}>
            <Plus aria-hidden />
            Add file…
          </Button>
        </div>
      </div>
    </div>
  );
}

/**
 * One file of the Audio sync tab (D142): the reference or the track to add, with "Choose…", the
 * choice of its audio track, and the subtitles that tell where someone speaks in it (D144). `next`: the next single drop lands here, which the title says.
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
  speech,
  onPick,
  onTrack,
  followAll,
  compact = false,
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
  speech: SpeechPick;
  onPick: () => void;
  onTrack: (id: number) => void;
  /**
   * In an episode of the list (D152): the track follows the choice for all episodes unless one is
   * chosen here; `kindMissing`: the file has no track of the kind chosen for all.
   */
  followAll?: { on: boolean; kindMissing: boolean; onFollow: () => void };
  /** In the narrow settings beside the waves (D175): each control below its name. */
  compact?: boolean;
}) {
  const readTracks = path !== null && !loading && error === null;
  return (
    <SettingsSection
      title={title}
      actions={next ? <span className="text-2xs text-muted-foreground">The next dropped file goes here</span> : undefined}
    >
      <SettingRow
        name="File"
        stacked={compact}
        hint={
          path === null ? (
            empty
          ) : (
            <span className="font-mono break-all text-foreground select-text">{path}</span>
          )
        }
      >
        <Button size="sm" variant="outline" className={cn(compact && "self-start")} disabled={disabled} onClick={onPick}>
          <FolderOpen aria-hidden />
          Choose…
        </Button>
      </SettingRow>
      {path !== null && (
        <SettingRow name="Audio track" stacked={compact}>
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
            <span className="flex flex-col gap-1">
              <select
                aria-label={`Audio track of the ${title.toLowerCase()}`}
                className={cn(SELECT, "w-[26rem] max-w-full")}
                disabled={disabled}
                value={followAll?.on ? "all" : (track ?? "")}
                onChange={(event) =>
                  event.target.value === "all" ? followAll?.onFollow() : onTrack(Number(event.target.value))
                }
              >
                {followAll !== undefined && (
                  <option value="all">
                    As for all episodes ({options.find((option) => option.id === track)?.label ?? "none"})
                  </option>
                )}
                {options.map((option) => (
                  <option key={option.id} value={option.id}>
                    {option.label}
                  </option>
                ))}
              </select>
              {followAll?.on && followAll.kindMissing && (
                <span className="text-xs text-warning">No track of the kind chosen for all here; the default is used.</span>
              )}
            </span>
          )}
        </SettingRow>
      )}
      {readTracks && <SpeechFrom title={title} speech={speech} disabled={disabled} />}
    </SettingsSection>
  );
}
