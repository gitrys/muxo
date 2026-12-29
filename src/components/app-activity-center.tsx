import { commands } from "@/bindings";
import { ActivityCenter } from "@/components/activity-center";
import { useJobs } from "@/hooks/use-jobs";
import { useLibrary } from "@/hooks/use-library";
import { useSubtitleSynced } from "@/hooks/use-subtitle-synced";
import { openReleasePage, useAppUpdateAtStart } from "@/hooks/use-app-update";
import { useActivityCenter } from "@/hooks/use-activity-center";
import { useRemux } from "@/hooks/use-remux";
import { useWork } from "@/hooks/use-work";
import { useServers } from "@/hooks/use-servers";
import { useTmdb } from "@/hooks/use-tmdb";
import { useTools } from "@/hooks/use-tools";
import { type Place } from "@/lib/navigation";
import {
  type CenterAction,
  type CenterEntry,
  centerCounts,
  finishedTodayEntries,
  needsYouEntries,
  runningEntries,
  systemStrip,
} from "@/lib/activity-center";
import { messageOf } from "@/lib/backend";
import { showToast } from "@/lib/toasts";
import type { Navigation } from "@/hooks/use-navigation";

/** The activity center in the bottom bar (D193): derived from what the window already has, nothing stored. */
export function AppActivityCenter({
  center,
  library,
  remux,
  jobs,
  work,
  tools,
  tmdb,
  servers,
  appUpdate,
  synced,
  nav,
}: {
  center: ReturnType<typeof useActivityCenter>;
  library: ReturnType<typeof useLibrary>;
  remux: ReturnType<typeof useRemux>;
  jobs: ReturnType<typeof useJobs>;
  work: ReturnType<typeof useWork>;
  tools: ReturnType<typeof useTools>;
  tmdb: ReturnType<typeof useTmdb>;
  servers: ReturnType<typeof useServers>;
  appUpdate: ReturnType<typeof useAppUpdateAtStart>;
  /** The syncs started in this window, for "Play" on their entry (D100). */
  synced: ReturnType<typeof useSubtitleSynced>;
  nav: Navigation;
}) {
  const { files } = library;
  const { jump } = nav;
  const centerState = {
    jobs: jobs.jobs,
    view: work.view,
    files,
    tools: tools.status,
    toolUpdates: tools.updates,
    appUpdate,
    quota: center.quota,
  };
  const centerRunning = runningEntries(jobs.jobs);
  const centerNeeds = needsYouEntries(centerState, center.dismissed);
  // "Play" only for syncs started in this window: their audio track is known (D100).
  const centerFinished = finishedTodayEntries(jobs.jobs, files, center.now).map((entry) => ({
    ...entry,
    actions: entry.actions.filter((a) => a.kind !== "playSync" || synced.targets.has(a.job)),
  }));
  const centerStrip = systemStrip(
    centerState,
    {
      tmdb: tmdb.status?.state ?? null,
      subdl: center.subdlKey,
      opensubtitles: center.opensubtitlesKey,
      subsource: center.subsourceKey,
      jimaku: center.jimakuKey,
    },
    (servers.servers ?? []).map((s) => ({ id: s.id, name: s.name, state: servers.stateOf(s.id) })),
  );
  const centerAction = (_entry: CenterEntry, action: CenterAction) => {
    // A way to another place closes the center, so the place is seen.
    const go = (place: Place) => {
      center.setOpen(false);
      jump(place);
    };
    switch (action.kind) {
      case "cancel":
        return void jobs.cancelJob(action.job);
      case "retry":
        return void jobs.retryJob(action.job);
      case "confirmMatch":
        return void tmdb.confirm(action.paths).catch((e: unknown) => showToast(messageOf(e), "warning"));
      case "showFile":
        return go({
          tab: "main",
          view: "files",
          path: action.path,
          track: action.trackId === null ? null : { trackId: action.trackId, openRow: false },
          dialog: null,
          group: null,
        });
      case "showTools":
        return go({ tab: "main", view: "tools", anchor: null });
      case "showSubtitles":
        return go({ tab: "subtitles" });
      case "openOutput":
        return void remux.openOutputDir();
      case "revealSaved":
        return void commands.revealSavedSubtitle(action.job).then((result) => {
          if (result.status === "error") showToast(result.error.message, "warning");
        });
      case "playSync": {
        const target = synced.targets.get(action.job);
        if (target !== undefined) void library.playWithSubtitle(target.path, target.trackId, target.audioTrackId);
        return;
      }
      case "releasePage":
        return void openReleasePage();
      case "copy":
        // The copy button copies by itself.
        return;
    }
  };

  return (
    <ActivityCenter
      counts={centerCounts(centerRunning, centerNeeds, centerFinished)}
      running={centerRunning}
      needs={centerNeeds}
      finished={centerFinished}
      strip={centerStrip}
      open={center.open}
      onOpenChange={center.setOpen}
      onAction={centerAction}
      onDismiss={center.dismiss}
    />
  );
}
