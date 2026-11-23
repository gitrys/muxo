/**
 * Dragging inside the app (folder sidebar → file list, a file, the details; D43), driven by pointer
 * events instead of the native drag and drop. Taken over from MKV Track Worker (`lib/app-drag.ts`):
 * on Windows a native drop got lost when the button was released within ~10–30 ms of the last
 * move; a pointerup has no such window. Drops from the file manager stay native (`useFileDrop`)
 * and never pass through here.
 *
 * Drop zones register an element through `appDropZoneRef`. The zone of the innermost registered
 * element under the pointer receives the drop (a file row before the list around it); every zone
 * on the way up hears `onOver`.
 */

/** What can be dragged from the sidebar: folders, videos and subtitles. */
export type DragKind = "directory" | "video" | "subtitle";

export type DragItem = {
  /** The full path, as the backend lists it. */
  path: string;
  name: string;
  kind: DragKind;
};

export type AppDragPoint = {
  clientX: number;
  clientY: number;
  /** Element under the pointer (document.elementFromPoint), null outside the window. */
  element: Element | null;
};

export type AppDropZone = {
  /** Whether a drop here does something. False: "not allowed" cursor and no drop. Default: true. */
  accepts?: (items: DragItem[]) => boolean;
  /** Pointer over this zone or one inside it. `isTarget`: this zone would receive the drop. */
  onOver?: (items: DragItem[], isTarget: boolean) => void;
  onLeave?: () => void;
  onDrop: (items: DragItem[]) => void;
};

/** What the preview and the cursor show. A new object on every change (useSyncExternalStore snapshot). */
export type AppDragView = {
  items: DragItem[];
  clientX: number;
  clientY: number;
  /** The zone under the pointer accepts the drop. */
  accepted: boolean;
};

const zones = new WeakMap<Element, AppDropZone>();

/**
 * Ref callback that registers `el` as a drop zone. A new callback per render is fine: React
 * detaches the old one first, and the old one only unregisters its own zone.
 */
export function appDropZoneRef(zone: AppDropZone): (el: Element | null) => void {
  let current: Element | null = null;
  return (el) => {
    if (current && zones.get(current) === zone) zones.delete(current);
    current = el;
    if (el) zones.set(el, zone);
  };
}

type ActiveDrag = {
  items: DragItem[];
  /** Registered elements under the pointer, innermost first, with the zone they had when entered. */
  chain: Array<{ element: Element; zone: AppDropZone }>;
  view: AppDragView;
};

let active: ActiveDrag | null = null;
const listeners = new Set<() => void>();

function notify(): void {
  for (const listener of listeners) listener();
}

export function subscribeAppDrag(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

export function getAppDragView(): AppDragView | null {
  return active?.view ?? null;
}

/** Cursor and text selection for the whole page while dragging (rules in index.css). */
function setDocumentState(state: "accept" | "reject" | null): void {
  const root = document.documentElement;
  if (state) root.setAttribute("data-app-drag", state);
  else root.removeAttribute("data-app-drag");
}

function zoneChain(element: Element | null): Array<{ element: Element; zone: AppDropZone }> {
  const chain: Array<{ element: Element; zone: AppDropZone }> = [];
  for (let el = element; el; el = el.parentElement) {
    const zone = zones.get(el);
    if (zone) chain.push({ element: el, zone });
  }
  return chain;
}

function acceptsAt(zone: AppDropZone | undefined, items: DragItem[]): boolean {
  if (!zone) return false;
  return zone.accepts ? zone.accepts(items) : true;
}

export function beginAppDrag(items: DragItem[], clientX: number, clientY: number): void {
  if (active) cancelAppDrag();
  window.getSelection?.()?.removeAllRanges();
  active = { items, chain: [], view: { items, clientX, clientY, accepted: false } };
  moveAppDrag(clientX, clientY);
}

export function moveAppDrag(clientX: number, clientY: number): void {
  const drag = active;
  if (!drag) return;
  const chain = zoneChain(document.elementFromPoint(clientX, clientY));
  const stillThere = new Set(chain.map((entry) => entry.element));
  for (const entry of drag.chain) {
    if (!stillThere.has(entry.element)) entry.zone.onLeave?.();
  }
  drag.chain = chain;
  chain.forEach((entry, index) => entry.zone.onOver?.(drag.items, index === 0));
  const accepted = acceptsAt(chain[0]?.zone, drag.items);
  drag.view = { items: drag.items, clientX, clientY, accepted };
  setDocumentState(accepted ? "accept" : "reject");
  notify();
}

function finish(drag: ActiveDrag): void {
  for (const entry of drag.chain) entry.zone.onLeave?.();
  if (active === drag) active = null;
  setDocumentState(null);
  notify();
}

/** Release at (clientX, clientY): the zone under the pointer gets exactly one drop if it accepts. */
export function dropAppDrag(clientX: number, clientY: number): void {
  const drag = active;
  if (!drag) return;
  moveAppDrag(clientX, clientY);
  const target = drag.chain[0];
  // The zone as registered now: a re-render since entering may have replaced its handlers.
  const zone = target ? (zones.get(target.element) ?? target.zone) : undefined;
  const accepted = acceptsAt(zone, drag.items);
  finish(drag);
  if (zone && accepted) zone.onDrop(drag.items);
}

export function cancelAppDrag(): void {
  if (active) finish(active);
}
