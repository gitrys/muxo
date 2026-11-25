import { useState, type FormEvent } from "react";
import { CircleAlert, CircleCheck, Info, KeyRound, Trash2 } from "lucide-react";
import { Button } from "@/components/ui/button";
import { useSubdlKey } from "@/hooks/use-subdl-key";
import { SUBDL_KEY } from "@/lib/navigation";
import { FIELD, SettingRow, SettingsSection } from "./settings-form";

const STATE_TEXT = {
  none: "No key: the Online subtitles tab cannot search.",
  saved: "Saved in the system keyring.",
  session: "Kept for this session only: there is no system keyring.",
} as const;

/**
 * The SubDL API key (D71): status, a field to enter a new one (checked with SubDL before it is
 * kept) and Remove. What Muxo sends to SubDL is said on the page.
 */
export function SubdlSettings() {
  const subdl = useSubdlKey();
  const [typed, setTyped] = useState("");
  const status = subdl.status;

  const save = async (event: FormEvent) => {
    event.preventDefault();
    if (await subdl.saveKey(typed)) setTyped("");
  };

  return (
    <div className="flex flex-col gap-6">
      {/* A link from the Online subtitles tab opens here (D80 addendum). */}
      <SettingsSection id={SUBDL_KEY} title="API key">
        <SettingRow name="Status" hint={status?.note ?? undefined}>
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
          hint="The API key from your account panel on subdl.com (free, with a daily limit). Muxo checks it with SubDL before keeping it."
          stacked
        >
          <form onSubmit={(event) => void save(event)} className="flex flex-wrap items-center gap-2">
            <input
              type="password"
              autoComplete="off"
              spellCheck={false}
              aria-label="SubDL API key"
              placeholder="Paste the key"
              className={`${FIELD} w-80`}
              disabled={subdl.busy}
              value={typed}
              onChange={(event) => setTyped(event.target.value)}
            />
            <Button type="submit" size="sm" disabled={subdl.busy || typed.trim() === ""}>
              <KeyRound aria-hidden />
              {subdl.busy ? "Checking…" : "Save"}
            </Button>
            {status !== null && status.state !== "none" && (
              <Button
                type="button"
                size="sm"
                variant="ghost"
                disabled={subdl.busy}
                onClick={() => void subdl.removeKey()}
              >
                <Trash2 aria-hidden />
                Remove key
              </Button>
            )}
          </form>
          {subdl.error && (
            <p role="alert" className="flex items-center gap-1.5 text-xs text-destructive">
              <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
              {subdl.error}
            </p>
          )}
        </SettingRow>
      </SettingsSection>

      <SettingsSection title="What Muxo sends">
        <p className="py-3 text-sm text-muted-foreground">
          For a search Muxo sends SubDL the title, year, film or series, season and episode, the languages you chose, or
          the TMDB or IMDb id, never paths or file names. Whether a subtitle fits your file is worked out on your
          computer from the release names SubDL lists. Each result page is one request of your daily limit; a search
          is kept for a day, so the same search again costs nothing until you choose Refresh. A new key empties what
          was kept.
        </p>
      </SettingsSection>
    </div>
  );
}
