import { useState, type FormEvent } from "react";
import { CircleAlert, CircleCheck, Info, KeyRound, Trash2 } from "lucide-react";
import { Button } from "@/components/ui/button";
import { useSubSourceKey } from "@/hooks/use-subsource-key";
import { SUBSOURCE_KEY } from "@/lib/navigation";
import { FIELD, SettingRow, SettingsSection } from "./settings-form";

const STATE_TEXT = {
  none: "No key: the Online subtitles tab cannot search.",
  saved: "Saved in the system keyring.",
  session: "Kept for this session only: there is no system keyring.",
} as const;

/**
 * The SubSource API key (D194): status, a field to enter a new one (checked with SubSource before
 * it is kept) and Remove. What Muxo sends to SubSource is said on the page.
 */
export function SubSourceSettings() {
  const subsource = useSubSourceKey();
  const [typed, setTyped] = useState("");
  const status = subsource.status;

  const save = async (event: FormEvent) => {
    event.preventDefault();
    if (await subsource.saveKey(typed)) setTyped("");
  };

  return (
    <div className="flex flex-col gap-6">
      {/* A link from the Online subtitles tab opens here (D80 addendum). */}
      <SettingsSection id={SUBSOURCE_KEY} title="API key">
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
          hint="The API key from the API tab of your account on subsource.net (free: 60 requests a minute, 7,200 a day). Muxo checks it with SubSource before keeping it."
          stacked
        >
          <form onSubmit={(event) => void save(event)} className="flex flex-wrap items-center gap-2">
            <input
              type="password"
              autoComplete="off"
              spellCheck={false}
              aria-label="SubSource API key"
              placeholder="Paste the key"
              className={`${FIELD} w-80`}
              disabled={subsource.busy}
              value={typed}
              onChange={(event) => setTyped(event.target.value)}
            />
            <Button type="submit" size="sm" disabled={subsource.busy || typed.trim() === ""}>
              <KeyRound aria-hidden />
              {subsource.busy ? "Checking…" : "Save"}
            </Button>
            {status !== null && status.state !== "none" && (
              <Button
                type="button"
                size="sm"
                variant="ghost"
                disabled={subsource.busy}
                onClick={() => void subsource.removeKey()}
              >
                <Trash2 aria-hidden />
                Remove key
              </Button>
            )}
          </form>
          {subsource.error && (
            <p role="alert" className="flex items-center gap-1.5 text-xs text-destructive">
              <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
              {subsource.error}
            </p>
          )}
        </SettingRow>
      </SettingsSection>

      <SettingsSection title="What Muxo sends">
        <p className="py-3 text-sm text-muted-foreground">
          For a search Muxo sends SubSource the title, year, film or series, season, the languages you chose, or the
          IMDb id, never paths, file names or the video’s hash. SubSource cannot search by TMDB id: for a file Muxo
          searches its title and picks the entry with the file’s TMDB id. Which episode a subtitle is for, and whether
          it fits your file, is worked out on your computer from the release names SubSource lists. A search costs one
          request for the title and one per language and result page; it is kept for a day, so the same search again
          costs nothing until you choose Refresh. A new key empties what was kept.
        </p>
      </SettingsSection>
    </div>
  );
}
