import { useState } from "react";
import { ChevronDown, ChevronUp, Folder, FolderPlus, Trash2, Unplug } from "lucide-react";
import type { Favorite, MoveDirection } from "@/bindings";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

// Taken over from MKV Track Worker (folder-sidebar/favorite-list.tsx).

/** Longest name of a favorite, as the backend allows. */
const MAX_LABEL = 100;

/** The name field saves on Enter or when it loses focus, not on every key. */
function LabelInput({ favorite, onRename }: { favorite: Favorite; onRename: (label: string) => void }) {
  const [draft, setDraft] = useState(favorite.label);
  const [shownLabel, setShownLabel] = useState(favorite.label);
  // A rename elsewhere (or the trimmed answer of the backend) replaces the draft.
  if (shownLabel !== favorite.label) {
    setShownLabel(favorite.label);
    setDraft(favorite.label);
  }
  const commit = () => {
    if (draft.trim() !== favorite.label) onRename(draft);
  };
  return (
    <input
      value={draft}
      maxLength={MAX_LABEL}
      onChange={(e) => setDraft(e.target.value)}
      onBlur={commit}
      onKeyDown={(e) => {
        if (e.key === "Enter") commit();
        if (e.key === "Escape") setDraft(favorite.label);
      }}
      aria-label={`Name of favorite ${favorite.label}`}
      title={favorite.path}
      className="h-7 min-w-0 flex-1 rounded-md border bg-background px-2 text-xs focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring"
    />
  );
}

type FavoriteListProps = {
  favorites: Favorite[];
  activeId: number | null;
  /** Favorites whose drive did not answer at the last try. */
  unreachable: ReadonlySet<number>;
  editing: boolean;
  onSelect: (id: number) => void;
  onRename: (id: number, label: string) => void;
  onMove: (id: number, direction: MoveDirection) => void;
  onRemove: (id: number) => void;
  /** The "Add folder" tile after the last favorite. */
  onAdd: () => void;
};

export function FavoriteList({
  favorites,
  activeId,
  unreachable,
  editing,
  onSelect,
  onRename,
  onMove,
  onRemove,
  onAdd,
}: FavoriteListProps) {
  if (editing) {
    return (
      <div className="flex flex-col gap-1 p-2">
        {favorites.map((favorite, index) => (
          <div key={favorite.id} className="flex items-center gap-1">
            <div className="flex flex-col">
              <Button
                variant="ghost"
                size="icon-sm"
                className="h-3.5 w-5"
                disabled={index === 0}
                onClick={() => onMove(favorite.id, "up")}
                aria-label={`Move ${favorite.label} up`}
              >
                <ChevronUp className="h-3 w-3" />
              </Button>
              <Button
                variant="ghost"
                size="icon-sm"
                className="h-3.5 w-5"
                disabled={index === favorites.length - 1}
                onClick={() => onMove(favorite.id, "down")}
                aria-label={`Move ${favorite.label} down`}
              >
                <ChevronDown className="h-3 w-3" />
              </Button>
            </div>
            <LabelInput favorite={favorite} onRename={(label) => onRename(favorite.id, label)} />
            <Button
              variant="ghost"
              size="icon-sm"
              className="h-7 w-7 text-destructive hover:text-destructive"
              onClick={() => onRemove(favorite.id)}
              aria-label={`Remove favorite ${favorite.label}`}
              title="Removes the favorite only; the folder stays on disk"
            >
              <Trash2 className="h-3.5 w-3.5" />
            </Button>
          </div>
        ))}
        <p className="px-1 pt-1 text-2xs leading-snug text-muted-foreground">
          Removing a favorite never deletes the folder.
        </p>
      </div>
    );
  }

  // As many tiles per row as fit at 7.5rem each: two at the default width, one at the narrowest
  // (so names stay readable), more in a wide sidebar. Adding is the last tile.
  return (
    <ul className="grid grid-cols-[repeat(auto-fill,minmax(7.5rem,1fr))] gap-1 p-1.5" aria-label="Favorite folders">
      {favorites.map((favorite) => {
        const active = favorite.id === activeId;
        const offline = unreachable.has(favorite.id);
        return (
          <li key={favorite.id}>
            <button
              type="button"
              aria-current={active ? "true" : undefined}
              onClick={() => onSelect(favorite.id)}
              title={offline ? `${favorite.path}\nNot reachable at the last try` : favorite.path}
              className={cn(
                // The transparent border keeps the tile as high as the dashed "Add folder" tile.
                "flex w-full items-center gap-2 rounded-md border border-transparent px-2 py-1 text-left text-sm transition-colors",
                "focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring",
                active
                  ? "bg-accent font-medium text-accent-foreground"
                  : "text-muted-foreground hover:bg-accent/60 hover:text-foreground",
              )}
            >
              <Folder className="h-4 w-4 shrink-0" aria-hidden />
              <span className="min-w-0 flex-1 truncate">{favorite.label}</span>
              {offline && (
                <>
                  <Unplug className="h-3.5 w-3.5 shrink-0 text-destructive" aria-hidden />
                  <span className="sr-only">(not reachable)</span>
                </>
              )}
            </button>
          </li>
        );
      })}
      <li>
        <button
          type="button"
          onClick={onAdd}
          title="Add a favorite folder"
          className={cn(
            "flex w-full items-center gap-2 rounded-md border border-dashed px-2 py-1 text-left text-sm text-muted-foreground transition-colors",
            "hover:border-solid hover:bg-accent/60 hover:text-foreground",
            "focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring",
          )}
        >
          <FolderPlus className="h-4 w-4 shrink-0" aria-hidden />
          <span className="min-w-0 flex-1 truncate">Add folder</span>
        </button>
      </li>
    </ul>
  );
}
