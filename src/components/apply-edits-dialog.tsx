import { useEffect, useMemo, useState } from "react";
import { ChevronRight, CircleAlert, LoaderCircle } from "lucide-react";
import { commands, type LibraryFile_Serialize } from "@/bindings";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import { applyChoices, selectable, type ApplyChoices } from "@/lib/same-tracks";
import { cn } from "@/lib/utils";

/**
 * Applies the user's changes to one file to other files with the same tracks (D62, issue #7):
 * same kinds, codecs and languages in the same order, as the backend decides. The files that fit
 * start chosen, grouped as in the file list; files in a remux are shown but cannot be chosen; the
 * others are listed collapsed with the reason.
 */
export function ApplyEditsDialog({
  source,
  files,
  isLocked,
  onApply,
  onCancel,
}: {
  source: LibraryFile_Serialize;
  files: LibraryFile_Serialize[];
  isLocked: (file: LibraryFile_Serialize) => boolean;
  onApply: (targets: string[]) => void;
  onCancel: () => void;
}) {
  const changes = source.status.status === "ready" ? source.status.proposal.editCount : 0;
  // Null while the backend compares the tracks.
  const [choices, setChoices] = useState<ApplyChoices | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [chosen, setChosen] = useState<ReadonlySet<string>>(new Set());

  // The comparison is made once when the dialog opens; the file list may change meanwhile, the
  // backend checks each file again when applying.
  const [snapshot] = useState(() => ({ files, isLocked }));
  useEffect(() => {
    let active = true;
    commands
      .sameTracks(source.path)
      .then((result) => {
        if (!active) return;
        if (result.status === "error") {
          setError(result.error.message);
          return;
        }
        const next = applyChoices(snapshot.files, result.data, snapshot.isLocked);
        setChoices(next);
        setChosen(new Set(selectable(next)));
      })
      .catch((e: unknown) => {
        if (active) setError(`Comparing the tracks failed: ${String(e)}`);
      });
    return () => {
      active = false;
    };
  }, [source.path, snapshot]);

  const all = useMemo(() => (choices === null ? [] : selectable(choices)), [choices]);
  const toggle = (path: string, on: boolean) =>
    setChosen((current) => {
      const next = new Set(current);
      if (on) next.add(path);
      else next.delete(path);
      return next;
    });

  return (
    <Dialog open onOpenChange={(open) => !open && onCancel()}>
      <DialogContent keepOnOutsideClick className="flex max-h-[85vh] w-[44rem] max-w-[calc(100vw-2rem)] flex-col gap-3 px-5 pt-4 pb-4">
        <div className="flex flex-col gap-2 pr-8">
          <DialogTitle>
            Apply {changes === 1 ? "1 change" : `${changes} changes`} to files with the same tracks
          </DialogTitle>
          <DialogDescription>
            Files whose tracks match <span className="font-medium text-foreground">{source.name}</span>: the same
            kinds, codecs and languages in the same order. The name of the video track and changes to added
            subtitles stay with this file. Applying replaces the changes made in a file.
          </DialogDescription>
        </div>

        {error !== null && (
          <p role="alert" className="flex items-center gap-2 text-sm">
            <CircleAlert className="h-4 w-4 shrink-0 text-destructive" aria-hidden />
            <span className="select-text">{error}</span>
          </p>
        )}
        {choices === null && error === null && (
          <p role="status" className="flex items-center gap-2 py-4 text-sm text-muted-foreground">
            <LoaderCircle className="h-4 w-4 animate-spin text-primary" aria-hidden />
            Comparing the tracks…
          </p>
        )}

        {choices !== null && (
          <div className="flex min-h-0 flex-col gap-3 overflow-y-auto">
            {choices.groups.length === 0 ? (
              <p className="text-sm text-muted-foreground">No other file in the list has the same tracks.</p>
            ) : (
              <>
                <div className="flex items-center gap-1">
                  <Button
                    size="sm"
                    variant="ghost"
                    className="h-7 px-2 text-xs"
                    disabled={chosen.size === all.length}
                    onClick={() => setChosen(new Set(all))}
                  >
                    Select all
                  </Button>
                  <Button
                    size="sm"
                    variant="ghost"
                    className="h-7 px-2 text-xs"
                    disabled={chosen.size === 0}
                    onClick={() => setChosen(new Set())}
                  >
                    Select none
                  </Button>
                </div>
                {choices.groups.map((group) => (
                  <section key={group.id} aria-label={group.title} className="flex flex-col">
                    <h3 className="pb-1 text-xs font-semibold text-muted-foreground">{group.title}</h3>
                    <ul className="flex flex-col divide-y rounded-md border">
                      {group.rows.map((row) => (
                        <li key={row.path}>
                          <label
                            className={cn(
                              "flex items-center gap-2.5 px-3 py-1.5 text-xs",
                              row.locked ? "opacity-60" : "cursor-pointer hover:bg-accent/60",
                            )}
                            title={row.path}
                          >
                            <input
                              type="checkbox"
                              className="size-4 shrink-0 accent-primary"
                              checked={chosen.has(row.path)}
                              disabled={row.locked}
                              onChange={(event) => toggle(row.path, event.target.checked)}
                            />
                            <span className="min-w-0 truncate">{row.name}</span>
                            {row.locked ? (
                              <span className="ml-auto shrink-0 text-muted-foreground">Being written</span>
                            ) : (
                              row.ownChanges > 0 && (
                                <span className="ml-auto shrink-0 text-warning">
                                  replaces {row.ownChanges === 1 ? "1 change" : `${row.ownChanges} changes`} made there
                                </span>
                              )
                            )}
                          </label>
                        </li>
                      ))}
                    </ul>
                  </section>
                ))}
              </>
            )}
            {choices.different.length > 0 && (
              <details className="group">
                <summary
                  className={cn(
                    "flex cursor-pointer list-none items-center gap-1 rounded-md py-1 text-xs font-medium",
                    "focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring [&::-webkit-details-marker]:hidden",
                  )}
                >
                  <ChevronRight className="h-3.5 w-3.5 transition-transform group-open:rotate-90" aria-hidden />
                  Different tracks ({choices.different.length})
                </summary>
                <ul className="mt-1 flex flex-col divide-y rounded-md border">
                  {choices.different.map((file) => (
                    <li key={file.path} className="flex items-center gap-3 px-3 py-1.5 text-xs" title={file.path}>
                      <span className="min-w-0 truncate">{file.name}</span>
                      <span className="ml-auto shrink-0 text-muted-foreground">{file.reason}</span>
                    </li>
                  ))}
                </ul>
              </details>
            )}
          </div>
        )}

        <div className="mt-1 flex items-center gap-2">
          <span className="text-xs text-muted-foreground tabular-nums" role="status">
            {choices === null || all.length === 0 ? "" : `${chosen.size} of ${all.length} chosen`}
          </span>
          <Button size="sm" variant="outline" className="ml-auto" onClick={onCancel}>
            Cancel
          </Button>
          <Button size="sm" disabled={chosen.size === 0} onClick={() => onApply([...chosen])}>
            {chosen.size === 1 ? "Apply to 1 file" : `Apply to ${chosen.size} files`}
          </Button>
        </div>
      </DialogContent>
    </Dialog>
  );
}
