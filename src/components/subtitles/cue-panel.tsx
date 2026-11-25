import { useEffect, useMemo, useState } from "react";
import { CircleAlert, LoaderCircle, Play, X } from "lucide-react";
import { commands, type CueRow } from "@/bindings";
import { Button } from "@/components/ui/button";
import { useDelayed } from "@/hooks/use-delayed";
import { filterCues } from "@/lib/removed-segments";
import type { BatchRow } from "@/lib/subtitle-batch";
import { cn } from "@/lib/utils";

/** One line of a cue, cut to a sensible length (the whole text is in the tooltip). */
function oneLine(text: string, max = 140): string {
  const line = text.replace(/\s+/g, " ").trim();
  return line.length <= max ? line : `${line.slice(0, max - 1)}…`;
}

/**
 * The cues of one added subtitle (D71, inventory 7.8, as the old app's cue window), at the right
 * of the Subtitles tab and not modal: filter by text, time or number; double-click or Enter plays
 * the film in mpv from that cue, in the one mpv Muxo keeps for it. Read again when the copy
 * changed (`version`, e.g. after HI removal or a sync).
 */
export function CuePanel({
  row,
  version,
  playBlocked,
  onClose,
}: {
  row: BatchRow;
  version: string;
  /** Why playing does not work (mpv missing), else null. */
  playBlocked: string | null;
  onClose: () => void;
}) {
  const [cues, setCues] = useState<CueRow[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [filter, setFilter] = useState("");
  const [chosen, setChosen] = useState<number | null>(null);

  useEffect(() => {
    let active = true;
    commands
      .subtitleCues(row.path, row.trackId)
      .then((result) => {
        if (!active) return;
        if (result.status === "ok") {
          setCues(result.data);
          setError(null);
        } else setError(result.error.message);
      })
      .catch((e: unknown) => active && setError(`The cues could not be read: ${String(e)}`));
    return () => {
      active = false;
    };
  }, [row.path, row.trackId, version]);

  const slow = useDelayed(cues === null && error === null);
  const shown = useMemo(() => filterCues(cues ?? [], filter), [cues, filter]);

  function play(cue: CueRow) {
    setChosen(cue.index);
    if (playBlocked !== null) return;
    setError(null);
    void commands
      .playSubtitleAt(row.path, row.trackId, cue.startMs)
      .then((result) => result.status === "error" && setError(result.error.message))
      .catch((e: unknown) => setError(`mpv could not be started: ${String(e)}`));
  }

  return (
    <aside
      aria-label={`Cues of ${row.fileName}`}
      className="flex w-96 shrink-0 flex-col border-l bg-card"
      onKeyDown={(e) => {
        if (e.key === "Escape") {
          e.stopPropagation();
          onClose();
        }
      }}
    >
      <div className="flex shrink-0 flex-col gap-1.5 border-b px-3 py-2">
        <div className="flex items-center gap-2">
          <h2 className="min-w-0 flex-1 truncate text-sm font-semibold" title={row.fileName}>
            {row.fileName}
          </h2>
          <Button size="sm" variant="ghost" className="h-7 w-7 p-0" aria-label="Close the cue list" title="Close (Esc)" onClick={onClose}>
            <X aria-hidden />
          </Button>
        </div>
        <p className="truncate text-xs text-muted-foreground" title={row.videoName}>
          {row.videoName}
        </p>
        <p className="text-xs text-muted-foreground tabular-nums">
          {/* A no-break space keeps the line's height while loading, so the filter does not move. */}
          {cues !== null ? `${cues.length} cues · double-click to play from a cue` : slow ? "Reading…" : " "}
        </p>
        <input
          type="search"
          value={filter}
          onChange={(e) => setFilter(e.target.value)}
          placeholder="Filter by text, time or number…"
          aria-label="Filter the cues"
          className="h-8 rounded-md border bg-background px-2 text-sm focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring"
        />
        {playBlocked !== null && <p className="text-xs text-warning">{playBlocked}</p>}
        {error !== null && (
          <p role="alert" className="flex items-start gap-1.5 text-xs text-destructive">
            <CircleAlert className="mt-0.5 h-3.5 w-3.5 shrink-0" aria-hidden />
            <span className="select-text">{error}</span>
          </p>
        )}
      </div>
      {cues === null && error === null ? (
        slow && (
          <p role="status" className="flex items-center gap-2 px-3 py-4 text-sm text-muted-foreground">
            <LoaderCircle className="h-4 w-4 animate-spin text-primary" aria-hidden />
            Reading the cues…
          </p>
        )
      ) : (
        <ul className="min-h-0 flex-1 overflow-y-auto py-1" aria-label="Cues">
          {shown.map((cue) => (
            <li key={cue.index}>
              <button
                type="button"
                className={cn(
                  "group flex w-full items-start gap-2 px-3 py-1 text-left text-xs hover:bg-muted/50 focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring",
                  chosen === cue.index && "bg-primary/10",
                )}
                title={`${cue.text}\n\nDouble-click or Enter: play from here`}
                onClick={() => setChosen(cue.index)}
                onDoubleClick={() => play(cue)}
                onKeyDown={(e) => {
                  if (e.key === "Enter") {
                    e.preventDefault();
                    play(cue);
                  }
                }}
              >
                <span className="w-8 shrink-0 text-right tabular-nums text-muted-foreground">{cue.index}</span>
                <span className="w-20 shrink-0 font-mono text-2xs leading-4">{cue.start}</span>
                <span className="min-w-0 flex-1">{oneLine(cue.text)}</span>
                <Play className="mt-0.5 h-3 w-3 shrink-0 text-muted-foreground opacity-0 group-hover:opacity-100" aria-hidden />
              </button>
            </li>
          ))}
          {cues !== null && shown.length === 0 && (
            <li className="px-3 py-6 text-center text-sm text-muted-foreground">No cue matches the filter.</li>
          )}
        </ul>
      )}
    </aside>
  );
}
