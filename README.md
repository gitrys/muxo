# Muxo

[![Latest release](https://img.shields.io/github/v/release/gitrys/muxo)](https://github.com/gitrys/muxo/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/gitrys/muxo/total)](https://github.com/gitrys/muxo/releases)
[![License: GPL-3.0-or-later](https://img.shields.io/github/license/gitrys/muxo)](LICENSE)
![Platform: Windows | Linux (untested)](https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20(untested)-informational)
![Built with Tauri 2, Rust and React](https://img.shields.io/badge/built%20with-Tauri%202%20%C2%B7%20Rust%20%C2%B7%20React-orange)
![Vibe-coded with Claude Code](https://img.shields.io/badge/vibe--coded-Claude%20Code-blueviolet)
[![Stars](https://img.shields.io/github/stars/gitrys/muxo)](https://github.com/gitrys/muxo/stargazers)

Muxo is a desktop app for Windows and Linux (Wayland) that cleans up the tracks of MKV files.
It reads whole folders, suggests per file which audio and subtitle tracks to keep, in which order
and with which flags, and then writes the result with MKVToolNix: a full remux with `mkvmerge`,
or a quick in-place edit of the header with `mkvpropedit`.

![Muxo with a film open: the suggested tracks with their order, flags and names](docs/images/main.png)

> **Status:** early (0.x). Muxo is used daily on Windows by its author.
>
> **Linux is pretty much untested for now.** It builds and has only been tried under WSL2 (WSLg,
> Wayland), not on a real Linux desktop. Development currently focuses on Windows (new features and
> bug fixes); Linux will be tested properly later. Bug reports from Linux are welcome.

> **Vibe-coded:** Muxo is written almost entirely by an AI coding assistant (Claude Code), directed
> and tested by its author. Every change runs through automated checks (Rust and TypeScript tests,
> Clippy, ESLint), and the reasons behind it are recorded in [`docs/decisions.md`](docs/decisions.md).
> Muxo is still young: keep a backup of files you care about.

## Download

Windows 11, 64-bit (Windows 10 with the WebView2 runtime should work but is untested): download `Muxo-<version>-windows-x64.zip` from the
[releases](https://github.com/gitrys/muxo/releases), unpack it into a folder of its own and start
`muxo.exe`. Muxo is portable: it keeps its data (`portable_data/`) and the tools it installs
(`tools/`) next to `muxo.exe`, so choose a folder you can write to, not `C:\Program Files`. The
program is not signed, so Windows SmartScreen warns on the first start (More info › Run anyway).
To update, replace `muxo.exe` and keep the two folders. Changes per version: [CHANGELOG.md](CHANGELOG.md).

Linux: build from source (see below). Pretty much untested so far, see the status note above.

## Features

- **Folders and files:** add by dialog or drag and drop, all video formats `mkvmerge` reads; films
  and series grouped, search, multi-select, exclusions by folder or file name. A folder sidebar with
  favourites, watched folders, "new since last visit" and ZIP/RAR/7z archives.
- **Seasons and series:** a season or series opens on the right with all its episodes; the bulk
  editor keeps or removes a track in every episode, one episode or one season at once.
- **Track analysis** with `mkvmerge -J` and `ffprobe`, several files in parallel.
- **Suggestions by rules:** free language profiles (any number of languages, each with its own
  order of audio and subtitle kinds), keep/remove, order, flags (default, forced, hearing impaired,
  commentary, original) and track names from templates. Every suggestion can be overridden per track.
  SDH subtitles can be kept only when there is no full subtitle in the same language.
- **Original language from TMDB:** films and series are matched by name and year, the match can be
  corrected by hand. Without a key Muxo works with the languages in the files.
- **Remux and quick edit** as background jobs with progress, cancel and retry; they survive a restart.
  Remuxed files are named by a template from the TMDB title ("Das Boot (1981).mkv",
  "Series - S01E03.mkv"), and Muxo reads each new file back to check it matches the plan. Files
  that are incomplete or were changed since their analysis are refused. While jobs run the PC
  stays awake, and when they are done Muxo can shut it down, hibernate or put it to sleep, and
  put a server to sleep over SSH (with keep-on times, for example for a backup).
  Before Muxo sends an SSH password it shows the server's fingerprint for you to confirm.
- **Activity center** in the bottom bar: what is running, what needs you (with buttons to retry,
  confirm or jump to the file) and what finished today, plus the state of tools and services.
  When the jobs end while Muxo is in the background, the taskbar button flashes and a desktop
  notification says how they ended.
- **External subtitles:** add SRT, ASS, VTT and VobSub (.idx + .sub) files to a remux, from disk,
  from archives or per season.
- **Online subtitles** from SubDL, OpenSubtitles, SubSource and, for anime, Jimaku: pick one service
  or several for one shared list, filter by language, HI and fit, and add a result to the file in
  one click. "Only missing" shows just the files that still lack a wanted subtitle and says what
  is missing; a whole season can be searched at once, and a season pack is spread over its episodes.
- **Compare cues:** Ctrl+click two subtitle tracks in the track table and compare them cue by cue,
  text and timing side by side; the Subtitles tab does the same for two subtitle files.
- **Subtitles tab:** an editor for single subtitles with an mpv preview, removing hearing-impaired
  text with a preview of every change (also for subtitle files without a video), and timing sync
  with LAPSE, alass, ffsubsync or autosubsync.
- **Audio sync tab:** add an audio track from another release of the same film or season. Muxo
  measures the offset, shows both tracks as waveforms, lets you listen to both at once and correct
  the offset, and adds the track to one file or to all episodes of a season at once. A release at
  another speed (PAL) is stretched to fit.
- **Tools:** Muxo finds MKVToolNix, ffmpeg, mpv, LAPSE, alass and 7-Zip, shows their versions and,
  on Windows, downloads and installs MKVToolNix, ffmpeg and mpv itself (with checksum, backup and
  rollback); LAPSE, alass and the Python sync engines it installs on both systems, the Python
  engines in fixed versions with checksums. On Linux it shows the package to install for the rest.
- **Settings** save by themselves a moment after a change, with Undo, and a search field finds
  pages and options by name. A backup holds the settings, rules, servers and favourite folders,
  and if you like the API keys and logins too, encrypted with a password of your own.
- **Update check:** at most once a day Muxo asks GitHub for a newer release and says so; this can
  be switched off under Settings › About.

## Screenshots

The screenshots show generated demo files (test pattern, test tones, made-up subtitles); only the
online search shows real results.

| | |
|---|---|
| **A season with all its episodes**<br>![Season view with the episodes open one below the other](docs/images/season.png) | **Bulk editor**: one track kept or removed in every episode<br>![Bulk editor matrix of tracks and episodes](docs/images/bulk-editor.png) |
| **Online subtitles**, grouped by language, with HI and fit filters<br>![Online subtitles tab with the results for a film](docs/images/online-subtitles.png) | **Compare cues** of two subtitle tracks<br>![Compare cues dialog with an English and a German track side by side](docs/images/compare-cues.png) |
| **Remove HI** with a preview of every change<br>![Remove HI preview with the removed sound descriptions struck through](docs/images/remove-hi.png) | **Subtitle sync** with LAPSE<br>![Subtitles tab with the LAPSE sync panel](docs/images/subtitle-sync.png) |
| **Audio sync**: offset measured, both tracks as waveforms<br>![Audio sync tab with a constant offset and two waveforms](docs/images/audio-sync.png) | **Visual sync** with mpv inside Muxo<br>![Visual sync with two scenes set in the embedded mpv](docs/images/visual-sync.png) |
| **Activity center**: running, needs you, finished today<br>![Activity center open in the bottom bar](docs/images/activity-center.png) | **Settings** with search, here the language profiles<br>![Settings with the search field and the profiles page](docs/images/profiles.png) |
| **Light and dark**, colour schemes, corners and zoom<br>![Main, dark on the left and light on the right](docs/images/theme.png) | |

## Requirements

| Tool | Needed for | Windows | Linux |
|---|---|---|---|
| [MKVToolNix](https://mkvtoolnix.download/) | reading tracks, remux, quick edit | installed by Muxo | `sudo apt install mkvtoolnix` |
| [ffmpeg](https://ffmpeg.org/) | `ffprobe` analysis; `ffmpeg` for subtitle sync | installed by Muxo | `sudo apt install ffmpeg` |
| [mpv](https://mpv.io/) | preview (optional) | installed by Muxo | package manager |
| [LAPSE](https://github.com/Schwponaco-org/lapse) | subtitle sync, the default engine (optional) | installed by Muxo | installed by Muxo |
| [alass](https://github.com/kaegi/alass) | subtitle sync (optional) | installed by Muxo | installed by Muxo |
| Python with ffsubsync / autosubsync | subtitle sync (optional) | installed by Muxo | installed by Muxo |
| [7-Zip](https://www.7-zip.org/) | RAR and 7z archives, also from Jimaku (optional; from Jimaku only 25.00 or newer) | install or set its folder | package manager |

API keys are your own and optional: a [TMDB](https://www.themoviedb.org/settings/api) key for
original languages and a [SubDL](https://subdl.com/), [OpenSubtitles](https://www.opensubtitles.com/),
[SubSource](https://subsource.net/) or [Jimaku](https://jimaku.cc/) key for online subtitles
(OpenSubtitles optionally with your account). Muxo keeps them in the system keyring.

## Data

- Windows: `portable_data/` next to `muxo.exe` (portable).
- Linux: `$XDG_DATA_HOME/muxo`, else `~/.local/share/muxo`.
- Override with the environment variable `MUXO_DATA_DIR`.

The folder holds the SQLite database, logs (`logs/`, crash reports in `logs/crash.log`) and caches.

## Building from source

Prerequisites: [Rust](https://rustup.rs/) (stable, edition 2024), Node.js with npm 11, and the
[Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/) for your system
(on Windows the Visual Studio Build Tools and WebView2, on Linux WebKitGTK). On Linux the
sound output also needs the ALSA headers: `sudo apt install libasound2-dev pkg-config`.

```sh
npm install
npm run tauri dev      # development build with hot reload
npm run tauri build -- --no-bundle   # release build: target/release/muxo.exe, portable, no installer
```

Checks:

```sh
npm run typecheck && npm run lint && npm test
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
cargo test --workspace   # needs external tools, see below
```

GitHub Actions runs these checks on Linux for every push to `main` (`.github/workflows/ci.yml`),
with the unit tests, the integration tests that need only MKVToolNix and ffmpeg, and
`cargo deny check`.

The tests in `core/tests/` run against the small, synthetic MKV files in `tests/fixtures/` and need
MKVToolNix and ffmpeg: in `tools/`, on the `PATH`, or via `MUXO_MKVMERGE`, `MUXO_MKVPROPEDIT`,
`MUXO_FFPROBE` and `MUXO_FFMPEG`. The sync and installation tests also need alass, LAPSE, mpv and
Muxo's Python with the sync engines.
`cargo test` also regenerates the TypeScript bindings in `src/bindings.ts`.

## Project layout

- `core/` (crate `muxo-core`): the application logic, without Tauri: data model, SQLite, jobs,
  tools, rules and suggestions, platform differences (`core/src/platform/`).
- `src-tauri/` (crate `muxo`): the thin Tauri layer with commands and events.
- `src/`: the React interface (TypeScript, Tailwind, Radix).
- `docs/decisions.md`: architecture and technical decisions with their reasons (in German).

Most project documents (`docs/`, `TODO.md`, `AGENTS.md`) are written in German; code, comments and
commit messages are in English.

## Contributing

Bug reports and ideas are welcome as [issues](https://github.com/gitrys/muxo/issues). For larger
changes please open an issue first, so we can agree on the approach before you write code.
Security problems: see [SECURITY.md](SECURITY.md).

## Credits

The app lists its data sources and all the tools it uses under Settings › About.

- [MKVToolNix](https://mkvtoolnix.download/) by Moritz Bunkus does the actual work on the files.
- Titles, years and original languages come from [The Movie Database (TMDB)](https://www.themoviedb.org/).
  This application uses TMDB and the TMDB APIs but is not endorsed, certified, or otherwise approved by TMDB.
- Online subtitles come from [SubDL](https://subdl.com/), [OpenSubtitles](https://www.opensubtitles.com/),
  [SubSource](https://subsource.net/) and, for anime, [Jimaku](https://jimaku.cc/).

## License

Muxo is free software under the [GNU General Public License v3.0 or later](LICENSE).
