import { useEffect, useState } from "react";
import { commands, type RestoreNotice } from "@/bindings";
import { RestoreNoticeDialog } from "@/components/restore-notice-dialog";
import { type SettingsPage } from "@/components/settings/settings-view";
import { rereadKeys } from "@/hooks/use-service-key";
import { messageOf, unwrap } from "@/lib/backend";
import { showToast } from "@/lib/toasts";

/** After a restore of the database (D192): what to set up again, asked once at the start. */
export function RestoreNoticeAtStart({ onOpen }: { onOpen: (page: SettingsPage, anchor: string) => void }) {
  const [restoreNotice, setRestoreNotice] = useState<RestoreNotice | null>(null);
  useEffect(() => {
    unwrap(() => commands.restoreNotice(), "What the restore left to set up could not be read")
      .then((notice) => {
        if (notice === null) return;
        if (notice.failed === null && notice.gaps.length === 0 && !notice.keysWaiting && !notice.listRestored) {
          showToast("Database restored from the backup; nothing is left to set up.");
          return;
        }
        setRestoreNotice(notice);
      })
      .catch((e: unknown) => showToast(messageOf(e), "warning"));
  }, []);
  if (restoreNotice === null) return null;
  return (
    <RestoreNoticeDialog
      notice={restoreNotice}
      onOpen={(page, anchor) => {
        // Only hidden: the next start lists again what is still missing.
        setRestoreNotice(null);
        onOpen(page, anchor);
      }}
      onImport={async (password) => {
        try {
          const next = await unwrap(() => commands.importBackupKeys(password), "The keys could not be imported");
          if (next.gaps.length === 0 && !next.keysWaiting && !next.listRestored) {
            setRestoreNotice(null);
            showToast("Keys and logins imported; nothing is left to set up.");
          } else {
            setRestoreNotice(next);
          }
          return null;
        } catch (e: unknown) {
          return messageOf(e);
        } finally {
          // Also after an error: some may have been taken.
          rereadKeys();
        }
      }}
      onClose={() => {
        setRestoreNotice(null);
        void unwrap(() => commands.dismissRestoreNotice(), "The notice could not be closed").catch((e: unknown) =>
          showToast(messageOf(e), "warning"),
        );
      }}
    />
  );
}
