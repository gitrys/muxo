# Security policy

## Reporting a vulnerability

Please do **not** open a public issue for security problems. Report them privately through
GitHub: on the repository page, go to **Security › Report a vulnerability**
([direct link](https://github.com/gitrys/muxo/security/advisories/new)).

Please include what you found, the steps to reproduce it, the Muxo version or commit, and your
operating system. You will get an answer as soon as possible; Muxo is maintained by one person in
their free time, so there is no fixed response time.

## Supported versions

Only the latest commit on `main` (and, once there are releases, the latest release) gets fixes.

## What is in scope

Muxo is a local desktop app without a server or accounts. Relevant are in particular:

- **API keys** (TMDB, SubDL, OpenSubtitles, SubSource, Jimaku): kept in the system keyring and only sent to their own service.
  A key that ends up in logs, the database, error messages or another host is a vulnerability.
- **Tool downloads** (MKVToolNix, ffmpeg, alass, Python): Muxo connects only to a fixed list of
  hosts over HTTPS, checks every redirect against that list and verifies the published SHA-256
  before it installs anything. A way around any of these checks is a vulnerability. The sync
  engines (ffsubsync, autosubsync) are then installed by `pip` over HTTPS, only in
  the versions and with the SHA-256 hashes built into Muxo.
- **External programs** (`mkvmerge`, `mkvpropedit`, `ffprobe`, `ffmpeg`, `mpv`, `alass`, 7-Zip):
  file names, track names and subtitle files come from untrusted media. If such content can inject
  arguments or commands, or make Muxo write outside the chosen output folder, it is a vulnerability.
- **Archives** (ZIP, RAR, 7z): extracting a file outside the intended folder (path traversal).

Not in scope: problems in the external tools themselves (please report those to their projects),
and attacks that already require control over the user's account or Muxo's data folder.
