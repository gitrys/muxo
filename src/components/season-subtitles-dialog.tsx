import { useEffect, useState } from "react";
import { LoaderCircle } from "lucide-react";
import { commands, type CodeSpan } from "@/bindings";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import { byEpisode, episodeCodeParts, initialAssignment, type Season } from "@/lib/season-subtitles";
import { cn } from "@/lib/utils";

/** The last part of a path, also of one inside an archive (D59). */
export function fileName(path: string): string {
  return path.split(/[\\/]/).pop() ?? path;
}

/** A name with its episode code marked, so subtitle and episode are easy to match (old app). */
export function MarkedName({ name, code }: { name: string; code: CodeSpan | null }) {
  return (
    <span className="min-w-0 truncate" title={name}>
      {episodeCodeParts(name, code).map((part, i) =>
        part.code ? (
          <span key={i} className="mx-px rounded-sm bg-primary/15 px-1 font-mono font-semibold text-primary">
            {part.text}
          </span>
        ) : (
          <span key={i}>{part.text}</span>
        ),
      )}
    </span>
  );
}

/**
 * Adds several subtitles to the episodes of a season at once (D60, issue #6), as the old app's
 * dialog did: each subtitle starts at the episode its name names (season and episode, matched by
 * the backend), the user can change that or leave one out, "Add" gives each episode its subtitles.
 * Language and flags come from the file name as for every added subtitle (D34); they are changed
 * in the track table afterwards, not here.
 * `title` and `description`: another heading and note, for a SubDL pack (D169 addendum).
 */
export function SeasonSubtitlesDialog({
  season,
  subtitles,
  title,
  description,
  onAdd,
  onCancel,
}: {
  season: Season;
  subtitles: string[];
  title?: string;
  description?: string;
  onAdd: (groups: { path: string; files: string[] }[]) => void;
  onCancel: () => void;
}) {
  // Null while the backend matches; then the episode index of each subtitle, null: not added.
  const [assignment, setAssignment] = useState<(number | null)[] | null>(null);
  // Where the backend found the episode code in each name (D86), for marking it.
  const [codes, setCodes] = useState<(CodeSpan | null)[]>([]);

  useEffect(() => {
    let active = true;
    const none = subtitles.map(() => null);
    commands
      .matchEpisodes(
        subtitles,
        season.episodes.map((e) => e.path),
      )
      .then((result) => {
        if (!active) return;
        const matches = result.status === "ok" ? result.data : [];
        setCodes(matches.map((m) => m.code));
        setAssignment(
          initialAssignment(
            result.status === "ok" ? matches.map((m) => m.episode) : none,
            season.episodes,
          ),
        );
      })
      .catch(() => {
        if (active) setAssignment(none);
      });
    return () => {
      active = false;
    };
  }, [season, subtitles]);

  const assigned = assignment === null ? 0 : assignment.filter((index) => index !== null).length;
  const choose = (row: number, value: string) =>
    setAssignment((current) =>
      current === null ? current : current.map((index, i) => (i === row ? (value === "" ? null : Number(value)) : index)),
    );

  return (
    <Dialog open onOpenChange={(open) => !open && onCancel()}>
      <DialogContent keepOnOutsideClick className="flex max-h-[85vh] w-[44rem] max-w-[calc(100vw-2rem)] flex-col gap-3 px-5 pt-4 pb-4">
        <div className="flex flex-col gap-2 pr-8">
          <DialogTitle>{title ?? `Add subtitles to ${season.title}`}</DialogTitle>
          <DialogDescription>
            {description ??
              "Each subtitle goes to the episode its name names; change it where needed. Language and flags come from the file name, as for every added subtitle – change them in the track table afterwards."}
          </DialogDescription>
        </div>
        {assignment === null ? (
          <p role="status" className="flex items-center gap-2 py-4 text-sm text-muted-foreground">
            <LoaderCircle className="h-4 w-4 animate-spin text-primary" aria-hidden />
            Matching the subtitles to the episodes…
          </p>
        ) : (
          <ul className="flex min-h-0 flex-col divide-y overflow-y-auto rounded-md border" aria-label="Subtitles">
            {subtitles.map((subtitle, row) => {
              const index = assignment[row] ?? null;
              const name = fileName(subtitle);
              return (
                <li key={subtitle} className="flex items-center gap-3 px-3 py-1.5 text-xs">
                  <MarkedName name={name} code={codes[row] ?? null} />
                  <select
                    aria-label={`Episode for ${name}`}
                    value={index === null ? "" : String(index)}
                    onChange={(e) => choose(row, e.target.value)}
                    className={cn(
                      "ml-auto h-7 w-64 shrink-0 rounded-md border bg-background px-2 text-xs focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring",
                      index === null && "text-muted-foreground",
                    )}
                  >
                    <option value="">— not added</option>
                    {season.episodes.map((episode, i) => (
                      <option key={episode.path} value={String(i)} disabled={episode.locked}>
                        {episode.label}
                        {episode.locked ? " (being written)" : ""}
                      </option>
                    ))}
                  </select>
                </li>
              );
            })}
          </ul>
        )}
        <div className="mt-1 flex items-center gap-2">
          <span className="text-xs text-muted-foreground tabular-nums" role="status">
            {assignment === null ? "" : `${assigned} of ${subtitles.length} assigned`}
          </span>
          <Button size="sm" variant="outline" className="ml-auto" onClick={onCancel}>
            Cancel
          </Button>
          <Button
            size="sm"
            disabled={assignment === null || assigned === 0}
            onClick={() => assignment !== null && onAdd(byEpisode(subtitles, assignment, season.episodes))}
          >
            {assigned === 1 ? "Add 1 subtitle" : `Add ${assigned} subtitles`}
          </Button>
        </div>
      </DialogContent>
    </Dialog>
  );
}
