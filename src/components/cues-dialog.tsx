import { useMemo, useState } from "react";
import type { Track_Serialize } from "@/bindings";
import { CuesLoading } from "@/components/cues-loading";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import { useTrackCues } from "@/hooks/use-track-cues";
import { filterCues } from "@/lib/removed-segments";

const HEAD = "sticky top-0 border-b bg-card px-2 py-2 text-left text-2xs font-semibold uppercase tracking-wider text-muted-foreground";

/** The track as the table names it: number, language and name. */
export function trackLabel(track: Pick<Track_Serialize, "id" | "language" | "name">): string {
  const parts = [`Subtitle track ${track.id}`, track.language, track.name && `“${track.name}”`];
  return parts.filter(Boolean).join(" · ");
}

/**
 * The cues of one subtitle track (D97), to check whether Muxo took it for forced, SDH or
 * commentary rightly: number, time and text, with a filter. Reading them: `useTrackCues`.
 */
export function CuesDialog({
  path,
  fileName,
  track,
  onClose,
}: {
  path: string;
  fileName: string;
  track: Track_Serialize;
  onClose: () => void;
}) {
  const loading = useTrackCues(path, track.id);
  const [filter, setFilter] = useState("");
  const cues = loading.state.kind === "ready" ? loading.state.cues : null;
  const shown = useMemo(() => filterCues(cues ?? [], filter), [cues, filter]);

  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="flex h-[42rem] max-h-[85vh] w-[52rem] max-w-[calc(100vw-2rem)] flex-col gap-3 px-5 pt-4 pb-4">
        <div className="flex flex-col gap-2 pr-8">
          <DialogTitle>Cues</DialogTitle>
          <DialogDescription>
            {trackLabel(track)} of <span className="font-mono text-2xs select-text">{fileName}</span>
            {cues !== null && ` · ${cues.length} cues`}
          </DialogDescription>
          {cues !== null && (
            <input
              type="search"
              value={filter}
              onChange={(e) => setFilter(e.target.value)}
              placeholder="Filter by text, time or number…"
              aria-label="Filter the cues"
              className="h-8 rounded-md border bg-background px-2 text-sm focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring"
            />
          )}
        </div>
        {cues === null ? (
          // Fills the space the table will take while asking.
          <div className="flex-1">
            <CuesLoading loading={loading} />
          </div>
        ) : cues.length === 0 ? (
          <p className="flex flex-1 items-center justify-center text-sm text-muted-foreground">The track has no cues.</p>
        ) : (
          <div className="min-h-0 flex-1 overflow-auto rounded-md border">
            <table className="w-full table-fixed text-xs">
              <colgroup>
                <col className="w-14" />
                <col className="w-28" />
                <col />
              </colgroup>
              <thead>
                <tr>
                  <th className={HEAD}>#</th>
                  <th className={HEAD}>Time</th>
                  <th className={HEAD}>Text</th>
                </tr>
              </thead>
              <tbody>
                {shown.map((cue) => (
                  <tr key={cue.index} className="border-b align-top hover:bg-muted/50">
                    <td className="px-2 py-1.5 tabular-nums text-muted-foreground">{cue.index}</td>
                    <td className="px-2 py-1.5 font-mono text-2xs whitespace-nowrap">{cue.start}</td>
                    <td className="px-2 py-1.5 break-words whitespace-pre-wrap select-text">{cue.text}</td>
                  </tr>
                ))}
                {shown.length === 0 && (
                  <tr>
                    <td colSpan={3} className="px-3 py-6 text-center text-sm text-muted-foreground">
                      No cue matches the filter.
                    </td>
                  </tr>
                )}
              </tbody>
            </table>
          </div>
        )}
      </DialogContent>
    </Dialog>
  );
}
