import { useState, type FormEvent } from "react";
import { CircleAlert, CircleDashed, KeyRound, LoaderCircle, TriangleAlert } from "lucide-react";
import type { RestoreGap, RestoreNotice, ToolPackage } from "@/bindings";
import type { SettingsPage } from "@/components/settings/settings-view";
import { FIELD } from "@/components/settings/settings-form";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import {
  JIMAKU_KEY,
  OPENSUBTITLES_ACCOUNT,
  OPENSUBTITLES_KEY,
  PAGE_HEAD,
  SERVER_LIST,
  SUBDL_KEY,
  SUBSOURCE_KEY,
  TMDB_KEY,
} from "@/lib/navigation";

const TOOL_NAMES: Record<ToolPackage, string> = {
  mkvtoolnix: "MKVToolNix",
  ffmpeg: "ffmpeg",
  alass: "alass",
  python: "Python",
  mpv: "mpv",
  lapse: "LAPSE",
};

/** What a gap asks for, and the settings section that does it. */
export function gapEntry(gap: RestoreGap): { text: string; link: string; page: SettingsPage; anchor: string } {
  switch (gap.kind) {
    case "tmdbKey":
      return { text: "Enter the TMDB API key.", link: "TMDB", page: "tmdb", anchor: TMDB_KEY };
    case "subdlKey":
      return { text: "Enter the SubDL API key, if you use SubDL.", link: "SubDL", page: "subdl", anchor: SUBDL_KEY };
    case "openSubtitlesKey":
      return {
        text: "Enter the OpenSubtitles API key, if you use OpenSubtitles.",
        link: "OpenSubtitles",
        page: "opensubtitles",
        anchor: OPENSUBTITLES_KEY,
      };
    case "openSubtitlesLogin":
      return {
        text: "Log in to OpenSubtitles again, if you had an account there.",
        link: "OpenSubtitles account",
        page: "opensubtitles",
        anchor: OPENSUBTITLES_ACCOUNT,
      };
    case "subSourceKey":
      return {
        text: "Enter the SubSource API key, if you use SubSource.",
        link: "SubSource",
        page: "subsource",
        anchor: SUBSOURCE_KEY,
      };
    case "jimakuKey":
      return {
        text: "Enter the Jimaku API key, if you use Jimaku.",
        link: "Jimaku",
        page: "jimaku",
        anchor: JIMAKU_KEY,
      };
    case "serverLogin":
      return {
        text: `${gap.name}: its SSH key is not in this keyring. Reset the login and set it up again.`,
        link: "Servers",
        page: "servers",
        anchor: SERVER_LIST,
      };
    case "toolFolder":
      return {
        text: `${TOOL_NAMES[gap.package]}: the folder ${gap.folder} is not on this PC. Choose another or use the automatic search.`,
        link: "Tools",
        page: "tools",
        anchor: PAGE_HEAD,
      };
  }
}

/**
 * After a restore (D192): what this PC still lacks of what the backup expects, each with a link to
 * its settings, or why the restore failed. A backup with keys asks for its password first (D201). "Close" ends it; a link only hides it, so the next
 * start lists again what is still missing.
 */
export function RestoreNoticeDialog({
  notice,
  onOpen,
  onClose,
  onImport,
}: {
  notice: RestoreNotice;
  onOpen: (page: SettingsPage, anchor: string) => void;
  onClose: () => void;
  /** Takes the keys of the backup with `password` (D201); resolves to why it failed, or `null`. */
  onImport: (password: string) => Promise<string | null>;
}) {
  const failed = notice.failed;
  const [password, setPassword] = useState("");
  const [importing, setImporting] = useState(false);
  const [importError, setImportError] = useState<string | null>(null);
  async function importKeys(event: FormEvent) {
    event.preventDefault();
    setImporting(true);
    setImportError(null);
    const error = await onImport(password);
    setImporting(false);
    if (error !== null) setImportError(error);
    else setPassword("");
  }
  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent keepOnOutsideClick className="flex w-[34rem] max-w-[calc(100vw-2rem)] flex-col gap-4 px-5 pt-4 pb-4">
        <div className="flex flex-col gap-2 pr-8">
          <DialogTitle>{failed !== null ? "The restore failed" : "Database restored"}</DialogTitle>
          <DialogDescription>
            {failed !== null
              ? "Muxo started with the database it had before. The backup is kept as muxo.db.restore-failed in the data folder."
              : notice.keysWaiting
                ? "The settings come from the backup. It also holds keys and logins: enter its password to take them over. Close skips them."
                : notice.gaps.length > 0
                  ? "The settings come from the backup. Set these up again on this PC:"
                  : "The settings come from the backup."}
          </DialogDescription>
          {failed === null && notice.listRestored && (
            <p className="flex items-start gap-1.5 text-xs text-muted-foreground">
              <TriangleAlert className="mt-0.5 h-3.5 w-3.5 shrink-0 text-warning" aria-hidden />
              <span className="min-w-0 flex-1 select-text">
                The database before could not be read, so the file list comes from the backup too. In the data folder it is
                kept as muxo.db.damaged; copies of added subtitles the list does not name are in subtitles-before-restore.
              </span>
            </p>
          )}
        </div>
        {failed === null && notice.keysWaiting && (
          <form onSubmit={(event) => void importKeys(event)} className="flex flex-col gap-1.5">
            <div className="flex flex-wrap items-center gap-2">
              <input
                type="password"
                autoComplete="off"
                aria-label="Password of the backup"
                placeholder="Password of the backup"
                className={`${FIELD} w-64`}
                disabled={importing}
                value={password}
                onChange={(event) => setPassword(event.target.value)}
              />
              <Button type="submit" size="sm" disabled={importing || password === ""}>
                {importing ? <LoaderCircle className="animate-spin" aria-hidden /> : <KeyRound aria-hidden />}
                Import keys and logins
              </Button>
            </div>
            {importError !== null && (
              <p role="alert" className="flex items-start gap-1.5 text-xs text-destructive">
                <CircleAlert className="mt-0.5 h-3.5 w-3.5 shrink-0" aria-hidden />
                <span className="min-w-0 flex-1 select-text">{importError}</span>
              </p>
            )}
          </form>
        )}
        {failed === null && notice.keysWaiting && notice.gaps.length > 0 && (
          <p className="text-xs text-muted-foreground">Missing on this PC so far:</p>
        )}
        {failed !== null && (
          <p role="alert" className="flex items-start gap-1.5 text-xs text-destructive">
            <CircleAlert className="mt-0.5 h-3.5 w-3.5 shrink-0" aria-hidden />
            <span className="min-w-0 flex-1 select-text">{failed}</span>
          </p>
        )}
        {notice.gaps.length > 0 && (
          <ul className="flex flex-col divide-y divide-border rounded-lg border bg-card px-3">
            {notice.gaps.map((gap, i) => {
              const entry = gapEntry(gap);
              return (
                // The same kind can come twice (two servers); the place in the list is its identity.
                <li key={i} className="flex items-center gap-3 py-2 text-sm">
                  <CircleDashed className="h-4 w-4 shrink-0 text-muted-foreground" aria-hidden />
                  <span className="min-w-0 flex-1">{entry.text}</span>
                  <Button
                    size="sm"
                    variant="link"
                    className="h-auto shrink-0 px-0 text-xs"
                    onClick={() => onOpen(entry.page, entry.anchor)}
                  >
                    Open {entry.link}
                  </Button>
                </li>
              );
            })}
          </ul>
        )}
        <div className="flex justify-end">
          <Button size="sm" onClick={onClose}>
            Close
          </Button>
        </div>
      </DialogContent>
    </Dialog>
  );
}
