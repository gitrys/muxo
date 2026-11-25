import { ArrowLeft } from "lucide-react";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

/** Where "Back to …" leads after a link was followed (D80): its name and the way there. */
export type BackTarget = { name: string; onBack: () => void };

/**
 * "Back to …" in the head row of a part of the app a link opened (D54 addendum, D80), the same as
 * the mouse's back button; shown only while there is somewhere to go back to. A long name is cut
 * short, the tooltip has it whole, so the button never pushes the row wider.
 */
export function BackButton({ back, className }: { back: BackTarget; className?: string }) {
  return (
    <Button
      size="sm"
      variant="ghost"
      className={cn("max-w-56 shrink-0", className)}
      title={`Back to ${back.name} (also the mouse's back button)`}
      onClick={back.onBack}
    >
      <ArrowLeft aria-hidden />
      <span className="truncate">Back to {back.name}</span>
    </Button>
  );
}
