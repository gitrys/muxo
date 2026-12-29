import type { ReactNode } from "react";
import { CircleAlert } from "lucide-react";
import { CopyButton } from "@/components/copy-button";
import { cn } from "@/lib/utils";

/**
 * An error under or beside what failed: symbol and text in the error colour, announced to screen
 * readers; the text can always be selected and copied. A box over the content is `AppBanner`, a
 * message in the corner a toast.
 */
export function ErrorLine({
  message,
  size = "xs",
  copy = false,
  oneLine = false,
  id,
  className,
  children,
}: {
  message: string;
  /** `sm` where the text around it is `text-sm`. */
  size?: "xs" | "sm";
  /** With "Copy" at the end, for messages worth a report. */
  copy?: boolean;
  /** Where the place has a fixed height: cut off, the whole text as tooltip. */
  oneLine?: boolean;
  /** For `aria-describedby` of the field it belongs to. */
  id?: string;
  className?: string;
  /** A button after the text ("Try again"). */
  children?: ReactNode;
}) {
  return (
    // A span, so it may stand inside a hint (which is a paragraph) as well.
    <span
      id={id}
      role="alert"
      className={cn(
        "flex min-w-0 items-start gap-1.5 text-destructive",
        size === "sm" ? "text-sm" : "text-xs",
        className,
      )}
    >
      <CircleAlert className={cn("shrink-0", size === "sm" ? "mt-0.5 h-4 w-4" : "mt-px h-3.5 w-3.5")} aria-hidden />
      <span
        className={cn("min-w-0 flex-1 select-text", oneLine ? "truncate" : "break-words")}
        title={oneLine ? message : undefined}
      >
        {message}
      </span>
      {children}
      {copy && <CopyButton text={message} />}
    </span>
  );
}
