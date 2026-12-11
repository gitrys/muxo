import { useEffect, useState } from "react";
import { CircleAlert, Info, LoaderCircle, SlidersHorizontal, Wrench } from "lucide-react";
import { commands, type EngineInfo_Serialize, type LibraryFile_Serialize, type ToolPackage } from "@/bindings";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import { MoreEnginesLink } from "@/components/settings/sync-settings";
import { audioChoices, engineChoices, engineLabel } from "@/lib/subtitle-sync";
import { cn } from "@/lib/utils";

export const SELECT =
  "h-8 w-full rounded-md border bg-background px-2 text-sm focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-50";

/**
 * Syncs an added subtitle to an audio track of its file (D68): the audio track (one in the
 * subtitle's language, else the first kept one, to start with; D120) and the engine (the one from the settings to start with; one that is not
 * installed shows why, with a link to it in the Tools view). Only installed engines are listed,
 * with a link to the others in Tools (D111). The engine's options come from Settings › Subtitle
 * files, linked below the engine (D80).
 */
export function SyncDialog({
  file,
  trackId,
  subtitleName,
  onStart,
  onCancel,
  onShowTool,
  onOpenOptions,
}: {
  file: LibraryFile_Serialize;
  trackId: number;
  subtitleName: string;
  onStart: (audioTrackId: number, engine: string) => void;
  onCancel: () => void;
  /** Closes the dialog and shows the engine's package in the Tools view. */
  onShowTool: (tool: ToolPackage) => void;
  /** Closes the dialog and opens the engine options in the settings. */
  onOpenOptions: () => void;
}) {
  const choices = audioChoices(file);
  // The backend says which track a sync of this subtitle takes when none is chosen (D85, D120).
  const [audio, setAudio] = useState<number | null>(
    () => file.facts.subtitles.find((s) => s.track === trackId)?.syncAudio ?? null,
  );
  const [engines, setEngines] = useState<EngineInfo_Serialize[] | null>(null);
  const [engine, setEngine] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    void Promise.all([commands.syncEngines(), commands.syncSettings()])
      .then(([list, settings]) => {
        if (!active) return;
        if (list.status === "error") return setError(list.error.message);
        setEngines(list.data);
        const preferred = settings.status === "ok" ? settings.data.engine : null;
        const ready = list.data.filter((e) => e.missing === null);
        setEngine((ready.find((e) => e.id === preferred) ?? ready[0] ?? list.data[0])?.id ?? null);
      })
      .catch((e: unknown) => {
        if (active) setError(`The sync engines could not be read: ${String(e)}`);
      });
    return () => {
      active = false;
    };
  }, []);

  const chosen = engines?.find((e) => e.id === engine) ?? null;
  const { listed, more } = engineChoices(engines ?? [], engine);
  const blocked = chosen?.missing ?? (audio === null ? "The file has no audio track." : null);

  return (
    <Dialog open onOpenChange={(open) => !open && onCancel()}>
      <DialogContent keepOnOutsideClick className="flex w-[34rem] max-w-[calc(100vw-2rem)] flex-col gap-4 px-5 pt-4 pb-4">
        <div className="flex flex-col gap-2 pr-8">
          <DialogTitle>Sync {subtitleName} to the audio</DialogTitle>
          <DialogDescription>
            The engine moves the cues to where they are spoken in the chosen audio track. Muxo&apos;s copy of the
            subtitle is replaced; your own file stays as it is.
          </DialogDescription>
        </div>
        <label className="flex flex-col gap-1 text-xs font-medium">
          Audio track
          <select
            className={SELECT}
            value={audio === null ? "" : String(audio)}
            onChange={(event) => setAudio(Number(event.target.value))}
            disabled={choices.length === 0}
          >
            {choices.map((choice) => (
              <option key={choice.id} value={String(choice.id)}>
                {choice.label}
              </option>
            ))}
          </select>
        </label>
        <label className="flex flex-col gap-1 text-xs font-medium">
          Engine
          {engines === null && error === null ? (
            <span className="flex items-center gap-2 text-muted-foreground">
              <LoaderCircle className="h-3.5 w-3.5 animate-spin" aria-hidden />
              Reading…
            </span>
          ) : (
            <select
              className={SELECT}
              value={engine ?? ""}
              onChange={(event) => setEngine(event.target.value)}
              disabled={engines === null}
            >
              {listed.map((e) => (
                <option key={e.id} value={e.id}>
                  {engineLabel(e, false)}
                </option>
              ))}
            </select>
          )}
        </label>
        {chosen?.notes.map((note) => (
          <p key={note} className="flex items-start gap-1.5 text-xs text-muted-foreground">
            <Info className="mt-0.5 h-3.5 w-3.5 shrink-0" aria-hidden />
            {note}
          </p>
        ))}
        <Button size="sm" variant="link" className="-mt-2 h-auto self-start px-0 text-xs" onClick={onOpenOptions}>
          <SlidersHorizontal aria-hidden />
          Engine options…
        </Button>
        <MoreEnginesLink more={more} onShowTool={onShowTool} className="-mt-3" />
        {(error ?? blocked) && (
          <div role="alert" className={cn("flex items-start gap-1.5 text-xs", error ? "text-destructive" : "text-warning")}>
            <CircleAlert className="mt-0.5 h-3.5 w-3.5 shrink-0" aria-hidden />
            <span className="min-w-0 flex-1">{error ?? blocked}</span>
            {error === null && chosen?.missing && (
              <Button
                size="sm"
                variant="outline"
                className="-my-1 h-7 shrink-0 px-2 text-xs"
                onClick={() => onShowTool(chosen.package)}
              >
                <Wrench aria-hidden />
                Show in Tools
              </Button>
            )}
          </div>
        )}
        <div className="mt-1 flex items-center justify-end gap-2">
          <Button size="sm" variant="outline" onClick={onCancel}>
            Cancel
          </Button>
          <Button
            size="sm"
            disabled={blocked !== null || error !== null || engine === null || audio === null}
            onClick={() => audio !== null && engine !== null && onStart(audio, engine)}
          >
            Sync
          </Button>
        </div>
        <span className="sr-only">Subtitle track {trackId}</span>
      </DialogContent>
    </Dialog>
  );
}
