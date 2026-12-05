import { useEffect, useState } from "react";
import { Power } from "lucide-react";
import type { AfterJobs, Server } from "@/bindings";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import type { usePower } from "@/hooks/use-power";
import { useNotice } from "@/hooks/use-notice";
import { afterJobsLabel, countdownTitle, nowLabel, secondsLeft, serverName } from "@/lib/power";

/**
 * The countdown before the action after the jobs (D134) and the server put to sleep first (D162):
 * the backend counts, this shows the seconds and sends "Cancel" (also Esc and the close button) or
 * "… now". A failed action stays as a notice until it is closed or the next countdown starts; so
 * does a choice that could not be saved.
 */
export function PowerCountdown({
  power,
  servers,
}: {
  power: ReturnType<typeof usePower>;
  servers: readonly Server[] | null;
}) {
  const countdown = power.state?.countdown ?? null;
  const afterError = power.state?.afterError ?? null;

  useNotice(
    afterError === null
      ? null
      : { key: `after-jobs:${afterError}`, text: `The action after the jobs failed: ${afterError}`, tone: "warning" },
  );

  // A failed intent from outside the dialog (the footer's menu); the dialog shows its own.
  const failed = countdown === null ? power.error : null;
  useNotice(failed === null ? null : { key: `power:${failed}`, text: failed, tone: "warning" });

  if (countdown === null) return null;
  // A new countdown is a new dialog, so its clock starts fresh.
  return (
    <CountdownDialog
      key={countdown.atMs ?? 0}
      action={countdown.action}
      server={serverName(servers, countdown.server)}
      atMs={countdown.atMs ?? 0}
      power={power}
    />
  );
}

function CountdownDialog({
  action,
  server,
  atMs,
  power,
}: {
  action: AfterJobs;
  /** The name of the server put to sleep first; null for none. */
  server: string | null;
  atMs: number;
  power: ReturnType<typeof usePower>;
}) {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), 250);
    return () => clearInterval(timer);
  }, []);

  const label = afterJobsLabel(action);
  const what =
    server === null ? `“${label}”` : action === "nothing" ? `“Sleep ${server}”` : `“Sleep ${server}”, then “${label}”`;
  return (
    <Dialog open onOpenChange={(open) => !open && void power.cancelAfterJobs()}>
      <DialogContent className="flex w-[26rem] flex-col gap-4 px-5 pt-4 pb-4" aria-describedby="power-countdown-text">
        <div className="flex flex-col gap-2 pr-8">
          <DialogTitle className="flex items-center gap-2 tabular-nums">
            <Power className="h-4 w-4 shrink-0 text-primary" aria-hidden />
            {countdownTitle(action, secondsLeft(atMs, now), server)}
          </DialogTitle>
          <DialogDescription id="power-countdown-text">
            All jobs are done. Muxo does {what} unless you cancel. Choose what comes after the jobs in Settings › Power.
            {server !== null && (
              <span className="mt-2 block text-foreground">
                Make sure nobody else is using {server} and no backup is running on it.
              </span>
            )}
          </DialogDescription>
        </div>
        {power.error && (
          <p role="alert" className="text-xs text-destructive">
            {power.error}
          </p>
        )}
        <div className="flex justify-end gap-2">
          <Button size="sm" variant="outline" disabled={power.busy} onClick={() => void power.afterJobsNow()}>
            {nowLabel(action, server)}
          </Button>
          <Button size="sm" autoFocus disabled={power.busy} onClick={() => void power.cancelAfterJobs()}>
            Cancel
          </Button>
        </div>
      </DialogContent>
    </Dialog>
  );
}
