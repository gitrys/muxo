import { useState } from "react";
import { open, save } from "@tauri-apps/plugin-dialog";
import { Check, CircleAlert, Clock, Download, LoaderCircle, Upload } from "lucide-react";
import { commands } from "@/bindings";
import { Button } from "@/components/ui/button";
import { messageOf, refusalOf } from "@/lib/backend";
import { useBackendValue } from "@/hooks/use-backend-value";
import { SettingRow, SettingsSection } from "./settings-form";

const FILTERS = [{ name: "Muxo backup", extensions: ["db"] }];

/** The name offered for a new backup, with today's date: muxo-backup-2026-12-10.db. */
export function backupName(today: Date): string {
  const pad = (n: number) => String(n).padStart(2, "0");
  return `muxo-backup-${today.getFullYear()}-${pad(today.getMonth() + 1)}-${pad(today.getDate())}.db`;
}

function fileName(path: string): string {
  return path.split(/[\\/]/).pop() ?? path;
}

/**
 * Settings › Backup (D192): a copy of Muxo's database saved where the user wants, and a restore
 * from one at the next start, after a question. Keys and logins are not in the copy.
 */
export function BackupSettings() {
  const pending = useBackendValue(commands.restorePending, "The restore state");
  const [busy, setBusy] = useState<string | null>(null);
  const [saved, setSaved] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  /** The backup chosen to restore, while the question is open. */
  const [asking, setAsking] = useState<string | null>(null);

  async function run(what: string, work: () => Promise<void>) {
    setBusy(what);
    setError(null);
    try {
      await work();
    } catch (e: unknown) {
      setError(messageOf(e));
    } finally {
      setBusy(null);
    }
  }

  const backUp = () =>
    run("Saving the backup…", async () => {
      setSaved(null);
      const path = await save({ defaultPath: backupName(new Date()), filters: FILTERS });
      if (path === null) return;
      const refusal = await refusalOf(() => commands.backUpDatabase(path), "The backup could not be saved");
      if (refusal !== null) throw new Error(refusal);
      setSaved(path);
    });

  const choose = () =>
    run("Choosing the backup…", async () => {
      const path = await open({ multiple: false, directory: false, filters: FILTERS });
      if (typeof path === "string") setAsking(path);
    });

  const restore = (path: string) =>
    run("Checking the backup…", async () => {
      setAsking(null);
      const refusal = await refusalOf(() => commands.restoreDatabase(path), "The restore could not be prepared");
      if (refusal !== null) throw new Error(refusal);
      pending.replace(true);
    });

  const cancel = () =>
    run("Cancelling the restore…", async () => {
      const refusal = await refusalOf(() => commands.cancelRestore(), "The restore could not be cancelled");
      if (refusal !== null) throw new Error(refusal);
      pending.replace(false);
    });

  const off = busy !== null;
  const shownError = error ?? pending.error;
  return (
    <div className="flex flex-col gap-6">
      <SettingsSection title="Back up">
        <SettingRow
          name="Save a backup"
          hint="Settings, rules, servers, favorite folders, original languages and the caches, in one file. API keys, the OpenSubtitles login and the SSH keys of the servers stay in the system keyring and are not in it."
          stacked
        >
          <div className="flex flex-wrap items-center gap-2">
            <Button size="sm" variant="outline" disabled={off} onClick={() => void backUp()}>
              <Download aria-hidden />
              Save backup…
            </Button>
            {saved !== null && (
              <span role="status" className="flex min-w-0 items-center gap-1.5 text-xs text-muted-foreground">
                <Check className="h-3.5 w-3.5 shrink-0 text-success" aria-hidden />
                <span className="min-w-0 truncate select-text" title={saved}>
                  Saved as {saved}
                </span>
              </span>
            )}
          </div>
        </SettingRow>
      </SettingsSection>

      <SettingsSection title="Restore">
        <SettingRow
          name="Restore from a backup"
          hint="Takes everything from the backup when Muxo starts the next time. The file list stays as it is, the job list is emptied, and the database before is kept as muxo.db.bak in the data folder. Afterwards Muxo shows what to set up again on this PC."
          stacked
        >
          {pending.value === true ? (
            <div className="flex flex-wrap items-center gap-2">
              <span role="status" className="flex items-center gap-1.5 text-sm">
                <Clock className="h-4 w-4 shrink-0 text-primary" aria-hidden />
                The restore waits: close Muxo and start it again.
              </span>
              <Button size="sm" variant="ghost" disabled={off} onClick={() => void cancel()}>
                Cancel restore
              </Button>
            </div>
          ) : asking !== null ? (
            <span role="group" aria-label="Restore from this backup?" className="flex flex-wrap items-center gap-2">
              <span className="text-xs text-muted-foreground">
                Replace the settings with those of {fileName(asking)} at the next start?
              </span>
              <Button size="sm" variant="destructive" autoFocus disabled={off} onClick={() => void restore(asking)}>
                Restore
              </Button>
              <Button size="sm" variant="ghost" onClick={() => setAsking(null)}>
                Cancel
              </Button>
            </span>
          ) : (
            <div>
              <Button size="sm" variant="outline" disabled={off || pending.value === null} onClick={() => void choose()}>
                <Upload aria-hidden />
                Restore from backup…
              </Button>
            </div>
          )}
        </SettingRow>
      </SettingsSection>

      {busy !== null && (
        <p role="status" className="flex items-center gap-1.5 text-xs text-muted-foreground">
          <LoaderCircle className="h-3.5 w-3.5 animate-spin" aria-hidden />
          {busy}
        </p>
      )}
      {shownError !== null && (
        <p role="alert" className="flex items-center gap-1.5 text-xs text-destructive">
          <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
          <span className="min-w-0 flex-1 select-text">{shownError}</span>
        </p>
      )}
    </div>
  );
}
