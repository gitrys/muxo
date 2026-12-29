import { useEffect, useState } from "react";
import { CircleAlert, LoaderCircle, RotateCcw, Search } from "lucide-react";
import type { ToolPackage } from "@/bindings";
import { BackButton, type BackTarget } from "@/components/back-button";
import { Button } from "@/components/ui/button";
import type { useAppearance } from "@/hooks/use-appearance";
import type { useServers } from "@/hooks/use-servers";
import type { useRules } from "@/hooks/use-rules";
import type { useTmdb } from "@/hooks/use-tmdb";
import type { useTools } from "@/hooks/use-tools";
import { keepAtTop, LINKED_FRAME } from "@/lib/linked";
import { PAGE_HEAD } from "@/lib/navigation";
import { RULE_PAGES, pageChanged, type RulePage } from "@/lib/rule-draft";
import { cn } from "@/lib/utils";
import { AboutSettings } from "./about-settings";
import { AppearanceSettings } from "./appearance-settings";
import { AudioSyncSettings } from "./audio-sync-settings";
import { FIELD } from "./settings-form";
import { searchSettings } from "./settings-index";
import { BackupSettings } from "./backup-settings";
import { ServersSettings } from "./servers-settings";
import { DuplicatesEditor } from "./duplicates-editor";
import { ExclusionsSettings } from "./exclusions-settings";
import { FileNamesSettings } from "./file-names-settings";
import { KeyboardSettings } from "./keyboard-settings";
import { LanguageCorrectionEditor } from "./language-correction-editor";
import { LanguageMappingEditor } from "./language-mapping-editor";
import { LoggingSettings } from "./logging-settings";
import { PowerSettings } from "./power-settings";
import { ProfilesEditor } from "./profiles-editor";
import { OpenSubtitlesSettings } from "./opensubtitles-settings";
import { JimakuSettings } from "./jimaku-settings";
import { SubSourceSettings } from "./subsource-settings";
import { SubdlSettings } from "./subdl-settings";
import { SubtitleFilesSettings } from "./subtitle-files-settings";
import { SubtitleKindsEditor } from "./subtitle-kinds-editor";
import { TmdbSettings } from "./tmdb-settings";
import { ToolsSettings } from "./tools-settings";
import { TrackNamesEditor } from "./track-names-editor";

type Rules = ReturnType<typeof useRules>;

/** A page of the settings: one of the rule pages, or one that saves on its own (D29–D33). */
export type SettingsPage = RulePage | OtherPage;

type OtherPage =
  | "exclusions"
  | "subtitle-files"
  | "audio-sync"
  | "file-names"
  | "tmdb"
  | "subdl"
  | "opensubtitles"
  | "subsource"
  | "jimaku"
  | "tools"
  | "servers"
  | "appearance"
  | "keyboard"
  | "power"
  | "logging"
  | "backup"
  | "about";

/** The pages outside the rules, in the order of their groups in the navigation. */
const OTHER_PAGES: { id: OtherPage; group: string; title: string; description: string }[] = [
  {
    id: "exclusions",
    group: "Files",
    title: "Adding files",
    description:
      "What comes with a video and what Muxo leaves out when you add a folder: subtitles beside the video, extras, samples.",
  },
  {
    id: "subtitle-files",
    group: "Files",
    title: "Subtitle files",
    description: "What “without HI” removes, with a preview, and how subtitles are synced.",
  },
  {
    id: "audio-sync",
    group: "Files",
    title: "Audio sync",
    description: "How much of the audio decoded by measurements is kept, for the waveforms of the episodes measured.",
  },
  {
    id: "file-names",
    group: "Files",
    title: "File names",
    description:
      "What remuxed files are called: templates for films and episodes, with titles from TMDB or the file name.",
  },
  {
    id: "tmdb",
    group: "Online services",
    title: "TMDB",
    description:
      "The Movie Database gives the original language of films and series, for the proposals. It needs your own free API key.",
  },
  {
    id: "subdl",
    group: "Online services",
    title: "SubDL",
    description: "SubDL finds subtitles online, in the Online subtitles tab. It needs your own free API key.",
  },
  {
    id: "opensubtitles",
    group: "Online services",
    title: "OpenSubtitles",
    description:
      "OpenSubtitles finds subtitles online, in the Online subtitles tab, also by the video’s hash. It needs your own free API key.",
  },
  {
    id: "subsource",
    group: "Online services",
    title: "SubSource",
    description:
      "SubSource, the successor of Subscene, finds subtitles online, in the Online subtitles tab. It needs your own free API key.",
  },
  {
    id: "jimaku",
    group: "Online services",
    title: "Jimaku",
    description:
      "Jimaku finds Japanese subtitles for anime, in the Online subtitles tab. It needs your own free API key.",
  },
  {
    id: "tools",
    group: "System",
    title: "Tools",
    description:
      "Where Muxo takes MKVToolNix, ffmpeg and mpv from. By default it finds them by itself; choose a folder to use your own. Status, install and update are in the Tools view.",
  },
  {
    id: "servers",
    group: "System",
    title: "Servers",
    description: "Servers to wake by Wake on LAN; the header shows whether they are online.",
  },
  {
    id: "appearance",
    group: "App",
    title: "Appearance",
    description: "Theme, colour scheme, zoom, how the track table shows tracks, links, questions before removing, and the window.",
  },
  {
    id: "keyboard",
    group: "App",
    title: "Keyboard",
    description: "The keys of the file list, the track table and the fields.",
  },
  {
    id: "power",
    group: "System",
    title: "Power",
    description:
      "What the PC does while jobs run and once they are done: it stays awake, and can shut down, hibernate or sleep afterwards.",
  },
  {
    id: "logging",
    group: "System",
    title: "Logging",
    description: "What Muxo writes to its log file, to find out what happened when something goes wrong.",
  },
  {
    id: "backup",
    group: "System",
    title: "Backup",
    description:
      "A copy of Muxo's settings to keep or take to another PC, and a restore from one. Keys and logins stay in the system keyring.",
  },
  {
    id: "about",
    group: "App",
    title: "About",
    description: "Version, license, where the source code is, and the services and programs Muxo uses.",
  },
];

/** The groups in the navigation (G20, D207): Files, Online services, System, App. */
const OTHER_GROUPS = ["Files", "Online services", "System", "App"];
const ALL_PAGES = [...RULE_PAGES, ...OTHER_PAGES];

function NavEntry({
  title,
  chosen,
  unsaved,
  found,
  onClick,
}: {
  title: string;
  chosen: boolean;
  unsaved: boolean;
  /** While searching (W9): the terms found on the page, or `null` when it has none; `undefined` without a search. */
  found?: string[] | null;
  onClick: () => void;
}) {
  return (
    <li className={cn(found === null && "opacity-40")}>
      <button
        type="button"
        aria-current={chosen ? "page" : undefined}
        onClick={onClick}
        className={cn(
          "flex w-full items-center gap-1.5 rounded-md px-2 py-1 text-left text-sm outline-hidden focus-visible:ring-2 focus-visible:ring-ring",
          chosen ? "bg-accent font-semibold" : "text-muted-foreground hover:bg-accent hover:text-foreground",
        )}
      >
        {title}
        {unsaved && (
          <span className="h-1.5 w-1.5 rounded-full bg-primary" title="Changes on this page not saved yet">
            <span className="sr-only">(unsaved changes)</span>
          </span>
        )}
        {found === null && <span className="sr-only">(no match)</span>}
      </button>
      {found !== undefined && found !== null && found.length > 0 && (
        <span className="block truncate px-2 pb-0.5 text-2xs text-primary" title={found.join(", ")}>
          {found.join(" · ")}
        </span>
      )}
    </li>
  );
}

/**
 * The settings: navigation on the left, the chosen page on the right. Rule pages share one draft
 * that saves itself after a pause, with Undo (W8, D207; a change makes every proposal again, D26);
 * a dot marks the pages with changes not saved yet. The other pages (exclusions, services) save on their own. The page is
 * kept by the app, so it stays chosen when the tab changes.
 */
export function SettingsView({
  rules,
  tmdb,
  tools,
  appearance,
  servers,
  page,
  onPage,
  anchor = null,
  onAnchorShown,
  back = null,
  onShowTool,
  onOpenTools,
}: {
  rules: Rules;
  tmdb: ReturnType<typeof useTmdb>;
  tools: ReturnType<typeof useTools>;
  appearance: ReturnType<typeof useAppearance>;
  servers: ReturnType<typeof useServers>;
  page: SettingsPage;
  onPage: (page: SettingsPage) => void;
  /** A section to scroll to once it is shown (`SettingsSection` `id`), e.g. from a notice (D46). */
  anchor?: string | null;
  onAnchorShown?: () => void;
  /** After a link was followed (D54 addendum, D80): where "Back to …" above the page leads. */
  back?: BackTarget | null;
  /** Shows a package in the Tools view (the sync engines left out of the choice, D111). */
  onShowTool: (tool: ToolPackage) => void;
  /** Opens the Tools view: status, install and update (G20). */
  onOpenTools: () => void;
}) {
  // Leaving the settings saves a rule change that still waits for its pause (W8, D207).
  const { flush } = rules;
  useEffect(() => () => void flush(), [flush]);
  // The section may come a render later (the rules load first); tried until it is there.
  useEffect(() => {
    if (anchor === null) return;
    const section = document.getElementById(anchor);
    if (!section) return;
    keepAtTop(section);
    onAnchorShown?.();
  });
  const [query, setQuery] = useState("");
  const hits = searchSettings(query, ALL_PAGES);
  const searching = query.trim() !== "";
  const foundOn = (id: SettingsPage) => (searching ? (hits.find((hit) => hit.page === id)?.terms ?? null) : undefined);
  const otherPage = OTHER_PAGES.find((p) => p.id === page) ?? null;
  const rulePage = otherPage !== null ? null : (RULE_PAGES.find((p) => p.id === page) ?? RULE_PAGES[0]);
  const heading = rulePage ?? otherPage ?? OTHER_PAGES[0];
  return (
    // Navigation and page scroll each on their own, so the navigation stays while a long page
    // scrolls; the save bar stays below the page.
    <div className="flex h-full">
      <nav aria-label="Settings" className="flex w-52 shrink-0 flex-col gap-1 overflow-y-auto border-r px-3 py-4">
        <h2 className="text-base font-bold">Settings</h2>
        <p className="text-xs text-muted-foreground">Rules apply to every file in the list.</p>
        {/* Search (W9, D207): pages with a match stay bright and name what matched; the others
            dim, nothing is hidden, so the navigation does not move. Enter opens the first match. */}
        <label className="relative mt-2 block">
          <Search className="pointer-events-none absolute top-1/2 left-2 h-3.5 w-3.5 -translate-y-1/2 text-muted-foreground" aria-hidden />
          <input
            type="search"
            value={query}
            placeholder="Search settings"
            aria-label="Search settings"
            className={cn(FIELD, "w-full pl-7")}
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter" && hits.length > 0) onPage(hits[0].page);
              else if (e.key === "Escape" && query !== "") {
                e.stopPropagation();
                setQuery("");
              }
            }}
          />
        </label>
        <p role="status" className="min-h-4 px-0.5 text-2xs text-muted-foreground">
          {searching ? (hits.length === 0 ? "No setting matches" : `${hits.length} ${hits.length === 1 ? "page" : "pages"}`) : ""}
        </p>
        <h3 className="mt-2 px-2 text-2xs font-semibold uppercase tracking-wider text-muted-foreground">Rules</h3>
        <ul className="flex flex-col gap-0.5">
          {RULE_PAGES.map((entry) => (
            <NavEntry
              key={entry.id}
              title={entry.title}
              chosen={entry.id === page}
              unsaved={rules.draft !== null && rules.saved !== null && pageChanged(entry.id, rules.draft, rules.saved)}
              found={foundOn(entry.id)}
              onClick={() => onPage(entry.id)}
            />
          ))}
        </ul>
        {OTHER_GROUPS.map((group) => (
          <div key={group} className="contents">
            <h3 className="mt-4 px-2 text-2xs font-semibold uppercase tracking-wider text-muted-foreground">{group}</h3>
            <ul className="flex flex-col gap-0.5">
              {OTHER_PAGES.filter((entry) => entry.group === group).map((entry) => (
                <NavEntry
                  key={entry.id}
                  title={entry.title}
                  chosen={entry.id === page}
                  unsaved={false}
                  found={foundOn(entry.id)}
                  onClick={() => onPage(entry.id)}
                />
              ))}
            </ul>
          </div>
        ))}
      </nav>

      <div className="flex min-w-0 flex-1 flex-col">
        {/* `relative`: absolutely placed content (the `sr-only` text of a changed-value dot) is
            placed and clipped in here; else `main` was its box, and a changed value far down the
            page made the whole window scroll and shift (observation after D68/D69 addenda). The
            scrollbar's room is kept, so a shorter page does not widen the content (D93 addendum). */}
        <div className="relative min-h-0 flex-1 overflow-y-auto px-6 py-4 [scrollbar-gutter:stable]">
          <div className="flex max-w-[52rem] flex-col gap-5">
            {/* Framed when a link opens the page as a whole (D80). "Back to …" sits right of the
                title, lower than group and title together, so nothing moves when it comes; the
                description has its own row, so it does not wrap anew beside the buttons. */}
            <header
              id={PAGE_HEAD}
              className={cn(
                "flex scroll-mt-4 flex-col gap-1 rounded-lg ring-offset-4 ring-offset-background",
                LINKED_FRAME,
              )}
            >
              <div className="flex items-start gap-3">
                <div className="flex min-w-0 flex-1 flex-col gap-1">
                  <span className="text-xs text-muted-foreground">
                    {rulePage === null ? (otherPage ?? OTHER_PAGES[0]).group : "Rules"}
                  </span>
                  <h2 className="truncate text-xl font-bold">{heading.title}</h2>
                </div>
                {back !== null && <BackButton back={back} />}
                {rulePage !== null && (
                  <ResetAllButton disabled={rules.busy || rules.draft === null} onReset={() => void rules.reset()} />
                )}
              </div>
              <p className="text-sm text-muted-foreground">{heading.description}</p>
            </header>
            {rulePage === null ? (
              <OtherPageContent
                page={otherPage?.id ?? OTHER_PAGES[0].id}
                tmdb={tmdb}
                tools={tools}
                appearance={appearance}
                servers={servers}
                onShowTool={onShowTool}
                onOpenTools={onOpenTools}
              />
            ) : rules.draft === null ? (
              rules.error === null && (
                <p className="flex items-center gap-2 text-sm text-muted-foreground">
                  <LoaderCircle className="h-4 w-4 animate-spin text-primary" aria-hidden />
                  Loading the rules…
                </p>
              )
            ) : (
              <PageEditor page={rulePage.id} rules={rules} anchor={anchor} />
            )}
          </div>
        </div>
        {rulePage !== null && <SaveStatus rules={rules} />}
      </div>
    </div>
  );
}

function OtherPageContent({
  page,
  tmdb,
  tools,
  appearance,
  servers,
  onShowTool,
  onOpenTools,
}: {
  page: OtherPage;
  tmdb: ReturnType<typeof useTmdb>;
  tools: ReturnType<typeof useTools>;
  appearance: ReturnType<typeof useAppearance>;
  servers: ReturnType<typeof useServers>;
  onShowTool: (tool: ToolPackage) => void;
  onOpenTools: () => void;
}) {
  switch (page) {
    case "exclusions":
      return <ExclusionsSettings />;
    case "subtitle-files":
      return <SubtitleFilesSettings onShowTool={onShowTool} />;
    case "audio-sync":
      return <AudioSyncSettings />;
    case "file-names":
      return <FileNamesSettings />;
    case "tmdb":
      return <TmdbSettings tmdb={tmdb} />;
    case "subdl":
      return <SubdlSettings />;
    case "opensubtitles":
      return <OpenSubtitlesSettings />;
    case "subsource":
      return <SubSourceSettings />;
    case "jimaku":
      return <JimakuSettings />;
    case "tools":
      return <ToolsSettings tools={tools} onOpenTools={onOpenTools} />;
    case "servers":
      return <ServersSettings servers={servers} confirmRemoval={appearance.appearance?.confirmRemoval ?? true} />;
    case "appearance":
      return <AppearanceSettings appearance={appearance} />;
    case "keyboard":
      return <KeyboardSettings />;
    case "power":
      return <PowerSettings />;
    case "logging":
      return <LoggingSettings />;
    case "backup":
      return <BackupSettings />;
    case "about":
      return <AboutSettings />;
  }
}

/** Resets after a second click, since it replaces every rule. */
function ResetAllButton({ disabled, onReset }: { disabled: boolean; onReset: () => void }) {
  const [asking, setAsking] = useState(false);
  if (!asking) {
    return (
      <Button size="sm" variant="ghost" className="shrink-0" disabled={disabled} onClick={() => setAsking(true)}>
        <RotateCcw aria-hidden />
        Reset to defaults
      </Button>
    );
  }
  return (
    <span role="group" aria-label="Reset all rules to the defaults?" className="flex shrink-0 items-center gap-2">
      <span className="text-xs text-muted-foreground">Replace all rules with the defaults?</span>
      <Button
        size="sm"
        variant="destructive"
        autoFocus
        disabled={disabled}
        onClick={() => {
          setAsking(false);
          onReset();
        }}
      >
        Reset
      </Button>
      <Button size="sm" variant="ghost" onClick={() => setAsking(false)}>
        Cancel
      </Button>
    </span>
  );
}

/**
 * Below the rule pages (W8, D207): the rules save by themselves after a pause, so this only says
 * where they stand. A draft the backend refused shows the reason and can be undone here.
 */
function SaveStatus({ rules }: { rules: Rules }) {
  return (
    <div className="flex shrink-0 flex-col gap-2 border-t bg-card px-6 py-2.5">
      {rules.error && (
        <div
          role="alert"
          className="flex items-start gap-2.5 rounded-lg border border-destructive bg-destructive/10 px-3 py-2 text-sm"
        >
          <CircleAlert className="mt-0.5 h-4 w-4 shrink-0 text-destructive" aria-hidden />
          <span className="flex-1 select-text">Not saved: {rules.error}</span>
          {rules.changed && (
            <Button size="sm" variant="ghost" className="-my-1 shrink-0" disabled={rules.busy} onClick={rules.discard}>
              Undo these changes
            </Button>
          )}
        </div>
      )}
      <span role="status" className="text-xs text-muted-foreground">
        {rules.busy ? "Saving…" : rules.changed ? (rules.error ? "Not saved" : "Saving soon…") : "Rules save by themselves"}
      </span>
    </div>
  );
}

function PageEditor({ page, rules, anchor }: { page: RulePage; rules: Rules; anchor: string | null }) {
  if (rules.draft === null) return null;
  // Never off while the rules save themselves: a field that is off loses the focus mid-typing.
  const props = { rules: rules.draft, defaults: rules.defaults, disabled: false, onChange: rules.change };
  switch (page) {
    case "profiles":
      // A link to a folded profile opens it (D79).
      return <ProfilesEditor {...props} anchor={anchor} />;
    case "subtitle-kinds":
      return <SubtitleKindsEditor {...props} />;
    case "language-correction":
      return (
        <>
          <LanguageCorrectionEditor {...props} />
          <LanguageMappingEditor {...props} />
        </>
      );
    case "duplicates":
      return <DuplicatesEditor {...props} />;
    case "track-names":
      return <TrackNamesEditor {...props} />;
  }
}
