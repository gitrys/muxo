import { useEffect, useState } from "react";
import { Check, Copy } from "lucide-react";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

/**
 * Copies a message to the clipboard (Inventar 11.6, D33), e.g. an error to paste into a report.
 * Says "Copied" for a moment, or "Copy failed" when the clipboard refuses.
 */
export function CopyButton({
  text,
  label = "Copy the message",
  className,
  iconOnly = false,
}: {
  text: string;
  /** The button's accessible name while idle; it should say what is copied. */
  label?: string;
  className?: string;
  /** Only the icon, for tight rows such as the bottom bar (D125); the words stay for screen readers. */
  iconOnly?: boolean;
}) {
  const [state, setState] = useState<"idle" | "copied" | "failed">("idle");

  useEffect(() => {
    if (state === "idle") return;
    const timer = setTimeout(() => setState("idle"), 2000);
    return () => clearTimeout(timer);
  }, [state]);

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(text);
      setState("copied");
    } catch {
      setState("failed");
    }
  };

  const word = state === "copied" ? "Copied" : state === "failed" ? "Copy failed" : "Copy";
  return (
    <Button
      size="sm"
      variant="ghost"
      className={cn("-my-1 h-7 shrink-0 px-2 text-xs", className)}
      aria-label={state === "idle" ? label : undefined}
      title={iconOnly ? (state === "idle" ? label : word) : undefined}
      onClick={() => void copy()}
    >
      {state === "copied" ? <Check aria-hidden /> : <Copy aria-hidden />}
      <span aria-live="polite" className={cn(iconOnly && "sr-only")}>
        {word}
      </span>
    </Button>
  );
}
