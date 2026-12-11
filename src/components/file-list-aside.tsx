import { useEffect, useState, type ReactNode } from "react";
import { commands, FILE_LIST_WIDTHS } from "@/bindings";
import { ResizeHandle } from "@/components/ui/resize-handle";
import { useBackendValue } from "@/hooks/use-backend-value";
import { messageOf, unwrap } from "@/lib/backend";
import { showToast } from "@/lib/toasts";

const WIDTH_EVENT = "muxo:file-list-width";
import { cn } from "@/lib/utils";

/**
 * The file list's column beside the track table, as wide as the user drags it (G6, D206): the
 * backend keeps the width within `FILE_LIST_WIDTHS`; narrower leaves the table room, so it does
 * not scroll sideways as soon. Arrows on the handle change it too, Home sets the default. The
 * file list of Online subtitles takes the same width (G27, D208): both are "the file list".
 */
export function FileListAside({
  hidden = false,
  label = "File list",
  children,
}: {
  hidden?: boolean;
  label?: string;
  children: ReactNode;
}) {
  const width = useBackendValue(commands.fileListWidth, "The width of the file list");
  const [preview, setPreview] = useState<number | null>(null);
  const { error } = width;
  useEffect(() => {
    if (error !== null) showToast(error, "warning");
  }, [error]);
  // The other list follows a width saved here (both stay mounted, one hidden).
  const { replace } = width;
  useEffect(() => {
    const follow = (e: Event) => replace((e as CustomEvent<number>).detail);
    window.addEventListener(WIDTH_EVENT, follow);
    return () => window.removeEventListener(WIDTH_EVENT, follow);
  }, [replace]);
  const shown = preview ?? width.value ?? FILE_LIST_WIDTHS.default;
  return (
    <aside
      className={cn("relative flex shrink-0 flex-col border-r", hidden && "hidden")}
      style={{ width: shown }}
      aria-label={label}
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
          void unwrap(() => commands.setFileListWidth(next), "The width of the file list could not be saved")
            .then((kept) => window.dispatchEvent(new CustomEvent(WIDTH_EVENT, { detail: kept })))
            .catch((e: unknown) => showToast(messageOf(e), "warning"));
        }}
      />
    </aside>
  );
}
