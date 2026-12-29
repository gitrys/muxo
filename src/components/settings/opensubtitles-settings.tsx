import { useState, type FormEvent } from "react";
import { CircleCheck, Info, LogIn, LogOut } from "lucide-react";
import { ErrorLine } from "@/components/error-line";
import { Button } from "@/components/ui/button";
import { blockedProps } from "@/lib/blocked";
import { useOnlineSubtitlesSetting } from "@/hooks/use-online-subtitles-setting";
import { useOpenSubtitlesKey } from "@/hooks/use-opensubtitles-key";
import { useOpenSubtitlesLogin } from "@/hooks/use-opensubtitles-login";
import { OPENSUBTITLES_ACCOUNT, OPENSUBTITLES_KEY } from "@/lib/navigation";
import { ServiceKeySection } from "./service-key-section";
import { FIELD, SettingRow, SettingsSection, Switch } from "./settings-form";

/**
 * The OpenSubtitles API key (D187): status, a field to enter a new one (checked with
 * OpenSubtitles before it is kept) and Remove; whether a search for a listed file sends the
 * video's hash. What Muxo sends is said on the page.
 */
export function OpenSubtitlesSettings() {
  const service = useOpenSubtitlesKey();
  const setting = useOnlineSubtitlesSetting();
  const sendHash = setting.value?.sendMoviehash ?? null;

  return (
    <div className="flex flex-col gap-6">
      {/* A link from the Online subtitles tab opens here (as SubDL's, D80 addendum). */}
      <ServiceKeySection
        id={OPENSUBTITLES_KEY}
        service={service}
        none="No key: the Online subtitles tab cannot search OpenSubtitles."
        hint="The API key of a consumer you create under API consumers in your profile on opensubtitles.com (free). Muxo checks it with OpenSubtitles before keeping it."
        label="OpenSubtitles API key"
      />

      <AccountSection hasKey={service.status !== null && service.status.state !== "none"} />

      <SettingsSection title="Search">
        <SettingRow
          name="Send the video’s hash"
          hint="For a file of the list, Muxo also sends OpenSubtitles a hash of the video: a number from its size and its first and last 64 KB. It finds subtitles made for exactly this release; nothing of the content can be read back from it."
          disabled={setting.busy}
          onReset={sendHash === false ? () => void setting.change({ sendMoviehash: true }) : null}
        >
          {sendHash === null ? (
            <span className="text-xs text-muted-foreground">Reading…</span>
          ) : (
            <Switch
              checked={sendHash}
              label="Send the video’s hash"
              disabled={setting.busy}
              onChange={(on) => void setting.change({ sendMoviehash: on })}
            />
          )}
        </SettingRow>
        {setting.error && <ErrorLine message={setting.error} className="py-2" />}
      </SettingsSection>

      <SettingsSection title="What Muxo sends">
        <p className="py-3 text-sm text-muted-foreground">
          For a search Muxo sends OpenSubtitles the title, year, film or series, season and episode, the languages you
          chose, or the TMDB or IMDb id, and the video’s hash when that is switched on above; never paths or file names.
          Whether a subtitle fits your file is worked out on your computer from the release name, or by OpenSubtitles
          from the hash. Searching does not count against the daily downloads; a search is kept for a day, so the same
          search again sends nothing until you choose Refresh. A new key empties what was kept. For a download Muxo
          sends the id of the subtitle file, with an account also its login; a downloaded file is kept for an hour, so
          taking it again is no second download.
        </p>
      </SettingsSection>
    </div>
  );
}

/**
 * The optional account (D187 part B): without one OpenSubtitles allows a few downloads a day per
 * address, with one the account's. Name and password are checked with a login before Muxo keeps
 * them; the password never comes back to the window.
 */
function AccountSection({ hasKey }: { hasKey: boolean }) {
  const account = useOpenSubtitlesLogin();
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const status = account.status;
  const loggedIn = status !== null && status.state !== "none";

  const logIn = async (event: FormEvent) => {
    event.preventDefault();
    if (!hasKey) return;
    if (await account.logIn(username, password)) {
      setUsername("");
      setPassword("");
    }
  };

  return (
    <SettingsSection id={OPENSUBTITLES_ACCOUNT} title="Account (optional)">
      <SettingRow
        name="Status"
        hint={
          status?.note ??
          "Without an account OpenSubtitles allows only a few downloads a day; with a free account more, with VIP many more."
        }
      >
        {status === null ? (
          <span className="text-xs text-muted-foreground">Reading…</span>
        ) : loggedIn ? (
          <span className="flex items-center gap-1.5 text-xs">
            <CircleCheck className="h-3.5 w-3.5 shrink-0 text-success" aria-hidden />
            Logged in as {status.username}
            {status.state === "session" ? " for this session" : ""}.
          </span>
        ) : (
          <span className="flex items-center gap-1.5 text-xs">
            <Info className="h-3.5 w-3.5 shrink-0 text-muted-foreground" aria-hidden />
            No account: downloads count for your internet address.
          </span>
        )}
      </SettingRow>
      <SettingRow
        name={loggedIn ? "Other account" : "Log in"}
        hint="Your opensubtitles.com user name and password. Muxo logs in to check them, then keeps them in the system keyring."
        stacked
      >
        <form onSubmit={(event) => void logIn(event)} className="flex flex-wrap items-center gap-2">
          <input
            type="text"
            autoComplete="username"
            spellCheck={false}
            aria-label="OpenSubtitles user name"
            placeholder="User name"
            className={`${FIELD} w-48`}
            disabled={account.busy || !hasKey}
            value={username}
            onChange={(event) => setUsername(event.target.value)}
          />
          <input
            type="password"
            autoComplete="current-password"
            aria-label="OpenSubtitles password"
            placeholder="Password"
            className={`${FIELD} w-48`}
            disabled={account.busy || !hasKey}
            value={password}
            onChange={(event) => setPassword(event.target.value)}
          />
          <Button
            type="submit"
            size="sm"
            // Without a key it says so and stays reachable (G5); the empty fields need no words.
            {...blockedProps(hasKey ? null : "Save the API key first", "Log in", undefined, "default")}
            disabled={hasKey && (account.busy || username.trim() === "" || password === "")}
          >
            <LogIn aria-hidden />
            {account.busy ? "Logging in…" : "Log in"}
          </Button>
          {loggedIn && (
            <Button type="button" size="sm" variant="ghost" disabled={account.busy} onClick={() => void account.logOut()}>
              <LogOut aria-hidden />
              Log out
            </Button>
          )}
        </form>
        {account.error && <ErrorLine message={account.error} />}
      </SettingRow>
    </SettingsSection>
  );
}
