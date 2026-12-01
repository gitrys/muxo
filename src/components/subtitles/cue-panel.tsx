import { useEffect, useMemo, useState } from "react";
import { CircleAlert, ListOrdered, LoaderCircle, PanelRightClose, PanelRightOpen, Play } from "lucide-react";
import { commands, type CueRow, type VisualLines_Serialize } from "@/bindings";
import { Button } from "@/components/ui/button";
import { useDelayed } from "@/hooks/use-delayed";
import { filterCues } from "@/lib/removed-segments";
import type { BatchRow } from "@/lib/subtitle-batch";
import { defaultLine, type SceneKey } from "@/lib/visual-sync";
import { cn } from "@/lib/utils";

/** One line of a cue, cut to a sensible length (the whole text is in the tooltip). */
function oneLine(text: string, max = 140): string {
  const line = text.replace(/\s+/g, " ").trim();
  return line.length <= max ? line : `${line.slice(0, max - 1)}…`;
}

/** Why the cues of `row` cannot be shown, else null. */
function noCues(row: BatchRow | null): string | null {
  if (row === null) return "Click a subtitle to see its cues.";
  if (row.missing) return "Muxo's copy of this subtitle is missing.";
  if (!row.srt) return "Muxo shows the cues of SRT subtitles only.";
  return null;
}

/** The cue list folded in (D75): a narrow rail at the right, as the folder sidebar's at the left. */
export function CueRail({ onShow }: { onShow: () => void }) {
  return (
    <nav aria-label="Cues (folded in)" className="flex w-11 shrink-0 flex-col items-center gap-1 border-l bg-card py-2">
      <Button variant="ghost" size="icon-sm" onClick={onShow} aria-label="Show cues" title="Show cues">
        <PanelRightOpen />
      </Button>
    </nav>
  );
}

/**
 * The cues of the current added subtitle (D75, inventory 7.8, as the old app's cue window), at the
 * right of the Subtitles tab: it follows the row clicked last and stays open until folded in.
 * Filter by text, time or number; the play button, a double-click or Enter plays the film in mpv from that cue, in
 * the one mpv Muxo keeps for it. Read again when the copy changed (`version`, e.g. after HI
 * removal or a sync). Keyed by the row, so a new row starts with an empty filter.
 */
export function CuePanel({
  row,
  audio,
  version,
  playBlocked,
  onHide,
  pick,
}: {
  /** While Visual sync is open (D105): the scenes' lines (null: their default line) and picking one. */
  pick?: {
    a: number | null;
    b: number | null;
    lines: VisualLines_Serialize;
    onPick: (which: SceneKey, cue: CueRow) => void;
  };
  row: BatchRow | null;
  /** The audio track of the row (column "Audio", D100); null: the file's default. */
  audio: number | null;
  version: string;
  /** Why playing does not work (mpv missing), else null. */
  playBlocked: string | null;
  onHide: () => void;
}) {
  const [cues, setCues] = useState<CueRow[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [filter, setFilter] = useState("");
  const [chosen, setChosen] = useState<number | null>(null);
  const unavailable = noCues(row);
  // Read again only when another subtitle is shown or its copy changed, not on every new row object.
  const path = row?.path ?? null;
  const trackId = row?.trackId ?? null;

  useEffect(() => {
    if (path === null || trackId === null || unavailable !== null) return;
    let active = true;
    commands
      .subtitleCues(path, trackId)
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
  }, [path, trackId, unavailable, version]);

  const loading = unavailable === null && cues === null && error === null;
  const slow = useDelayed(loading);
  const shown = useMemo(() => filterCues(cues ?? [], filter), [cues, filter]);
  // The scenes' default lines (setting "Visual sync", D105 addendum).
  const firstIndex = pick === undefined ? null : (defaultLine(cues ?? [], "a", pick.lines)?.index ?? null);
  const lastIndex = pick === undefined ? null : (defaultLine(cues ?? [], "b", pick.lines)?.index ?? null);

  function play(cue: CueRow) {
    setChosen(cue.index);
    if (row === null || playBlocked !== null) return;
    setError(null);
    void commands
      .playSubtitleAt({ path: row.path, trackId: row.trackId, audioTrackId: audio }, cue.startMs)
      .then((result) => result.status === "error" && setError(result.error.message))
      .catch((e: unknown) => setError(`mpv could not be started: ${String(e)}`));
  }

  return (
    <aside aria-label={row === null ? "Cues" : `Cues of ${row.fileName}`} className="flex w-96 shrink-0 flex-col border-l bg-card">
      <div className="flex shrink-0 flex-col gap-1.5 border-b px-3 py-2">
        <div className="flex items-center gap-2">
          <h2 className="min-w-0 flex-1 truncate text-sm font-semibold" title={row?.fileName}>
            {row?.fileName ?? "Cues"}
          </h2>
          <Button variant="ghost" size="icon-sm" className="shrink-0" aria-label="Hide cues" title="Hide cues" onClick={onHide}>
            <PanelRightClose />
          </Button>
        </div>
        {row !== null && unavailable === null && (
          <>
            <p className="truncate text-xs text-muted-foreground" title={row.videoName}>
              {row.videoName}
            </p>
            <p className="text-xs text-muted-foreground tabular-nums">
              {/* A no-break space keeps the line's height while loading, so the filter does not move. */}
              {cues !== null ? `${cues.length} cues · play button or double-click plays from a cue` : slow ? "Reading…" : " "}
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
          </>
        )}
        {error !== null && (
          <p role="alert" className="flex items-start gap-1.5 text-xs text-destructive">
            <CircleAlert className="mt-0.5 h-3.5 w-3.5 shrink-0" aria-hidden />
            <span className="select-text">{error}</span>
          </p>
        )}
      </div>
      {unavailable !== null ? (
        <p className="flex flex-1 flex-col items-center justify-center gap-2 px-4 py-10 text-center text-sm text-muted-foreground">
          <ListOrdered className="h-8 w-8" aria-hidden />
          {unavailable}
        </p>
      ) : loading ? (
        slow && (
          <p role="status" className="flex items-center gap-2 px-3 py-4 text-sm text-muted-foreground">
            <LoaderCircle className="h-4 w-4 animate-spin text-primary" aria-hidden />
            Reading the cues…
          </p>
        )
      ) : (
        <ul className="min-h-0 flex-1 overflow-y-auto py-1" aria-label="Cues">
          {shown.map((cue) => (
            // Row and play button are siblings: a button may not hold another one.
            <li key={cue.index} className={cn("group flex items-start hover:bg-muted/50", chosen === cue.index && "bg-primary/10")}>
              <button
                type="button"
                className="flex min-w-0 flex-1 items-start gap-2 py-1 pl-3 text-left text-xs focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring"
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
              </button>
              {pick !== undefined &&
                (["a", "b"] as const).map((which) => {
                  const chosenLine = which === "a" ? (pick.a ?? firstIndex) : (pick.b ?? lastIndex);
                  const isLine = chosenLine === cue.index;
                  const letter = which.toUpperCase();
                  return (
                    <button
                      key={which}
                      type="button"
                      aria-pressed={isLine}
                      aria-label={`Cue ${cue.index} as scene ${letter}`}
                      title={isLine ? `The line of scene ${letter}` : `Make this the line of scene ${letter}`}
                      onClick={() => pick.onPick(which, cue)}
                      className={cn(
                        "ml-0.5 flex h-5 w-5 shrink-0 items-center justify-center self-start rounded-sm text-2xs font-semibold focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring",
                        isLine
                          ? "bg-primary text-primary-foreground"
                          : "text-muted-foreground/60 hover:bg-muted hover:text-foreground group-hover:text-muted-foreground",
                      )}
                    >
                      {letter}
                    </button>
                  );
                })}
              <button
                type="button"
                className={cn(
                  "mr-1.5 ml-1 flex h-5 w-5 shrink-0 items-center justify-center self-start rounded-sm text-muted-foreground/60 hover:bg-muted hover:text-foreground focus-visible:text-foreground focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring disabled:pointer-events-none disabled:opacity-40",
                  "group-hover:text-muted-foreground",
                  chosen === cue.index && "text-foreground",
                )}
                aria-label={`Play from cue ${cue.index}`}
                title={playBlocked ?? "Play from here"}
                disabled={playBlocked !== null}
                onClick={() => play(cue)}
              >
                <Play className="h-3 w-3" aria-hidden />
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
