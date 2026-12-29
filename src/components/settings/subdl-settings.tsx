import { useOnlineKey } from "@/hooks/use-online-key";
import { SUBDL_KEY } from "@/lib/navigation";
import { ServiceKeySection } from "./service-key-section";
import { SettingsSection } from "./settings-form";

/**
 * The SubDL API key (D71): status, a field to enter a new one (checked with SubDL before it is
 * kept) and Remove. What Muxo sends to SubDL is said on the page.
 */
export function SubdlSettings() {
  const subdl = useOnlineKey("subdl");

  return (
    <div className="flex flex-col gap-6">
      {/* A link from the Online subtitles tab opens here (D80 addendum). */}
      <ServiceKeySection
        id={SUBDL_KEY}
        service={subdl}
        none="No key: the Online subtitles tab cannot search."
        hint="The API key from your account panel on subdl.com (free, with a daily limit). Muxo checks it with SubDL before keeping it."
        label="SubDL API key"
      />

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
