import { LoaderCircle, RotateCcw, X } from "lucide-react";
import { ErrorLine } from "@/components/error-line";
import { Button } from "@/components/ui/button";
import { useDelayed } from "@/hooks/use-delayed";
import type { useTrackCues } from "@/hooks/use-track-cues";

/**
 * Reading a track's cues while they are not there (D97, D159): the job's progress with Cancel,
 * why it failed with "Read again", or after a moment "Reading the cues…". `what` names the
 * track when there are two ("Track A: ").
 */
export function CuesLoading({ loading, what = "" }: { loading: ReturnType<typeof useTrackCues>; what?: string }) {
  const { state, again, cancel, cancelError } = loading;
  const slow = useDelayed(state.kind === "asking");
  if (state.kind === "failed")
    return (
      <div className="flex flex-col items-start gap-3">
        <ErrorLine message={`${what}${state.message}`} size="sm" />
        {state.again && (
          <Button variant="outline" size="sm" onClick={again}>
            <RotateCcw aria-hidden />
            Read again
          </Button>
        )}
      </div>
    );
  if (state.kind === "reading")
    return (
      <div className="flex flex-col items-start gap-3">
        <p role="status" className="flex items-center gap-2 text-sm text-muted-foreground">
          <LoaderCircle className="h-4 w-4 animate-spin text-primary" aria-hidden />
          {what}
          {state.message ?? "Waiting to read the whole file for the subtitle…"}
        </p>
        <Button variant="outline" size="sm" onClick={cancel}>
          <X aria-hidden />
          Cancel
        </Button>
        {cancelError !== null && <ErrorLine message={cancelError} />}
      </div>
    );
  if (state.kind === "asking" && slow)
    return (
      <p role="status" className="flex items-center gap-2 py-4 text-sm text-muted-foreground">
        <LoaderCircle className="h-4 w-4 animate-spin text-primary" aria-hidden />
        {what}
        Reading the cues…
      </p>
    );
  return null;
}
