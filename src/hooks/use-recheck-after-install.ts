import { useEffect, useRef } from "react";
import { JOB_KINDS, type Job_Serialize } from "@/bindings";

/** Checks the tools again whenever a tool installation job newly succeeds. */
export function useRecheckAfterInstall(jobs: Job_Serialize[], check: () => void) {
  const succeeded = jobs
    .filter((job) => job.kind === JOB_KINDS.toolInstall && job.state === "succeeded")
    .map((job) => job.id);
  const key = succeeded.join(",");
  const seen = useRef<Set<number>>(new Set());

  useEffect(() => {
    const ids = key === "" ? [] : key.split(",").map(Number);
    const fresh = ids.some((id) => !seen.current.has(id));
    seen.current = new Set(ids);
    if (fresh) check();
  }, [key, check]);
}
