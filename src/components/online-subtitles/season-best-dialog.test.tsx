import { render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import type { SubdlQuota } from "@/bindings";
import { SeasonBestDialog } from "./season-best-dialog";

function renderDialog(service: string, downloads: SubdlQuota | null) {
  render(
    <SeasonBestDialog
      season={{ id: "season:show:1", title: "Show · Season 1", episodes: [] }}
      group={{ code: "DE", name: "German", subtitles: [] }}
      files={new Map()}
      service={service}
      downloads={downloads}
      onAdd={vi.fn()}
      onCancel={vi.fn()}
    />,
  );
  return screen.getByRole("dialog").textContent;
}

describe("Add to episodes: the quota it names (D225)", () => {
  it.each(["SubDL", "OpenSubtitles"])("is that of %s when it was searched", (service) => {
    expect(renderDialog(service, { today: 17, limit: 20, remaining: 3 })).toContain(
      `Each one is a download of ${service}’s daily quota.`,
    );
  });

  it.each(["Jimaku", "SubDL and Jimaku"])("is none for %s", (service) => {
    expect(renderDialog(service, null)).not.toContain("quota");
  });
});
