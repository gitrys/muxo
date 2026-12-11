import { useState, type ReactNode } from "react";
import { CircleAlert, TriangleAlert, X } from "lucide-react";
import { CopyButton } from "@/components/copy-button";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

/**
 * A message above the content (library warning, failed action, jobs unavailable), with Copy and a
 * close button that only hides it (ta02 F16, G28, D208). Render it with `key={text}`: a new
 * message, or the same one coming back after it was gone, shows again.
 */
export function AppBanner({
  tone,
  text,
  title,
  action,
}: {
  tone: "warning" | "destructive";
  text: string;
  /** A bold first line, e.g. "Jobs are unavailable"; the text goes below it. */
  title?: string;
  /** A button beside it, e.g. "Show rules". */
  action?: ReactNode;
}) {
  const [closed, setClosed] = useState(false);
  if (closed) return null;
  const Icon = tone === "warning" ? TriangleAlert : CircleAlert;
  return (
    <div
      role="alert"
      className={cn(
        "mx-4 mt-3 flex items-start gap-2.5 rounded-lg border px-3 py-2 text-sm",
        tone === "warning" ? "border-warning bg-warning/10" : "border-destructive bg-destructive/10",
      )}
    >
      <Icon className={cn("mt-0.5 h-4 w-4 shrink-0", tone === "warning" ? "text-warning" : "text-destructive")} aria-hidden />
      {title === undefined ? (
        <span className="min-w-0 flex-1 select-text">{text}</span>
      ) : (
        <span className="flex min-w-0 flex-1 flex-col gap-0.5">
          <span className="font-semibold">{title}</span>
          <span className="select-text text-muted-foreground">{text}</span>
        </span>
      )}
      {action}
      <CopyButton text={text} />
      <Button
        size="icon-sm"
        variant="ghost"
        className="-my-1 shrink-0"
        aria-label="Close the message"
        title="Close the message"
        onClick={() => setClosed(true)}
      >
        <X aria-hidden />
      </Button>
    </div>
  );
}
