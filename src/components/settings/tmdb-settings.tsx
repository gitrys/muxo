import { useState, type FormEvent } from "react";
import { CircleAlert, CircleCheck, Info, KeyRound, Trash2 } from "lucide-react";
import { Button } from "@/components/ui/button";
import type { useTmdb } from "@/hooks/use-tmdb";
import { FIELD, SettingRow, SettingsSection } from "./settings-form";

type Tmdb = ReturnType<typeof useTmdb>;

const STATE_TEXT = {
  none: "No key: original languages come from the files only.",
  saved: "Saved in the system keyring.",
  session: "Kept for this session only: there is no system keyring.",
} as const;

/**
 * The TMDB API key (D29): status, a field to enter a new one (checked with TMDB before it is
 * kept) and Remove. What Muxo sends to TMDB is said on the page.
 */
export function TmdbSettings({ tmdb }: { tmdb: Tmdb }) {
  const [typed, setTyped] = useState("");
  const status = tmdb.status;

  const save = async (event: FormEvent) => {
    event.preventDefault();
    if (await tmdb.saveKey(typed)) setTyped("");
  };

  return (
    <div className="flex flex-col gap-6">
      <SettingsSection title="API key">
        <SettingRow
          name="Status"
          hint={status?.note ?? undefined}
        >
          {status === null ? (
            <span className="text-xs text-muted-foreground">Reading…</span>
          ) : (
            <span className="flex items-center gap-1.5 text-xs">
              {status.state === "none" ? (
                <Info className="h-3.5 w-3.5 shrink-0 text-muted-foreground" aria-hidden />
              ) : (
                <CircleCheck className="h-3.5 w-3.5 shrink-0 text-success" aria-hidden />
              )}
              {STATE_TEXT[status.state]}
            </span>
          )}
        </SettingRow>
        <SettingRow
          name={status?.state === "none" ? "Key" : "New key"}
          hint="The API key (v3) or the read access token (v4) from your TMDB account, under Settings › API. Muxo checks it with TMDB before keeping it."
          stacked
        >
          <form onSubmit={(event) => void save(event)} className="flex flex-wrap items-center gap-2">
            <input
              type="password"
              autoComplete="off"
              spellCheck={false}
              aria-label="TMDB API key or read access token"
              placeholder="Paste the key"
              className={`${FIELD} w-80`}
              disabled={tmdb.busy}
              value={typed}
              onChange={(event) => setTyped(event.target.value)}
            />
            <Button type="submit" size="sm" disabled={tmdb.busy || typed.trim() === ""}>
              <KeyRound aria-hidden />
              {tmdb.busy ? "Checking…" : "Save"}
            </Button>
            {status !== null && status.state !== "none" && (
              <Button
                type="button"
                size="sm"
                variant="ghost"
                disabled={tmdb.busy}
                onClick={() => void tmdb.removeKey()}
              >
                <Trash2 aria-hidden />
                Remove key
              </Button>
            )}
          </form>
          {tmdb.error && (
            <p role="alert" className="flex items-center gap-1.5 text-xs text-destructive">
              <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
              {tmdb.error}
            </p>
          )}
        </SettingRow>
      </SettingsSection>

      <SettingsSection title="What Muxo sends">
        <p className="py-3 text-sm text-muted-foreground">
          Muxo sends only titles and years from file names, and series names, to TMDB, never paths or other data.
          Answers are kept for 30 days (“nothing found” for a day), so a title is not asked again on every start.
          The original language from TMDB comes after one you set by hand and before the Original flag in the file.
        </p>
      </SettingsSection>
    </div>
  );
}
