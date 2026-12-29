import { useOnlineKey } from "@/hooks/use-online-key";
import { SUBSOURCE_KEY } from "@/lib/navigation";
import { ServiceKeySection } from "./service-key-section";
import { SettingsSection } from "./settings-form";

/**
 * The SubSource API key (D194): status, a field to enter a new one (checked with SubSource before
 * it is kept) and Remove. What Muxo sends to SubSource is said on the page.
 */
export function SubSourceSettings() {
  const subsource = useOnlineKey("subSource");

  return (
    <div className="flex flex-col gap-6">
      {/* A link from the Online subtitles tab opens here (D80 addendum). */}
      <ServiceKeySection
        id={SUBSOURCE_KEY}
        service={subsource}
        none="No key: the Online subtitles tab cannot search."
        hint="The API key from the API tab of your account on subsource.net (free: 60 requests a minute, 7,200 a day). Muxo checks it with SubSource before keeping it."
        label="SubSource API key"
      />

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
