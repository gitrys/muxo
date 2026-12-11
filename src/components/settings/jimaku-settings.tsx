import { useState, type FormEvent } from "react";
import { CircleAlert, CircleCheck, Info, KeyRound, Trash2 } from "lucide-react";
import { Button } from "@/components/ui/button";
import { useJimakuKey } from "@/hooks/use-jimaku-key";
import { JIMAKU_KEY } from "@/lib/navigation";
import { FIELD, SettingRow, SettingsSection } from "./settings-form";

const STATE_TEXT = {
  none: "No key: the Online subtitles tab cannot search.",
  saved: "Saved in the system keyring.",
  session: "Kept for this session only: there is no system keyring.",
} as const;

/**
 * The Jimaku API key (D195): status, a field to enter a new one (checked with Jimaku before it is
 * kept) and Remove. What Muxo sends to Jimaku is said on the page.
 */
export function JimakuSettings() {
  const jimaku = useJimakuKey();
  const [typed, setTyped] = useState("");
  const status = jimaku.status;

  const save = async (event: FormEvent) => {
    event.preventDefault();
    if (await jimaku.saveKey(typed)) setTyped("");
  };

  return (
    <div className="flex flex-col gap-6">
      {/* A link from the Online subtitles tab opens here (D80 addendum). */}
      <SettingsSection id={JIMAKU_KEY} title="API key">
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
          hint="The API key from your account page on jimaku.cc (free with an account). Muxo checks it with Jimaku before keeping it."
          stacked
        >
          <form onSubmit={(event) => void save(event)} className="flex flex-wrap items-center gap-2">
            <input
              type="password"
              autoComplete="off"
              spellCheck={false}
              aria-label="Jimaku API key"
              placeholder="Paste the key"
              className={`${FIELD} w-80`}
              disabled={jimaku.busy}
              value={typed}
              onChange={(event) => setTyped(event.target.value)}
            />
            <Button type="submit" size="sm" disabled={jimaku.busy || typed.trim() === ""}>
              <KeyRound aria-hidden />
              {jimaku.busy ? "Checking…" : "Save"}
            </Button>
            {status !== null && status.state !== "none" && (
              <Button
                type="button"
                size="sm"
                variant="ghost"
                disabled={jimaku.busy}
                onClick={() => void jimaku.removeKey()}
              >
                <Trash2 aria-hidden />
                Remove key
              </Button>
            )}
          </form>
          {jimaku.error && (
            <p role="alert" className="flex items-center gap-1.5 text-xs text-destructive">
              <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
              {jimaku.error}
            </p>
          )}
        </SettingRow>
      </SettingsSection>

      <SettingsSection title="What Muxo sends">
        <p className="py-3 text-sm text-muted-foreground">
          Jimaku has Japanese subtitles for anime. Muxo searches it only when Japanese is among the chosen languages.
          For a search Muxo sends Jimaku the TMDB id (or the title), whether it is a film or a series, and the
          episode, never paths, file names or the video’s hash. Which entry fits a season, and which episode a file
          is for, is worked out on your computer from the names Jimaku lists. A search costs two requests; it is
          kept for a day, so the same search again costs nothing until you choose Refresh. Files are downloaded
          without the key unless Jimaku asks for it. RAR and 7z archives open with 7-Zip (Settings › Tools):
          Muxo takes their subtitles; without 7-Zip, download them on jimaku.cc. A new key empties what was kept.
        </p>
      </SettingsSection>
    </div>
  );
}
