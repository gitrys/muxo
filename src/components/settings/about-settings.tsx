import { useEffect, useState } from "react";
import { ExternalLink, LoaderCircle, RefreshCw } from "lucide-react";
import { APP_VERSION, commands, type AppUpdate_Serialize as AppUpdate } from "@/bindings";
import tmdbLogo from "@/assets/tmdb-logo.svg";
import { CopyButton } from "@/components/copy-button";
import { Button } from "@/components/ui/button";
import { openReleasePage, updateLine } from "@/hooks/use-app-update";
import { messageOf, unwrap } from "@/lib/backend";
import { SettingRow, SettingsSection, Switch } from "./settings-form";

const REPOSITORY = "https://github.com/gitrys/muxo";

/** The programs Muxo runs, each with what it does here and its home page. */
const TOOLS = [
  { name: "MKVToolNix", use: "Reads the tracks, remuxes and edits files in place.", url: "https://mkvtoolnix.download/" },
  { name: "ffmpeg", use: "ffprobe completes the analysis; ffmpeg serves the sync engines.", url: "https://ffmpeg.org/" },
  { name: "mpv", use: "Plays files and subtitles for the preview.", url: "https://mpv.io/" },
  { name: "LAPSE", use: "Syncs subtitles to the audio (default engine).", url: "https://github.com/Schwponaco-org/lapse" },
  { name: "alass", use: "Syncs subtitles to the audio.", url: "https://github.com/kaegi/alass" },
  { name: "ffsubsync", use: "Syncs subtitles to the audio.", url: "https://github.com/smacke/ffsubsync" },
  { name: "autosubsync", use: "Syncs subtitles to the audio.", url: "https://github.com/oseiskar/autosubsync" },
  { name: "7-Zip", use: "Opens RAR and 7z archives, also from Jimaku.", url: "https://www.7-zip.org/" },
] as const;

/**
 * Settings › About (D110): version, license, where the source is, and the credits, among them the
 * TMDB logo and notice that TMDB's API terms ask for in an "About" or "Credits" section. Addresses
 * are shown with a copy button; the only page Muxo opens itself is that of a newer Muxo (D177).
 */
export function AboutSettings() {
  return (
    <div className="flex flex-col gap-6">
      <SettingsSection title="Muxo">
        <div className="flex flex-col gap-1 py-3">
          <p className="text-base font-semibold">
            Muxo <span className="text-sm font-normal text-muted-foreground tabular-nums">{APP_VERSION}</span>
          </p>
          <p className="text-sm text-muted-foreground">
            Cleans up and reorders the tracks of MKV files: suggestions by rules, remux with mkvmerge, quick edit with
            mkvpropedit.
          </p>
        </div>
        <SettingRow name="License" hint="Free software: you may use, study, share and change it.">
          <span className="text-sm">GPL-3.0-or-later</span>
        </SettingRow>
        <LinkRow name="Source code" hint="Code, issues and security reports." url={REPOSITORY} />
      </SettingsSection>

      <UpdatesSection />

      <SettingsSection title="Data sources">
        <div className="flex flex-col gap-2 py-3">
          {/* TMDB's approved logo, unchanged (no other colour, ratio or rotation), kept smaller than Muxo's name. */}
          <img src={tmdbLogo} alt="TMDB" className="h-3 w-auto self-start" />
          <p className="text-sm text-muted-foreground">
            Titles, years and original languages come from The Movie Database (TMDB). This application uses TMDB and
            the TMDB APIs but is not endorsed, certified, or otherwise approved by TMDB.
          </p>
        </div>
        <LinkRow name="TMDB" hint="The Movie Database." url="https://www.themoviedb.org/" />
        <LinkRow name="SubDL" hint="Subtitles in the Online subtitles tab." url="https://subdl.com/" />
        <LinkRow
          name="OpenSubtitles"
          hint="Subtitles in the Online subtitles tab."
          url="https://www.opensubtitles.com/"
        />
        <LinkRow name="SubSource" hint="Subtitles in the Online subtitles tab." url="https://subsource.net/" />
        <LinkRow name="Jimaku" hint="Japanese subtitles for anime in the Online subtitles tab." url="https://jimaku.cc/" />
      </SettingsSection>

      <SettingsSection title="Tools">
        <p className="py-3 text-sm text-muted-foreground">
          Muxo does its work with these programs. They are separate projects under their own licenses.
        </p>
        {TOOLS.map((tool) => (
          <LinkRow key={tool.name} name={tool.name} hint={tool.use} url={tool.url} />
        ))}
      </SettingsSection>
    </div>
  );
}

/** A name with its web address, selectable and with a copy button. */
/**
 * Whether a newer Muxo is out (D177): the switch for the search at start, what the last search
 * found, "Check now" and the page of a newer release.
 */
function UpdatesSection() {
  const [update, setUpdate] = useState<AppUpdate | null>(null);
  const [checking, setChecking] = useState(false);
  const [refusal, setRefusal] = useState<string | null>(null);

  useEffect(() => {
    let gone = false;
    unwrap(() => commands.appUpdate(), "Reading the update search failed")
      .then((found) => !gone && setUpdate(found))
      .catch((e: unknown) => !gone && setRefusal(messageOf(e)));
    return () => {
      gone = true;
    };
  }, []);

  const run = async (call: () => Promise<AppUpdate>) => {
    setRefusal(null);
    try {
      setUpdate(await call());
    } catch (e: unknown) {
      setRefusal(messageOf(e));
    }
  };
  const checkNow = async () => {
    setChecking(true);
    await run(() => unwrap(() => commands.checkAppUpdate(true), "Looking for a newer Muxo failed"));
    setChecking(false);
  };

  return (
    <SettingsSection title="Updates">
      <SettingRow
        name="Check for a new version at start"
        hint="At most once a day. Muxo asks GitHub for the newest release; GitHub sees your IP address and Muxo's version."
      >
        <Switch
          checked={update?.state.checkAtStart ?? true}
          label="Check for a new version at start"
          disabled={update === null}
          onChange={(on) => void run(() => unwrap(() => commands.setAppUpdateCheck(on), "Saving the switch failed"))}
        />
      </SettingRow>
      <SettingRow name="Newest version" hint={update === null ? "…" : updateLine(update)}>
        {update?.newer && (
          <Button size="sm" variant="outline" onClick={() => void openReleasePage()}>
            <ExternalLink aria-hidden />
            Release page
          </Button>
        )}
        <Button size="sm" variant="outline" disabled={update === null || checking} onClick={() => void checkNow()}>
          {checking ? <LoaderCircle className="animate-spin" aria-hidden /> : <RefreshCw aria-hidden />}
          Check now
        </Button>
      </SettingRow>
      {refusal !== null && (
        <p role="alert" className="pb-3 text-xs text-destructive select-text">
          {refusal}
        </p>
      )}
    </SettingsSection>
  );
}

function LinkRow({ name, hint, url }: { name: string; hint: string; url: string }) {
  return (
    <SettingRow name={name} hint={hint}>
      <span className="select-text text-xs text-muted-foreground">{url}</span>
      <CopyButton text={url} label={`Copy the address of ${name}`} />
    </SettingRow>
  );
}
