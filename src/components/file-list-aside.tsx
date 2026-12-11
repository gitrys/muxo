import { useEffect, useState, type ReactNode } from "react";
import { commands, FILE_LIST_WIDTHS } from "@/bindings";
import { ResizeHandle } from "@/components/ui/resize-handle";
import { useBackendValue } from "@/hooks/use-backend-value";
import { showToast } from "@/lib/toasts";
import { cn } from "@/lib/utils";

/**
 * The file list's column beside the track table, as wide as the user drags it (G6, D206): the
 * backend keeps the width within `FILE_LIST_WIDTHS`; narrower leaves the table room, so it does
 * not scroll sideways as soon. Arrows on the handle change it too, Home sets the default.
 */
export function FileListAside({ hidden, children }: { hidden: boolean; children: ReactNode }) {
  const width = useBackendValue(commands.fileListWidth, "The width of the file list");
  const [preview, setPreview] = useState<number | null>(null);
  const { error } = width;
  useEffect(() => {
    if (error !== null) showToast(error, "warning");
  }, [error]);
  const shown = preview ?? width.value ?? FILE_LIST_WIDTHS.default;
  return (
    <aside
      className={cn("relative flex shrink-0 flex-col border-r", hidden && "hidden")}
      style={{ width: shown }}
      aria-label="File list"
    >
      {children}
      <ResizeHandle
        orientation="vertical"
        value={shown}
        min={FILE_LIST_WIDTHS.min}
        max={FILE_LIST_WIDTHS.max}
        defaultValue={FILE_LIST_WIDTHS.default}
        grow={1}
        label="Resize the file list"
        keyboard
        className="absolute top-0 -right-1 bottom-0 z-10"
        onPreview={setPreview}
        onCommit={(next) => {
          setPreview(null);
          void width.save(() => commands.setFileListWidth(next));
        }}
      />
    </aside>
  );
}
