import { ArrowLeft } from "lucide-react";
import { Button } from "@/components/ui/button";

/** Where "Back to …" leads after a link was followed (D74): its name and the way there. */
export type BackTarget = { name: string; onBack: () => void };

/**
 * "Back to …" above a part of the app a link opened (D54 addendum, D74), the same as the mouse's
 * back button; shown only while there is somewhere to go back to.
 */
export function BackButton({ back, className }: { back: BackTarget; className?: string }) {
  return (
    <Button
      size="sm"
      variant="ghost"
      className={className}
      title="Back to where this link came from (also the mouse's back button)"
      onClick={back.onBack}
    >
      <ArrowLeft aria-hidden />
      Back to {back.name}
    </Button>
  );
}
