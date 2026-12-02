# Changelog

All notable changes to Muxo are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/): while Muxo is at 0.x, a new minor version (0.2.0) brings
new features, a new patch version (0.1.1) only fixes.

## [Unreleased]

## [0.2.0] – 2026-12-02

### Added

- **Mapped network drives:** a drive letter such as `Z:` now names the server behind it, so Muxo
  recognises a server that is off on mapped drives too, not only on `\\server\share` paths.
- **Sync engine as a list:** Settings › Subtitle files, the sync panel of the Subtitles tab and the
  sync dialog offer only installed engines (plus the chosen one while it is missing, marked
  "not installed"); "N more engines in Tools…" leads to the Tools view to install the others.

### Fixed

- With a server switched off, choosing or opening the output folder no longer freezes the window
  until Windows gives up; Muxo asks the server first and answers within a few seconds.
- "Show in folder", playing in mpv, "Re-analyse", the mkvmerge command and exporting a subtitle no
  longer freeze the window when the file or folder is on a server that is off.
- Removing the last favourite while editing the favourites no longer leaves the sidebar blank until
  a restart; "Add folder" comes back.
- Visual sync: the "Play … and back" slider keeps its new value when let go, and while a scene
  plays its button turns into "Pause".

### Changed

- Profile editor: profiles are spaced further apart and have a tinted header, so each reads as a
  block of its own.

## [0.1.1] – 2026-12-02

### Changed

- Updated Tauri from 2.12 to 2.13 (wry 0.58, tao 0.38, dialog plugin 2.9). On Linux this moves
  the GTK bindings to gtk 0.19 and webkit2gtk 3 with glib 0.22, which fixes the glib advisory
  GHSA-wrw7-89jp-8q8g (unsound `VariantStrIter`). The Windows build never contained glib.

### Security

- Updated cross-spawn to 7.1.2 (GHSA-ghv9-86vm-4v8m). It is only used by the development tools
  (ESLint) and was never part of the app.

## [0.1.0] – 2026-12-02

First public release, for Windows (portable, 64-bit).

### Added

- **Library:** add folders and files by dialog or drag and drop; films and series grouped; search,
  multi-select, exclusions; the list survives a restart.
- **Folder sidebar:** favourites, watched folders, "new since last visit", recycle bin, subtitles
  from ZIP, RAR and 7z archives.
- **Analysis** with `mkvmerge -J` and `ffprobe`, several files in parallel.
- **Suggestions by rules:** language profiles, keep/remove, order, flags and track names from
  templates; every suggestion can be overridden per track.
- **Original language from TMDB**, with manual correction of the match.
- **Remux** with `mkvmerge` and **quick edit** in place with `mkvpropedit`, as background jobs that
  survive a restart.
- **External subtitles:** add SRT and ASS files from disk, archives, per season, or online via SubDL.
- **Subtitles tab:** editor for single subtitles with an mpv preview inside Muxo's window; timing
  sync with alass, ffsubsync or autosubsync; removing hearing-impaired cues.
- **Tools:** finds MKVToolNix, ffmpeg, mpv, alass and 7-Zip; downloads and updates MKVToolNix,
  ffmpeg, alass and the Python sync engines itself (fixed HTTPS hosts, SHA-256, rollback).
- **Settings** for rules, naming, services, tools, appearance, keyboard and logging; About page
  with credits.

### Known limitations

- Windows only as a download. The program is not signed, so Windows SmartScreen warns on the first
  start ("Windows protected your PC" › More info › Run anyway).
- Linux (Wayland) builds from source and has only been tested under WSL2 (WSLg); tools that Muxo
  installs itself (alass, Python) go next to the program, which may fail where that folder is
  read-only.
- No automatic updates: download the new ZIP and replace `muxo.exe`, keeping `portable_data/`
  and `tools/`.

[Unreleased]: https://github.com/gitrys/muxo/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/gitrys/muxo/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/gitrys/muxo/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/gitrys/muxo/releases/tag/v0.1.0
