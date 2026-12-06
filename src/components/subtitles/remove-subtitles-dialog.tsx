import { NameList } from "@/components/name-list";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import { removeQuestion, restoreQuestion } from "@/lib/subtitle-batch";

/** A subtitle the question is about: its file and the video it is added to (null: none, D116). */
export type RemovedSubtitle = { key: string; fileName: string; videoName: string | null };

/**
 * Asks before added subtitles leave their video or the list (D116, D117), in the Subtitles tab
 * and at the track in Main (D118); only while Settings › Appearance › Ask before removing is on.
 * "Restore original" for several subtitles asks with it too, with its own question and a button
 * that is not red (`restore`).
 */
export function RemoveSubtitlesDialog({
  subtitles,
  restore = false,
  onConfirm,
  onClose,
}: {
  subtitles: RemovedSubtitle[];
  /** Asks before restoring the originals (D103) instead of removing. */
  restore?: boolean;
  onConfirm: () => void;
  onClose: () => void;
}) {
  const question = restore ? restoreQuestion(subtitles) : removeQuestion(subtitles);
  const verb = restore ? "Restore" : "Remove";
  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="flex w-[30rem] max-w-[calc(100vw-2rem)] flex-col gap-3 px-5 pt-4 pb-4">
        <div className="flex flex-col gap-2 pr-8">
          <DialogTitle>{question.title}</DialogTitle>
          <DialogDescription>{question.description}</DialogDescription>
        </div>
        {subtitles.length > 1 && <NameList names={subtitles.map((s) => ({ key: s.key, name: s.fileName }))} />}
        <div className="mt-1 flex items-center justify-end gap-2">
          <Button size="sm" variant="outline" autoFocus onClick={onClose}>
            Cancel
          </Button>
          <Button
            size="sm"
            variant={restore ? "default" : "destructive"}
            onClick={() => {
              onConfirm();
              onClose();
            }}
          >
            {subtitles.length === 1 ? verb : `${verb} ${subtitles.length}`}
          </Button>
        </div>
      </DialogContent>
    </Dialog>
  );
}
