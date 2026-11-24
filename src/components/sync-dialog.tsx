import { useEffect, useState } from "react";
import { CircleAlert, Info, LoaderCircle } from "lucide-react";
import { commands, type EngineInfo_Serialize, type LibraryFile_Serialize } from "@/bindings";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import { audioChoices, defaultAudio } from "@/lib/subtitle-sync";
import { cn } from "@/lib/utils";

const SELECT =
  "h-8 w-full rounded-md border bg-background px-2 text-sm focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-50";

/**
 * Syncs an added subtitle to an audio track of its file (D68): the audio track (the first kept one
 * to start with) and the engine (the one from the settings to start with; one that is not
 * installed shows why). The engine's options come from Settings › Subtitle files.
 */
export function SyncDialog({
  file,
  trackId,
  subtitleName,
  onStart,
  onCancel,
}: {
  file: LibraryFile_Serialize;
  trackId: number;
  subtitleName: string;
  onStart: (audioTrackId: number, engine: string) => void;
  onCancel: () => void;
}) {
  const choices = audioChoices(file);
  const [audio, setAudio] = useState<number | null>(() => defaultAudio(choices));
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
  const blocked = chosen?.missing ?? (audio === null ? "The file has no audio track." : null);

  return (
    <Dialog open onOpenChange={(open) => !open && onCancel()}>
      <DialogContent className="flex w-[34rem] max-w-[calc(100vw-2rem)] flex-col gap-4 px-5 pt-4 pb-4">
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
              {engines?.map((e) => (
                <option key={e.id} value={e.id}>
                  {e.name}
                  {e.missing === null ? "" : " (not installed)"}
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
        {(error ?? blocked) && (
          <p role="alert" className={cn("flex items-start gap-1.5 text-xs", error ? "text-destructive" : "text-warning")}>
            <CircleAlert className="mt-0.5 h-3.5 w-3.5 shrink-0" aria-hidden />
            {error ?? blocked}
          </p>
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
