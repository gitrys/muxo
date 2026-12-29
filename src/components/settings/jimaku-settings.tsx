import { useOnlineKey } from "@/hooks/use-online-key";
import { JIMAKU_KEY } from "@/lib/navigation";
import { ServiceKeySection } from "./service-key-section";
import { SettingsSection } from "./settings-form";

/**
 * The Jimaku API key (D195): status, a field to enter a new one (checked with Jimaku before it is
 * kept) and Remove. What Muxo sends to Jimaku is said on the page.
 */
export function JimakuSettings() {
  const jimaku = useOnlineKey("jimaku");

  return (
    <div className="flex flex-col gap-6">
      {/* A link from the Online subtitles tab opens here (D80 addendum). */}
      <ServiceKeySection
        id={JIMAKU_KEY}
        service={jimaku}
        none="No key: the Online subtitles tab cannot search."
        hint="The API key from your account page on jimaku.cc (free with an account). Muxo checks it with Jimaku before keeping it."
        label="Jimaku API key"
      />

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
