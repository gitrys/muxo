# Testdateien

Kleine, echte MKV-Dateien und Untertitel-Dateien für die Tests von `core`. Alle sind synthetisch erzeugt: 5 Sekunden schwarzes Bild, stiller Ton, Text-Untertitel (außer `align/`: 45 s mit Rauschen, siehe dort). Kein Filmmaterial, keine Rechtefrage.

Übernommen aus MKV Track Worker (`../_dev_trackworker/test-media/`): die drei Skripte dort sind hier in [`build-fixtures.ps1`](build-fixtures.ps1) zusammengefasst.

## Neu erzeugen

```powershell
pwsh tests/fixtures/build-fixtures.ps1 -Clean
```

- Braucht **ffmpeg** und **mkvmerge**: aus `$env:FFMPEG` / `$env:MKVMERGE`, sonst aus dem PATH, sonst aus `tools/` im Repository.
- Dauer: wenige Sekunden. `-Clean` löscht vorher Zwischendateien (`.work/`) und alle erzeugten Dateien.
- **Byte-gleiche Ausgabe** bei gleichen Werkzeug-Versionen (ffmpeg `-bitexact`, mkvmerge `--deterministic`). Ein erneuter Lauf ändert also nichts in Git. Mit anderen Versionen ändern sich die Bytes, nicht der Inhalt.
- Erzeugt und geprüft am 2026-11-21 mit ffmpeg 7.1.1 und mkvmerge v103.0: 65 Dateien, 8,06 MB (seit `formats/sample.mp4` und den beiden `formats/no-statistics*.mkv`; die übrigen blieben beim Neuaufbau byte-gleich).
- Die Tests in `core/tests/` brauchen **mkvmerge** und **ffprobe** (`tools/`, PATH oder `MUXO_MKVMERGE`/`MUXO_FFPROBE`), unter Windows für `tool_install.rs` auch **mpv** (`tools/mpv/`, PATH oder `MUXO_MPV`).
- mkvmerge bekommt seine Argumente über eine JSON-Optionsdatei (`.work/mkvmerge-options.json`), weil `many-tracks.mkv` sonst die Längengrenze der Windows-Kommandozeile (32.767 Zeichen) überschreiten würde.

Die erzeugten Dateien sind im Git, damit die Tests ohne ffmpeg und mkvmerge laufen (auch in CI). Wer eine Datei ändert, ändert das Skript und erzeugt neu, nie die Datei von Hand.

## `movies/`: Spurkombinationen für die Vorschlagsregeln

| Datei | Originalsprache | Prüft |
|---|---|---|
| `test-en-movie.mkv` | Englisch | Englisch-Spalte; Audio EN 5.1, DE 5.1, FR 2.0; Untertitel EN Forced/Full, DE Full, FR Full |
| `test-de-movie.mkv` | Deutsch | Deutsch-Spalte; zwei deutsche Audiospuren (5.1, 2.0); deutscher Forced-Untertitel |
| `test-fr-movie.mkv` | Französisch | Spalte „andere Sprache“; FR-Audio vor EN/DE |
| `test-subtitle-types.mkv` | Englisch | Untertitelarten über den Titel: Forced, Full, SDH, Commentary in EN/DE/FR |
| `test-multi-channel-en.mkv` | Englisch | gleiche Sprache, verschiedene Kanalzahlen: FLAC 7.1, AC-3 5.1, AC-3 2.0, AAC 1.0 |
| `test-formats.mkv` | Englisch | gleicher Name „Full English“ als SRT und ASS (Format-Priorität) |

## `edge/`: Sonderfälle

| Datei | Prüft |
|---|---|
| `anime-ja.mkv` | Japanisches Original (Opus, Original-Flag); englische ASS-Untertitel, „Signs & Songs“ als Forced; **Anhang** (`cover.png`) und **Kapitel** |
| `untagged.mkv` | Sprache `und` und **falsche Tags** („English 2.0“ als `ger`, „Deutsch Full“ als `eng`); ein Untertitel ohne Sprache und Titel |
| `audio-codecs.mkv` | DTS 5.1, TrueHD 5.1, E-AC-3 5.1, FLAC 2.0, AAC 2.0; Commentary-Flag; Audiodeskription (Visual-Impaired-Flag) |
| `real-world-titles.mkv` | typische Spurtitel: leerer Titel, „English (SDH)“ mit HI-Flag, „English [Forced]“, „Deutsch (Erzwungen)“, HI nur per Flag, „Español (Latinoamérica)“; genau ein Default-Untertitel |
| `many-languages.mkv` | 15 Untertitelsprachen; erzeugt mit ISO-639-2/T-Codes (`deu`, `fra`, `zho`, `nld`), die mkvmerge als `ger`, `fre`, `chi`, `dut` speichert |
| `Über die Brücke (2020).mkv` | Umlaute im Dateinamen und im Spurtitel |
| `series/Test Show/Season 00/…S00E01 - Special.mkv` | Specials-Staffel |
| `series/Test Show/Season 01/…S01E01`, `…S01E02` | zwei gleich aufgebaute Folgen, Deutsch und Englisch |
| `series/Test Show/Season 01/…S01E03 - Third Episode.mkv` | Folge **ohne deutsche Tonspur** (weicht innerhalb der Staffel ab) |
| `series/Test Show/Season 02/…S02E01`, `…S02E02-E03 - Double Feature.mkv` | zweite Staffel; **Doppelfolge** |
| `series/Another Show (2019)/Another Show 1x01.mkv`, `another.show.s01e02.mkv` | zweite Serie **ohne Staffelordner**; Namensmuster `1x01` und klein mit Punkten; Englisch zuerst, Deutsch als Zweitsprache |
| `language-variants.mkv` | Sprachvarianten für frei festlegbare Profile (D12): Audio `pt-BR`/`pt`, `es-419`/`es-ES`; Untertitel `pt-BR`, `es-419`, `zh-Hans`, `zh-Hant`, `yue`, `de-CH`, `ar`, `ja`, `ko`, `ru` mit Titeln in eigener Schrift |
| `original-missing.mkv` | Originalsprache (gedacht: Französisch) **fehlt in der Datei**; nur Englisch und Deutsch |
| `original-zh.mkv` | chinesisches Original: Mandarin (`zh`, Original-Flag), Kantonesisch (`yue`), Englisch; Untertitel `zh-Hans`, `zh-Hant`, Englisch |
| `many-tracks.mkv` | **Stresstest** für die Spurtabelle: 251 Spuren (1 Video, 10 Audio, 240 Untertitel) in wechselnden Sprachen |
| `formats/sample.mp4` | anderer Container als Matroska (D17): MP4 mit H.264-Video und englischer AAC-Spur |
| `formats/no-statistics.mkv` | Untertitel (1 und 5 Einträge) ohne mkvmerges Statistik-Tags, aber mit Index: die Anzahl ist geschätzt (D19) |
| `formats/no-statistics-no-cues.mkv` | wie oben, ohne Index: nur ffprobe kann zählen (D19) |
| `broken/truncated.mkv` | nach der Hälfte abgeschnitten (abgebrochene Kopie): Kopf lesbar, Daten unvollständig |
| `broken/not-a-video.mkv` | Textdatei mit `.mkv`-Endung |
| `bitmap-subs.mkv` | nur mit eigenen Quellen, siehe unten |

Hinweis zu den Flags: Wo das Skript kein Default-Flag setzt, setzt mkvmerge es selbst auf „ja“. Das entspricht echten Dateien und ist gewollt.

Hinweis zu den Sprachcodes: Matroska speichert je Spur einen alten Code (ISO 639-2, `language`) und einen IETF-Tag (`language_ietf`). Der alte Code verliert Region und Schrift (`pt-BR` → `por`, `zh-Hant` → `chi`) und kennt manche Sprachen gar nicht: Kantonesisch (`yue`) wird dort zu `chi`, also nicht von Mandarin unterscheidbar. Geprüft mit `mkvmerge -J`. Sprachprofile müssen deshalb den IETF-Tag auswerten und den alten Code nur als Rückfall nehmen.

## `align/`: Tonspuren zum Ausrichten (D141)

Hier ist der Ton **nicht still**: Rauschstöße zu zufälligen Zeitpunkten (in allen Dateien dieselben, fester Seed) bilden den „Soundtrack“, dazu kommt eine leisere „Dialog-Schicht“, die je Datei anders ist, wie bei einer Synchronfassung. 45 s, Mono-AC-3 mit 64 kbps, zusammen 2,7 MB. Bei den `speech-*`-Dateien wechselt der Dialog alle 100 ms die Lautstärke wie Silben; ein Test prüft, dass ihre Untertitelzeiten auf der Zeit der dekodierten Spur liegen.

| Datei | Prüft |
|---|---|
| `reference.mkv` | Referenz: Video, englische Tonspur |
| `dub-delayed.mkv` | Synchronfassung, setzt **1,250 s später** ein |
| `dub-early.ac3` | reine Tonspur-Datei, setzt **0,480 s früher** ein (die ersten 0,48 s des Soundtracks fehlen) |
| `dub-pal.mkv` | **PAL-beschleunigt** (25/23,976, als 50050 Hz gelesen) und 0,800 s später |
| `unrelated.mka` | anderer Soundtrack, nichts gemeinsam mit der Referenz |
| `speech-reference.mkv` | Sprechstellen (D144): lauter „Dialog“ nur in sieben bekannten Abschnitten über einem leiseren gemeinsamen Soundtrack, dazu eine SRT-Spur (ID 2) mit genau diesen Abschnitten |
| `speech-dub.mkv` | dasselbe mit eigenem Dialog, als Ganzes **0,900 s später**, die SRT-Spur (ID 2) auf der eigenen Zeit |
| `speech-dub.srt` | die SRT von `speech-dub.mkv` als eigene Datei |

Erzeugt und auf Byte-Gleichheit geprüft (zweimal gebaut) am 2026-12-04 mit ffmpeg 9.1 und dem mkvmerge aus `tools/`; die übrigen Dateien blieben dabei byte-gleich. Die `speech-*`-Dateien kamen am selben Tag dazu, ebenso zweimal gebaut und byte-gleich; die älteren blieben unverändert.

## `subs/`: Untertitel zum Hinzufügen von außen

| Pfad | Prüft |
|---|---|
| `en/`, `de/`, `fr/`, `es/` | Full, Forced, SDH, Commentary je Sprache; `en/multi-cue.srt` mit 5 Einträgen; `en/no-hi.srt` für HI-Entfernung |
| `patterns/` | Sprache und Art aus dem Dateinamen (`Movie.en.forced.srt`, `Movie.eng.srt` …), `.sub` ohne Sprache, UTF-8 mit BOM; dieselbe Sprache als `de`, `ger` und `deu`; IETF-Tags `pt-BR` und `zh-Hant` im Namen |
| `batch/` | mehrere Dateien auf einmal |
| `series/` | Folgen-Namen passend zu den Serien in `edge/series/` (`S01E01`, `S02E02-E03`, `1x01`, `s01e02`); `S01E04` hat absichtlich kein passendes Video |
| `duplicates/` | gleicher Name als SRT und ASS |

## Bildbasierte Untertitel (PGS, VobSub)

ffmpeg kann Text-Untertitel nicht in Bildformate umwandeln, deshalb lassen sie sich nicht erzeugen. Eigene Quellen nach `tests/fixtures/sources/` legen (`*.sup`, oder `*.idx` mit passender `*.sub`, z. B. mit mkvextract aus einer eigenen Blu-ray-Sicherung). Das Skript baut daraus `edge/bitmap-subs.mkv`; ohne Quellen überspringt es die Datei mit einer Warnung. **Quellen und `bitmap-subs.mkv` nie committen** (beide stehen in `.gitignore`). Tests, die PGS brauchen, müssen ohne die Datei übersprungen werden.

## Abweichungen von der alten App

- Anhang ist ein erzeugtes Coverbild statt `arial.ttf` (Systemschrift, darf nicht weitergegeben werden).
- Spurtitel stimmen mit der echten Kanalzahl überein: „German 7.1“, „English 7.1“ (in Wahrheit 5.1-AC-3) und „French 5.1“ (in Wahrheit Stereo) sind korrigiert. ffmpegs TrueHD-Encoder kann höchstens 5.1, deshalb heißt die TrueHD-Spur jetzt „TrueHD 5.1“, und 7.1 kommt aus FLAC.
- `subs/duplicates/Full English.ass` ist eine echte ASS-Datei statt eines Platzhalters.
- Audio wird als roher Stream statt als `.mka` erzeugt; sonst kollidieren beim Muxen die Spur-IDs und mkvmerge vergibt zufällige.
