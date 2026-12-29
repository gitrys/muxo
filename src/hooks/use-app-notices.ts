import { useCallback } from "react";
import { useJobs } from "@/hooks/use-jobs";
import { useLibrary } from "@/hooks/use-library";
import { useFinishAttention } from "@/hooks/use-finish-attention";
import { useJobFailed } from "@/hooks/use-job-failed";
import { useNotice } from "@/hooks/use-notice";
import { useWork } from "@/hooks/use-work";
import { useTmdb } from "@/hooks/use-tmdb";
import { useTools } from "@/hooks/use-tools";
import { TMDB_KEY, toolCard } from "@/lib/navigation";
import { newUnnamedText } from "@/lib/seen-values";
import { analysisStoppedNotice, tmdbStoppedNotice } from "@/lib/activity";
import type { Navigation } from "@/hooks/use-navigation";

/** The notices of the window (D38), each while its reason stands. */
export function useAppNotices({
  library,
  tmdb,
  jobs,
  work,
  tools,
  nav,
}: {
  library: ReturnType<typeof useLibrary>;
  tmdb: ReturnType<typeof useTmdb>;
  jobs: ReturnType<typeof useJobs>;
  work: ReturnType<typeof useWork>;
  tools: ReturnType<typeof useTools>;
  nav: Navigation;
}) {
  const { files } = library;
  const { jump } = nav;
  // Notices instead of banners, so nothing above the list moves (D38). Each goes by itself once
  // its reason is gone; closed by hand, it comes back only with a new occurrence.
  // Channel counts and subtitle codecs an analysis found for the first time without a name (D46):
  // "Add names" opens the table they belong in; the boxes there list every one seen.
  const newUnnamedNotice = newUnnamedText(library.newUnnamed);
  const unnamedChannelsFirst = library.newUnnamed.some((v) => v.kind === "channels");
  useNotice(
    newUnnamedNotice === null
      ? null
      : {
          key: `unnamed-${library.newUnnamed.map((v) => `${v.kind}:${v.value}`).join(",")}`,
          text: newUnnamedNotice,
          tone: "info",
          action: {
            label: "Add names",
            run: () => {
              jump({
                tab: "settings",
                page: unnamedChannelsFirst ? "track-names" : "duplicates",
                anchor: unnamedChannelsFirst ? "channel-names" : "subtitle-formats",
              });
              library.dismissNewUnnamed();
            },
          },
        },
  );
  useNotice(
    tmdb.status?.state === "none" && files.length > 0
      ? {
          key: "tmdb-key",
          text: "Muxo can look up the original language of films and series on TMDB. It needs your own free API key.",
          tone: "info",
          action: { label: "Add a key", run: () => jump({ tab: "settings", page: "tmdb", anchor: TMDB_KEY }) },
        }
      : null,
  );
  // Failures also as a toast, besides their card in the center (D193 addendum); successes not.
  const { retryJob: sendRetry } = jobs;
  const retryJob = useCallback((id: number) => void sendRetry(id), [sendRetry]);
  useJobFailed(jobs.loaded ? jobs.jobs : null, files, retryJob);
  // The taskbar asks for attention when the jobs end in the background (W10, D210).
  useFinishAttention(jobs.loaded ? jobs.jobs : null);
  useNotice(analysisStoppedNotice(work.view, retryJob));
  useNotice(tmdbStoppedNotice(work.view, retryJob));
  // The card "Show tools" opens the Tools view at (D80).
  const firstMissing = tools.status?.packages.find((pkg) => !pkg.ready && !pkg.optional)?.package ?? null;
  const missingTools = tools.missing.map((pkg) => `${pkg.name} (${pkg.programs.join(", ")})`).join("; ");
  useNotice(
    missingTools !== ""
      ? {
          key: `tools-${missingTools}`,
          text: `Missing tools: ${missingTools}. Files cannot be analysed or changed completely without them.`,
          tone: "warning",
          action: {
            label: "Show tools",
            run: () => jump({ tab: "main", view: "tools", anchor: firstMissing ? toolCard(firstMissing) : null }),
          },
        }
      : null,
  );
}
