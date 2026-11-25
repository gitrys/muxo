import type { PackageStatus_Serialize, ToolUpdate_Serialize } from "@/bindings";

/**
 * Updates of the tools Muxo installs (D67). Which update is pending the backend says with each
 * package (`pendingUpdate`, D84); here only the words are made.
 */

/** One line about the check: how many updates, or that all is current, and which checks failed. */
export function describeUpdateCheck(
  updates: ToolUpdate_Serialize[],
  packages: PackageStatus_Serialize[],
): string {
  const pending = packages.filter((pkg) => pkg.pendingUpdate !== null).map((pkg) => pkg.displayName);
  const failed = updates
    .filter((u) => u.error !== null)
    .map((u) => packages.find((pkg) => pkg.package === u.package)?.displayName ?? u.package);
  const parts = [pending.length === 0 ? "Everything is up to date." : `Updates available: ${pending.join(", ")}.`];
  if (failed.length > 0) parts.push(`Could not check: ${failed.join(", ")}.`);
  return parts.join(" ");
}
