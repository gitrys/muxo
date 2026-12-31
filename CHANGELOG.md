# Changelog

All notable changes to Muxo are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/): while Muxo is at 0.x, a new minor version (0.2.0) brings
new features, a new patch version (0.1.1) only fixes.

## [Unreleased]

## [0.12.0] – 2026-12-31

### Added

- **Expand all / Collapse all in the Online subtitles list:** right-click a series or season
  heading to open or close all seasons of that series at once, as in Main.
- **Confirm for a whole season:** an uncertain TMDB match can be confirmed right in the head of a
  season or series, as at a single file.
- **Online subtitles name the languages without a result** ("No results in German.").
- **Server fingerprint before the SSH password:** when you set up a server, Muxo shows the
  fingerprint of its key and sends the password only after you confirmed it.

### Changed

- **Season and series matrix in the profile's order:** the rows follow the order the profile gives
  the tracks (e.g. Forced before Full subtitles), even when a track is missing in some episodes,
  instead of the track order of the first episode.
- **States you can tell without colour:** the matrix marks removed tracks with an x and partly kept
  ones with a minus, and flags of removed tracks are grey. Checkboxes, lists and scrollbars are
  dark in the dark versions.
- **The remux button leaves out files that are done** and says how many need a review. "Remux
  again" still writes a done file once more.
- **Sync engines in fixed versions:** ffsubsync, autosubsync, PyTorch and silero are installed in
  versions fixed by Muxo and checked against their SHA-256. What is already installed stays until
  you reinstall or update Muxo's Python.
- **Shorter messages:** a message about many files names three and counts the rest; "Copy" still
  copies all.

### Fixed

- **Remux and Edit in place**
  - refuse a file that was changed since its analysis;
  - refuse an MKV that is incomplete, e.g. from a copy that broke off, and report a result that is
    clearly shorter than its source. Audio sync refuses incomplete files too.
- **Tracks and rules**
  - Audio that may be the original stays, with a note under Review, while the original language is
    unknown; before, it could be removed without a word.
  - A short forced subtitle no longer replaces a full one of the same name and language.
  - A film of the same name from another year no longer counts as a sure TMDB match.
  - Subtitle file names give only real language codes (`Film.jp.srt` made the remux fail), and
    names in every script are matched with their video.
- **Subtitles**
  - "Shift" and Visual sync no longer move lines with differently written times to the start of the
    film.
  - SRT files with spaces in empty lines, or empty lines within a cue, keep all their text.
  - Sync to audio is right for audio tracks that start late.
  - Visual sync keeps to its lines after "Remove HI".
  - Jimaku no longer offers files of another season.
- **Audio sync:** replacing a file forgets the offset of the old one, and a small limit for decoded
  audio no longer makes Muxo decode again and again.
- **File list and jobs**
  - Files on a server that is off at the start keep their analysis and "Done".
  - "Retry" no longer runs beside another job of the same file.
  - Changes that could not be saved are saved with the next one.
- **Settings and backup**
  - "Reset to defaults" holds, and saving no longer takes the cursor out of a field.
  - A backup can be restored even when the current database is damaged, and restored keys count at
    once.
  - Removing a key while the system keyring is locked now says that it failed.
- **Servers:** a new server closes its form and uses the SSH password; the setup no longer breaks
  another key in `authorized_keys`.
- **mpv:** playing a cue no longer blocks the window, and a jump right after the start works.
- **silero** can be switched on again; its installation had failed since 2026-12-17.
- **Linux:** updated the D-Bus library (zbus) because of known security holes (RUSTSEC-2026-0724,
  RUSTSEC-2026-0740, RUSTSEC-2026-0741).

## [0.11.0] – 2026-12-11

### Added

- **Compare two subtitle tracks right in Main:** Ctrl+click picks subtitle tracks in the track
  table; with two picked, "Compare cues…" in the right-click menu or the "⋯" compares them. Esc
  takes the picks back. The Subtitles tab does the same for two subtitle files.
- **Muxo tells you when the jobs are done** while its window is in the background: the taskbar
  button flashes and a desktop notification says how they ended ("2 jobs done, 1 failed.").
  Switch it off under Settings › Power › "Tell me when jobs are done".
- **Search in the settings:** a field over the settings' list finds pages and options by name.
- **Online subtitles:** a toggle "Only missing" shows just the files that lack a wanted subtitle,
  each row says what is missing, and the frame rate of each file is shown.
- **The file list can be made wider or narrower** by dragging its edge or with the arrow keys; the
  width is kept.
- **Password strength** under the backup password, with a hint to use a passphrase.

### Changed

- **Settings save by themselves** a moment after a change, with Undo; "Save rules" and the other
  Save buttons are gone (service keys keep "Check & save"). The settings are grouped anew: Files,
  Online services, System, App.
- **Calmer track table:** Muxo switches on every track it keeps, so the Enabled column is gone
  (the changes still list "Enabled on"). Removed tracks are grey text instead of a faded row.
- **Online subtitles results:** the language heads each group, the source is a small label before
  the release, and filters are chips.
- **Buttons that cannot be used say why** in their tooltip and can still be reached with Tab.
- **Focus is easier to see:** one clear focus ring everywhere and a bar on the highlighted menu
  entry; after removing a file the focus moves to the next one.
- **Dialogs with fields stay open** on a click beside them; Esc, Close and Cancel still close them.
- **Stronger backup encryption:** new backups use stronger key settings, and the password for keys
  and logins needs at least 12 characters. Older backups still open.
- **Smoother with many files:** job and library updates are bundled.

### Fixed

- **Safer with archives and backups from elsewhere:** RAR and 7z from Jimaku open only with 7-Zip
  25.00 or newer (older versions have known security holes; Settings › Tools says when yours is
  too old), archives with more than 500 subtitles are refused, and the key settings in a backup
  are checked before use.

## [0.10.1] – 2026-12-11

### Added

- **Backups with keys and logins:** Settings › App › Backup can now include the API keys, the
  OpenSubtitles login and the SSH keys of the servers, encrypted with a password you choose
  (Argon2id and AES-256-GCM). After a restore Muxo asks for the password and takes them over.

## [0.10.0] – 2026-12-11

### Added

- **Activity center in the bottom bar:** a button with four counters (running or waiting, needs
  you, failed, done today) opens a panel with what is running, what needs you (with buttons to
  retry, confirm or jump to the file) and what finished today, plus the state of tools, services,
  servers and a newer Muxo. It never opens by itself; the button turns orange while something
  needs you. Successful ends of a remux batch, an export, a sync or subtitle processing, and the
  notice about a newer Muxo, show there instead of as pop-up notices; a failed job still pops up,
  with Retry.

- **SubSource as a third source for online subtitles:** add your free SubSource API key under
  Settings › Services › SubSource and choose SubSource in the Online subtitles tab. The services
  are now chosen from a list instead of buttons.
- **Jimaku for Japanese anime subtitles:** add your free Jimaku API key under Settings › Services ›
  Jimaku and choose Jimaku in the Online subtitles tab. It is searched only when Japanese is among
  the chosen languages; single subtitle files and ZIP archives can be added directly, RAR and 7z
  archives with 7-Zip (Settings › Tools); without it they are marked up front, with a way to 7-Zip
  and to the entry on Jimaku.

### Changed

- **Choose the services to search right in the Online subtitles tab:** tick one or several in
  its list (the button says "SubDL" or "2 of 4"); a click on a name searches only that one.
  Several give one list with a Source column. "Both" and its switch in the OpenSubtitles settings
  are gone; a saved choice is taken over. Jimaku joins a list from several only when Japanese is
  among the languages.
- **Episodes in a show folder are grouped by it:** in `<Show>/Season NN/` the show folder now names
  the series too when it names the same show as the file, so release names with and without the
  year no longer split one series into two groups. "Specials" counts as season 0. A series
  language or TMDB match saved for such a series may have to be set again.

## [0.9.0] – 2026-12-11

### Added

- **OpenSubtitles as a second source for online subtitles:** add your OpenSubtitles API key under
  Settings › Services › OpenSubtitles and choose SubDL or OpenSubtitles in the Online subtitles
  tab. Muxo searches by TMDB id, falls back to the name and can send the video's hash for exact
  matches (on by default, can be switched off). Hearing-impaired, forced and machine-translated
  subtitles are marked, and the download count is shown.
- **Download from OpenSubtitles,** optionally with your account. The downloads left today are
  shown under the results; a file taken again within an hour costs no download.
- **Both services in one list:** switch on "Both services in one list" in the OpenSubtitles
  settings, then "Both" in the Online subtitles tab searches SubDL and OpenSubtitles at once. A
  Source column says where each result comes from, and if one service fails, the other's results
  still show.
- **VobSub subtitles (.idx + .sub):** add them to a video like SRT files: found next to the video,
  via "Add subtitle…", dragged from the sidebar or taken from a ZIP archive. Muxo copies the .sub
  together with its .idx and says so when the .sub is missing.
- **Back up and restore the settings:** Settings › App › Backup saves a copy of Muxo's database
  (settings, rules, servers, favorite folders) and restores one at the next start. The file list
  stays as it is. API keys and logins are not in a backup; after a restore Muxo lists what to set
  up again on this PC, with links to each setting.

### Changed

- **The remux batch progress counts by file size,** so a small film added to a large batch no
  longer makes the bar jump back.

### Fixed

- **Manual sync shows the right film:** the mpv inside Muxo's window no longer shows the previous
  file when the editor of another file opens.
- **Shift has a Play/Pause button.**
- **Visual sync steps add up:** ten steps of −0.1 s now make exactly −1 s, and Play/Pause no longer
  moves the scene.
- **Dependencies:** minimatch updated for a security advisory (only used for development).

### Note

- **Linux is pretty much untested for now.** Development focuses on Windows; Linux will be tested
  properly later.

## [0.8.0] – 2026-12-10

### Added

- **Muxo says when a new version is out:** at start, at most once a day, Muxo asks GitHub for the
  newest release and shows "Muxo X is available." with a link to the release page. Settings ›
  About shows the state and has "Check now"; the check can be switched off there.
- **Confirm an uncertain TMDB match:** when the match is already right, "Confirm TMDB match" in the
  file list's menu or the "Confirm" button in the details removes the warning and "Needs review"
  for good. "Look up again" undoes it.
- **Best only per audio slot:** a new box on each audio slot keeps only the best copy of the same
  sound, for example drops AC-3 5.1 next to DTS-HD MA 5.1. The order of the audio formats is a list
  under Settings › Rules › Duplicates and dubs that you sort yourself.
- **Atmos and DTS:X are recognised** in E-AC-3 and DTS tracks and named so, also in track names.
- **Region in track names only when needed:** "English (US)" becomes "English" unless the file has
  English in another region too. Settings › Track names › Language in names can switch this off or
  keep the region for chosen languages.
- **Play a subtitle with the audio in its language:** Play on a subtitle in Main picks the audio
  track a sync of that subtitle would take, not the file's default audio.

### Changed

- **Tracks are no longer switched off by rule, only kept or removed.** Players such as Jellyfin,
  Kodi and mpv show switched-off tracks all the same, so "Disable" worked like "Keep". Rules that
  used it now remove those tracks; a switched-off slot takes no tracks. Files remuxed with Disable
  propose removing those tracks after a new analysis.
- **An enabled slot switches its tracks on** when the file had them off.
- **Audio sync is laid out anew:** the measurement on the left, the settings on the right, with
  two lines to drag. The look of the waveforms is behind a "View" button, so one row of controls
  stays under the waves.
- **Title keywords** in the rules are explained as whole phrases.

### Fixed

- **Forced on video and audio** is now switched off in the file as proposed; before, the remux
  copied it from the source.
- **MP4 subtitles** that mkvmerge writes as SRT no longer count as "differs from the plan" in the
  check after the remux.
- **The details stay still** when switching back to Main.
- **Long names cut in the middle** keep the space at the cut ("English EAC3 Atmos 5.1").
- **Dependencies** updated where a version was yanked (serde, ecdsa).

## [0.7.0] – 2026-12-08

### Added

- **Audio sync stretches a track at another speed:** a release that runs at another speed (PAL
  25 fps against 23.976 fps) is now stretched to the reference's speed and re-encoded when it is
  added, so it fits from start to end instead of drifting apart. Under "New track" › Speed choose
  Resample (speed and pitch together, which undoes the PAL speed-up) or Keep pitch, and FLAC,
  AC-3 or Opus. Play and the waveforms show the track stretched before it is written. In a season,
  episodes at another speed that measure surely are ticked, and each is stretched by its own
  factor.
- **Search a whole season online:** right-click a season heading in Main, use "Search online" in
  the season view or click the season row in Online subtitles: one SubDL search for all its
  episodes. The results show which episodes each one covers and whether it fits the release.
- **Season packs and the best result per episode:** "Add to N episodes…" spreads a season pack
  over the listed episodes; "Add to episodes…" per language adds the best single result to each
  episode, with hearing-impaired versions first or last as your rules say, within the day's quota.
- **Online subtitles and the Subtitles tab are grouped like Main:** Movies, series and seasons
  (and "Without a video" in the Subtitles tab), each list with its own collapsed sections, kept
  across restarts.
- **Main and the Subtitles tab are linked both ways:** "Edit in Subtitles tab…" on an added
  subtitle, "Open N added subtitle(s) in Subtitles tab" in the bulk editor, "Show in Main" stays in
  the season you look at, and "Rules for “without HI”…" is in the Subtitles tab too.
- **"⋯" on group headings:** Movies, series and season headings in Main and the season view have a
  "⋯" button with the same menu as a right-click.

### Changed

- **The bulk editor confirms every change** with a short message saying what changed.
- **"Restore original" for several subtitles asks first**, naming them, while Settings ›
  Appearance › Ask before removing is on.
- **Content Security Policy:** Muxo's window runs only its own code and loads images only from
  itself and TMDB.

### Fixed

- **"Replace source" on a network drive:** the original stays beside the new file as
  `….original.mkv`, as there is no Recycle Bin there; before, Windows could delete it for good.
- **A file of the same name is never replaced:** remux and "New file" in Audio sync reserve their
  name first, so a network drive that briefly does not answer can no longer make them replace an
  existing file. After a stopped "Replace source" the original goes back only when its name is
  surely free.
- **Starting with a server that is off:** cleaning up after an interrupted audio merge, subtitle
  export or subtitle processing no longer holds up the start (about 40 s per job).
- **Adding a folder of a server that is off** says so within about 2 seconds instead of waiting.
- **Settings that cannot be read** at start no longer seem to save: changes are refused with a
  message, where before they were lost on closing.
- **Setting up SSH suspend again** no longer sends the password to a server whose host key changed.
- **Muxo's Python** no longer loads modules from the folder it is started in.
- **Changes during a remux:** every change by hand to a file that waits for or is in a remux is
  refused, not only the original language.
- **Copy buttons** are named for what they copy, for screen readers.
- **Small text** is at least 11 px everywhere; the episode numbers of the bulk editor and the axis
  of the offset chart were 10 px.
- **Dependencies** updated for security advisories (serde_json, curve25519-dalek).

## [0.6.0] – 2026-12-06

### Added

- **Audio sync tab:** line up an audio track from another release of the same film or episode
  and add it to your file. Muxo measures the offset, says when the other release runs at another
  speed or does not match, shows both tracks as waveforms with the offset over time and where
  someone speaks (from the subtitles), and lets you correct it with the mouse, the keys or by hand.
  Listen to the reference, the other track or both at once; the sound is prepared while measuring.
  The new track goes into a new file or replaces the source (the original goes to the Recycle Bin).
- **Audio sync for whole seasons:** with several files on each side Muxo pairs the episodes by
  season and episode, measures them all, ticks the ones it is sure about and adds the tracks with
  "Add tracks to N files". Choose the tracks to measure and to add for all episodes, and change them
  for a single episode; measure with one track (German against German) and add another of the same
  file (Norwegian).
- **Compare two subtitle tracks:** "Compare cues…" in the menu of a subtitle track shows its cues
  beside those of another track, lined up by time, to see which of two similar tracks is better.
- **Frame rate of video tracks** in the track table and the bulk editor ("H.265 · 23.976 fps").
- **Bulk editor:** set the language of a row in every episode, switch Enabled on or off, and add a
  subtitle row as a track without hearing-impaired text in all episodes (right-click or "⋯"). A
  series or season opens in the bulk editor, with a visible switch to the episode list.
- **Same language:** Settings › Language correction › Same language lists codes that count as one
  language, for example `nb` and `nn` as Norwegian (`no`), so such tracks count as the original
  language TMDB names.
- **Conditions on profile slots:** a slot can apply only if the file keeps no track in the
  languages you name, for example English only if there is no German.
- **Expand all and Collapse all in the list:** right-click a series or season heading to open the
  series with all its seasons, or to close its seasons so only they show.
- **Switch off tracks no slot takes:** Settings › Rules › Profiles › Tracks no slot takes now offers
  Keep, Disable or Remove. Disable keeps them in the file, after the tracks the slots take, with
  Enabled and Default off; one audio track always stays on. Saved rules keep their choice.
- **Switch off a slot, or switch off instead of remove:** each audio and subtitle slot of a profile
  has an Enabled box. Off, the slot keeps its tracks in their place but switched off, and it is
  never the default slot. A slot with conditions can remove its tracks or switch them off when a
  condition is met ("If one is kept: Remove | Disable"). A switched-off slot shows pale in the
  editor and as "(off)" in the line of a folded profile.
- **"Forced by cue count" has a switch:** turning it off keeps the share you set.
- **Keep Muxo on top:** the pin in the header keeps Muxo's window above other windows, also after a
  restart.
- **Put a server to sleep after the jobs:** the "Then: …" menu beside the remux button can put a
  server from Settings › Servers to sleep when all jobs are done, before the PC action. Keep-on
  times per server (for example Monday 02:00–06:00 for a backup) keep it on.
- **The file list remembers** which series and seasons are collapsed, across restarts.
- **Job bar on every working tab:** Subtitles, Online subtitles and Audio sync show the same bar
  with the running job and batch as Main, and it lists subtitle processing.

### Changed

- **Words that remove a subtitle:** the "dub keywords" are named for what they do: Settings › Rules
  › Subtitle removal › Remove by title.
- **Tracks removed everywhere move down** in the bulk editor, once the pointer leaves the table.
- **One Muxo per data folder:** starting Muxo a second time on the same data folder only says that
  it is running. Before, the second one took over the jobs of the first and deleted their partial
  files.
- **The suspend question names what writes:** "Suspend" on a server asks first while a remux,
  Quick-Edit, added audio track or subtitle export waits or runs.

### Fixed

- **Remux to a server that is off:** a remux to an output folder there fails at once and a cancel
  ends it at once; before, it sat at 0 % for minutes and the banner counted cancelled files as done.
- **Saving a subtitle to a sleeping server** no longer freezes the window.
- **Original language during a remux:** it can no longer be changed while the file waits for or is
  in a remux, where the file was then marked done without it.
- **Added subtitles:** two added to a file at the same time both stay, and one being synced or
  processed can no longer be removed until the job ends.
- **Refused Cancel or Retry** of a job shows a message where you clicked; the tools panel and the
  Subtitles tab no longer show each other's errors.
- **Copied mkvmerge command:** the line from "Show mkvmerge command" is quoted for PowerShell, so a
  track or file name with `$(…)` or quotes no longer runs as a command when pasted.
- **Small display faults:** removed rows no longer count as selected in the Subtitles tab, blocked
  buttons show their reason on hover, and a "Why" row in the track table opens without its text
  showing through the rows below.
- **Online subtitles with switched-off tracks:** the SubDL tab no longer counts a subtitle that
  Muxo switches off as present, and no longer looks for the language of a switched-off slot.
- **Profile slots line up:** in Settings › Rules › Profiles the kind, Enabled, Default and
  Conditions of every slot sit under each other, also where a slot uses the original language and
  has no code field; the same in the conditions of a slot.
- **Bulk editor columns:** the episode and season columns sit close together right of the track
  names, as with many episodes; with a few episodes they spread over the whole width before.

## [0.5.0] – 2026-12-03

### Added

- **Flags in the bulk editor:** open a row to set Default or Original for a track in every episode,
  one season or one episode at once, for example German audio as default in a whole series.
- **Keep the PC awake:** while jobs wait or run, the PC no longer goes to sleep by itself (Settings ›
  Power, on by default). On Linux this uses `systemd-inhibit`; when the system refuses, the setting
  shows why.
- **When all jobs are done:** Settings › Power can shut the PC down, hibernate or put it to sleep
  once the jobs after a remux or Quick-Edit are done, after a 60-second countdown you can cancel.
  Switch it from the footer beside the remux button, or in Settings › Power. Actions the system
  does not offer (for example hibernation turned off) are greyed out with the reason, and Muxo checks
  again when the jobs are done instead of failing after the countdown.

### Changed

- **Work side by side:** analysis, TMDB lookups and subtitle jobs no longer wait for a running
  remux or Quick-Edit; remuxes still run one after the other, jobs of the same file keep their
  order, and tool installs run alone.

### Fixed

- **Batch progress:** a remux of many files counted up ("1 of 24", "2 of 24" …) and its percentage
  rose steadily; before, each finished file dropped out of the batch ("1 of 23") and the percentage
  started again at 0.

## [0.4.0] – 2026-12-03

### Added

- **Remux check:** after a remux Muxo reads the new file and compares it with the plan (tracks,
  order, codecs, languages, names and flags). A file that differs stays and counts as done, but
  shows "Done · differs from the plan" with the differences in its tooltip and in the bottom bar.
- **Subtitle format in track names:** the subtitle name templates take a `{format}` placeholder
  (SRT, ASS, PGS, VobSub or your own name from Subtitle formats), for names like
  "Full German (PGS)". The default templates stay as they were.

### Changed

- **Toasts:** the text takes the full width and the buttons ("Show tools", "Open folder", "Copy")
  stand below it, so long notices no longer wrap after a few words. Dismiss stays top right.

## [0.3.0] – 2026-12-03

### Added

- **Season and series view:** choosing a season or series in the file list shows all its episodes
  on the right, each as a card with its details and tracks; episodes that need review start open,
  seasons of a series can be collapsed, and Remux at the bottom covers only that group.
- **Bulk editor:** "Bulk edit" in the season or series view lists every track the episodes share
  and keeps or removes it in all episodes, one episode or one season with a click; as a matrix
  (track × episode) or compact list. Each click is one step you can undo.
- **SDH only without Full:** an SDH subtitle slot in a profile can be set to "Only without Full",
  so its subtitles are removed when the file keeps a Full subtitle in that language. On in the
  default profiles; profiles you saved keep their behaviour until you tick it or reset them.
- **File names by template:** Settings › Files › File names names remuxed files from TMDB title,
  year, season and episode (for example "Das Boot (1981).mkv" or "Series - S01E03.mkv"), with a
  live preview; "Keep source name" keeps the old behaviour. An existing file is never overwritten.
- **LAPSE as sync engine:** installable from Tools with one click and the new default engine; it
  matched far more cues than the others in a sync benchmark, also on centre or front audio.
- **mpv with one click** on Windows: Tools installs and updates mpv from its official builds.
- **Subtitles without a video:** subtitle files can be dropped on the Subtitles tab without a video
  to remove hearing-impaired text; the result is saved next to the file as `name.no-hi.srt`.
- **"Ask before removing"** (Settings › Appearance): asks before removing files from the list or
  added subtitles everywhere, or never.
- Right-click in the Subtitles tab acts on all selected subtitles where the entry fits.
- Progress while the audio for a sync is cut out, and autosubsync's progress by its steps.

### Changed

- **Bottom bar:** a "Job" row for the running file and a "Batch" row for all of them, each with its
  own bar; the box above the file details is gone, so the track table no longer jumps.
- **Sync defaults** from a benchmark: "Reject implausible sync" is off, ffsubsync searches up to
  120 s and uses the fine frame rate search. Settings you saved stay; "Reset" brings the new values.
- A sync uses the audio track in the subtitle's language when there is one, instead of the first
  kept audio track.
- Cut-out sync audio is kept until the file is done (or until Muxo closes, as set in
  Settings › Subtitle files), so syncing another subtitle of the same film starts at once.

### Fixed

- alass: a split penalty below 3 broke results and now falls back to the default.
- The hint for a missing mpv no longer points at the old app's folder.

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

[Unreleased]: https://github.com/gitrys/muxo/compare/v0.12.0...HEAD
[0.12.0]: https://github.com/gitrys/muxo/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/gitrys/muxo/compare/v0.10.1...v0.11.0
[0.10.1]: https://github.com/gitrys/muxo/compare/v0.10.0...v0.10.1
[0.10.0]: https://github.com/gitrys/muxo/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/gitrys/muxo/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/gitrys/muxo/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/gitrys/muxo/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/gitrys/muxo/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/gitrys/muxo/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/gitrys/muxo/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/gitrys/muxo/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/gitrys/muxo/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/gitrys/muxo/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/gitrys/muxo/releases/tag/v0.1.0
