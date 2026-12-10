# Aufgabenliste (TODO)

## Einrichtung

- [x] 1. Name festgelegt: Muxo
- [x] 2. Toolchain unter Windows: Rust (MSVC), Visual Studio Build Tools, Node
- [x] 3. Linux-Testumgebung: WSL2 mit Ubuntu 26.04 und WSLg
- [x] 4. `PROJECT_BRIEF.md` ausgefüllt
- [x] 5. `AGENTS.md` Teil B ausgefüllt
- [x] 6. `docs/decisions.md` angelegt
- [x] 7. Feature-Inventar der alten App (`docs/feature-inventory.md`)
- [x] 8. Style-Guide, Design-Tokens und `components.json` übernommen
- [x] 9. `.gitignore` ergänzt; GitHub-Repo `gitrys/muxo` (seit 2026-12-02 öffentlich, mit README, SECURITY.md und Issue-Vorlagen)
- [x] 10. Testdateien in `tests/fixtures/`
- [x] 11. Tauri-Grundgerüst mit `core/` und `src-tauri/`, Commands über `tauri-specta`; Fenster unter Windows geprüft
- [x] 12. Machbarkeitstest: Dateiliste und Spurtabelle (`mkvmerge -J`, 200+ Zeilen) unter Windows und Linux (WSL, Wayland); Tauri bleibt (D14)

## MVP (`PROJECT_BRIEF.md`, Abschnitt 2)

- [x] 1. Ordner und Dateien einlesen
  - [x] 1a: Hinzufügen per Dialog und Drag & Drop, alle Videoformate, Liste in SQLite, Entfernen, im Dateimanager zeigen (D17)
  - [x] 1b: Filme und Serien gruppiert, Suche, Mehrfachauswahl (Inventar 1.3 bis 1.5, D18); Ausschlüsse (1.2) mit den Einstellungen (MVP 7), SRT neben dem Video (1.9) mit MVP 8
- [x] 2. Spuren analysieren (`mkvmerge -J` und `ffprobe`); dabei mehrere Dateien parallel analysieren (Windows-Test: 26 Dateien in 1203 ms, ca. 46 ms je Datei, nacheinander)
  - [x] Erneut analysieren: Umgebungsfehler beim Start und nach einer Tool-Installation, Knopf „Re-analyse“ (D19, Nachtrag)
- [x] 3. Spurvorschläge nach Regeln, mit frei festlegbaren Sprachprofilen (D12)
  - [x] 3a: Regel-Engine: Profile, Behalten/Entfernen, Reihenfolge, Flags und Begründungen; Anzeige in der Spurtabelle (D22)
  - [x] 3b: Namen und Zusatzregeln
    - [x] 3b-1: Spurnamen aus Vorlagen (Video, Audio, Untertitel; Sprach-, Codec- und Kanalnamen) (D24)
    - [x] 3b-2: Sprachkorrektur bei `und` aus dem Titel, Dub-Filter, doppelte Formate (D25)
  - [x] 3c: Manuelle Änderungen
    - [x] 3c-1: Originalsprache von Hand für Datei, Serie und Auswahl (D22, Nachtrag)
    - [x] 3c-2: Änderungen je Spur
      - [x] 3c-2a: Behalten/Entfernen, Flags (Default, Forced, HI, Commentary, Original, aktiviert), Revert je Spur und Datei (D23)
      - [x] 3c-2b: Sprache, Name, Vergleich, Reihenfolge, Tastatur
        - [x] 3c-2b-1: Sprache und Name von Hand, Vergleich mit der Datei (Spalte „Changes“, „was …“) (D23, Nachtrag)
        - [x] 3c-2b-2: Reihenfolge von Hand, Tastaturbedienung der Spurtabelle (Zeilenfokus, Leertaste, F2, Strg+L, Alt+↑/↓) (D23, Nachtrag)
  - [x] 3d: Regel-Editor in den Einstellungen; Regeln in SQLite, Vorschläge danach neu berechnet
    - [x] 3d-1: Regeln in SQLite, Haupt-Tabs Main/Settings, Profil-Editor mit Reset je Profil, ausdrücklich speichern (D26)
    - [x] 3d-2: Schlüsselwörter mit Testfeld, Forced nach Cues, Sprachkorrekturen, doppelte Untertitelformate; Reset je Abschnitt (D26, Nachtrag 3d-2)
    - [x] 3d-3: Namensgebung (Vorlagen, Videotitel, Kanal- und Codec-Namen) mit Vorschau; Platzhalter geprüft (D24, D26, Nachträge 3d-3)
- [x] 4. Remux als Job im Backend; erledigte Dateien ein- und ausblenden („Show done“, „Clear done“, Inventar 1.4)
  - [x] 4a: Remux-Job je Datei (Fortschritt, Abbruch, Wiederholen, Zwischendatei), fester Ausgabeordner, freier Zielname, „Done“ je Datei, Spursperre während des Remux (D27)
  - [x] 4b: „Show done“ / „Clear done“, Hinweis auf Spuren ohne Sprache, Ausgabeordner öffnen (D27, Nachtrag 4b)
- [x] 5. Quick-Edit mit `mkvpropedit`: einzeln und für die Auswahl, mit Rückfrage, nur ohne entfernte oder umsortierte Spuren, Neueinlesen davor und danach, „Done · edited in place“ (D28)
- [x] 6. TMDB-Originalsprache
  - [x] 6a: automatische Suche als Job (Filme nach Titel und Jahr, Serien einmal), Cache, Vorrang von Hand > TMDB > Datei-Flag, API-Key im Schlüsselbund (sonst nur Sitzung), Settings-Seite „TMDB“ (D29)
  - [x] 6b: Treffer korrigieren: TMDB nach Titel durchsuchen und je Datei oder Serie den Treffer wählen, „Not on TMDB“, „Look up again“; Wahl von Hand bleibt (Inventar 4.2, D29 Nachtrag 6b)
- [x] 7. Einstellungen
  - [x] 7a: Tool-Ordner je Paket (gilt allein, Prüfung beim Speichern), TMDB-Cache-Alter und Anfragebegrenzung einstellbar (Inventar 9.1, 4.5, D30)
  - [x] 7b: Ausschlüsse für Ordner und Dateinamen beim Einlesen, mit Platzhaltern (Inventar 1.2, D31)
  - [x] 7c: Darstellung: Hell/Dunkel/System, Fenstergröße und -position merken, entfernte Spuren einklappen, Übersicht der Tastenkürzel (Inventar 11.1, 11.4, 3.4, 11.5) (D32)
  - [x] 7d: Logdatei mit Stufe und Log-Ordner, Meldungen mit Fehlertext zum Kopieren, Rückfragen in der App (Inventar 11.10, 11.6, 11.9) (D33)
- [x] 8. Externe Untertitel: hinzufügen (von Hand und neben dem Video), als Kopie im Datenordner, Spur im Vorschlag, Remux mit Zeichensatz, Entfernen; fehlende Kopie sperrt den Remux (Inventar 7.1, 7.3, 1.9, D34)
- [x] 9. Tools (D15), zuerst umsetzen:
  - [x] Stufe 1: MKVToolNix und ffmpeg finden, Version prüfen, Status und Hinweise anzeigen
  - [x] Stufe 2a: SQLite-Grundlage und Job-System (D16)
  - [x] Stufe 2b: Download und Installation unter Windows als erster Job, mit Anzeige in der Oberfläche

## Nach dem MVP

- [x] ta_01 UX-Flows prüfen (Ergebnis: `audit/2026-11-22_ta01_ux-flows.md`)
  - [x] Punkte 1, 2, 3, 5 umgesetzt (D35), 4 (Spuränderungen übertragen, D62), 6 und 7 (#8, Nachträge D27/D28)
- [x] ta_06 Code-Architektur-Audit (Ergebnis: `audit/2026-11-22_ta06_code-architektur.md`; keine P0/P1, alle Punkte B1–B9 umgesetzt)
  - [x] B1, B2, B4, B9; B3; B5, B7, B8; B6
- [x] ta_07 Performance-Check (Ergebnis: `audit/2026-11-22_ta07_performance.md`; P1-a und P2-a umgesetzt, D36; Messung danach: dieselben 420 Dateien in 6,9 s statt 16,3 s)
- [x] Ordner-Seitenleiste (Inventar 2, auf Wunsch vorgezogen, D37; Teile 1 bis 4 fertig)
  - [x] Teil 1: Favoriten, Navigation, Filter, Sortierung, Breite, Einklappen; kein Einfrieren bei schlafenden Laufwerken; Unterordner je Favorit merken; Tippen springt zum Namen
  - [x] Teil 2a: Ziehen auf Dateiliste, Datei und Spurtabelle (D43)
  - [x] Teil 2b: Kontextmenü; Hinzufügen per Doppelklick/Enter und „Add this folder“; Alt+Enter; Kennzeichen an Untertiteln; passende Untertitel zur offenen Datei hervorheben (D44)
  - [x] Teil 3: Ordner beobachten, „neu seit dem letzten Besuch“, Papierkorb
    - [x] Status der Videos („in der Liste“, „geremuxt“) und „schon hinzugefügt“ bei Untertiteln (D55)
    - [x] „Neu seit dem letzten Besuch“ (D56)
    - [x] Ordner beobachten (D57)
    - [x] Papierkorb, Kontextmenü und Entf (D58)
  - [x] Teil 4: Archive (ZIP; RAR und 7z nach Klärung der Lizenz)
    - [x] ZIP öffnen und Untertitel daraus verwenden (D59)
    - [x] RAR und 7z mit externem 7-Zip (D61)
- [x] Untertitel auf eine Staffel ziehen und den Folgen zuordnen (Inventar 7.2, D60)
- [x] Online-Untertitel über SubDL (Issue #12, Inventar 7.9)
  - [x] Teil 1: Key, Suche, Cache, Tab „Online subtitles“ mit Treffern und Details (D71)
  - [x] Teil 2: Download, „Add to file“ / „Save only“, Auswahl im Archiv, Kontingent (D72)
- [ ] Online-Untertitel über OpenSubtitles (Wunsch des Nutzers, D187)
  - [x] Teil A: Key, Hash-Schalter, Suche, Cache, Umschalter SubDL / OpenSubtitles im Tab (D187)
  - [x] Teil B: optionaler Login, Download mit „Add to file“ / „Export…“, Kontingent (D188)
  - [ ] Teil C: Setting „beide Quellen in einer Liste“
- [x] Dateinamen beim Remux nach Vorlage, Titel von TMDB in gewählter Sprache, „Remux saves as“ in den Details (Inventar 5.8, D127)
- [ ] Vor der ersten Linux-Veröffentlichung: kurzer Test auf einem echten Linux-Desktop (Live-USB reicht): Scrollen, Fenstergröße mit dem normalen Renderer, Fensterrahmen; danach `WEBKIT_DISABLE_DMABUF_RENDERER` entscheiden (D14)
- Gestrichen 2026-12-08 (Entscheidung des Nutzers): eigene mpv-Steuerleiste im Editor; mpvs eigene Leiste (Plan 20, D109-Nachtrag) bleibt
- [x] Erstes Release 0.1.0 für Windows (portables ZIP), `CHANGELOG.md` und Ablauf in `docs/releasing.md`
- [x] Audio Sync (Wunsch des Nutzers, D141, D142, D143): zweite Tonspur messen, ausrichten und einmuxen
  - [x] Plan 1: Backend (Messen mit Tempo-Erkennung, Schreiben als neue Datei oder Ersatz, Jobs, Commands)
  - [x] Plan 2: Tab „Audio Sync“, Grundform (Dateien und Spuren wählen, Messen, Ergebnis, Versatz-Feld, Sprache/Name/Standard, Ziel, Schreiben)
  - [x] Plan 3: Ansichten (Wellenform mit Messfenstern, Verschieben mit der Maus, Versatz-Diagramm; Spektrogramm nicht umgesetzt, D143)
  - [x] Plan 3b: Arbeitsfläche nach Subtitle Edit (Wellenform-Leiste unten, beide Spuren übereinander mit Deckkraft, Normierung und Höhenregler, Einsatz-Striche, Zoom- und Positionsregler, Platzhalter statt aufpoppender Abschnitte; D143 Nachtrag)
  - [x] Plan 3e/3f: Sprechstellen aus Untertiteln (Quellen je Datei: Untertitelspuren oder SRT-Datei) in der Wellenform-Leiste, Zeilen je Quelle, Umschalter „Speech: Gray out | Mark | Off“; Weglassen beim Messen gemessen und verworfen (D144)
  - [x] Plan 4a: Ziehen in der Welle markiert (Klick setzt den Strich, Klick auf eine Untertitelzeile markiert sie), „Shift“-Schieber statt Verschieben mit der Maus, Leiste zweizeilig, „Speech from“ klappt und merkt sich das (D145)
  - [x] Plan 4b: Video im Tab und Anhören mit zwei mpv im Takt (Video rechts oben wie in Edit Subtitles, eingehängt unter Windows, Einstellung „Show mpv inside Muxo“; Diagramm kleiner darunter; ▶ Play ab dem Strich oder nur die Markierung, Loop; „Hear: Reference | Track to add | Both“; Strich folgt der Wiedergabe; ein mpv mischt nicht lückenlos, D146). Die dauerhafte mpv-Verbindung (`mpv_link`) steht damit auch für die eigene mpv-Leiste bereit.
  - [x] Plan 4c: Eigene Ton-Engine statt zwei mpv (D154, D155): beide Spuren in einem Strom, aufs Sample verschoben, Regler „Ears“ (Anteil der Referenz links); der Ton zum Anhören entsteht beim Messen, fehlender wird beim Öffnen nachgeholt; kein Video mehr im Tab
  - [x] Plan 4d: Mit einer Spur messen, eine andere derselben Datei einmuxen, für alle Folgen und je Folge; Play umschaltbar zwischen gemessener Spur und Spur zum Einmuxen (D156)
  - [x] Plan 5: Stretching (Resampling oder Rubber Band, Neukodieren, Zielformat; D174)
