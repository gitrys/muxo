import { useState } from "react";
import type { Job_Serialize } from "@/bindings";

/**
 * The tab's jobs `ids` from the backend's list. An ended one stays known here, since the backend
 * keeps only the newest jobs and may drop it from the list later.
 */
export function useOwnJobs(
  jobs: readonly Job_Serialize[],
  ids: readonly number[],
): (id: number | null) => Job_Serialize | undefined {
  const [ended, setEnded] = useState<ReadonlyMap<number, Job_Serialize>>(() => new Map());
  const changed = jobs.filter(
    (j) => ids.includes(j.id) && j.state !== "queued" && j.state !== "running" && ended.get(j.id)?.state !== j.state,
  );
  if (changed.length > 0) {
    setEnded((before) => {
      const next = new Map(before);
      for (const job of changed) next.set(job.id, job);
      return next;
    });
  }
  return (id) => (id === null ? undefined : (jobs.find((j) => j.id === id) ?? ended.get(id)));
}
