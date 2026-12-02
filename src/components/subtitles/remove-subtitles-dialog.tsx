import { NameList } from "@/components/name-list";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import { removeQuestion } from "@/lib/subtitle-batch";

/** A subtitle the question is about: its file and the video it is added to (null: none, D116). */
export type RemovedSubtitle = { key: string; fileName: string; videoName: string | null };

/**
 * Asks before added subtitles leave their video or the list (D116, D117), in the Subtitles tab
 * and at the track in Main (D118); only while Settings › Appearance › Ask before removing is on.
 */
export function RemoveSubtitlesDialog({
  subtitles,
  onConfirm,
  onClose,
}: {
  subtitles: RemovedSubtitle[];
  onConfirm: () => void;
  onClose: () => void;
}) {
  const question = removeQuestion(subtitles);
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
            variant="destructive"
            onClick={() => {
              onConfirm();
              onClose();
            }}
          >
            {subtitles.length === 1 ? "Remove" : `Remove ${subtitles.length}`}
          </Button>
        </div>
      </DialogContent>
    </Dialog>
  );
}
