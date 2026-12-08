import { Component, type ReactNode } from "react";
import {
  appear,
  appearSpans,
  glide,
  isShown,
  motionRows,
  rowShifts,
  rowTops,
  systemReducesMotion,
  type RowTops,
} from "@/lib/row-motion";

interface RowMotionProps {
  /** The setting "Animate changes" (D99); the system's "reduce motion" switches it off as well. */
  animate: boolean;
  children: ReactNode;
}

/**
 * Lets the rows inside (elements with `data-motion`) glide to their new place after a change and
 * fades and opens new rows (D99; new rows in a row as one block, D157), the FLIP way: where each row was is read just before React changes the
 * page, where it is just after; each row starts where it was and glides to where it is.
 *
 * A class because only `getSnapshotBeforeUpdate` reads the page before the change; an effect
 * comes after it. Reading where a row is on the screen includes a glide still running, so a quick
 * next change goes on from there instead of jumping. Scrolling or zooming between two changes
 * moves nothing: only the moment of a change is measured.
 *
 * A hidden area (the details stay mounted but hidden behind Online subtitles and Audio sync)
 * measures every row at 0; showing it again is a change, so the rows would glide in from the top
 * of the window. Nothing glides when the area is hidden before or after a change.
 */
export class RowMotion extends Component<RowMotionProps> {
  private area: HTMLDivElement | null = null;
  private running: Animation[] = [];

  private active(): boolean {
    return this.props.animate && this.area !== null && !systemReducesMotion();
  }

  getSnapshotBeforeUpdate(): RowTops | null {
    return this.active() && this.area && isShown(this.area) ? rowTops(motionRows(this.area)) : null;
  }

  componentDidUpdate(_props: RowMotionProps, _state: unknown, before: RowTops | null) {
    if (!before || !this.area) return;
    // Where the rows are now without the glides of the last change: the place they go to.
    for (const animation of this.running) animation.cancel();
    this.running = [];
    if (!isShown(this.area)) return;
    const rows = motionRows(this.area);
    const { moved, added } = rowShifts(before, rowTops(rows));
    for (const [key, shift] of moved) {
      const row = rows.get(key);
      if (!row) continue;
      const { keyframes, options } = glide(shift);
      this.running.push(row.animate(keyframes, options));
    }
    const fresh = new Set(added);
    const spans = appearSpans(
      [...rows].map(([key, row]) => {
        const box = row.getBoundingClientRect();
        return { key, top: box.top, height: box.height, added: fresh.has(key) };
      }),
    );
    for (const key of added) {
      const row = rows.get(key);
      const span = spans.get(key);
      if (!row || !span) continue;
      for (const { keyframes, options } of appear(span.from, span.to)) this.running.push(row.animate(keyframes, options));
    }
  }

  componentWillUnmount() {
    for (const animation of this.running) animation.cancel();
  }

  render() {
    return (
      <div ref={(element) => void (this.area = element)} className="contents">
        {this.props.children}
      </div>
    );
  }
}
