import { useState } from "react";
import { open, save } from "@tauri-apps/plugin-dialog";
import { Check, CircleAlert, Clock, Download, LoaderCircle, Upload } from "lucide-react";
import { commands } from "@/bindings";
import { Button } from "@/components/ui/button";
import { messageOf, refusalOf } from "@/lib/backend";
import { useBackendValue } from "@/hooks/use-backend-value";
import { passwordBits, strengthOf, type Strength } from "@/lib/password-strength";
import { FIELD, SettingRow, SettingsSection, Switch } from "./settings-form";

/** The shortest password for the keys in a backup (the backend checks it too, D201, D214). */
export const MIN_PASSWORD = 12;

const STRENGTH_TEXT: Record<Strength, string> = { weak: "weak", fair: "fair", strong: "strong" };
const STRENGTH_BAR: Record<Strength, string> = { weak: "bg-destructive", fair: "bg-warning", strong: "bg-success" };

/** A rough strength of the typed password (D214), as a bar and in words, with its bits. */
function PasswordStrength({ password }: { password: string }) {
  const bits = passwordBits(password);
  const strength = strengthOf(bits);
  return (
    <div className="flex w-full flex-col gap-1 text-xs text-muted-foreground">
      <div className="flex items-center gap-2">
        <span className="block h-1.5 w-40 rounded-sm bg-muted" aria-hidden>
          <span
            className={`block h-1.5 rounded-sm ${STRENGTH_BAR[strength]}`}
            style={{ width: `${Math.min(100, Math.round((bits / 100) * 100))}%` }}
          />
        </span>
        <span role="status">
          Strength: <span className="font-medium text-foreground">{STRENGTH_TEXT[strength]}</span>, about{" "}
          <span className="tabular-nums">{bits}</span> bits (a rough guess)
        </span>
      </div>
      <span>Use a passphrase of several words: the file holds your server logins and API keys.</span>
    </div>
  );
}

/** Why the two passwords cannot be used yet, or `null` when they can. */
export function passwordProblem(password: string, repeated: string): string | null {
  if ([...password].length < MIN_PASSWORD) return `The password needs at least ${MIN_PASSWORD} characters.`;
  if (password !== repeated) return "The two passwords differ.";
  return null;
}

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
 * from one at the next start, after a question. Keys and logins go in only when chosen, encrypted
 * with a password (D201).
 */
export function BackupSettings() {
  const pending = useBackendValue(commands.restorePending, "The restore state");
  const [busy, setBusy] = useState<string | null>(null);
  const [saved, setSaved] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  /** The backup chosen to restore, while the question is open. */
  const [asking, setAsking] = useState<string | null>(null);
  // Keys and logins in the backup (D201): off by default; the password lives only here.
  const [withKeys, setWithKeys] = useState(false);
  const [password, setPassword] = useState("");
  const [repeated, setRepeated] = useState("");
  const problem = withKeys ? passwordProblem(password, repeated) : null;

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
      const refusal = await refusalOf(
        () => commands.backUpDatabase(path, withKeys ? password : null),
        "The backup could not be saved",
      );
      if (refusal !== null) throw new Error(refusal);
      setSaved(path);
      setPassword("");
      setRepeated("");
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
          hint="Settings, rules, servers, favorite folders, original languages and the caches, in one file."
          stacked
        >
          <div className="flex flex-wrap items-center gap-2">
            <Button size="sm" variant="outline" disabled={off || problem !== null} onClick={() => void backUp()}>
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
        <SettingRow
          name="Include keys and logins"
          hint="The API keys, the OpenSubtitles login and the SSH keys of the servers, encrypted with a password. Muxo asks for it after a restore. A forgotten password cannot be recovered; the settings still restore without the keys."
          stacked
        >
          <div className="flex flex-col gap-2">
            <Switch checked={withKeys} label="Include keys and logins" disabled={off} onChange={setWithKeys} />
            {withKeys && (
              <div className="flex flex-wrap items-center gap-2">
                <input
                  type="password"
                  autoComplete="new-password"
                  aria-label="Password for the keys"
                  placeholder={`Password (at least ${MIN_PASSWORD} characters)`}
                  className={`${FIELD} w-64`}
                  disabled={off}
                  value={password}
                  onChange={(event) => setPassword(event.target.value)}
                />
                <input
                  type="password"
                  autoComplete="new-password"
                  aria-label="Repeat the password"
                  placeholder="Repeat the password"
                  className={`${FIELD} w-64`}
                  disabled={off}
                  value={repeated}
                  onChange={(event) => setRepeated(event.target.value)}
                />
                {problem !== null && (password !== "" || repeated !== "") && (
                  <span className="text-xs text-muted-foreground">{problem}</span>
                )}
                {password !== "" && <PasswordStrength password={password} />}
              </div>
            )}
          </div>
        </SettingRow>
      </SettingsSection>

      <SettingsSection title="Restore">
        <SettingRow
          name="Restore from a backup"
          hint="Takes everything from the backup when Muxo starts the next time. The file list stays as it is unless it can no longer be read, the job list is emptied, and the database before is kept in the data folder. Afterwards Muxo asks for the password of included keys and shows what to set up again on this PC. Restore only backups you made yourself: a backup brings the tool folders Muxo starts programs from."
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
