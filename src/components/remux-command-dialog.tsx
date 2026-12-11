import { useEffect, useState } from "react";
import { CircleAlert, TriangleAlert } from "lucide-react";
import { commands, type RemuxCommand } from "@/bindings";
import { CopyButton } from "@/components/copy-button";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import { messageOf, unwrap } from "@/lib/backend";

/**
 * The dry run of a remux (D90, Inventar 6.9): the mkvmerge command "Remux" would run for the file
 * now, to look at and copy. The backend makes it with the same checks as the remux; nothing runs.
 */
export function RemuxCommandDialog({ path, name, onClose }: { path: string; name: string; onClose: () => void }) {
  const [command, setCommand] = useState<RemuxCommand | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    unwrap(() => commands.remuxCommand(path), "The mkvmerge command could not be made")
      .then((data) => {
        if (active) setCommand(data);
      })
      .catch((e: unknown) => {
        if (active) setError(messageOf(e));
      });
    return () => {
      active = false;
    };
  }, [path]);

  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="flex max-h-[85vh] w-[48rem] max-w-[calc(100vw-2rem)] flex-col gap-3 px-5 pt-4 pb-4">
        <DialogTitle>mkvmerge command</DialogTitle>
        <DialogDescription>
          What “Remux” would run for <span className="font-semibold text-foreground">{name}</span> now. Nothing is run or
          written.
        </DialogDescription>
        {error !== null ? (
          <p role="alert" className="flex items-start gap-1.5 text-sm text-destructive">
            <CircleAlert className="mt-0.5 h-4 w-4 shrink-0" aria-hidden />
            <span className="select-text">{error}</span>
          </p>
        ) : command === null ? (
          <p className="text-sm text-muted-foreground" role="status">
            Making the command…
          </p>
        ) : (
          <>
            <pre
              aria-label="mkvmerge command"
              className="min-h-0 overflow-y-auto rounded-md border bg-muted px-3 py-2 font-mono text-xs whitespace-pre-wrap break-all select-text"
            >
              {command.line}
            </pre>
            {command.line.includes('"') && (
              // A name with “"” splits differently in Windows PowerShell 5.1: a prepared name could
              // then pass mkvmerge its own options (audit ta08 H1, H3, D212).
              <p role="alert" className="flex items-start gap-1.5 text-xs text-warning">
                <TriangleAlert className="mt-0.5 h-3.5 w-3.5 shrink-0" aria-hidden />
                <span>
                  A name in this line contains “"”. In Windows PowerShell 5.1 the line falls apart into other arguments
                  for mkvmerge; paste it only in PowerShell 7 or bash.
                </span>
              </p>
            )}
            <p className="text-xs text-muted-foreground">
              Writes <span className="select-text break-all text-foreground">{command.output}</span>. The remux itself writes
              a “.partial.mkv” in the same folder first and gives it this name when mkvmerge has finished. Quoted for the
              system’s shell (PowerShell on Windows, bash on Linux); the line does not work in cmd.exe, and a “"” in a track
              name needs PowerShell 7.
            </p>
          </>
        )}
        <div className="flex items-center justify-end gap-2">
          {command !== null && <CopyButton text={command.line} label="Copy the command" />}
          <Button size="sm" variant="outline" onClick={onClose}>
            Close
          </Button>
        </div>
      </DialogContent>
    </Dialog>
  );
}
