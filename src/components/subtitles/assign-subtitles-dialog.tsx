import { useEffect, useState } from "react";
import { LoaderCircle } from "lucide-react";
import { commands, type CodeSpan } from "@/bindings";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import { fileName, MarkedName } from "@/components/season-subtitles-dialog";
import { groupByVideo } from "@/lib/subtitle-batch";
import { cn } from "@/lib/utils";

export type AssignTarget = { path: string; name: string; locked: boolean };

/**
 * Assigns subtitle files to videos of the file list before they are added (D74), like the season
 * dialog (D60) but over all files: each subtitle starts at the one video its name surely names
 * (season and episode, else the title; matched by the backend), the user can change that or
 * leave it out. Language and flags come from the file name as for every added subtitle (D34).
 */
export function AssignSubtitlesDialog({
  subtitles,
  videos: offered,
  onAdd,
  onCancel,
}: {
  subtitles: string[];
  videos: AssignTarget[];
  onAdd: (groups: { path: string; files: string[] }[]) => void;
  onCancel: () => void;
}) {
  // The videos as they were when the dialog opened: the list is rebuilt on every render of the
  // window, which must not start the matching again and drop the user's choices.
  const [videos] = useState(offered);
  // Null while the backend matches; then the video of each subtitle, null: not added.
  const [assignment, setAssignment] = useState<(string | null)[] | null>(null);
  // Where the backend finds the episode code in each name (D86), for marking it.
  const [codes, setCodes] = useState<(CodeSpan | null)[]>([]);

  useEffect(() => {
    let active = true;
    commands
      .episodeCodes(subtitles)
      .then((result) => {
        if (active && result.status === "ok") setCodes(result.data);
      })
      // Without the marks the names are shown plain.
      .catch(() => {});
    return () => {
      active = false;
    };
  }, [subtitles]);

  useEffect(() => {
    let active = true;
    const none = subtitles.map(() => null);
    const usable = (path: string | null) => (path !== null && videos.some((v) => v.path === path && !v.locked) ? path : null);
    commands
      .matchSubtitles(subtitles)
      .then((result) => {
        if (active) setAssignment(result.status === "ok" ? result.data.map(usable) : none);
      })
      .catch(() => {
        if (active) setAssignment(none);
      });
    return () => {
      active = false;
    };
  }, [subtitles, videos]);

  const assigned = assignment === null ? 0 : assignment.filter((path) => path !== null).length;
  const choose = (row: number, value: string) =>
    setAssignment((current) => (current === null ? current : current.map((path, i) => (i === row ? value || null : path))));

  return (
    <Dialog open onOpenChange={(open) => !open && onCancel()}>
      <DialogContent className="flex max-h-[85vh] w-[52rem] max-w-[calc(100vw-2rem)] flex-col gap-3 px-5 pt-4 pb-4">
        <div className="flex flex-col gap-2 pr-8">
          <DialogTitle>Add {subtitles.length === 1 ? "1 subtitle" : `${subtitles.length} subtitles`} to videos</DialogTitle>
          <DialogDescription>
            Each subtitle goes to the video its name names, where that is clear; choose the others or leave them out.
            Language and flags come from the file name – change them in the track table afterwards.
          </DialogDescription>
        </div>
        {assignment === null ? (
          <p role="status" className="flex items-center gap-2 py-4 text-sm text-muted-foreground">
            <LoaderCircle className="h-4 w-4 animate-spin text-primary" aria-hidden />
            Matching the subtitles to the videos…
          </p>
        ) : videos.length === 0 ? (
          <p className="py-4 text-sm text-muted-foreground">
            The file list has no analysed video yet. Add the videos in Main first.
          </p>
        ) : (
          <ul className="flex min-h-0 flex-col divide-y overflow-y-auto rounded-md border" aria-label="Subtitles">
            {subtitles.map((subtitle, row) => {
              const video = assignment[row] ?? null;
              const name = fileName(subtitle);
              return (
                <li key={subtitle} className="flex items-center gap-3 px-3 py-1.5 text-xs">
                  <MarkedName name={name} code={codes[row] ?? null} />
                  <select
                    aria-label={`Video for ${name}`}
                    value={video ?? ""}
                    onChange={(e) => choose(row, e.target.value)}
                    className={cn(
                      "ml-auto h-7 w-80 shrink-0 rounded-md border bg-background px-2 text-xs focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring",
                      video === null && "text-muted-foreground",
                    )}
                  >
                    <option value="">— not added</option>
                    {videos.map((v) => (
                      <option key={v.path} value={v.path} disabled={v.locked}>
                        {v.name}
                        {v.locked ? " (in a remux)" : ""}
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
            onClick={() => assignment !== null && onAdd(groupByVideo(subtitles, assignment))}
          >
            {assigned === 1 ? "Add 1 subtitle" : `Add ${assigned} subtitles`}
          </Button>
        </div>
      </DialogContent>
    </Dialog>
  );
}
