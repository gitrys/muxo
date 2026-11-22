import { useState } from "react";
import { CircleAlert, LoaderCircle, RotateCcw, Save } from "lucide-react";
import { Button } from "@/components/ui/button";
import type { useRules } from "@/hooks/use-rules";
import type { useTmdb } from "@/hooks/use-tmdb";
import type { useTools } from "@/hooks/use-tools";
import { RULE_PAGES, pageChanged, type RulePage } from "@/lib/rule-draft";
import { cn } from "@/lib/utils";
import { DuplicatesEditor } from "./duplicates-editor";
import { LanguageCorrectionEditor } from "./language-correction-editor";
import { ProfilesEditor } from "./profiles-editor";
import { SubtitleKindsEditor } from "./subtitle-kinds-editor";
import { TmdbSettings } from "./tmdb-settings";
import { ToolsSettings } from "./tools-settings";
import { TrackNamesEditor } from "./track-names-editor";

type Rules = ReturnType<typeof useRules>;

/** A page of the settings: one of the rule pages, or a service (D29, D30). */
export type SettingsPage = RulePage | ServicePage;

type ServicePage = "tmdb" | "tools";

const SERVICE_PAGES: { id: ServicePage; title: string; description: string }[] = [
  {
    id: "tmdb",
    title: "TMDB",
    description:
      "The Movie Database gives the original language of films and series, for the proposals. It needs your own free API key.",
  },
  {
    id: "tools",
    title: "Tools",
    description:
      "Where Muxo takes MKVToolNix and ffmpeg from. By default it finds them by itself; choose a folder to use your own.",
  },
];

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

/**
 * The settings: navigation on the left, the chosen page on the right. Rule pages share one draft
 * and a bar to save it (D26: saved on purpose, since a change makes every proposal again); a dot
 * marks the pages with unsaved changes. Service pages (TMDB, D29) save on their own. The page is
 * kept by the app, so it stays chosen when the tab changes.
 */
export function SettingsView({
  rules,
  tmdb,
  tools,
  page,
  onPage,
}: {
  rules: Rules;
  tmdb: ReturnType<typeof useTmdb>;
  tools: ReturnType<typeof useTools>;
  page: SettingsPage;
  onPage: (page: SettingsPage) => void;
}) {
  const servicePage = SERVICE_PAGES.find((p) => p.id === page) ?? null;
  const rulePage = servicePage !== null ? null : (RULE_PAGES.find((p) => p.id === page) ?? RULE_PAGES[0]);
  const heading = rulePage ?? servicePage ?? SERVICE_PAGES[0];
  return (
    <div className="flex min-h-full">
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
        <h3 className="mt-4 px-2 text-2xs font-semibold uppercase tracking-wider text-muted-foreground">Services</h3>
        <ul className="flex flex-col gap-0.5">
          {SERVICE_PAGES.map((entry) => (
            <NavEntry
              key={entry.id}
              title={entry.title}
              chosen={entry.id === page}
              unsaved={false}
              onClick={() => onPage(entry.id)}
            />
          ))}
        </ul>
      </nav>

      <div className="flex min-w-0 flex-1 flex-col">
        <div className="flex-1 px-6 py-4">
          <div className="flex max-w-[52rem] flex-col gap-5">
            <header className="flex items-start gap-3">
              <div className="flex min-w-0 flex-1 flex-col gap-1">
                <span className="text-xs text-muted-foreground">{rulePage === null ? "Services" : "Rules"}</span>
                <h2 className="text-xl font-bold">{heading.title}</h2>
                <p className="text-sm text-muted-foreground">{heading.description}</p>
              </div>
              {rulePage !== null && (
                <ResetAllButton disabled={rules.busy || rules.draft === null} onReset={() => void rules.reset()} />
              )}
            </header>
            {rulePage === null ? (
              servicePage?.id === "tools" ? (
                <ToolsSettings tools={tools} />
              ) : (
                <TmdbSettings tmdb={tmdb} />
              )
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
