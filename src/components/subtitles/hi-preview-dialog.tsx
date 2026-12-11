import { useEffect, useState } from "react";
import { CircleAlert, Eraser, LoaderCircle, Settings } from "lucide-react";
import { commands, type HiPreview_Serialize } from "@/bindings";
import { Button } from "@/components/ui/button";
import { blockedProps } from "@/lib/blocked";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import { useDelayed } from "@/hooks/use-delayed";
import { removedSegments } from "@/lib/removed-segments";
import type { BatchRow } from "@/lib/subtitle-batch";

const HEAD = "sticky top-0 border-b bg-card px-2 py-2 text-left text-2xs font-semibold uppercase tracking-wider text-muted-foreground";

/**
 * What the HI removal with the current rules would change in one added subtitle (D75, as the old
 * app's preview): only the changed cues, the removed parts struck through, the text after, and
 * whether the cue is left out. "Remove HI now" queues the row with HI only.
 */
export function HiPreviewDialog({
  row,
  canRemove,
  onRemove,
  onOpenRules,
  onClose,
}: {
  row: BatchRow;
  /** Why "Remove HI now" is not possible (busy, in a remux), else null. */
  canRemove: string | null;
  onRemove: () => void;
  onOpenRules: () => void;
  onClose: () => void;
}) {
  const [preview, setPreview] = useState<HiPreview_Serialize | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    commands
      .hiPreviewOf(row.path, row.trackId)
      .then((result) => {
        if (!active) return;
        if (result.status === "ok") setPreview(result.data);
        else setError(result.error.message);
      })
      .catch((e: unknown) => active && setError(`The preview could not be made: ${String(e)}`));
    return () => {
      active = false;
    };
  }, [row.path, row.trackId]);

  const slow = useDelayed(preview === null && error === null);
  const changes = preview?.changes ?? [];
  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="flex h-[42rem] max-h-[85vh] w-[60rem] max-w-[calc(100vw-2rem)] flex-col gap-3 px-5 pt-4 pb-4">
        <div className="flex flex-col gap-2 pr-8">
          <DialogTitle>Remove HI preview</DialogTitle>
          <DialogDescription>
            <span className="font-mono text-2xs select-text">{row.fileName}</span>
            {row.videoName === null ? " (no video)" : ` of ${row.videoName}`}
            {preview !== null &&
              (changes.length === 0
                ? ` · The current rules change none of its ${preview.total} cues.`
                : ` · ${changes.length} of ${preview.total} cues change.`)}
          </DialogDescription>
        </div>
        {error !== null ? (
          <p role="alert" className="flex items-center gap-2 text-sm text-destructive">
            <CircleAlert className="h-4 w-4 shrink-0" aria-hidden />
            <span className="select-text">{error}</span>
          </p>
        ) : preview === null ? (
          // Fills the space the table will take, so the buttons stay at the bottom while loading.
          <div className="flex-1">
            {slow && (
              <p role="status" className="flex items-center gap-2 py-4 text-sm text-muted-foreground">
                <LoaderCircle className="h-4 w-4 animate-spin text-primary" aria-hidden />
                Reading the cues…
              </p>
            )}
          </div>
        ) : changes.length === 0 ? (
          <p className="flex flex-1 flex-col items-center justify-center gap-2 px-4 py-10 text-center text-sm text-muted-foreground">
            Nothing to remove with the current rules.
          </p>
        ) : (
          <div className="min-h-0 flex-1 overflow-auto rounded-md border">
            <table className="w-full table-fixed text-xs">
              <colgroup>
                <col className="w-12" />
                <col className="w-28" />
                <col />
                <col />
                <col className="w-24" />
              </colgroup>
              <thead>
                <tr>
                  <th className={HEAD}>#</th>
                  <th className={HEAD}>Time</th>
                  <th className={HEAD}>Before</th>
                  <th className={HEAD}>After</th>
                  <th className={HEAD}>
                    <span title="Cues left empty or with music only, as Settings › Subtitle files › After removal says">
                      Cue
                    </span>
                  </th>
                </tr>
              </thead>
              <tbody>
                {changes.map((change) => (
                  <tr key={change.index} className="border-b align-top hover:bg-muted/50">
                    <td className="px-2 py-1.5 tabular-nums text-muted-foreground">{change.index}</td>
                    <td className="px-2 py-1.5 font-mono text-2xs whitespace-nowrap">{change.start}</td>
                    <td className="px-2 py-1.5 break-words whitespace-pre-wrap select-text">
                      {removedSegments(change.before, change.after).map((segment, i) =>
                        segment.removed ? (
                          <del key={i} className="rounded-sm bg-destructive/15 px-0.5 text-destructive" title="Removed">
                            {segment.text}
                          </del>
                        ) : (
                          <span key={i}>{segment.text}</span>
                        ),
                      )}
                    </td>
                    <td className="px-2 py-1.5 break-words whitespace-pre-wrap select-text">
                      {change.after.trim() === "" ? <span className="italic text-muted-foreground">empty</span> : change.after}
                    </td>
                    <td className="px-2 py-1.5">
                      {change.dropped === null ? (
                        <span className="text-muted-foreground">kept</span>
                      ) : (
                        <span className="rounded-pill bg-warning/15 px-2 py-px text-2xs text-warning">
                          {change.dropped === "empty" ? "left out (empty)" : "left out (music)"}
                        </span>
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
        <div className="mt-1 flex items-center gap-2">
          <Button size="sm" variant="ghost" onClick={onOpenRules}>
            <Settings aria-hidden />
            Rules…
          </Button>
          <Button size="sm" variant="outline" className="ml-auto" autoFocus onClick={onClose}>
            Close
          </Button>
          <Button
            size="sm"
            {...blockedProps(
              canRemove ?? (changes.length === 0 ? "Nothing to remove" : null),
              "Remove HI now",
              "Queues this subtitle with Remove HI only",
              "default",
            )}
            onClick={() => {
              if (canRemove === null && changes.length > 0) onRemove();
            }}
          >
            <Eraser aria-hidden />
            Remove HI now
          </Button>
        </div>
      </DialogContent>
    </Dialog>
  );
}
