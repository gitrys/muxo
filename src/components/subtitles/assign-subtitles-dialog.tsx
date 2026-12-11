import { useEffect, useState } from "react";
import { LoaderCircle } from "lucide-react";
import { commands, type CodeSpan } from "@/bindings";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import { fileName, MarkedName } from "@/components/season-subtitles-dialog";
import { canGoWithoutVideo, groupByVideo, NO_VIDEO, withoutVideo } from "@/lib/subtitle-batch";
import { cn } from "@/lib/utils";

export type AssignTarget = { path: string; name: string; locked: boolean };

/**
 * Assigns subtitle files to videos of the file list before they are added (D74), like the season
 * dialog (D60) but over all files: each subtitle starts at the one video its name surely names
 * (season and episode, else the title; matched by the backend), the user can change that or
 * leave it out. Language and flags come from the file name as for every added subtitle (D34).
 * An SRT subtitle can also stay without a video (D116), to remove its HI only; one no video
 * surely fits starts so, and "All without video" sets every SRT subtitle so.
 */
export function AssignSubtitlesDialog({
  subtitles,
  videos: offered,
  onAdd,
  onCancel,
}: {
  subtitles: string[];
  videos: AssignTarget[];
  /** The subtitles per video, and those kept without a video (D116). */
  onAdd: (groups: { path: string; files: string[] }[], loose: string[]) => void;
  onCancel: () => void;
}) {
  // The videos as they were when the dialog opened: the list is rebuilt on every render of the
  // window, which must not start the matching again and drop the user's choices.
  const [videos] = useState(offered);
  // Null while the backend matches; then the video of each subtitle, null: not added, NO_VIDEO:
  // kept without a video (D116).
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
    // What no video surely fits starts without a video if it can (D116), else not added.
    const fallback = (subtitle: string) => (canGoWithoutVideo(subtitle) ? NO_VIDEO : null);
    const none = subtitles.map(fallback);
    const usable = (path: string | null, i: number) =>
      path !== null && videos.some((v) => v.path === path && !v.locked) ? path : fallback(subtitles[i] ?? "");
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
  const loose = assignment === null ? 0 : assignment.filter((path) => path === NO_VIDEO).length;
  const allWithoutVideo = () =>
    setAssignment((current) =>
      current === null ? current : current.map((path, i) => (canGoWithoutVideo(subtitles[i] ?? "") ? NO_VIDEO : path)),
    );
  const choose = (row: number, value: string) =>
    setAssignment((current) => (current === null ? current : current.map((path, i) => (i === row ? value || null : path))));

  return (
    <Dialog open onOpenChange={(open) => !open && onCancel()}>
      <DialogContent keepOnOutsideClick className="flex max-h-[85vh] w-[52rem] max-w-[calc(100vw-2rem)] flex-col gap-3 px-5 pt-4 pb-4">
        <div className="flex flex-col gap-2 pr-8">
          <DialogTitle>Add {subtitles.length === 1 ? "1 subtitle" : `${subtitles.length} subtitles`} to videos</DialogTitle>
          <DialogDescription>
            Each subtitle goes to the video its name names, where that is clear; choose the others, leave them out, or
            keep them without a video to remove their HI only (SRT; the result is saved next to the file as
            “name.no-hi.srt”). Language and flags come from the file name – change them in the track table afterwards.
          </DialogDescription>
        </div>
        {assignment === null ? (
          <p role="status" className="flex items-center gap-2 py-4 text-sm text-muted-foreground">
            <LoaderCircle className="h-4 w-4 animate-spin text-primary" aria-hidden />
            Matching the subtitles to the videos…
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
                    <option
                      value={NO_VIDEO}
                      disabled={!canGoWithoutVideo(subtitle)}
                      title={canGoWithoutVideo(subtitle) ? undefined : "Only SRT subtitles can go without a video."}
                    >
                      — no video (remove HI only){canGoWithoutVideo(subtitle) ? "" : " – SRT only"}
                    </option>
                    {videos.map((v) => (
                      <option key={v.path} value={v.path} disabled={v.locked}>
                        {v.name}
                        {v.locked ? " (being written)" : ""}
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
            {assignment === null
              ? ""
              : `${assigned} of ${subtitles.length} added${loose > 0 ? `, ${loose} without a video` : ""}`}
          </span>
          <Button
            size="sm"
            variant="ghost"
            className="ml-auto"
            disabled={assignment === null || !subtitles.some(canGoWithoutVideo)}
            title="Keep every SRT subtitle without a video, to remove its HI only"
            onClick={allWithoutVideo}
          >
            All without video
          </Button>
          <Button size="sm" variant="outline" onClick={onCancel}>
            Cancel
          </Button>
          <Button
            size="sm"
            disabled={assignment === null || assigned === 0}
            onClick={() =>
              assignment !== null && onAdd(groupByVideo(subtitles, assignment), withoutVideo(subtitles, assignment))
            }
          >
            {assigned === 1 ? "Add 1 subtitle" : `Add ${assigned} subtitles`}
          </Button>
        </div>
      </DialogContent>
    </Dialog>
  );
}
