import { PanelLeftOpen } from "lucide-react";
import type { Favorite } from "@/bindings";
import { favoriteInitials } from "@/lib/folder-sidebar";

// Taken over from MKV Track Worker (folder-sidebar/folder-rail.tsx); the native title replaces
// the tooltip component Muxo does not have yet.

type FolderRailProps = {
  favorites: Favorite[];
  onExpand: () => void;
  onOpenFavorite: (id: number) => void;
};

const RAIL_BUTTON =
  "flex h-8 w-8 items-center justify-center rounded-md text-muted-foreground hover:bg-accent hover:text-foreground focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring";

/** The folder sidebar folded in: the favorites stay one click away without taking room. */
export function FolderRail({ favorites, onExpand, onOpenFavorite }: FolderRailProps) {
  return (
    <nav aria-label="Folders (folded in)" className="flex w-11 shrink-0 flex-col items-center gap-1 border-r bg-card py-2">
      <button type="button" onClick={onExpand} aria-label="Show folders" title="Show folders" className={RAIL_BUTTON}>
        <PanelLeftOpen className="h-4 w-4" />
      </button>
      {favorites.length > 0 && <div className="my-1 h-px w-6 bg-border" aria-hidden />}
      {favorites.map((favorite) => (
        <button
          key={favorite.id}
          type="button"
          onClick={() => onOpenFavorite(favorite.id)}
          aria-label={`Open favorite ${favorite.label}`}
          title={`${favorite.label}\n${favorite.path}`}
          className={`${RAIL_BUTTON} text-2xs font-semibold`}
        >
          {favoriteInitials(favorite.label)}
        </button>
      ))}
    </nav>
  );
}
