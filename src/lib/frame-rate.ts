/**
 * The frame rate of a video track from the duration of one frame in nanoseconds (D163), e.g.
 * "23.976 fps" or "25 fps"; null when the file does not say. Three decimals tell 23.976 from 24
 * and 29.97 from 30; zeros at the end go, so whole rates have none.
 */
export function formatFrameRate(frameDurationNs: number | null | undefined): string | null {
  if (frameDurationNs == null || !(frameDurationNs > 0)) return null;
  return `${Number((1e9 / frameDurationNs).toFixed(3))} fps`;
}
