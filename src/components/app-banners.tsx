import { AppBanner } from "@/components/app-banner";
import { Button } from "@/components/ui/button";
import { useJobs } from "@/hooks/use-jobs";
import { useLibrary } from "@/hooks/use-library";
import { PAGE_HEAD } from "@/lib/navigation";
import { RULE_PAGES } from "@/lib/rule-draft";
import type { Navigation } from "@/hooks/use-navigation";

/** What stands above the panel until it is closed or its reason is gone. Each can be closed (G28, D208); `key`: a message that comes again shows again. */
export function AppBanners({
  nav,
  library,
  jobs,
  remuxError,
  dropError,
}: {
  nav: Navigation;
  library: ReturnType<typeof useLibrary>;
  jobs: ReturnType<typeof useJobs>;
  remuxError: string | null;
  dropError: string | null;
}) {
  const { tab, settingsPage, jump } = nav;
  const { error } = library;
  return (
    <>
      {library.warning && <AppBanner key={library.warning} tone="warning" text={library.warning} />}

      {library.rulesNotice && (
        <AppBanner
          key={library.rulesNotice}
          tone="warning"
          text={library.rulesNotice}
          action={
            tab !== "settings" && (
              <Button
                size="sm"
                variant="outline"
                className="-my-1 shrink-0"
                onClick={() =>
                  jump({
                    tab: "settings",
                    page: RULE_PAGES.some((p) => p.id === settingsPage) ? settingsPage : RULE_PAGES[0].id,
                    anchor: PAGE_HEAD,
                  })
                }
              >
                Show rules
              </Button>
            )
          }
        />
      )}

      {dropError && <AppBanner key={dropError} tone="destructive" text={dropError} />}

      {/* Without a database a backup can still be restored (D231). */}
      {jobs.error && (
        <AppBanner
          key={jobs.error}
          tone="destructive"
          title="Jobs are unavailable"
          text={jobs.error}
          action={
            !(tab === "settings" && settingsPage === "backup") && (
              <Button
                size="sm"
                variant="outline"
                className="-my-1 shrink-0"
                onClick={() => jump({ tab: "settings", page: "backup", anchor: PAGE_HEAD })}
              >
                Restore a backup
              </Button>
            )
          }
        />
      )}

      {/* What concerns the file list shows with it, in Main only; the output folder's error also on
          Audio sync, which can choose that folder too. */}
      {(tab === "main" || tab === "audio") && remuxError && (
        <AppBanner key={remuxError} tone="destructive" text={remuxError} />
      )}
      {tab === "main" && error && <AppBanner key={error} tone="destructive" text={error} />}
    </>
  );
}
