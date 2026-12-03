import { APP_VERSION } from "@/bindings";
import tmdbLogo from "@/assets/tmdb-logo.svg";
import { CopyButton } from "@/components/copy-button";
import { SettingRow, SettingsSection } from "./settings-form";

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
  { name: "7-Zip", use: "Opens RAR and 7z archives.", url: "https://www.7-zip.org/" },
] as const;

/**
 * Settings › About (D110): version, license, where the source is, and the credits, among them the
 * TMDB logo and notice that TMDB's API terms ask for in an "About" or "Credits" section. Addresses
 * are shown with a copy button, since Muxo opens no web pages itself.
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
function LinkRow({ name, hint, url }: { name: string; hint: string; url: string }) {
  return (
    <SettingRow name={name} hint={hint}>
      <span className="select-text text-xs text-muted-foreground">{url}</span>
      <CopyButton text={url} label={`Copy the address of ${name}`} />
    </SettingRow>
  );
}
