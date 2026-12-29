import { type FileActions } from "@/components/file-details";
import { QuickEditDialog, RemoveFilesDialog } from "@/components/file-list-menu";
import { ApplyEditsDialog } from "@/components/apply-edits-dialog";
import { RemuxCommandDialog } from "@/components/remux-command-dialog";
import { SeasonSubtitlesDialog } from "@/components/season-subtitles-dialog";
import { SyncDialog } from "@/components/sync-dialog";
import { OriginalLanguageDialog } from "@/components/original-language-dialog";
import { useLibrary } from "@/hooks/use-library";
import { useSubtitleSynced } from "@/hooks/use-subtitle-synced";
import { useRemux } from "@/hooks/use-remux";
import { useWork } from "@/hooks/use-work";
import { useTmdb } from "@/hooks/use-tmdb";
import { SYNC_SETTINGS, toolCard } from "@/lib/navigation";
import type { MainDialogsState } from "@/hooks/use-main-dialogs";
import type { Navigation } from "@/hooks/use-navigation";

/** The dialogs of Main (see `useMainDialogs`); each shows while it is open for something still listed. */
export function MainDialogs({
  dialogs,
  library,
  remux,
  tmdb,
  work,
  nav,
  synced,
  quickLanguages,
  fileActions,
}: {
  dialogs: MainDialogsState;
  library: ReturnType<typeof useLibrary>;
  remux: ReturnType<typeof useRemux>;
  tmdb: ReturnType<typeof useTmdb>;
  work: ReturnType<typeof useWork>;
  nav: Navigation;
  synced: ReturnType<typeof useSubtitleSynced>;
  /** The quick choices of the original language: the saved profiles' languages (D48). */
  quickLanguages: string[];
  fileActions: FileActions;
}) {
  const { files } = library;
  const { jump, fromFile } = nav;
  const { syncFor, setSyncFor, commandFor, setCommandFor, seasonAdd, setSeasonAdd, applyFrom, setApplyFrom } = dialogs;
  const { removeFilesFor, setRemoveFilesFor, languageFor, setLanguageFor, quickEditFor, setQuickEditFor } = dialogs;
  const syncFile = syncFor === null ? null : (files.find((f) => f.path === syncFor.path) ?? null);
  const syncTrack =
    syncFile?.status.status === "ready" && syncFor !== null
      ? (syncFile.status.tracks.find((t) => t.id === syncFor.trackId) ?? null)
      : null;
  const applySource = applyFrom === null ? null : (files.find((f) => f.path === applyFrom) ?? null);
  const removeFiles = removeFilesFor === null ? [] : files.filter((f) => removeFilesFor.includes(f.path));
  const languageFiles = languageFor === null ? [] : files.filter((f) => languageFor.includes(f.path));
  const quickEditFiles = quickEditFor === null ? [] : files.filter((f) => quickEditFor.includes(f.path));
  return (
    <>
      {syncFile !== null && syncFor !== null && syncTrack?.external && (
        <SyncDialog
          file={syncFile}
          trackId={syncFor.trackId}
          subtitleName={syncTrack.external.fileName}
          onCancel={() => setSyncFor(null)}
          // Back from the tools or the options opens the dialog again (D80).
          onShowTool={(tool) => {
            const from = fromFile(syncFor.path, { trackId: syncFor.trackId, openRow: true }, { kind: "sync", ...syncFor });
            setSyncFor(null);
            jump({ tab: "main", view: "tools", anchor: toolCard(tool) }, from);
          }}
          onOpenOptions={() => {
            const from = fromFile(syncFor.path, { trackId: syncFor.trackId, openRow: true }, { kind: "sync", ...syncFor });
            setSyncFor(null);
            jump({ tab: "settings", page: "subtitle-files", anchor: SYNC_SETTINGS }, from);
          }}
          onStart={(audioTrackId, engine) => {
            const target = syncFor;
            setSyncFor(null);
            void library.syncSubtitle(target.path, target.trackId, audioTrackId, engine).then((id) => {
              if (id !== null) synced.remember(id, target.path, target.trackId, audioTrackId);
            });
          }}
        />
      )}
      {commandFor !== null && (
        <RemuxCommandDialog
          path={commandFor}
          name={files.find((f) => f.path === commandFor)?.name ?? commandFor}
          onClose={() => setCommandFor(null)}
        />
      )}
      {applySource !== null && (
        <ApplyEditsDialog
          source={applySource}
          files={files}
          isLocked={(f) => work.locked(f.path)}
          onCancel={() => setApplyFrom(null)}
          onApply={(targets) => {
            setApplyFrom(null);
            const changes = applySource.status.status === "ready" ? applySource.status.proposal.editCount : 0;
            void library.applyEdits(applySource.path, targets, changes);
          }}
        />
      )}
      {seasonAdd !== null && (
        <SeasonSubtitlesDialog
          season={seasonAdd.season}
          subtitles={seasonAdd.subtitles}
          onCancel={() => setSeasonAdd(null)}
          onAdd={(groups) => {
            setSeasonAdd(null);
            void library.addSubtitlesToEpisodes(groups);
          }}
        />
      )}
      {removeFiles.length > 0 && (
        <RemoveFilesDialog
          files={removeFiles}
          onCancel={() => setRemoveFilesFor(null)}
          onConfirm={() => {
            void library.removeFiles(removeFiles.map((f) => f.path));
            setRemoveFilesFor(null);
          }}
        />
      )}
      {quickEditFiles.length > 0 && (
        <QuickEditDialog
          files={quickEditFiles}
          onCancel={() => setQuickEditFor(null)}
          onConfirm={() => {
            void remux.quickEdit(quickEditFiles.map((f) => f.path));
            setQuickEditFor(null);
          }}
        />
      )}
      {languageFiles.length > 0 && (
        <OriginalLanguageDialog
          open
          onOpenChange={(open) => !open && setLanguageFor(null)}
          target={
            languageFiles.length === 1 && languageFiles[0]
              ? {
                  kind: "file",
                  file: languageFiles[0],
                  tmdb,
                  quickLanguages,
                  onSetFile: fileActions.setOriginal,
                  onSetSeries: fileActions.setSeriesOriginal,
                  onOpenTmdbSettings: () => fileActions.openTmdbSettings(languageFor ?? []),
                }
              : {
                  kind: "files",
                  files: languageFiles,
                  quickLanguages,
                  onSet: (language) => library.setOriginalLanguage(languageFor ?? [], language),
                }
          }
        />
      )}
    </>
  );
}
