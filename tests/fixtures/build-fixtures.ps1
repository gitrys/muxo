# Builds the test media in tests/fixtures: short MKVs (5 s black video, silent audio, text subtitles) and
# sidecar subtitle files. Ported from MKV Track Worker (test-media/build-*.ps1) and merged into one script.
#
#   movies/  track layouts for the proposal rules (language columns, subtitle kinds, channels, formats)
#   edge/    edge cases (other original language, wrong tags, codecs, flags, attachment + chapters,
#            real-world titles, many languages, non-ASCII name, series, broken files)
#   subs/    sidecar subtitles for "add external subtitles"
#   align/   non-silent audio tracks with known offsets, for lining up two tracks (D141)
#
# Output is byte-identical for the same ffmpeg and mkvmerge versions (ffmpeg -bitexact, mkvmerge
# --deterministic), so re-running does not change the committed files.
#
# Tools: $env:FFMPEG / $env:MKVMERGE, otherwise PATH, otherwise the repository's tools/ folder.
# Bitmap subtitles (PGS/VobSub) cannot be generated from text: put your own *.sup or *.idx + *.sub into
# tests/fixtures/sources/ (never committed) to get edge/bitmap-subs.mkv.
#
# Usage:  pwsh tests/fixtures/build-fixtures.ps1 [-Clean]
#         -Clean deletes the intermediate files and all generated output before building.
param([switch]$Clean)

$ErrorActionPreference = "Stop"

$Root     = Split-Path -Parent $MyInvocation.MyCommand.Path
$RepoRoot = Split-Path -Parent (Split-Path -Parent $Root)
$Movies   = Join-Path $Root "movies"
$Edge     = Join-Path $Root "edge"
$Subs     = Join-Path $Root "subs"
$Sources  = Join-Path $Root "sources"
$Work     = Join-Path $Root ".work"
$Seed     = "muxo-fixtures"

if ($Clean) {
  foreach ($dir in @($Work, $Movies, $Edge, $Subs, (Join-Path $Root "align"))) {
    if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
  }
}
New-Item -ItemType Directory -Force -Path $Movies, $Edge, $Subs, $Work | Out-Null

function Resolve-Tool([string]$Name, [string[]]$Candidates) {
  $fromEnv = (Get-Item "env:$($Name.ToUpper())" -ErrorAction SilentlyContinue).Value
  if ($fromEnv -and (Test-Path $fromEnv)) { return $fromEnv }

  $onPath = Get-Command $Name -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
  if ($onPath) { return $onPath.Source }

  foreach ($c in $Candidates) {
    $p = Join-Path $RepoRoot $c
    if (Test-Path $p) { return $p }
  }
  throw "Could not find $Name. Set `$env:$($Name.ToUpper()) or put it on PATH."
}

$Ffmpeg   = Resolve-Tool "ffmpeg"   @("tools/ffmpeg/bin/ffmpeg.exe", "tools/ffmpeg/bin/ffmpeg")
$Mkvmerge = Resolve-Tool "mkvmerge" @("tools/mkvtoolnix/mkvmerge.exe", "tools/mkvtoolnix/mkvmerge")
Write-Host "ffmpeg:   $Ffmpeg"
Write-Host "mkvmerge: $Mkvmerge"

# --- Text files: UTF-8 without BOM (unless asked), CRLF line endings, identical on every OS ---

$Utf8NoBom = New-Object System.Text.UTF8Encoding $false
$Utf8Bom   = New-Object System.Text.UTF8Encoding $true

function Write-TextFile([string]$Path, [string[]]$Lines, [switch]$Bom) {
  $dir = Split-Path -Parent $Path
  if ($dir -and -not (Test-Path $dir)) { New-Item -ItemType Directory -Force -Path $dir | Out-Null }
  $text = ($Lines -join "`r`n") + "`r`n"
  $encoding = if ($Bom) { $Utf8Bom } else { $Utf8NoBom }
  [System.IO.File]::WriteAllText($Path, $text, $encoding)
}

function Write-Srt([string]$Path, [string]$Text, [int]$CueCount = 1, [switch]$Bom) {
  $lines = @()
  for ($i = 1; $i -le $CueCount; $i++) {
    $start = [TimeSpan]::FromSeconds(($i - 1) * 4 + 1).ToString("hh\:mm\:ss\,fff")
    $end   = [TimeSpan]::FromSeconds(($i - 1) * 4 + 4).ToString("hh\:mm\:ss\,fff")
    $cue   = if ($CueCount -eq 1) { $Text } else { "$Text (cue $i)" }
    $lines += @("$i", "$start --> $end", $cue, "")
  }
  Write-TextFile $Path $lines -Bom:$Bom
}

function Write-Ass([string]$Path, [string]$Text) {
  Write-TextFile $Path @(
    "[Script Info]"
    "ScriptType: v4.00+"
    ""
    "[V4+ Styles]"
    "Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding"
    "Style: Default,Arial,20,&H00FFFFFF,&H000000FF,&H00000000,&H80000000,0,0,0,0,100,100,0,0,1,2,0,2,10,10,10,1"
    ""
    "[Events]"
    "Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text"
    "Dialogue: 0,0:00:01.00,0:00:04.00,Default,,0,0,0,,$Text"
  )
}

function New-WorkSrt([string]$Name, [string]$Text) {
  $path = Join-Path $Work "$Name.srt"
  Write-Srt $path $Text
  return $path
}

# --- Media sources (ffmpeg, bit-exact) ---

function Invoke-Ffmpeg([string]$Out, [string[]]$FfArgs) {
  if (Test-Path $Out) { return }
  & $Ffmpeg -hide_banner -loglevel error -y @FfArgs -fflags +bitexact -flags +bitexact $Out
  if ($LASTEXITCODE -ne 0 -or -not (Test-Path $Out)) { throw "ffmpeg failed: $Out" }
}

$Video = Join-Path $Work "black.h264"
Invoke-Ffmpeg $Video @("-f", "lavfi", "-i", "color=c=black:s=640x360:d=5", "-an", "-c:v", "libx264", "-pix_fmt", "yuv420p", "-t", "5")

# Small cover image as attachment (instead of a system font, which may not be redistributed).
$Cover = Join-Path $Work "cover.png"
Invoke-Ffmpeg $Cover @("-f", "lavfi", "-i", "color=c=gray:s=64x64", "-frames:v", "1")

# Silent 5 s audio as a raw elementary stream: no container means no track UIDs that would collide when
# mkvmerge combines several sources. Opus has no raw format and stays in .mka (one per output file).
# DTS and TrueHD are experimental encoders in ffmpeg.
$AudioExtension = @{ ac3 = "ac3"; eac3 = "eac3"; dca = "dts"; truehd = "thd"; flac = "flac"; aac = "aac"; libopus = "mka" }

function New-Audio([string]$Name, [string]$Codec, [string]$Layout, [string[]]$Extra = @()) {
  $path = Join-Path $Work "$Name.$($AudioExtension[$Codec])"
  Invoke-Ffmpeg $path (@("-f", "lavfi", "-i", "anullsrc=r=48000:cl=$Layout", "-t", "5", "-c:a", $Codec) + $Extra)
  return $path
}

$audEn51   = New-Audio "en-51-ac3"    "ac3"     "5.1"    @("-b:a", "192k")
$audDe51   = New-Audio "de-51-ac3"    "ac3"     "5.1"    @("-b:a", "192k")
$audEn20   = New-Audio "en-20-ac3"    "ac3"     "stereo" @("-b:a", "192k")
$audDe20   = New-Audio "de-20-ac3"    "ac3"     "stereo" @("-b:a", "192k")
$audFr20   = New-Audio "fr-20-ac3"    "ac3"     "stereo" @("-b:a", "192k")
$audEn10   = New-Audio "en-10-aac"    "aac"     "mono"   @("-b:a", "128k")
$audJa20   = New-Audio "ja-20-opus"   "libopus" "stereo" @("-b:a", "96k")
$audDts51  = New-Audio "en-51-dts"    "dca"     "5.1"    @("-strict", "-2")
# ffmpeg's TrueHD encoder supports at most 5.1(side); FLAC is the 7.1 source.
$audThd51  = New-Audio "en-51-truehd" "truehd"  "5.1(side)" @("-strict", "-2")
$audEac351 = New-Audio "en-51-eac3"   "eac3"    "5.1"    @("-b:a", "384k")
$audFlac20 = New-Audio "en-20-flac"   "flac"    "stereo"
$audFlac71 = New-Audio "en-71-flac"   "flac"    "7.1"
$audAac20  = New-Audio "en-20-aac"    "aac"     "stereo" @("-b:a", "128k")

# --- Muxing (mkvmerge, deterministic) ---

function Invoke-Mkv([string]$Out, [string[]]$MkvArgs) {
  $dir = Split-Path -Parent $Out
  New-Item -ItemType Directory -Force -Path $dir | Out-Null
  Write-Host ">> $($Out.Substring($Root.Length + 1))"
  # Arguments go through a JSON option file (mkvmerge @file.json): files with hundreds of tracks would exceed
  # the Windows command-line limit of 32,767 characters, and non-ASCII paths stay plain UTF-8.
  $optionFile = Join-Path $Work "mkvmerge-options.json"
  $options = @("-q", "--deterministic", $Seed, "-o", $Out) + $MkvArgs
  [System.IO.File]::WriteAllText($optionFile, (ConvertTo-Json -InputObject $options -Compress), $Utf8NoBom)
  & $Mkvmerge "@$optionFile"
  # Exit code 1 means warnings; 2 means error.
  if ($LASTEXITCODE -ge 2 -or -not (Test-Path $Out)) { throw "mkvmerge failed: $Out (exit $LASTEXITCODE)" }
}

# ===== movies/: track layouts for the proposal rules =====

$enForced = New-WorkSrt "m-en-forced" "Forced line"
$enFull   = New-WorkSrt "m-en-full"   "Full English"
$deForced = New-WorkSrt "m-de-forced" "Forced German line"
$deFull   = New-WorkSrt "m-de-full"   "Full German"
$frFull   = New-WorkSrt "m-fr-full"   "Full French"

Invoke-Mkv (Join-Path $Movies "test-en-movie.mkv") @(
  "--language", "0:und", $Video,
  "--language", "0:eng", "--track-name", "0:English 5.1", "--default-track-flag", "0:no", $audEn51,
  "--language", "0:deu", "--track-name", "0:German 5.1", "--default-track-flag", "0:no", $audDe51,
  "--language", "0:fra", "--track-name", "0:French 2.0", "--default-track-flag", "0:no", $audFr20,
  "--language", "0:eng", "--track-name", "0:Forced", "--forced-display-flag", "0:yes", "--default-track-flag", "0:no", $enForced,
  "--language", "0:eng", "--track-name", "0:Full", "--default-track-flag", "0:no", $enFull,
  "--language", "0:deu", "--track-name", "0:Full", "--default-track-flag", "0:no", $deFull,
  "--language", "0:fra", "--track-name", "0:Full", "--default-track-flag", "0:no", $frFull
)

Invoke-Mkv (Join-Path $Movies "test-de-movie.mkv") @(
  "--language", "0:und", $Video,
  "--language", "0:deu", "--track-name", "0:German 5.1", "--default-track-flag", "0:no", $audDe51,
  "--language", "0:eng", "--track-name", "0:English 5.1", "--default-track-flag", "0:no", $audEn51,
  "--language", "0:deu", "--track-name", "0:German 2.0", "--default-track-flag", "0:no", $audDe20,
  "--language", "0:deu", "--track-name", "0:Forced", "--forced-display-flag", "0:yes", "--default-track-flag", "0:no", $deForced,
  "--language", "0:deu", "--track-name", "0:Full", $deFull,
  "--language", "0:eng", "--track-name", "0:Full", $enFull
)

Invoke-Mkv (Join-Path $Movies "test-fr-movie.mkv") @(
  "--language", "0:und", $Video,
  "--language", "0:fra", "--track-name", "0:French 2.0", "--default-track-flag", "0:no", $audFr20,
  "--language", "0:eng", "--track-name", "0:English 2.0", "--default-track-flag", "0:no", $audEn20,
  "--language", "0:deu", "--track-name", "0:German 2.0", "--default-track-flag", "0:no", $audDe20,
  "--language", "0:deu", "--track-name", "0:Full", $deFull,
  "--language", "0:eng", "--track-name", "0:Full", $enFull,
  "--language", "0:fra", "--track-name", "0:Full", $frFull
)

Invoke-Mkv (Join-Path $Movies "test-subtitle-types.mkv") @(
  "--language", "0:und", $Video,
  "--language", "0:eng", "--track-name", "0:English 5.1", $audEn51,
  "--language", "0:eng", "--track-name", "0:Forced", "--forced-display-flag", "0:yes", (New-WorkSrt "st-forced-en" "Forced"),
  "--language", "0:deu", "--track-name", "0:Forced", "--forced-display-flag", "0:yes", (New-WorkSrt "st-forced-de" "Forced"),
  "--language", "0:fra", "--track-name", "0:Forced", "--forced-display-flag", "0:yes", (New-WorkSrt "st-forced-fr" "Forced"),
  "--language", "0:eng", "--track-name", "0:Full", (New-WorkSrt "st-full-en" "Full"),
  "--language", "0:deu", "--track-name", "0:Full", (New-WorkSrt "st-full-de" "Full"),
  "--language", "0:fra", "--track-name", "0:Full", (New-WorkSrt "st-full-fr" "Full"),
  "--language", "0:eng", "--track-name", "0:SDH English", (New-WorkSrt "st-sdh-en" "SDH English line"),
  "--language", "0:deu", "--track-name", "0:SDH German", (New-WorkSrt "st-sdh-de" "SDH German line"),
  "--language", "0:eng", "--track-name", "0:Commentary English", (New-WorkSrt "st-comm-en" "Commentary English"),
  "--language", "0:deu", "--track-name", "0:Commentary German", (New-WorkSrt "st-comm-de" "Commentary German")
)

# The old script labelled 5.1 sources as "7.1"; here every title matches the real channel count.
Invoke-Mkv (Join-Path $Movies "test-multi-channel-en.mkv") @(
  "--language", "0:und", $Video,
  "--language", "0:eng", "--track-name", "0:English FLAC 7.1", $audFlac71,
  "--language", "0:eng", "--track-name", "0:English 5.1", $audEn51,
  "--language", "0:eng", "--track-name", "0:English 2.0", $audEn20,
  "--language", "0:eng", "--track-name", "0:English 1.0", $audEn10
)

$fmtAss = Join-Path $Work "m-fmt-full.ass"
Write-Ass $fmtAss "Full English ASS"
Invoke-Mkv (Join-Path $Movies "test-formats.mkv") @(
  "--language", "0:und", $Video,
  "--language", "0:eng", "--track-name", "0:English 5.1", $audEn51,
  "--language", "0:eng", "--track-name", "0:Full English", (New-WorkSrt "m-fmt-full" "Full English SRT"),
  "--language", "0:eng", "--track-name", "0:Full English", $fmtAss
)

# ===== edge/: edge cases =====

$assEnFull  = Join-Path $Work "e-en-full.ass";  Write-Ass $assEnFull  "Full English ASS"
$assEnSigns = Join-Path $Work "e-en-signs.ass"; Write-Ass $assEnSigns "SIGN: Tokyo Station"
$Chapters   = Join-Path $Work "chapters.txt"
Write-TextFile $Chapters @("CHAPTER01=00:00:00.000", "CHAPTER01NAME=Intro", "CHAPTER02=00:00:02.500", "CHAPTER02NAME=Main")

# 1. Japanese original (anime style): original flag, attachment, chapters.
Invoke-Mkv (Join-Path $Edge "anime-ja.mkv") @(
  "--chapters", $Chapters,
  "--attachment-name", "cover.png", "--attachment-mime-type", "image/png", "--attach-file", $Cover,
  "--language", "0:und", $Video,
  "--language", "0:jpn", "--track-name", "0:Japanese 2.0", "--original-flag", "0:yes", "--default-track-flag", "0:yes", $audJa20,
  "--language", "0:eng", "--track-name", "0:English 2.0", "--default-track-flag", "0:no", $audEn20,
  "--language", "0:eng", "--track-name", "0:Full English", "--default-track-flag", "0:yes", $assEnFull,
  "--language", "0:eng", "--track-name", "0:Signs & Songs", "--forced-display-flag", "0:yes", "--default-track-flag", "0:no", $assEnSigns,
  "--language", "0:ger", "--track-name", "0:Deutsch", "--default-track-flag", "0:no", (New-WorkSrt "e-de-full" "Vollständige Untertitel")
)

# 2. Missing and wrong language tags (language correction rules).
Invoke-Mkv (Join-Path $Edge "untagged.mkv") @(
  "--language", "0:und", $Video,
  "--language", "0:und", "--track-name", "0:English 5.1", $audEn51,
  "--language", "0:ger", "--track-name", "0:English 2.0", $audEn20,
  "--language", "0:und", "--track-name", "0:Deutsch", (New-WorkSrt "e-und-deutsch" "Deutsch ohne Sprach-Tag"),
  "--language", "0:eng", "--track-name", "0:Deutsch Full", (New-WorkSrt "e-eng-but-german" "Falsch markiert: eng, Inhalt deutsch"),
  "--language", "0:und", (New-WorkSrt "e-und-no-title" "Weder Sprache noch Titel")
)

# 3. Audio codecs, commentary and audio description.
Invoke-Mkv (Join-Path $Edge "audio-codecs.mkv") @(
  "--language", "0:und", $Video,
  "--language", "0:eng", "--track-name", "0:English DTS 5.1", $audDts51,
  "--language", "0:eng", "--track-name", "0:English TrueHD 5.1", $audThd51,
  "--language", "0:eng", "--track-name", "0:English E-AC-3 5.1", $audEac351,
  "--language", "0:eng", "--track-name", "0:English FLAC 2.0", $audFlac20,
  "--language", "0:eng", "--track-name", "0:English AAC 2.0", $audAac20,
  "--language", "0:eng", "--track-name", "0:Director's Commentary", "--commentary-flag", "0:yes", "--default-track-flag", "0:no", $audEn20,
  "--language", "0:eng", "--track-name", "0:Audio Description", "--visual-impaired-flag", "0:yes", "--default-track-flag", "0:no", $audAac20,
  "--language", "0:ger", "--track-name", "0:Deutsch 2.0", "--default-track-flag", "0:no", $audDe20
)

# 4. Real-world subtitle titles and flags; exactly one default subtitle.
$RealWorld = Join-Path $Edge "real-world-titles.mkv"
Invoke-Mkv $RealWorld @(
  "--language", "0:und", $Video,
  "--language", "0:eng", "--track-name", "0:English", $audEn51,
  "--language", "0:eng", "--default-track-flag", "0:no", (New-WorkSrt "e-rw-empty-title" "No title at all"),
  "--language", "0:eng", "--track-name", "0:English (SDH)", "--hearing-impaired-flag", "0:yes", "--default-track-flag", "0:no", (New-WorkSrt "e-rw-sdh" "[door creaks] SDH line"),
  "--language", "0:eng", "--track-name", "0:English [Forced]", "--forced-display-flag", "0:yes", "--default-track-flag", "0:yes", (New-WorkSrt "e-rw-forced" "Forced English"),
  "--language", "0:ger", "--track-name", "0:Deutsch (Erzwungen)", "--forced-display-flag", "0:yes", "--default-track-flag", "0:no", (New-WorkSrt "e-rw-de-forced" "Erzwungen"),
  "--language", "0:ger", "--track-name", "0:Deutsch", "--hearing-impaired-flag", "0:yes", "--default-track-flag", "0:no", (New-WorkSrt "e-rw-de-hi-flag-only" "HI nur per Flag, nicht im Titel"),
  "--language", "0:spa", "--track-name", "0:Español (Latinoamérica)", "--default-track-flag", "0:no", (New-WorkSrt "e-rw-es-419" "Español latino")
)

# 5. Many subtitle languages, incl. ISO 639-2/T codes that mkvmerge stores as 639-2/B (deu -> ger ...).
$manyArgs = @("--language", "0:und", $Video, "--language", "0:eng", "--track-name", "0:English", $audEn20)
foreach ($l in @("eng", "deu", "fra", "spa", "ita", "por", "pol", "rus", "jpn", "kor", "zho", "ara", "tur", "nld", "swe")) {
  $manyArgs += @("--language", "0:$l", "--default-track-flag", "0:no", (New-WorkSrt "e-many-$l" "Subtitle $l"))
}
Invoke-Mkv (Join-Path $Edge "many-languages.mkv") $manyArgs

# 6. Non-ASCII file name and track title.
Invoke-Mkv (Join-Path $Edge "Über die Brücke (2020).mkv") @(
  "--language", "0:und", $Video,
  "--language", "0:ger", "--track-name", "0:Deutsch 2.0", $audDe20,
  "--language", "0:ger", "--track-name", "0:Untertitel für Hörgeschädigte", "--hearing-impaired-flag", "0:yes", (New-WorkSrt "e-umlaut-hi" "Für Hörgeschädigte")
)

# 7. Series episodes in a typical library layout.
$Season = Join-Path $Edge (Join-Path "series" (Join-Path "Test Show" "Season 01"))
foreach ($ep in @(@("S01E01", "Pilot"), @("S01E02", "Second Episode"))) {
  Invoke-Mkv (Join-Path $Season "Test Show - $($ep[0]) - $($ep[1]).mkv") @(
    "--language", "0:und", $Video,
    "--language", "0:ger", "--track-name", "0:Deutsch 2.0", $audDe20,
    "--language", "0:eng", "--track-name", "0:English 5.1", $audEn51,
    "--language", "0:ger", "--track-name", "0:Deutsch", (New-WorkSrt "e-series-de-$($ep[0])" "Folge $($ep[0])"),
    "--language", "0:eng", "--track-name", "0:English", (New-WorkSrt "e-series-en-$($ep[0])" "Episode $($ep[0])")
  )
}

# 7b. More of "Test Show": specials (Season 00), an episode without German audio, a second season with a
#     double episode.
$ShowRoot = Join-Path $Edge (Join-Path "series" "Test Show")
Invoke-Mkv (Join-Path $ShowRoot (Join-Path "Season 00" "Test Show - S00E01 - Special.mkv")) @(
  "--language", "0:und", $Video,
  "--language", "0:ger", "--track-name", "0:Deutsch 2.0", $audDe20,
  "--language", "0:eng", "--track-name", "0:English 5.1", $audEn51,
  "--language", "0:eng", "--track-name", "0:English", (New-WorkSrt "e-series-en-S00E01" "Special S00E01")
)
Invoke-Mkv (Join-Path $Season "Test Show - S01E03 - Third Episode.mkv") @(
  "--language", "0:und", $Video,
  "--language", "0:eng", "--track-name", "0:English 5.1", $audEn51,
  "--language", "0:eng", "--track-name", "0:English", (New-WorkSrt "e-series-en-S01E03" "Episode S01E03, no German audio")
)
foreach ($ep in @(@("S02E01", "Return"), @("S02E02-E03", "Double Feature"))) {
  Invoke-Mkv (Join-Path $ShowRoot (Join-Path "Season 02" "Test Show - $($ep[0]) - $($ep[1]).mkv")) @(
    "--language", "0:und", $Video,
    "--language", "0:ger", "--track-name", "0:Deutsch 2.0", $audDe20,
    "--language", "0:eng", "--track-name", "0:English 5.1", $audEn51,
    "--language", "0:ger", "--track-name", "0:Deutsch", (New-WorkSrt "e-series-de-$($ep[0])" "Folge $($ep[0])"),
    "--language", "0:eng", "--track-name", "0:English", (New-WorkSrt "e-series-en-$($ep[0])" "Episode $($ep[0])")
  )
}

# 7c. A second series without season folders and with other naming patterns (1x01, lower-case dotted);
#     English first, German as second language.
$Another = Join-Path $Edge (Join-Path "series" "Another Show (2019)")
foreach ($name in @("Another Show 1x01.mkv", "another.show.s01e02.mkv")) {
  $tag = [System.IO.Path]::GetFileNameWithoutExtension($name)
  Invoke-Mkv (Join-Path $Another $name) @(
    "--language", "0:und", $Video,
    "--language", "0:eng", "--track-name", "0:English 5.1", $audEn51,
    "--language", "0:ger", "--track-name", "0:Deutsch 2.0", $audDe20,
    "--language", "0:eng", "--track-name", "0:English", (New-WorkSrt "e-another-en-$tag" "Another Show $tag")
  )
}

# 7d. Language variants for freely defined language profiles (docs/decisions.md, D12): IETF tags with region
#     and script, a language without an ISO 639-2 code (yue), track titles in their own script.
Invoke-Mkv (Join-Path $Edge "language-variants.mkv") @(
  "--language", "0:und", $Video,
  "--language", "0:pt-BR", "--track-name", "0:Português (Brasil)", $audEn20,
  "--language", "0:pt", "--track-name", "0:Português (Portugal)", "--default-track-flag", "0:no", $audDe20,
  "--language", "0:es-419", "--track-name", "0:Español (Latinoamérica)", "--default-track-flag", "0:no", $audFr20,
  "--language", "0:es-ES", "--track-name", "0:Español (España)", "--default-track-flag", "0:no", $audEn20,
  "--language", "0:pt-BR", "--track-name", "0:Português (Brasil)", "--default-track-flag", "0:no", (New-WorkSrt "e-lv-pt-br" "Legenda em português"),
  "--language", "0:es-419", "--track-name", "0:Español (Latinoamérica)", "--default-track-flag", "0:no", (New-WorkSrt "e-lv-es-419" "Subtítulo latino"),
  "--language", "0:zh-Hans", "--track-name", "0:中文（简体）", "--default-track-flag", "0:no", (New-WorkSrt "e-lv-zh-hans" "简体中文字幕"),
  "--language", "0:zh-Hant", "--track-name", "0:中文（繁體）", "--default-track-flag", "0:no", (New-WorkSrt "e-lv-zh-hant" "繁體中文字幕"),
  "--language", "0:yue", "--track-name", "0:粵語", "--default-track-flag", "0:no", (New-WorkSrt "e-lv-yue" "粵語字幕"),
  "--language", "0:de-CH", "--track-name", "0:Deutsch (Schweiz)", "--default-track-flag", "0:no", (New-WorkSrt "e-lv-de-ch" "Schweizer Untertitel"),
  "--language", "0:ar", "--track-name", "0:العربية", "--default-track-flag", "0:no", (New-WorkSrt "e-lv-ar" "ترجمة عربية"),
  "--language", "0:ja", "--track-name", "0:日本語", "--default-track-flag", "0:no", (New-WorkSrt "e-lv-ja" "日本語字幕"),
  "--language", "0:ko", "--track-name", "0:한국어", "--default-track-flag", "0:no", (New-WorkSrt "e-lv-ko" "한국어 자막"),
  "--language", "0:ru", "--track-name", "0:Русский", "--default-track-flag", "0:no", (New-WorkSrt "e-lv-ru" "Русские субтитры")
)

# 7e. Original language (French) not present in the file: only English and German tracks.
Invoke-Mkv (Join-Path $Edge "original-missing.mkv") @(
  "--language", "0:und", $Video,
  "--language", "0:eng", "--track-name", "0:English 5.1", $audEn51,
  "--language", "0:ger", "--track-name", "0:Deutsch 2.0", "--default-track-flag", "0:no", $audDe20,
  "--language", "0:eng", "--track-name", "0:English", "--default-track-flag", "0:no", (New-WorkSrt "e-om-en" "Dubbed from French"),
  "--language", "0:ger", "--track-name", "0:Deutsch", "--default-track-flag", "0:no", (New-WorkSrt "e-om-de" "Aus dem Französischen")
)

# 7f. Chinese original: Mandarin audio with original flag, Cantonese and English dubs, subtitles in
#     Simplified and Traditional script. (zh-Hans/zh-Hant name a script, so they fit subtitles, not audio.)
Invoke-Mkv (Join-Path $Edge "original-zh.mkv") @(
  "--language", "0:und", $Video,
  "--language", "0:zh", "--track-name", "0:普通话", "--original-flag", "0:yes", $audEn20,
  "--language", "0:yue", "--track-name", "0:粵語", "--default-track-flag", "0:no", $audDe20,
  "--language", "0:eng", "--track-name", "0:English 2.0", "--default-track-flag", "0:no", $audFr20,
  "--language", "0:zh-Hans", "--track-name", "0:简体中文", "--default-track-flag", "0:no", (New-WorkSrt "e-ozh-hans" "简体中文字幕"),
  "--language", "0:zh-Hant", "--track-name", "0:繁體中文", "--default-track-flag", "0:no", (New-WorkSrt "e-ozh-hant" "繁體中文字幕"),
  "--language", "0:eng", "--track-name", "0:English", "--default-track-flag", "0:no", (New-WorkSrt "e-ozh-en" "English subtitle")
)

# 7g. Stress test for the track table: 251 tracks (1 video, 10 audio, 240 subtitles) in rotating languages.
$stressLangs = @("eng", "ger", "fre", "spa", "ita", "jpn")
$stressAudio = @($audEn20, $audDe20, $audFr20)
$stressSrt = New-WorkSrt "e-stress" "Stress test subtitle"
$stressArgs = @("--language", "0:und", $Video)
for ($i = 1; $i -le 10; $i++) {
  $stressArgs += @("--language", "0:$($stressLangs[($i - 1) % 6])", "--track-name", "0:Audio $i", "--default-track-flag", "0:no", $stressAudio[($i - 1) % 3])
}
for ($i = 1; $i -le 240; $i++) {
  $stressArgs += @("--language", "0:$($stressLangs[($i - 1) % 6])", "--track-name", "0:Subtitle $i", "--default-track-flag", "0:no", $stressSrt)
}
Invoke-Mkv (Join-Path $Edge "many-tracks.mkv") $stressArgs

# 7h. Another container than Matroska (docs/decisions.md, D17): MP4 with the same H.264 video and an
#     English AAC track, stream-copied by ffmpeg.
$Formats = Join-Path $Edge "formats"
New-Item -ItemType Directory -Force -Path $Formats | Out-Null
$sampleMp4 = Join-Path $Formats "sample.mp4"
Write-Host ">> $($sampleMp4.Substring($Root.Length + 1))"
Invoke-Ffmpeg $sampleMp4 @("-r", "25", "-i", $Video, "-i", $audAac20, "-map", "0:v", "-map", "1:a", "-c", "copy", "-metadata:s:a:0", "language=eng")

# 7i. Subtitle counts without mkvmerge's statistics tags (D19): with the cues index (the count is
#     estimated from it) and without it (only ffprobe can count). Forced: 1 line, full: 5 lines.
$cueForced = New-WorkSrt "e-cues-forced" "Forced cue line"
$cueFull = Join-Path $Work "e-cues-full.srt"
if (-not (Test-Path $cueFull)) {
  $cueLines = @()
  for ($i = 0; $i -lt 5; $i++) {
    $cueLines += @("$($i + 1)", "00:00:0$($i).000 --> 00:00:0$($i).800", "Full line $($i + 1)", "")
  }
  Write-TextFile $cueFull $cueLines
}
# Options before an input file apply to that file; each SRT is its own input with track 0.
function Get-CueTracks([string[]]$SubOptions) {
  return @(
    "--language", "0:und", $Video,
    "--language", "0:eng", "--track-name", "0:Forced", "--forced-display-flag", "0:yes", "--default-track-flag", "0:no") + $SubOptions + @($cueForced,
    "--language", "0:eng", "--track-name", "0:Full", "--default-track-flag", "0:no") + $SubOptions + @($cueFull)
}
Invoke-Mkv (Join-Path $Formats "no-statistics.mkv") (@("--disable-track-statistics-tags") + (Get-CueTracks @()))
Invoke-Mkv (Join-Path $Formats "no-statistics-no-cues.mkv") (@("--disable-track-statistics-tags") + (Get-CueTracks @("--cues", "0:none")))

# 8. Broken files: an MKV cut off halfway (interrupted copy) and a text file with .mkv extension.
$Broken = Join-Path $Edge "broken"
New-Item -ItemType Directory -Force -Path $Broken | Out-Null
$full = [System.IO.File]::ReadAllBytes($RealWorld)
[System.IO.File]::WriteAllBytes((Join-Path $Broken "truncated.mkv"), $full[0..([int]($full.Length / 2))])
Write-TextFile (Join-Path $Broken "not-a-video.mkv") @("This is a text file, not a Matroska file.")

# 9. Bitmap subtitles, only from your own sources (never committed).
$bitmapInputs = @()
if (Test-Path $Sources) {
  $bitmapInputs += Get-ChildItem $Sources -Filter *.sup | Sort-Object Name | ForEach-Object { @("--track-name", "0:PGS $($_.BaseName)", $_.FullName) }
  $bitmapInputs += Get-ChildItem $Sources -Filter *.idx | Sort-Object Name | ForEach-Object { @("--track-name", "0:VobSub $($_.BaseName)", $_.FullName) }
}
$bitmapOut = Join-Path $Edge "bitmap-subs.mkv"
if ($bitmapInputs.Count -gt 0) {
  Invoke-Mkv $bitmapOut (@("--language", "0:und", $Video, "--language", "0:eng", "--track-name", "0:English", $audEn20) + $bitmapInputs)
} else {
  if (Test-Path $bitmapOut) { Remove-Item $bitmapOut }
  Write-Warning "No bitmap subtitle sources in $Sources (*.sup, or *.idx with *.sub): bitmap-subs.mkv skipped."
}

# ===== align/: audio tracks to line up (D141) =====
#
# Not silence: a "soundtrack" of noise bursts at random moments (the same in every file) plus a quieter
# "dialogue" layer that differs per file, as a dub differs from the original. Each copy of the
# soundtrack is moved by a known amount, so the tests know the offset to expect. 45 s, mono AC-3.

$AlignLength = 45
$alignVideo = Join-Path $Work "black-45.h264"
Invoke-Ffmpeg $alignVideo @("-f", "lavfi", "-i", "color=c=black:s=320x180:d=$AlignLength", "-an", "-c:v", "libx264", "-pix_fmt", "yuv420p", "-t", "$AlignLength")

# $Shift: filters that move (and maybe speed up) the soundtrack; $LayerSeed: the file's own dialogue.
# The moments come from random(0), whose state starts at 0 in every file: it is set to the seed on the
# first frame, else the dialogue of every file would burst at the same moments.
function New-AlignAudio([string]$Out, [string]$Shift, [int]$LayerSeed, [int]$SoundtrackSeed = 11) {
  $soundtrack = "[0]volume='st(1,if(eq(n,0),st(0,$SoundtrackSeed),0));if(gt(random(0),0.93),1,0.03)':eval=frame"
  if ($Shift) { $soundtrack += ",$Shift" }
  $layer = "[1]volume='st(1,if(eq(n,0),st(0,$LayerSeed),0));if(gt(random(0),0.6),1,0.3)':eval=frame,lowpass=f=3000"
  Invoke-Ffmpeg $Out @(
    "-f", "lavfi", "-i", "anoisesrc=seed=$($SoundtrackSeed):r=48000:a=0.8:d=$($AlignLength + 5)",
    "-f", "lavfi", "-i", "anoisesrc=seed=$($LayerSeed):r=48000:a=0.25:d=$($AlignLength + 5)",
    "-filter_complex", "$soundtrack[s];$layer[l];[s][l]amix=inputs=2:normalize=0,atrim=0:$AlignLength[a]",
    "-map", "[a]", "-ac", "1", "-c:a", "ac3", "-b:a", "64k")
  return $Out
}

$Align = Join-Path $Root "align"
New-Item -ItemType Directory -Force -Path $Align | Out-Null
$alignRef     = New-AlignAudio (Join-Path $Work "align-reference.ac3") "" 21
# The dub starts 1.25 s later than the reference.
$alignDelayed = New-AlignAudio (Join-Path $Work "align-delayed.ac3") "adelay=delays=1250:all=1" 22
# PAL speed-up: played 25/23.976 times as fast (48000 * 25 / 23.976 = 50050 Hz read as 48000), then 0.8 s later.
$alignPal     = New-AlignAudio (Join-Path $Work "align-pal.ac3") "asetrate=50050,aresample=48000,adelay=delays=800:all=1" 23

Invoke-Mkv (Join-Path $Align "reference.mkv") @(
  "--language", "0:und", $alignVideo,
  "--language", "0:eng", "--track-name", "0:English", $alignRef
)
Invoke-Mkv (Join-Path $Align "dub-delayed.mkv") @(
  "--language", "0:und", $alignVideo,
  "--language", "0:ger", "--track-name", "0:Deutsch", $alignDelayed
)
Invoke-Mkv (Join-Path $Align "dub-pal.mkv") @(
  "--language", "0:und", $alignVideo,
  "--language", "0:ger", "--track-name", "0:Deutsch", $alignPal
)
# A bare audio file whose dub starts 0.48 s earlier: the first 0.48 s of the soundtrack are missing.
$alignEarly = Join-Path $Align "dub-early.ac3"
Write-Host ">> $($alignEarly.Substring($Root.Length + 1))"
New-AlignAudio $alignEarly "atrim=start=0.48,asetpts=PTS-STARTPTS" 24 | Out-Null
# Nothing in common with the reference: another soundtrack.
Invoke-Mkv (Join-Path $Align "unrelated.mka") @(
  "--language", "0:ger", "--track-name", "0:Fremd", (New-AlignAudio (Join-Path $Work "align-unrelated.ac3") "" 25 -SoundtrackSeed 12)
)

# Speech only while someone speaks (D144): loud "dialogue" of the file's own in known lines (scene time,
# seconds), over a quieter shared soundtrack, each file with an SRT of those lines. The dub is moved as a
# whole, its lines with it. The dialogue changes its level every 100 ms like syllables; its frames are
# 100 ms long, so the lines start and end on those steps.
$SpeechLines = @(@(2.0, 5.5), @(8.0, 11.0), @(14.5, 18.0), @(21.0, 23.5), @(26.0, 30.0), @(33.0, 35.5), @(38.0, 41.5))

function New-SpeechAudio([string]$Out, [double]$Delay, [int]$DialogueSeed) {
  $inLine = ($SpeechLines | ForEach-Object { "between(t,$($_[0] - 0.05),$($_[1] - 0.05))" }) -join "+"
  $soundtrack = "[0]volume='st(1,if(eq(n,0),st(0,11),0));if(gt(random(0),0.93),1,0.03)':eval=frame"
  $dialogue = "[1]volume='st(1,if(eq(n,0),st(0,$DialogueSeed),0));if($inLine,0.6+0.4*random(0),0)':eval=frame,lowpass=f=3000"
  $mix = "[s][d]amix=inputs=2:normalize=0"
  if ($Delay -gt 0) { $mix += ",adelay=delays=$([int]($Delay * 1000)):all=1" }
  Invoke-Ffmpeg $Out @(
    "-f", "lavfi", "-i", "anoisesrc=seed=11:r=48000:a=0.5:d=$($AlignLength + 5)",
    "-f", "lavfi", "-i", "anoisesrc=seed=$($DialogueSeed):r=48000:a=0.6:d=$($AlignLength + 5):nb_samples=4800",
    "-filter_complex", "$soundtrack[s];$dialogue[d];$mix,atrim=0:$AlignLength[a]",
    "-map", "[a]", "-ac", "1", "-c:a", "ac3", "-b:a", "64k")
  return $Out
}

function Write-SpeechSrt([string]$Path, [double]$Delay, [string]$Text) {
  $lines = @()
  for ($i = 0; $i -lt $SpeechLines.Count; $i++) {
    $start = [TimeSpan]::FromSeconds($SpeechLines[$i][0] + $Delay).ToString("hh\:mm\:ss\,fff")
    $end   = [TimeSpan]::FromSeconds($SpeechLines[$i][1] + $Delay).ToString("hh\:mm\:ss\,fff")
    $lines += @("$($i + 1)", "$start --> $end", "$Text $($i + 1)", "")
  }
  Write-TextFile $Path $lines
}

$speechRefSrt = Join-Path $Work "speech-reference.srt"
Write-SpeechSrt $speechRefSrt 0 "Line"
Invoke-Mkv (Join-Path $Align "speech-reference.mkv") @(
  "--language", "0:und", $alignVideo,
  "--language", "0:eng", "--track-name", "0:English", (New-SpeechAudio (Join-Path $Work "speech-reference.ac3") 0 31),
  "--language", "0:eng", "--track-name", "0:English", $speechRefSrt
)
# The dub starts 0.9 s later; its subtitle is also there as a file of its own.
$speechDubSrt = Join-Path $Align "speech-dub.srt"
Write-Host ">> $($speechDubSrt.Substring($Root.Length + 1))"
Write-SpeechSrt $speechDubSrt 0.9 "Zeile"
Invoke-Mkv (Join-Path $Align "speech-dub.mkv") @(
  "--language", "0:und", $alignVideo,
  "--language", "0:ger", "--track-name", "0:Deutsch", (New-SpeechAudio (Join-Path $Work "speech-dub.ac3") 0.9 32),
  "--language", "0:ger", "--track-name", "0:Deutsch", $speechDubSrt
)

# ===== subs/: sidecar subtitles =====

$sidecars = [ordered]@{
  "en/full.srt"       = @("Full English external subtitle", 1)
  "en/forced.srt"     = @("Forced English line", 1)
  "en/sdh.srt"        = @("SDH English - [door slams]", 1)
  "en/commentary.srt" = @("Commentary English track", 1)
  "en/no-hi.srt"      = @("Hello (music) world", 1)
  "en/multi-cue.srt"  = @("English cue", 5)
  "de/full.srt"       = @("Voller deutscher Untertitel", 1)
  "de/forced.srt"     = @("Erzwungene deutsche Zeile", 1)
  "de/sdh.srt"        = @("SDH Deutsch - [Tür fällt zu]", 1)
  "fr/full.srt"       = @("Sous-titres français complets", 1)
  "fr/forced.srt"     = @("Ligne française forcée", 1)
  "es/full.srt"       = @("Subtítulos españoles completos", 1)
  "patterns/Movie.en.forced.srt" = @("Forced via filename pattern", 1)
  "patterns/Movie.de.full.srt"   = @("German full via filename", 1)
  "patterns/Movie.eng.srt"       = @("English eng code in filename", 1)
  "patterns/Movie.sub"           = @("Sub extension without language tag", 1)
  "patterns/Movie.de.srt"        = @("German, ISO 639-1 code de", 1)
  "patterns/Movie.ger.srt"       = @("German, ISO 639-2/B code ger", 1)
  "patterns/Movie.deu.srt"       = @("German, ISO 639-2/T code deu", 1)
  "patterns/Movie.pt-BR.srt"     = @("Português do Brasil, IETF tag pt-BR", 1)
  "patterns/Movie.zh-Hant.srt"   = @("繁體中文, IETF tag zh-Hant", 1)
  "batch/batch-en-01.srt" = @("Batch English subtitle 1", 1)
  "batch/batch-en-02.srt" = @("Batch English subtitle 2", 1)
  "batch/batch-de-01.srt" = @("Batch German subtitle 1", 1)
  "series/Test Show - S01E01.en.srt" = @("Episode 1 English sub", 1)
  "series/Test Show - S01E02.en.srt" = @("Episode 2 English sub", 1)
  "series/Test Show - S01E01.de.srt" = @("Episode 1 German sub", 1)
  "series/Test Show - S01E03.en.srt" = @("Episode 3 English sub", 1)
  "series/Test Show - S01E04.en.srt" = @("Episode 4 English sub (no matching mkv in fixtures)", 1)
  "series/Test Show - S02E01.en.srt" = @("Season 2 episode 1 English sub", 1)
  "series/Test Show - S02E02-E03.en.srt" = @("Season 2 double episode English sub", 1)
  "series/Another Show 1x01.de.srt" = @("Another Show 1x01 German sub", 1)
  "series/another.show.s01e02.en.srt" = @("Another Show s01e02 English sub", 1)
  "duplicates/Full English.srt" = @("External SRT duplicate name", 1)
}
foreach ($rel in $sidecars.Keys) {
  $path = Join-Path $Subs ($rel -replace "/", [System.IO.Path]::DirectorySeparatorChar)
  Write-Srt $path $sidecars[$rel][0] ([int]$sidecars[$rel][1])
}
Write-Srt (Join-Path $Subs (Join-Path "patterns" "Movie.utf8-bom.srt")) "UTF-8 BOM encoded subtitle" -Bom
Write-Ass (Join-Path $Subs (Join-Path "duplicates" "Full English.ass")) "External ASS duplicate name"

Write-Host ""
Write-Host "Done: $Root"
# mkvmerge warnings leave $LASTEXITCODE at 1; reaching this line means every step succeeded.
exit 0
