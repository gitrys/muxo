import { CircleAlert, LoaderCircle, TriangleAlert, Wrench } from "lucide-react";
import { APP_VERSION } from "@/bindings";
import { AppTabs } from "@/components/app-tabs";
import { OnTopToggle } from "@/components/on-top-toggle";
import { ServerMenu } from "@/components/server-menu";
import { ThemeToggle } from "@/components/theme-toggle";
import { Button } from "@/components/ui/button";
import { useWork } from "@/hooks/use-work";
import { useAppearance } from "@/hooks/use-appearance";
import { useServers } from "@/hooks/use-servers";
import { useZoomInput } from "@/hooks/use-zoom-input";
import { ZoomIndicator } from "@/components/zoom-indicator";
import { useTools } from "@/hooks/use-tools";
import { SERVER_LIST } from "@/lib/navigation";
import { cn } from "@/lib/utils";
import type { Navigation } from "@/hooks/use-navigation";
import type { MainSelection } from "@/hooks/use-main-selection";

/** The bar at the top: the tabs, the tools, the servers and the look of the window. */
export function AppHeader({
  nav,
  main,
  tools,
  servers,
  appearance,
  zoomIndicator,
  settingsChanged,
  writing,
}: {
  nav: Navigation;
  main: MainSelection;
  tools: ReturnType<typeof useTools>;
  servers: ReturnType<typeof useServers>;
  appearance: ReturnType<typeof useAppearance>;
  zoomIndicator: ReturnType<typeof useZoomInput>;
  /** The rules have changes not saved yet. */
  settingsChanged: boolean;
  /** Files are written right now, which a sleeping server would break off. */
  writing: ReturnType<typeof useWork>["view"]["writing"];
}) {
  const { tab } = nav;
  const { view } = main;
  return (
    // relative: the zoom indicator floats centred over the header (D78).
    <header className="relative flex min-h-12 items-center gap-3 border-b bg-card px-4">
      <ZoomIndicator {...zoomIndicator} />
      <h1 className="text-base font-bold leading-tight">Muxo</h1>
      {/* From the bindings, so it is there at the first paint and nothing shifts. */}
      <span className="text-xs text-muted-foreground tabular-nums">{APP_VERSION}</span>
      <AppTabs current={tab} settingsChanged={settingsChanged} onChange={nav.showTab} />
      <div className="ml-auto flex items-center gap-2 py-2">
        {/* On every tab (G20, D207): elsewhere it opens Main's Tools view, like the notice. */}
        <Button
          size="sm"
          variant="ghost"
          aria-pressed={tab === "main" && view === "tools"}
          onClick={() =>
            tab === "main"
              ? main.setView(view === "tools" ? "files" : "tools")
              : nav.jump({ tab: "main", view: "tools", anchor: null })
          }
          // The label stays "Tools", so nothing shifts once the check is done; what is missing
          // shows in the icon, here and in the "Missing tools" banner.
          title={tools.missing.length > 0 ? "Tools missing" : undefined}
          className={cn(tab === "main" && view === "tools" && "bg-accent")}
        >
          <ToolsIcon checking={tools.checking && tools.status === null} missing={tools.missing.length > 0} warning={tools.hasWarning} />
          Tools
          {tools.missing.length > 0 && <span className="sr-only">(missing)</span>}
        </Button>
        <ServerMenu
          servers={servers}
          writing={writing}
          onOpenSettings={() => nav.jump({ tab: "settings", page: "servers", anchor: SERVER_LIST })}
        />
        <OnTopToggle />
        <ThemeToggle appearance={appearance} />
      </div>
    </header>
  );
}

/** Tool state at a glance; the title and a screen-reader text say it in words. */
function ToolsIcon({ checking, missing, warning }: { checking: boolean; missing: boolean; warning: boolean }) {
  if (checking) return <LoaderCircle className="animate-spin" aria-hidden />;
  if (missing) return <CircleAlert className="text-destructive" aria-hidden />;
  if (warning) return <TriangleAlert className="text-warning" aria-hidden />;
  return <Wrench aria-hidden />;
}

