import { useState, type FormEvent } from "react";
import { CircleAlert, CircleCheck, Info, KeyRound, Save, Trash2 } from "lucide-react";
import type { TmdbLimits } from "@/bindings";
import { Button } from "@/components/ui/button";
import type { useTmdb } from "@/hooks/use-tmdb";
import { useTmdbLimits } from "@/hooks/use-tmdb-limits";
import { TMDB_KEY } from "@/lib/navigation";
import { FIELD, NumberField, SettingRow, SettingsSection } from "./settings-form";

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
      <SettingsSection id={TMDB_KEY} title="API key">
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

      <LimitsSection />

      <SettingsSection title="What Muxo sends">
        <p className="py-3 text-sm text-muted-foreground">
          Muxo sends only titles and years from file names, and series names, to TMDB, never paths or other data.
          For the file names (Settings › File names) it asks for the title of a found film or series by its TMDB
          number, in the language chosen there.
          Answers are kept as set under “Cache and limits”, so a title is not asked again on every start.
          The original language from TMDB comes after one you set by hand and before the Original flag in the file.
          Posters in the search come straight from TMDB’s image server (image.tmdb.org): without your key or any
          title, only the image’s path, and TMDB sees your address as with every request.
        </p>
      </SettingsSection>

      {/* Required by TMDB's API terms of use (paragraph 3, Attribution). */}
      <SettingsSection title="Data source">
        <p className="py-3 text-sm text-muted-foreground">
          Titles, years and original languages come from The Movie Database (TMDB). This application uses TMDB and
          the TMDB APIs but is not endorsed, certified, or otherwise approved by TMDB. The credits are under
          Settings › About.
        </p>
      </SettingsSection>
    </div>
  );
}

const LIMIT_ROWS = [
  {
    field: "matchDays",
    name: "Keep a match",
    hint: "Days a found title is kept before Muxo asks TMDB again (1 to 365).",
    unit: "days",
    maxLength: 3,
  },
  {
    field: "notFoundDays",
    name: "Keep “nothing found”",
    hint: "Days before Muxo asks again for a title TMDB did not know; 0 asks every time (0 to 30).",
    unit: "days",
    maxLength: 2,
  },
  {
    field: "requestsPerSecond",
    name: "Requests per second",
    hint: "At most this many requests to TMDB a second (1 to 20).",
    unit: "per second",
    maxLength: 2,
  },
] as const satisfies readonly { field: keyof TmdbLimits; name: string; hint: string; unit: string; maxLength: number }[];

/**
 * The cache ages and the request rate (D30), changed in a draft and saved with "Save", so the
 * backend checks the values once, not on each key press.
 */
function LimitsSection() {
  const limits = useTmdbLimits();
  const [draft, setDraft] = useState<TmdbLimits | null>(null);
  const { saved, defaults, busy } = limits;
  const shown = draft ?? saved;

  if (shown === null) {
    return limits.error ? (
      <p role="alert" className="flex items-center gap-1.5 text-xs text-destructive">
        <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
        {limits.error}
      </p>
    ) : null;
  }
  const changed = saved !== null && LIMIT_ROWS.some((row) => shown[row.field] !== saved[row.field]);
  const save = async () => {
    if (await limits.save(shown)) setDraft(null);
  };

  return (
    <SettingsSection title="Cache and limits">
      {LIMIT_ROWS.map((row) => (
        <SettingRow
          key={row.field}
          name={row.name}
          hint={row.hint}
          disabled={busy}
          onReset={
            defaults !== null && shown[row.field] !== defaults[row.field]
              ? () => setDraft({ ...shown, [row.field]: defaults[row.field] })
              : null
          }
        >
          <NumberField
            value={shown[row.field]}
            label={row.name}
            maxLength={row.maxLength}
            disabled={busy}
            onChange={(value) => setDraft({ ...shown, [row.field]: value })}
          />
          <span className="w-16 text-xs text-muted-foreground">{row.unit}</span>
        </SettingRow>
      ))}
      <div className="flex flex-col gap-2 py-3">
        {limits.error && (
          <p role="alert" className="flex items-center gap-1.5 text-xs text-destructive">
            <CircleAlert className="h-3.5 w-3.5 shrink-0" aria-hidden />
            {limits.error}
          </p>
        )}
        <div className="flex items-center gap-2">
          <span role="status" className="text-xs text-muted-foreground">
            {busy ? "Saving…" : changed ? "Unsaved changes" : "Saved"}
          </span>
          <Button size="sm" variant="ghost" className="ml-auto" disabled={!changed || busy} onClick={() => setDraft(null)}>
            Discard
          </Button>
          <Button size="sm" disabled={!changed || busy} onClick={() => void save()}>
            <Save aria-hidden />
            Save
          </Button>
        </div>
      </div>
    </SettingsSection>
  );
}
