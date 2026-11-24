import { useEffect, useState } from "react";
import { ArrowLeft, CircleAlert, LoaderCircle, RotateCcw, Save } from "lucide-react";
import { Button } from "@/components/ui/button";
import type { useAppearance } from "@/hooks/use-appearance";
import type { useServers } from "@/hooks/use-servers";
import type { useRules } from "@/hooks/use-rules";
import type { useTmdb } from "@/hooks/use-tmdb";
import type { useTools } from "@/hooks/use-tools";
import { markLinked } from "@/lib/linked";
import { MOUSE_BACK } from "@/lib/mouse";
import { RULE_PAGES, pageChanged, type RulePage } from "@/lib/rule-draft";
import { cn } from "@/lib/utils";
import { AppearanceSettings } from "./appearance-settings";
import { ServersSettings } from "./servers-settings";
import { DuplicatesEditor } from "./duplicates-editor";
import { ExclusionsSettings } from "./exclusions-settings";
import { KeyboardSettings } from "./keyboard-settings";
import { LanguageCorrectionEditor } from "./language-correction-editor";
import { LoggingSettings } from "./logging-settings";
import { ProfilesEditor } from "./profiles-editor";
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
  | "tmdb"
  | "subdl"
  | "tools"
  | "servers"
  | "appearance"
  | "keyboard"
  | "logging";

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
    description: "Where subtitles saved from a track go, and what “without HI” removes.",
  },
  {
    id: "tmdb",
    group: "Services",
    title: "TMDB",
    description:
      "The Movie Database gives the original language of films and series, for the proposals. It needs your own free API key.",
  },
  {
    id: "subdl",
    group: "Services",
    title: "SubDL",
    description: "SubDL finds subtitles online, in the Online subtitles tab. It needs your own free API key.",
  },
  {
    id: "tools",
    group: "Services",
    title: "Tools",
    description:
      "Where Muxo takes MKVToolNix and ffmpeg from. By default it finds them by itself; choose a folder to use your own.",
  },
  {
    id: "servers",
    group: "Services",
    title: "Servers",
    description: "Servers to wake by Wake on LAN; the header shows whether they are online.",
  },
  {
    id: "appearance",
    group: "App",
    title: "Appearance",
    description: "Theme, the removed tracks in the track table, and the window.",
  },
  {
    id: "keyboard",
    group: "App",
    title: "Keyboard",
    description: "The keys of the file list, the track table and the fields.",
  },
  {
    id: "logging",
    group: "App",
    title: "Logging",
    description: "What Muxo writes to its log file, to find out what happened when something goes wrong.",
  },
];

const OTHER_GROUPS = [...new Set(OTHER_PAGES.map((p) => p.group))];

function NavEntry({
  title,
  chosen,
  unsaved,
  onClick,
}: {
  title: string;
  chosen: boolean;
  unsaved: boolean;
  onClick: () => void;
}) {
  return (
    <li>
      <button
        type="button"
        aria-current={chosen ? "page" : undefined}
        onClick={onClick}
        className={cn(
          "flex w-full items-center gap-1.5 rounded-md px-2 py-1 text-left text-sm outline-hidden focus-visible:ring-[3px] focus-visible:ring-ring/50",
          chosen ? "bg-accent font-semibold" : "text-muted-foreground hover:bg-accent hover:text-foreground",
        )}
      >
        {title}
        {unsaved && (
          <span className="h-1.5 w-1.5 rounded-full bg-primary" title="Unsaved changes on this page">
            <span className="sr-only">(unsaved changes)</span>
          </span>
        )}
      </button>
    </li>
  );
}

/** How long a section opened by a link stays at the top while its page still builds (D54). */
const SETTLE_MS = 1000;

/** What the user does to take over the scrolling; any of them ends `keepAtTop`. */
const USER_INPUT = ["wheel", "touchstart", "keydown", "pointerdown"] as const;

/**
 * Scrolls `section` to the top and keeps it there for a moment: a part of the page above it that
 * loads later (e.g. a preview) would push it down otherwise. Ends after `SETTLE_MS` or as soon as
 * the user scrolls, types or clicks.
 */
function keepAtTop(section: HTMLElement) {
  const scroll = () => section.scrollIntoView({ block: "start" });
  scroll();
  markLinked(section);
  const page = section.parentElement;
  if (!page || typeof ResizeObserver === "undefined") return;
  const observer = new ResizeObserver(scroll);
  observer.observe(page);
  const stop = () => {
    observer.disconnect();
    clearTimeout(timer);
    for (const type of USER_INPUT) window.removeEventListener(type, stop, true);
  };
  const timer = setTimeout(stop, SETTLE_MS);
  for (const type of USER_INPUT) window.addEventListener(type, stop, { capture: true, passive: true });
}

/**
 * The settings: navigation on the left, the chosen page on the right. Rule pages share one draft
 * and a bar to save it (D26: saved on purpose, since a change makes every proposal again); a dot
 * marks the pages with unsaved changes. The other pages (exclusions, services) save on their own. The page is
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
  /**
   * After a link from a track's reason (D54 addendum): the file to go back to, by the button above
   * the page or the mouse's back button.
   */
  back?: { name: string; onBack: () => void } | null;
}) {
  // The section may come a render later (the rules load first); tried until it is there.
  useEffect(() => {
    if (anchor === null) return;
    const section = document.getElementById(anchor);
    if (!section) return;
    keepAtTop(section);
    onAnchorShown?.();
  });
  const otherPage = OTHER_PAGES.find((p) => p.id === page) ?? null;
  const rulePage = otherPage !== null ? null : (RULE_PAGES.find((p) => p.id === page) ?? RULE_PAGES[0]);
  const heading = rulePage ?? otherPage ?? OTHER_PAGES[0];
  return (
    <div
      className="flex min-h-full"
      // The mouse's back button goes back to the track, as it goes back through folders in the
      // sidebar (D37); without a link followed it does nothing here.
      onMouseDown={(e) => {
        if (back !== null && e.button === MOUSE_BACK) e.preventDefault();
      }}
      onMouseUp={(e) => {
        if (back !== null && e.button === MOUSE_BACK) back.onBack();
      }}
    >
      <nav aria-label="Settings" className="flex w-52 shrink-0 flex-col gap-1 border-r px-3 py-4">
        <h2 className="text-base font-bold">Settings</h2>
        <p className="text-xs text-muted-foreground">Saved rules apply to every file in the list.</p>
        <h3 className="mt-4 px-2 text-2xs font-semibold uppercase tracking-wider text-muted-foreground">Rules</h3>
        <ul className="flex flex-col gap-0.5">
          {RULE_PAGES.map((entry) => (
            <NavEntry
              key={entry.id}
              title={entry.title}
              chosen={entry.id === page}
              unsaved={rules.draft !== null && rules.saved !== null && pageChanged(entry.id, rules.draft, rules.saved)}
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
                  onClick={() => onPage(entry.id)}
                />
              ))}
            </ul>
          </div>
        ))}
      </nav>

      <div className="flex min-w-0 flex-1 flex-col">
        <div className="flex-1 px-6 py-4">
          <div className="flex max-w-[52rem] flex-col gap-5">
            {back !== null && (
              <Button
                size="sm"
                variant="ghost"
                className="-mb-3 -ml-2 self-start"
                title="Back to the track this link came from (also the mouse's back button)"
                onClick={back.onBack}
              >
                <ArrowLeft aria-hidden />
                Back to {back.name}
              </Button>
            )}
            <header className="flex items-start gap-3">
              <div className="flex min-w-0 flex-1 flex-col gap-1">
                <span className="text-xs text-muted-foreground">
                  {rulePage === null ? (otherPage ?? OTHER_PAGES[0]).group : "Rules"}
                </span>
                <h2 className="text-xl font-bold">{heading.title}</h2>
                <p className="text-sm text-muted-foreground">{heading.description}</p>
              </div>
              {rulePage !== null && (
                <ResetAllButton disabled={rules.busy || rules.draft === null} onReset={() => void rules.reset()} />
              )}
            </header>
            {rulePage === null ? (
              <OtherPageContent
                page={otherPage?.id ?? OTHER_PAGES[0].id}
                tmdb={tmdb}
                tools={tools}
                appearance={appearance}
                servers={servers}
              />
            ) : rules.draft === null ? (
              rules.error === null && (
                <p className="flex items-center gap-2 text-sm text-muted-foreground">
                  <LoaderCircle className="h-4 w-4 animate-spin text-primary" aria-hidden />
                  Loading the rules…
                </p>
              )
            ) : (
              <PageEditor page={rulePage.id} rules={rules} />
            )}
          </div>
        </div>
        {rulePage !== null && <SaveBar rules={rules} />}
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
}: {
  page: OtherPage;
  tmdb: ReturnType<typeof useTmdb>;
  tools: ReturnType<typeof useTools>;
  appearance: ReturnType<typeof useAppearance>;
  servers: ReturnType<typeof useServers>;
}) {
  switch (page) {
    case "exclusions":
      return <ExclusionsSettings />;
    case "subtitle-files":
      return <SubtitleFilesSettings />;
    case "tmdb":
      return <TmdbSettings tmdb={tmdb} />;
    case "subdl":
      return <SubdlSettings />;
    case "tools":
      return <ToolsSettings tools={tools} />;
    case "servers":
      return <ServersSettings servers={servers} />;
    case "appearance":
      return <AppearanceSettings appearance={appearance} />;
    case "keyboard":
      return <KeyboardSettings />;
    case "logging":
      return <LoggingSettings />;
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

function SaveBar({ rules }: { rules: Rules }) {
  return (
    <div className="sticky bottom-0 flex flex-col gap-2 border-t bg-card px-6 py-2.5">
      {rules.error && (
        <div
          role="alert"
          className="flex items-start gap-2.5 rounded-lg border border-destructive bg-destructive/10 px-3 py-2 text-sm"
        >
          <CircleAlert className="mt-0.5 h-4 w-4 shrink-0 text-destructive" aria-hidden />
          <span className="select-text">{rules.error}</span>
        </div>
      )}
      <div className="flex items-center gap-2">
        <span role="status" className="text-xs text-muted-foreground">
          {rules.busy ? "Saving…" : rules.changed ? "Unsaved changes" : "All changes saved"}
        </span>
        <Button
          size="sm"
          variant="ghost"
          className="ml-auto"
          disabled={!rules.changed || rules.busy}
          onClick={rules.discard}
        >
          Discard
        </Button>
        <Button size="sm" disabled={!rules.changed || rules.busy} onClick={() => void rules.save()}>
          <Save aria-hidden />
          Save rules
        </Button>
      </div>
    </div>
  );
}

function PageEditor({ page, rules }: { page: RulePage; rules: Rules }) {
  if (rules.draft === null) return null;
  const props = { rules: rules.draft, defaults: rules.defaults, disabled: rules.busy, onChange: rules.change };
  switch (page) {
    case "profiles":
      return <ProfilesEditor {...props} />;
    case "subtitle-kinds":
      return <SubtitleKindsEditor {...props} />;
    case "language-correction":
      return <LanguageCorrectionEditor {...props} />;
    case "duplicates":
      return <DuplicatesEditor {...props} />;
    case "track-names":
      return <TrackNamesEditor {...props} />;
  }
}
