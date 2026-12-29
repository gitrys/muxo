# Entscheidungen

Kurzes Protokoll der Architektur- und Technikentscheidungen mit Begründung. Was hier steht, gilt als entschieden und wird nicht in jeder Session neu diskutiert. Wer eine Entscheidung ändern will, ergänzt einen neuen Eintrag, der den alten ausdrücklich ersetzt.

Format je Eintrag: **Entscheidung**, **Begründung**, **Folgen**.

## Übersicht

Eine Zeile je Eintrag. „Ersetzt“ und „teils geändert“ nennen die Einträge, die heute gelten; wer einen Eintrag ändert, trägt es hier nach. Im Zweifel gilt der jüngere Eintrag.

| Nr. | Entscheidung | Stand |
|---|---|---|
| D1 | Tauri 2 statt Electron, React bleibt | gilt |
| D2 | Flutter verworfen | gilt |
| D3 | Avalonia als Ausweichlösung | hinfällig durch D14 |
| D4 | Tool-Matrix | gilt |
| D5 | SQLite statt JSON-Dateien | gilt |
| D6 | mpv als eigenes Fenster | gilt, teils geändert durch D109 |
| D7 | Das Backend besitzt den Zustand | gilt |
| D8 | Kein Import aus der alten App | gilt |
| D9 | Linux nur mit Wayland | gilt, teils geändert durch D14 |
| D10 | TMDB im MVP | gilt |
| D11 | Tailwind 4 statt Tailwind 3 | gilt |
| D12 | Frei festlegbare Sprachprofile im MVP | gilt |
| D13 | Aufbau des Grundgerüsts | gilt |
| D14 | Tauri bleibt (Ergebnis des Machbarkeitstests) | gilt |
| D15 | Tool-System im MVP, Download nur unter Windows | gilt, teils geändert durch D67, D115 |
| D16 | Speicherort der Daten, Datenbank und Jobs | gilt |
| D17 | Einlesen: alle Videoformate, Liste in SQLite | gilt, teils geändert durch D229 |
| D18 | Serien erkennen und gruppieren | gilt |
| D19 | Analyse als Job, parallel, mit Untertitel-Anzahl | gilt |
| D20 | Panics: Unwinding statt Abort, Crash-Log | gilt, teils geändert durch D109 |
| D21 | Lizenz GPL-3.0-or-later, Prüfung mit cargo-deny | gilt |
| D22 | Spurvorschläge: Regel-Engine | gilt |
| D23 | Änderungen je Spur von Hand | gilt, teils geändert durch D47 |
| D24 | Spurnamen aus Vorlagen | gilt |
| D25 | Sprachkorrektur, Dub-Filter, doppelte Formate | gilt, teils geändert durch D158, D233 |
| D26 | Regeln speichern und bearbeiten | gilt, teils geändert durch D207 |
| D27 | Remux als Job | gilt, teils geändert durch D221 |
| D28 | Quick-Edit mit mkvpropedit | gilt |
| D29 | Originalsprache von TMDB | gilt, teils geändert durch D38, D40, D185 |
| D30 | Tool-Ordner und TMDB-Grenzen einstellbar | gilt |
| D31 | Ausschlüsse beim Einlesen | gilt |
| D32 | Darstellung: Farbschema, Fenster, entfernte Spuren, Tastenkürzel | gilt |
| D33 | Logdatei, Meldungen, Rückfragen | gilt |
| D34 | Externe Untertitel | gilt, teils geändert durch D96, D235 |
| D35 | UX-Verbesserungen aus dem Audit ta_01 | gilt, teils geändert durch D41 |
| D36 | Dateiliste gebündelt senden, alte Jobs löschen | gilt, teils geändert durch D203 |
| D37 | Ordner-Seitenleiste, Teil 1: Favoriten und Navigation | gilt |
| D38 | Nichts verschiebt sich: Fortschritt unten, Hinweise als Toasts, feste Fußzeile der Liste | gilt |
| D39 | Spurtabelle: Flag-Buchstaben, Legende hinter einem Knopf, Stift nur bei Bedarf | gilt, teils geändert durch D47 |
| D40 | Originalsprache als Chip, ein Dialog mit Sprachwahl und TMDB-Suche mit Postern | gilt |
| D41 | Kopf der Dateiliste wie in der alten App: Hinzufügen, Suche, Schnellfilter | gilt |
| D42 | „was …“ unter dem Titel zum Übernehmen, Flags als Buchstaben oder Wörter | gilt, teils geändert durch D54 |
| D43 | Ordner-Seitenleiste, Teil 2a: aus der Seitenleiste in die App ziehen | gilt |
| D44 | Ordner-Seitenleiste, Teil 2b: Kontextmenü, Hinzufügen ohne Ziehen, passende Untertitel | gilt, teils geändert durch D235 |
| D45 | Eine Liste „Subtitle formats“ | gilt |
| D46 | Gesehen, aber ohne Namen: Kanäle, Codecs und Untertitel-Formate | gilt |
| D47 | Keine eigenen Tasten in der Spurtabelle | gilt |
| D48 | Dialog „Original language“ neu: feste Größe, Sprachen der Profile, TMDB-Tabelle | gilt |
| D49 | Kopf der Details wie in der alten App, Hell/Dunkel-Knopf, kein Rand für die Scrollleiste | gilt |
| D50 | Server: Liste, Online-Status, Wake on LAN | gilt |
| D51 | Suspend per SSH: eigener Schlüssel, Passwort nur einmal | gilt, teils geändert durch D228, D250 |
| D52 | Kontextmenü in der Dateiliste | gilt |
| D53 | Größe und Änderungsübersicht in der Dateiliste | gilt |
| D54 | Links von der Begründung zur Einstellung | gilt |
| D55 | Status in der Ordner-Seitenleiste | gilt |
| D56 | Neu seit dem letzten Besuch | gilt |
| D57 | Den offenen Ordner der Seitenleiste beobachten | gilt |
| D58 | Papierkorb in der Seitenleiste | gilt |
| D59 | ZIP-Archive in der Seitenleiste | gilt |
| D60 | Untertitel auf eine Staffel | gilt |
| D61 | RAR und 7z mit externem 7-Zip | gilt |
| D62 | Spuränderungen auf Dateien mit gleichen Spuren übertragen | gilt |
| D63 | Undo und Redo der Änderungen von Hand | gilt |
| D64 | Vorschau mit mpv | gilt, teils geändert durch D115 |
| D65 | Untertitelspur als SRT speichern | gilt, teils geändert durch D96 |
| D66 | HI-Entfernung, Speichern ohne HI, Speicherort | gilt, teils geändert durch D96 |
| D67 | Install und Update per Knopf; alass als Paket | gilt |
| D68 | Untertitel zur Audiospur synchronisieren, Engines als Beschreibung | gilt |
| D69 | ffsubsync und autosubsync mit Muxos eigenem Python | gilt, teils geändert durch D252 |
| D70 | silero für ffsubsync, zuschaltbar, mit Adapter | gilt, teils geändert durch D252 |
| D71 | Online-Untertitel über SubDL, Teil 1: Key, Suche, Cache, Tab | gilt, teils geändert durch D249 |
| D72 | Online-Untertitel über SubDL, Teil 2: Download | gilt, teils geändert durch D96, D249 |
| D73 | Online-Untertitel: Treffer als Tabelle wie in der alten App | gilt |
| D74 | Untertitel-Tab: hinzugefügte Untertitel im Stapel | gilt, teils geändert durch D108, D251 |
| D75 | HI-Vorschau mit echten Cues, Cue-Liste mit gesteuertem mpv | gilt, teils geändert durch D96 |
| D76 | Farbschemas der alten App | gilt |
| D77 | Schema „Custom“: Farbbasis, Schrift, Ecken, Pillen | gilt |
| D78 | Zoom der Oberfläche | gilt |
| D79 | Settings scrollen getrennt, Profile als Klappkarten, ein Default-Slot | gilt |
| D80 | Sprünge mit Rückweg, Maus Zurück/Vor, Rahmen für jedes Ziel, neue Links | gilt |
| D81 | Start ohne weißes Fenster, Tailwind sucht nur in `src/` | gilt |
| D82 | Jobs melden ihr Ergebnis als Feld | gilt |
| D83 | Den Remux-Stand bestimmt das Backend | gilt |
| D84 | Fakten je Datei und der übrige Arbeitsstand aus dem Backend | gilt |
| D85 | Standard-Audiospur, Untertitel-, Archiv- und Kontingent-Fakten aus dem Backend | gilt |
| D86 | Zoom-Grenzen, SSH-Schlüsselname und Folgen-Kennung aus dem Backend | gilt |
| D87 | Kleine Korrekturen aus dem Regel-Audit (Punkte 2, 4, 5, 14) | gilt |
| D88 | Systemverhalten nur in `platform.rs` | gilt, teils geändert durch D172 |
| D89 | Spuränderungen, Flags, Verschieben und SubDL-Vorschläge aus dem Backend | gilt |
| D90 | Remux-Probelauf und Fortschritt in der Taskleiste | gilt |
| D91 | Seitenleiste ohne Überlappen, klappbare SSH-Anleitung, Schalter in der Akzentfarbe | gilt |
| D92 | Codec-Namen getrennt nach Video und Audio | gilt |
| D93 | HI- und Sync-Einstellungen im Untertitel-Tab | gilt |
| D94 | Rechtsklick: kein Browser-Menü, Zeilenmenüs wie „⋯“ | gilt |
| D95 | Letzte Logzeilen in Settings › Logging | gilt |
| D96 | Untertitel: ein Arbeitsort, Export statt Speichern | gilt |
| D97 | Untertitelmenü, Flags an entfernten Spuren, „View cues…“ | gilt, teils geändert durch D224 |
| D98 | Eine Spur ist höchstens Forced, SDH oder Commentary | gilt |
| D99 | Bewegung in der Spurtabelle | gilt, teils geändert durch D157 |
| D100 | Eine Audiospur für Sync und Abspielen im Untertitel-Tab | gilt |
| D101 | Ausgeschnittene Audiospur für weitere Sync-Versuche behalten | gilt, teils geändert durch D122 |
| D102 | Die Sync-Prüfung erkennt Bildratenkorrekturen | gilt |
| D103 | „Restore original“ für hinzugefügte Untertitel | gilt |
| D104 | Manueller Sync: Unterbau und „Shift“ | gilt |
| D105 | Visual sync | gilt |
| D106 | mpv-Fenster bleibt, öffnet neben Muxo; Spieldauer von „Play … and back“ | gilt, teils geändert durch D186 |
| D107 | mpv bleibt im Vordergrund; Zeilenwahl öffnet bei der gewählten Zeile | gilt |
| D108 | Untertitel-Tab: Liste und Editor eines Untertitels | gilt |
| D109 | mpv im Editor als Kind-Fenster | gilt |
| D110 | Seite „About“ mit TMDB-Logo (Veröffentlichung) | gilt |
| D111 | Sync-Engine als Auswahlliste, nur installierte Engines | gilt |
| D112 | Ausgabeordner auf einem Server, der aus ist: nie warten lassen | gilt, teils geändert durch D161 |
| D113 | Verbundenes Laufwerk: Freigabe per `WNetGetConnection` (unsafe) | gilt |
| D114 | Keine Laufwerksabfrage mehr auf dem Hauptthread | gilt |
| D115 | mpv per Knopf unter Windows, aus mpvs eigenen Releases | gilt |
| D116 | Untertitel ohne Video im Untertitel-Tab | gilt |
| D117 | Rechtsklick auf mehrere ausgewählte Untertitel | gilt |
| D118 | Schalter „Ask before removing“ | gilt |
| D119 | Sync-Standardwerte aus einem Benchmark | gilt |
| D120 | Tonspur für den Sync nach der Sprache des Untertitels | gilt |
| D121 | LAPSE als Sync-Engine | gilt |
| D122 | Ausgeschnittenen Ton behalten, bis die Datei fertig ist | gilt |
| D123 | Fortschritt beim Ausschneiden der Tonspur | gilt |
| D124 | Fortschritt von autosubsync in Stufen | gilt |
| D125 | Fußleiste mit zwei Zeilen „Job“ und „Batch“ | gilt |
| D126 | Staffel- und Serienansicht rechts | gilt |
| D127 | Dateinamen beim Remux nach Vorlage | gilt |
| D128 | Bulk-Editor für Staffel und Serie | gilt |
| D129 | SDH nur, wenn kein Full da ist | gilt, teils geändert durch D137 |
| D130 | Untertitelformat im Spurnamen | gilt |
| D131 | Ergebnis nach dem Remux prüfen | gilt, teils geändert durch D226 |
| D132 | Zwei Spuren im Job-System | gilt, teils geändert durch D230 |
| D133 | PC wach halten, solange Jobs laufen | gilt |
| D134 | Aktion nach den Jobs: Herunterfahren, Ruhezustand, Energiesparen | gilt |
| D135 | Muxo im Vordergrund halten | gilt |
| D136 | Bulk-Editor: überall entfernte Spuren nach unten | gilt |
| D137 | Bedingungen an Profil-Slots | gilt |
| D138 | Spuren ohne Slot: behalten, abschalten oder entfernen | ersetzt durch D183 |
| D139 | Slots und erfüllte Bedingungen abschalten statt entfernen | gilt, teils geändert durch D183 |
| D140 | Schalter für „Forced by cue count“ | gilt |
| D141 | Audio Sync: zweite Tonspur ausrichten und einmuxen, Teil 1: Backend | gilt |
| D142 | Audio Sync, Teil 2: Tab „Audio sync“ | gilt, teils geändert durch D150, D175 |
| D143 | Audio Sync, Teil 3: Wellenform, Verschieben mit der Maus, Versatz-Diagramm | gilt, teils geändert durch D145 |
| D144 | Audio Sync: Sprechstellen aus Untertiteln zeigen, nicht weglassen | gilt |
| D145 | Audio Sync: Ziehen markiert, „Shift“ verschiebt, Leiste zweizeilig, „Speech from“ klappt | gilt |
| D146 | Audio Sync: Anhören mit zwei mpv im Takt, Video im Tab | ersetzt durch D155 |
| D147 | Audio Sync: Tasten wie im Test-Skript, mit Legende | gilt |
| D148 | Audio Sync: Die Leiste merkt sich ihre Einstellungen | gilt |
| D149 | Audio Sync: „Add track“ in einer festen Leiste über den Wellen | gilt, teils geändert durch D175 |
| D150 | Audio Sync: Liste der Folgen und Einzelansicht | gilt |
| D151 | Audio Sync: Häkchen und „Add tracks to N files“ | gilt |
| D152 | Audio Sync: Spurwahl für alle Folgen und je Folge | gilt |
| D153 | Audio Sync: Größe der behaltenen dekodierten Spuren als Einstellung | gilt, teils geändert durch D237 |
| D154 | Audio Sync: eigene Ton-Engine in core | gilt |
| D155 | Audio Sync: Anhören mit der eigenen Ton-Engine | gilt |
| D156 | Audio Sync: mit einer Spur messen, eine andere einmuxen | gilt |
| D157 | Bulk-Editor: Enabled, Sprache aller Folgen, ruhiges Aufklappen | gilt |
| D158 | Sprachzuordnung: Codes, die als andere Sprache gelten | gilt |
| D159 | Cues zweier Untertitelspuren vergleichen | gilt |
| D160 | Klappzustand der Dateiliste bleibt über Neustarts | gilt |
| D161 | Remux in einen Ausgabeordner auf einem Server, der aus ist: gar nicht starten, sofort abbrechen | gilt |
| D162 | Server nach den Jobs schlafen legen | gilt, teils geändert durch D165 |
| D163 | Bildrate der Videospur in der Spurtabelle | gilt |
| D164 | Menü an Untertitelzeilen im Bulk-Editor: „Add as track without HI“ für alle Folgen | gilt |
| D165 | Ruhezeiten je Server: nach den Jobs nicht schlafen legen | gilt |
| D166 | Ein Muxo je Datenordner | gilt |
| D167 | Einmuxen sperrt die Datei sichtbar, ein Sync je Spur, „After jobs“ auch danach | gilt |
| D168 | Rückmeldungen und Startstand im Fenster | gilt |
| D169 | Eine Staffel online suchen | gilt |
| D170 | CI auf Linux | gilt |
| D171 | Komponententests mit jsdom | gilt |
| D172 | Plattform-Modul als Ordner | gilt |
| D173 | Content Security Policy | gilt |
| D174 | Audio Sync: Spuren mit anderem Tempo strecken | gilt |
| D175 | Audio Sync: Messung links, Einstellungen rechts, Größen ziehbar | gilt, teils geändert durch D202 |
| D176 | Audio Sync: Aussehen der Wellen hinter „View“ | gilt |
| D177 | Hinweis auf eine neue Muxo-Version | gilt |
| D178 | Atmos und DTS:X über das Profil von ffprobe | gilt |
| D179 | Region im Spurnamen nur, wenn nötig | gilt |
| D180 | Ein Slot mit Enabled schaltet seine Spuren ein | gilt |
| D181 | „Best only“: nur die beste Kopie eines Tons je Audio-Slot | gilt |
| D182 | Forced auf Video und Ton aus der Quelle wird abgeschaltet | gilt |
| D183 | Muxo schaltet keine Spuren mehr nach Regel ab; ein abgeschalteter Slot nimmt keine Spuren | gilt |
| D184 | Eigene Reihenfolge der Audioformate für „Best only“ | gilt |
| D185 | Unsicheren TMDB-Treffer bestätigen | gilt |
| D186 | Manueller Sync: kein fremder Film im Editor, Play in „Shift“, Schritte ohne Drift | gilt |
| D187 | Online-Untertitel über OpenSubtitles, Teil A: Key, Hash, Suche, Cache, Umschalter | gilt, teils geändert durch D190, D249 |
| D188 | Online-Untertitel über OpenSubtitles, Teil B: Konto, Download, Kontingent | gilt, teils geändert durch D249 |
| D189 | OpenSubtitles: Kontingentzeile vor dem ersten Download und bei Fehlern | gilt |
| D190 | Online-Untertitel: beide Quellen in einer Liste | gilt, teils geändert durch D196, D199 |
| D191 | VobSub (`.idx` + `.sub`) als externer Untertitel | gilt |
| D192 | Datenbank sichern und wiederherstellen | gilt, teils geändert durch D201, D231 |
| D193 | Aktivitätszentrum in der Leiste unten | gilt |
| D194 | SubSource als dritte Quelle für Online-Untertitel | gilt, teils geändert durch D249 |
| D195 | Jimaku als vierte Quelle für Online-Untertitel | gilt, teils geändert durch D249 |
| D196 | „All“: eine Liste aus den gewählten Diensten | gilt, teils geändert durch D199 |
| D197 | RAR und 7z von Jimaku mit 7-Zip | gilt |
| D198 | Jimaku-Archive ohne 7-Zip vorab gesperrt | gilt |
| D199 | Dienste im Tab ankreuzen statt „All“ | gilt |
| D200 | Der Serienordner benennt die Serie auch bei Episodencode im Dateinamen | gilt |
| D201 | Backup mit Keys und Logins, verschlüsselt mit Passwort | gilt, teils geändert durch D214 |
| D202 | Tastatur und Fokus: ein Fokusring, sichtbare Menüeinträge, Fokus bleibt nach dem Entfernen | gilt |
| D203 | Jobs-Stand gebündelt, kein Snapshot mehr je analysierter Datei | gilt |
| D204 | Fremde Dateien: 7-Zip ab 25.00, Archiv einmal lesen und begrenzen, Argon2 aus dem Backup begrenzt | gilt |
| D205 | Gesperrte Knöpfe nennen ihren Grund überall | gilt |
| D206 | Hauptansicht ruhiger: kein „Enabled“, Spalten aus einer Quelle, Pillen nur mit Aussage | gilt |
| D207 | Settings speichern sich selbst, mit Undo; Suche; Gruppen neu | gilt |
| D208 | Online subtitles: nur fehlende Untertitel, FPS, eine Sprachangabe, Quelle als Pille | gilt, teils geändert durch D215 |
| D209 | „Compare cues“ für zwei gewählte Untertitel, Strg-Klick, gemeinsame Auswahlstile | gilt |
| D210 | Taskleiste blinkt, wenn die Jobs im Hintergrund enden | gilt |
| D211 | Nutzungsmessung im Entwicklungs-Build, Tab „Usage“ | gilt |
| D212 | Restpaket des Audits: Dialoge, Lesbarkeit, Erststart, Hinweise | gilt |
| D213 | Desktop-Benachrichtigung am Ende der Jobs | gilt |
| D214 | Sicherungspasswort: strengere Werte und Anzeige der Stärke | gilt |
| D215 | Online subtitles: alle Dateien, Umschalter, in der Zeile nur was fehlt | gilt |
| D216 | „Compare cues“ für zwei gewählte Spuren auch in Main | gilt |
| D217 | Bulk-Editor: Zeilen in der Reihenfolge des Profils | gilt |
| D218 | „Replace source“ läuft nie ein zweites Mal über sein eigenes Ergebnis | gilt |
| D219 | Remux und Quick-Edit schreiben nur mit der analysierten Datei | gilt |
| D220 | Untertitelzeiten: lesen wie mkvmerge, Unlesbares nie als 0 | gilt |
| D221 | Der Remux-Knopf nimmt nur bereite Dateien und nennt die zu prüfenden | gilt |
| D222 | Kopf der Staffel- und Serienansicht: Knöpfe unter dem Titel, „Confirm“ an der Warnung | gilt |
| D223 | Meldungen nennen höchstens drei Dateien, „Copy“ kopiert alle | gilt |
| D224 | Zustand nie nur über Farbe: Bulk-Matrix, Flags entfernter Spuren, native Kästchen | gilt |
| D225 | Leere Sprachen benennen, Texte ohne Internes | gilt |
| D226 | Unvollständige Quelle: vorher ablehnen, sonst Laufzeit melden | gilt |
| D227 | Unbekannte Originalsprache: Tonspuren vorerst behalten | gilt |
| D228 | SSH-Einrichtung: Muxos Schlüssel immer in eigener Zeile | gilt |
| D229 | Fehlende Dateien verlieren nichts (NAS aus) | gilt |
| D230 | „Retry“ hält die Sperren eines neuen Jobs ein | gilt |
| D231 | Sicherung auch bei beschädigter Datenbank einspielen | gilt |
| D232 | Nicht gespeicherte Änderungen holt die nächste Speicherung nach | gilt |
| D233 | Doppelte Untertitelformate: ein kurzer Untertitel verdrängt keinen vollständigen | gilt |
| D234 | Sprachcodes, die mkvmerge nicht kennt | gilt |
| D235 | Untertitel neben dem Video: jede Schrift und Release-Gruppen | gilt |
| D236 | SRT lesen wie mkvmerge: Trennzeilen mit Leerzeichen, Leerzeilen im Text | gilt |
| D237 | Audio Sync: beide Spuren eines Paars bleiben auch bei kleinem Limit | gilt |
| D238 | „Sync to audio“: Tonspuren, die später beginnen | gilt |
| D239 | Visual sync: Szenen bleiben an ihrer Zeile | gilt |
| D240 | mpv im Editor: Abspielen hält das Fenster nicht mehr an | gilt |
| D241 | Server hinzufügen: Formular schließt, SSH-Passwort wird genutzt | gilt |
| D242 | Jimaku: keine Dateien einer anderen Staffel | gilt |
| D243 | TMDB: ein Film aus einem anderen Jahr ist kein sicherer Treffer | gilt |
| D244 | „Remove key“ bei gesperrtem Schlüsselbund | gilt |
| D245 | Schlüssel aus einer Sicherung gelten sofort | gilt |
| D246 | mpv: springen, während die Datei noch aufgeht | gilt |
| D247 | Gemeinsame Bausteine der Oberfläche: Fehlerzeile, Schlüsselseite, Aufrufe | gilt |
| D248 | Dateien in einem Schritt schreiben: ein Weg | gilt |
| D249 | Die vier Untertitel-Dienste: ein Unterbau, ein Befehl je Aufgabe | gilt |
| D250 | SSH: Fingerabdruck des Servers bestätigen, bevor Muxo sich anmeldet | gilt |
| D251 | Aufträge für hinzugefügte Untertitel: ein Weg im Backend | gilt |
| D252 | Sync-Engines: feste Versionen mit Prüfsumme | gilt |
| D253 | React Compiler bleibt aus (gemessen) | gilt |

---

## D1 – Tauri 2 statt Electron, React bleibt

*2026-11-21*

- **Entscheidung:** Muxo wird mit Tauri 2 und einem Rust-Backend gebaut. Die Oberfläche bleibt React.
- **Begründung:** Linux-Unterstützung und ein Backend, das den Zustand besitzt (siehe D7). React bleibt, weil die Oberfläche der alten App existiert und Bereich für Bereich übernommen werden kann und weil die Komponenten-Welt dort am reifsten ist (shadcn/Radix, Tabellen).
- **Folgen:** Unter Linux rendert WebKitGTK statt Chromium. Ob das reicht, prüft der Machbarkeitstest (siehe D3).

## D2 – Flutter verworfen

*2026-11-21*

- **Entscheidung:** Flutter wird nicht verwendet.
- **Begründung:** schwach für Desktop-Werkzeuge mit vielen Tabellen; außerdem ließe sich die bestehende React-Oberfläche nicht übernehmen.

## D3 – Avalonia als Ausweichlösung

*2026-11-21*

- **Entscheidung:** Fällt der Machbarkeitstest unter Linux schlecht aus (Darstellung oder Flüssigkeit von WebKitGTK) oder wird eine eingebettete Vorschau unter Linux wichtig, wird die Oberfläche mit Avalonia neu gebaut.
- **Begründung:** Das ist nur möglich, weil `core` nicht von Tauri abhängt. Dann müsste nur die Oberfläche neu entstehen, die App-Logik bliebe.
- **Folgen:** Die Regel „`core` importiert nie Tauri“ ist Pflicht (`AGENTS.md`, Teil B).

## D4 – Tool-Matrix

*2026-11-21*

- **Entscheidung:**

  | Zweck | Alte App | Muxo |
  |---|---|---|
  | Spuranalyse | MediaInfo | `mkvmerge -J` + `ffprobe` |
  | Untertitel-Sync | assy-cli über Python (WinPython) mit den Engines alass, ffsubsync, autosubsync | weiterhin alle drei Engines wählbar, ohne assy-cli: alass direkt (D67, D68); ffsubsync und autosubsync über eine eigene Python-Umgebung von Muxo (D69) |
  | Archive entpacken | 7-Zip | Rust-Pakete |
  | SSH | ssh/plink | `russh` |
  | Zugangsdaten | Electron `safeStorage` | `keyring` |

  Als externe Tools bleiben MKVToolNix, ffmpeg und mpv.
- **Begründung:** weniger externe Abhängigkeiten. Python wird nur noch für die Sync-Engines ffsubsync und autosubsync gebraucht, nicht mehr für die übrige App.

## D5 – SQLite statt JSON-Dateien

*2026-11-21*

- **Entscheidung:** Alle Daten liegen in SQLite (`rusqlite`). JSON nur für Export und Import, nicht zum Bearbeiten von Hand.
- **Begründung:** Transaktionen statt verstreuter Dateien, die halb geschrieben werden können; Schema-Versionen und Migrationen an einer Stelle.
- **Folgen:** Speichern in Transaktionen, jede Tabelle mit Schema-Version und Migrationen (`AGENTS.md`, Teil B).

## D6 – mpv als eigenes Fenster

*2026-11-21*

- **Entscheidung:** Die Vorschau startet mpv als eigenes Fenster. Kein Einbetten ins App-Fenster.
- **Begründung:** Das Einbetten funktioniert unter Wayland nicht.

## D7 – Das Backend besitzt den Zustand

*2026-11-21*

- **Entscheidung:** Der Zustand (Dateien, Spuren, Änderungen, Jobs) gehört dem Backend. Die Oberfläche schickt nur Absichten und zeigt an, was das Backend per Event zurückmeldet.
- **Begründung:** In der alten App schickt die Oberfläche Snapshots an den Main-Prozess. Das war die Ursache mehrerer Audit-Befunde.

## D8 – Kein Import aus der alten App

*2026-11-21*

- **Entscheidung:** Kein Import aus der alten App. Muxo startet mit leerem Datenbestand.
- **Begründung:** Übernehmenswert wären nur die Regeln für die Spurvorschläge und einige Einstellungen. Die sind schneller neu angelegt als ein Import gebaut. Zwischenspeicher (Videoliste, Session-Cache, TMDB-Cache) bauen sich ohnehin neu auf.
- **Folgen:** Es gibt keine Pflicht, das alte Datenformat (`portable_data/` der alten App) zu erhalten oder zu lesen.

## D9 – Linux nur mit Wayland

*2026-11-21*

- **Entscheidung:** Unter Linux wird nur Wayland unterstützt, X11 ist kein Ziel.
- **Folgen:**
  - Der Machbarkeitstest prüft unter Linux nur Wayland.
  - WebKitGTK hatte unter Wayland in der Vergangenheit Darstellungsprobleme (leere oder flackernde Fenster bei bestimmten Grafiktreibern). Das typische Gegenmittel ist `WEBKIT_DISABLE_DMABUF_RENDERER=1`. Ob das heute noch nötig ist, ist nicht geprüft und zeigt erst der Test.
  - Getestet wird unter WSL2 mit WSLg. Das ist kein echter Desktop mit KDE oder GNOME. Vor der endgültigen Entscheidung über Tauri folgt deshalb ein kurzer Test auf einem echten Linux-Desktop (Live-USB reicht).

## D10 – TMDB im MVP

*2026-11-21*

- **Entscheidung:** Der TMDB-Abgleich für die Originalsprache gehört zum MVP.
- **Begründung:** Die Regeln für die Spurvorschläge brauchen die Originalsprache. Ohne TMDB müsste sie für jede Datei von Hand gesetzt werden.
- **Folgen:** Der MVP braucht Netzwerkzugriff (nur TMDB) und den API-Key im Schlüsselbund (`keyring`). Ohne Key oder Netz arbeitet die App ohne Originalsprache weiter.

## D11 – Tailwind 4 statt Tailwind 3

*2026-11-21*

- **Entscheidung:** Muxo nutzt Tailwind 4. Die Design-Tokens der alten App (Tailwind 3) werden übernommen, ihre Zuordnung zu Klassen steht als `@theme` in `src/index.css`; eine `tailwind.config.js` gibt es nicht.
- **Begründung:** Tailwind 4 ist der aktuelle Stand, und die heutigen Vorlagen von shadcn/ui und Vite setzen es voraus. Ein neues Projekt soll nicht auf einer Vorgängerversion beginnen.
- **Folgen:**
  - Die Klassennamen der alten App (`rounded-sm` … `rounded-xl`, `rounded-pill`, `shadow-sm`, `text-2xs`, Farb-Tokens) behalten ihre Werte, damit Komponenten ohne Umbau übernommen werden können.
  - Einzelne Klassen unterscheiden sich trotzdem (nacktes `rounded`, `outline-none`, `ring`). Die Liste steht im Style-Guide, Abschnitt 11.1.
  - Ob die Tokens wie beabsichtigt übersetzt werden, prüfen Build und Sichtkontrolle mit dem Tauri-Grundgerüst.

## D12 – Frei festlegbare Sprachprofile im MVP

*2026-11-21*

- **Entscheidung:** Die Profile für die Spurvorschläge sind nicht mehr fest (Englisch, Deutsch, `{language}` wie in der alten App). Der Nutzer legt beliebig viele Profile selbst fest, z. B. „FR, ES, ZH, andere Originalsprache“ oder „nur ZH“. Das gehört zum MVP, inklusive Bearbeitung in den Einstellungen.
- **Begründung:** Die festen Spalten passen nur für deutsch- und englischsprachige Nutzer. Ein späterer Umbau von drei festen Spalten auf eine Liste von Profilen wäre teuer.
- **Folgen:**
  - Das Datenmodell in `core` speichert eine Liste von Profilen, keine festen Spalten.
  - Die Testdateien (`tests/fixtures/`) decken eine breite Sprachpalette ab: lateinische und andere Schriften, Code-Varianten (`de`/`ger`/`deu`, `pt-BR`, `es-419`, `zh-Hans`/`zh-Hant`), `und`, falsche Tags und eine Originalsprache, die in der Datei fehlt. Die Profile selbst werden gegen die analysierten Spurlisten dieser Dateien getestet, nicht mit einer Datei je Profil.

## D13 – Aufbau des Grundgerüsts

*2026-11-21*

- **Entscheidung:**
  - Cargo-Workspace im Hauptverzeichnis mit zwei Crates: `core/` als `muxo-core` (App-Logik, ohne Tauri) und `src-tauri/` als `muxo` (App-Schicht).
  - Tauri 2 (2.12.x), nicht die auf crates.io neuere 3.0-Alpha.
  - TypeScript bleibt auf 6.0.x, obwohl 7.0 erschienen ist.
  - `specta` (`=2.0.0-rc.28`), `tauri-specta` (`=2.0.0-rc.29`) und `specta-typescript` (`=0.0.15`) sind exakt festgelegt.
  - Commands liefern im Frontend `{ status: "ok", data }` oder `{ status: "error", error: AppError }` (`ErrorHandlingMode::Result`); `src/bindings.ts` wird von `cargo test` erzeugt und committet.
- **Begründung:**
  - Ein Crate namens `core` kollidiert mit Rusts eingebauter `core`-Bibliothek.
  - `src-tauri/` ist Tauris Standardordner; Tauri-CLI und Werkzeuge finden ihn ohne Zusatzkonfiguration.
  - typescript-eslint unterstützt TypeScript nur bis `<6.1.0`.
  - specta und tauri-specta sind Release-Kandidaten; ihr Autor rät ausdrücklich zu exakten Versionen.
  - Mit typisiertem Fehlerobjekt muss die Oberfläche keine Ausnahme ohne Typ auswerten. Der Export im Test braucht kein offenes App-Fenster.
- **Folgen:**
  - Unter Windows linkt `src-tauri/build.rs` Tauris App-Manifest in alle Ziele (auch Test-Binaries), sonst starten Tests mit `STATUS_ENTRYPOINT_NOT_FOUND` nicht.
  - Der Build bestätigt die Token-Übersetzung aus D11 (`rounded-lg` → `var(--radius)`, Farben → `hsl(var(--…))`); die Sichtkontrolle im Fenster steht noch aus.
  - `cn()` kennt `rounded-pill` als Radius-Klasse (in der alten App fehlte das, dort blieben `rounded-md` und `rounded-pill` beide stehen).

## D14 – Tauri bleibt (Ergebnis des Machbarkeitstests)

*2026-11-21*

- **Entscheidung:** Muxo bleibt bei Tauri; Avalonia (D3) wird nicht weiterverfolgt. Der Test auf einem echten Linux-Desktop wird verschoben und muss vor der ersten Linux-Veröffentlichung stattfinden. Das ersetzt den Satz in D9, nach dem dieser Test vor der endgültigen Entscheidung über Tauri kommt.
- **Begründung:**
  - Gemessen mit der Dateiliste und Spurtabelle aus dem Machbarkeitstest (Commit `a4a14e9`), Ordner `tests/fixtures/` mit 26 Dateien und 413 Spuren, Werte aus der Fußzeile der App:

    | | Windows 11 | Linux (WSL2, Ubuntu 26.04, WSLg/Wayland) |
    |---|---|---|
    | Analyse aller Dateien (`mkvmerge -J`, nacheinander) | 1203 ms | 657 ms und 639 ms |
    | Tabelle sichtbar nach Klick auf eine Datei | 4 ms (Datei nicht festgehalten) | 55 ms (`many-tracks.mkv`, 251 Zeilen) |
    | Darstellung, Ordnerdialog, Icons | keine Mängel gemeldet | gut (hell, WSLg hat keine Hell/Dunkel-Einstellung) |
    | Fenstergröße ändern | keine Mängel gemeldet | Fenster wird schwarz; mit `WEBKIT_DISABLE_DMABUF_RENDERER=1` gut |
    | Scrollen | nicht gesondert bewertet | zäh, auch ohne DMA-BUF-Renderer |
    | Fensterrahmen | keine Mängel gemeldet | schwarzer Rand um das Fenster |

  - Die Linux-Mängel sind unter WSLg nicht von WSL zu trennen: Mesa findet dort keinen GPU-Treiber für WebKit (`failed to create dri2 screen`, auch nachdem der Nutzer in den Gruppen `video` und `render` ist), und WSLg überträgt jedes Bild per RDP an Windows. Ein Headless-Server oder eine VM hätte dieselben Störfaktoren.
  - Windows ist die Hauptplattform des Nutzers; dort wurden keine Mängel gemeldet. Auch unter WSLg bleibt die Tabelle unter 100 ms.
  - Fällt Linux später durch, ist nur die Oberfläche betroffen: `core` hängt nicht von Tauri ab (D3).
- **Folgen:**
  - Der Test auf einem echten Linux-Desktop (Live-USB reicht) steht in `TODO.md`. Er prüft Scrollen, Fenstergröße mit dem normalen Renderer und den Fensterrahmen. Ist das Scrollen dort zäh oder wird das Fenster schwarz, wird D3 neu bewertet.
  - **[OFFEN]** Ob Muxo `WEBKIT_DISABLE_DMABUF_RENDERER=1` selbst setzt (immer unter Linux, nur unter WSL oder gar nicht), entscheidet der Test auf dem echten Desktop.
  - Plattform-Unterschiede zeigen sich schon bei den Tools: MKVToolNix nennt seine Übersetzungen unter Windows `en`, unter Linux `en_US` (geprüft mit v103 auf beiden, v97 unter Linux; Commit `ee6a590`). `core` und seine Tests laufen auf beiden Systemen.
  - `npm ci` scheitert unter Linux mit npm 11.19.1 an der unter Windows mit npm 11.6.2 erzeugten `package-lock.json` (`Missing: @emnapi/core`); mit npm 11.6.2 läuft es durch. Seit Commit `d268c38` verlangt `package.json` per `devEngines` npm `>=11.19.1 <12`, und die Lock-Datei ist damit neu erzeugt.

## D15 – Tool-System im MVP, Download nur unter Windows

*2026-11-21*

- **Entscheidung:**
  - Das Tool-System gehört zum MVP (`PROJECT_BRIEF.md`, Muss 9) und kommt zuerst, in zwei Stufen:
    1. Tools finden, Version prüfen, Status und Hinweise in der Oberfläche anzeigen.
    2. SQLite-Grundlage und Job-System, dann Download und Installation fehlender Tools als erster Job: nur von festen HTTPS-Hosts, mit SHA-256-Prüfung, Sicherung, Zurückrollen und Probe (`--version` muss die gewählte Version melden), wie in der alten App.
  - Unter Windows lädt Muxo selbst herunter (portable App, alles in `tools/`). Unter Linux nicht: Muxo sucht im PATH und zeigt den Installationsbefehl der Paketverwaltung.
  - Zunächst MKVToolNix (`mkvmerge`, `mkvpropedit`) und ffmpeg (`ffprobe`, `ffmpeg`). mpv kommt mit der Vorschau (Später 3). Versionswahl, Changelog, Verlauf und Sicherungen verwalten bleiben Später 4.
- **Begründung:**
  - Ohne die Tools funktioniert keine Funktion der App; unter Windows soll der Nutzer sie nicht von Hand besorgen müssen.
  - Unter Linux kommen solche Tools üblicherweise über die Paketverwaltung; eigene Downloads dort bräuchten erst geprüfte Quellen.
  - Stufe 2 braucht Job-System und SQLite (Architekturregeln: langlaufende Aktionen als Job, Daten in SQLite). Beides wäre sonst erst mit Remux und Einstellungen gekommen; die Tool-Installation ist ein kleinerer erster Job als der Remux.
- **Folgen:**
  - Die alte App ist Vorlage für Quellen und Ablauf (`electron/tool-updates/`): MKVToolNix von `mkvtoolnix.download` (ZIP und `sha256sums.txt`), ffmpeg von `gyan.dev` (nur die aktuelle Version abrufbar, Programme in `bin/`).
  - MKVToolNix unter 102.0 bekommt eine Warnung (Sicherheitskorrekturen in 101.0 und 102.0, laut alter App), ohne etwas zu blockieren.
  - Abweichend von der alten App (Stufe 2b): Muxo installiert nur die Programme, die es braucht (`mkvmerge.exe`, `mkvpropedit.exe`, `bin/ffprobe.exe`, `bin/ffmpeg.exe`), nicht das ganze Paket mit GUI und Dokumentation; diese laufen einzeln (in Stufe 1 geprüft). Die Sicherung der ersetzten Dateien wird nach erfolgreicher Installation gelöscht; zu einer älteren Version zurückkehren gehört zu Später 4.
  - Kontaktiert werden nur `mkvtoolnix.download` und `www.gyan.dev`, über HTTPS, auch nach Weiterleitungen (selbst verfolgt und je Schritt geprüft). Ohne passende veröffentlichte SHA-256 wird nichts installiert.
- **Nachtrag 2026-11-24 (D67):** Updates per Knopf für alles, was Muxo installiert, und alass als erstes Paket, das Muxo auch unter Linux installiert (dort hat es keine Distribution).

## D16 – Speicherort der Daten, Datenbank und Jobs

*2026-11-21*

- **Entscheidung:**
  - Die Datenbank `muxo.db` liegt im Datenordner (`platform::data_dir`):
    - `MUXO_DATA_DIR`, wenn gesetzt;
    - Entwicklungs-Builds: `portable_data/` im Repository;
    - Windows: `portable_data/` neben der `.exe` (portable App);
    - Linux: `$XDG_DATA_HOME/muxo`, sonst `~/.local/share/muxo`.
  - Jede Tabelle hat ihre eigene Schema-Version in `schema_versions`; Migrationen werden nur angehängt und laufen beim Öffnen zusammen in einer Transaktion. Ist eine Tabelle neuer, als die App kennt, öffnet Muxo die Datenbank nicht und ändert nichts.
  - Jobs liegen in der Tabelle `jobs`. Ein Worker arbeitet sie nacheinander ab. Was beim Beenden lief, wird beim nächsten Start „unterbrochen“ (nach dem Aufräumen der Job-Art) und kann wiederholt werden; wartende Jobs laufen weiter.
  - Kann die Datenbank beim Start nicht geöffnet werden, läuft die App ohne Jobs weiter und zeigt den Grund an.
- **Begründung:**
  - Ein unter Linux installiertes Programm (Paket oder AppImage) kann nicht neben sich schreiben; unter Windows bleibt Muxo portabel wie die alte App.
  - Im Repository überstehen die Entwicklungsdaten `cargo clean`.
  - Eine laufende Aktion kann nach einem Absturz nicht an derselben Stelle weiterlaufen; „unterbrochen“ mit Wiederholen ist ehrlicher als ein stiller Neustart.
- **Folgen:**
  - Jobs laufen vorerst nur nacheinander; parallele Jobs kommen, wenn sie gebraucht werden.
  - Ein Job bricht an den Stellen ab, an denen er die Markierung prüft; externe Programme werden über `platform::run_cancellable` sofort beendet.
  - Das Linux-Paketformat ist noch offen (`PROJECT_BRIEF.md`); der Datenordner hängt nicht davon ab.
- **Nachtrag 2026-11-24 (Fehler behoben):** Der Worker ersetzte die Meldung jedes erfolgreichen Jobs durch „Done.“ `[VERIFIED]` in der Entwicklungsdatenbank: alle erfolgreichen Jobs hatten „Done.“. Damit gingen die Ergebnisse von „Save as SRT“ (Pfad für „Show in folder“, D65) und Sync (Verschiebung, „Not applied …“, D68) verloren; ein abgelehnter Sync wurde als Erfolg mit „Play“ gemeldet. Jetzt meldet ein Job sein Ergebnis mit `JobContext::finish(meldung)`; diese Meldung bleibt beim Erfolg stehen, ohne `finish` weiter „Done.“. Regressionstest `a_finished_job_keeps_its_result_message`.

## D17 – Einlesen: alle Videoformate, Liste in SQLite

*2026-11-21*

- **Entscheidung:**
  - Muxo liest dieselben 24 Videoendungen ein wie die alte App (`mkv`, `mp4`, `avi`, `mov`, `wmv`, `m4v`, `mpg`, `mpeg`, `flv`, `ts`, `webm`, `m2ts`, `mts`, `vob`, `ogv`, `3gp`, `asf`, `rm`, `rmvb`, `divx`, `xvid`, `mk3d`, `mka`, `mks`), nicht nur MKV. Remux schreibt immer MKV; Quick-Edit gibt es nur für MKV.
  - Ordner werden in allen Tiefen durchsucht (nicht wie in der alten App nur eine Ebene plus „Season“-Ordner). Unlesbare Ordner und nicht vorhandene Pfade werden übersprungen und gemeldet, statt die ganze Suche abzubrechen.
  - Die Dateiliste liegt in der Tabelle `library_files`, mit dem Analyseergebnis sowie Größe und Änderungszeit der Datei. Beim Start gilt ein gespeichertes Ergebnis nur, wenn Größe und Änderungszeit gleich sind; sonst wird neu analysiert. Eine verschwundene Datei bleibt als „Missing“ in der Liste, bis der Nutzer sie entfernt.
  - „Im Dateimanager zeigen“: Windows öffnet den Explorer mit markierter Datei, Linux öffnet den Ordner mit `xdg-open` (ohne Markierung).
- **Begründung:**
  - Der Nutzer hat in der alten App auch MP4 und andere Formate verarbeitet; `mkvmerge` liest sie.
  - Ein Laufwerk enthält fast immer einen Ordner ohne Leserecht; er darf das Einlesen nicht verhindern.
  - Größe und Änderungszeit zusammen erkennen eine geänderte Datei, ohne sie zu lesen.
  - Linux kennt keinen einheitlichen Weg, eine Datei im Dateimanager zu markieren.
- **Folgen:**
  - Die Spuränderungen (MVP 3) kommen später in eigene Tabellen; die Analyse wird mit MVP 2 ein Job und parallel.
  - Ist die Datenbank nicht verfügbar (D16), arbeitet die Liste nur im Speicher.
- **Nachtrag (2026-12-29, D229):** Das Ergebnis einer fehlenden Datei bleibt gespeichert und gilt wieder, wenn sie unverändert zurückkommt.

## D18 – Serien erkennen und gruppieren

*2026-11-21*

- **Entscheidung:**
  - Das Backend (`core/src/series.rs`) erkennt Episoden am Dateinamen mit den Mustern der alten App: `Show S01E02`, `Show S01 E02` (auch mit `_` oder `-` dazwischen) und `Show 1x02`; der Teil davor ist der Serienname (`.`, `_`, `-` werden zu Leerzeichen).
  - Neu gegenüber der alten App: Doppelfolgen (`S02E02-E03`, `S01E01E02`), Staffel 0 als „Specials“ (die alte App verwarf `S00`), und ohne Muster im Namen ein Ordner `Season NN` oder `Staffel NN`, dessen übergeordneter Ordner die Serie benennt. Die Regeln gelten gleich, egal wie eine Datei hinzugefügt wurde (in der alten App hingen sie davon ab).
  - Dateien einer Serie werden über einen Schlüssel zusammengefasst, der Groß- und Kleinschreibung und Satzzeichen ignoriert; angezeigt wird die erste Schreibweise mit Großbuchstaben.
  - Die Serieninformation wird aus dem Pfad berechnet, nicht gespeichert.
  - Gruppierung, Suche und Mehrfachauswahl sind Anzeige und liegen im Frontend. Die Suche findet Dateien, deren Name alle Suchwörter enthält, in beliebiger Reihenfolge.
- **Begründung:**
  - Die Originalsprache gilt je Serie (MVP 6); dafür braucht das Backend eine stabile Serienkennung.
  - Specials gehören zur Serie, nicht zu den Filmen.
  - Ohne gespeicherte Serieninformation wirken verbesserte Regeln auch auf schon gespeicherte Listen.
- **Folgen:**
  - Ein Filmtitel, der wie ein Episodencode aussieht, gilt als Serie; korrigieren lässt sich das mit TMDB (MVP 6).
  - „Show done“/„Clear done“ (Inventar 1.4) kommen mit dem Remux (MVP 4), weil es erst dann erledigte Dateien gibt.

## D19 – Analyse als Job, parallel, mit Untertitel-Anzahl

*2026-11-21*

- **Entscheidung:**
  - Die Analyse läuft als Job `analyze-files` (D16): mit Fortschritt („Analysed 12 of 26 files“), Abbruch und Wiederholen. Innerhalb des Jobs laufen bis zu 4 Dateien gleichzeitig (höchstens so viele wie CPU-Kerne). Nicht analysierte Dateien bleiben „pending“ und werden beim nächsten Start oder per „Retry“ analysiert; Hinzufügen und Start legen je einen Job an. Ohne Job-System läuft die Analyse wie zuvor in einem Thread, ebenfalls parallel.
  - Untertitelspuren bekommen die Anzahl ihrer Einträge („cues“), in dieser Reihenfolge: Statistik-Tag von mkvmerge (`tag_number_of_frames`, genau), Index (`num_index_entries`, geschätzt, angezeigt mit „~“), ffprobe `-count_packets` (genau). Ohne ffprobe oder wenn es scheitert, bleibt die Anzahl unbekannt („?“); die Analyse gilt trotzdem.
  - ffprobe-Streams werden den Spuren über den Index zugeordnet (beide zählen in Dateireihenfolge; an `test-en-movie.mkv` geprüft); nur Untertitel-Streams zählen, sodass ein Index, der auf eine andere Spurart zeigt, unbekannt bleibt.
- **Begründung:**
  - Langlaufende Aktionen laufen als Jobs (`AGENTS.md`). Parallel ist die Analyse von 30 Testdateien unter Windows von 1618 ms auf 401 ms gefallen (Testlauf `analysis.rs`).
  - Die Anzahl zeigt erzwungene Untertitel (wenige Einträge); die alte App zeigte sie als „cues“. MediaInfo (D4) entfällt; was die alte App daraus sonst nutzte (Formatname, Kanäle), liefert mkvmerge.
- **Folgen:**
  - ffprobe liest zum Zählen die ganze Datei; das läuft nur, wenn Tags und Index fehlen (z. B. Dateien von ffmpeg oder HandBrake), und lässt sich abbrechen.
  - Jobs laufen nacheinander; eine lange Analyse hält eine wartende Tool-Installation auf. Jeder Analyse-Job bleibt in der Job-Tabelle; Aufräumen kommt später.
  - Die Tests in `core/tests/` brauchen jetzt auch ffprobe.
- **Nachtrag 2026-11-22: erneut analysieren.**
  - Ein gespeicherter Fehler zählt nur als endgültig, wenn er an der Datei liegt: `UnsupportedFile` (mkvmerge hat sie gelesen und abgelehnt). Alle anderen Fehler (Tool fehlt, stürzt ab oder überschreitet 30 Sekunden, Datei nicht lesbar) werden beim Start erneut versucht, auch bei unveränderter Datei. Vorher blieb z. B. „mkvmerge not found“ nach der Installation stehen, bis man die Datei entfernte und neu hinzufügte.
  - Nach einer erfolgreichen Tool-Installation (Windows) werden diese Fehler sowie Dateien mit unbekannter Untertitel-Anzahl neu analysiert (Rückruf `OnInstalled` des Installations-Jobs). Unter Linux installiert Muxo nichts selbst; dort helfen der Neustart oder der Knopf.
  - Der Knopf „Re-analyse“ (eine Datei oder die Auswahl) verwirft das Ergebnis und analysiert neu. Wartende Dateien überspringt er, fehlende markiert er als „missing“.
  - Bewusst ohne Zähler für Fehlversuche: Eine Datei, die mkvmerge jedes Mal zu lange braucht, kostet bei jedem Start bis zu 30 Sekunden im Hintergrund (abbrechbar). Ein Zähler wäre eine Schema-Änderung für einen sehr seltenen Fall.
  - Eine Versionsnummer der Analyse, mit der Muxo veraltete Ergebnisse selbst erkennt, kommt erst, wenn ein MVP Analysedaten braucht, die heute nicht gespeichert werden. Regeländerungen (MVP 3) sollen keine neue Analyse brauchen: Vorschläge sollen aus der gespeicherten Spurliste berechnet werden.

## D20 – Panics: Unwinding statt Abort, Crash-Log

*2026-11-22*

- **Entscheidung:**
  - Das Release-Profil verzichtet auf `panic = "abort"` (stand dort seit dem Grundgerüst). `core/src/jobs.rs` bricht den Build mit `compile_error!` ab, wenn `cfg(panic = "abort")` gesetzt ist.
  - Panics und fatale Startfehler landen in `logs/crash.log` im Datenordner (D16, unter Windows `portable_data/`), mit Unix-Zeit, Thread, Meldung und Fundstelle. Der Hook wird als Erstes beim Start installiert (`core/src/crash_log.rs`). Ab 1 MiB wird die Datei vor dem nächsten Eintrag zu `crash.old.log`.
  - Clippy verbietet `unwrap`, `expect`, `panic!`, `todo!` und `unimplemented!` außerhalb von Tests, `unsafe` ist verboten. Ausnahmen nur mit `#[expect(..., reason = "...")]`. Seit D109 steht `unsafe_code` auf `deny` statt `forbid`: erlaubt nur an den drei Stellen in `core/src/platform.rs` für das Kind-Fenster von mpv (seit dem D109-Nachtrag drei).
- **Begründung:**
  - Der Job-Worker fängt Panics eines Jobs mit `catch_unwind` ab, damit nur dieser Job fehlschlägt. Mit `abort` fängt `catch_unwind` nichts, und eine Panic beendet die App. Tests sehen das nicht, weil Cargo Tests immer mit Unwinding baut; deshalb prüft der Build.
  - Im Release unter Windows hat die App keine Konsole, `eprintln!` und die Standard-Panic-Meldung gehen verloren. Ohne Datei bliebe von einem Absturz keine Spur.
- **Folgen:**
  - Die Release-Binary wird durch die Unwind-Tabellen etwas größer (geschätzt einige hundert KB, nicht gemessen).
  - Das Crash-Log ist kein allgemeines Logging; die übrigen `eprintln!` bleiben vorerst, wie sie sind.

## D21 – Lizenz GPL-3.0-or-later, Prüfung mit cargo-deny

*2026-11-22*

- **Entscheidung:**
  - Muxo steht unter **GPL-3.0-or-later** (`LICENSE`; `license` in `Cargo.toml`, `package.json` und `bundle.license` in `tauri.conf.json`). `LICENSE` ist eine unveränderte Kopie von `/usr/share/common-licenses/GPL-3` aus Ubuntu (SHA-256 `3972dc9744f6499f0f9b2dbf76696f2ae7ad8af9b23dde66d6af86c9dfb36986`, 35.149 Bytes).
  - `cargo deny check` (`deny.toml`) prüft alle Rust-Dependencies für Windows und Linux: nur erlaubte Lizenzen, keine bekannten Sicherheitslücken, keine gelöschten (yanked) Versionen, nur crates.io als Quelle, keine Wildcard-Versionen. Doppelte Versionen erzeugen nur eine Warnung. Die eigenen Crates prüft es nicht (`[licenses.private] ignore = true`), damit `allow` eine reine Liste für Dependencies bleibt.
  - „Unmaintained“- und „unsound“-Meldungen zählen nur für direkte Dependencies (`unmaintained`/`unsound = "workspace"`).
- **Begründung:**
  - Das Repo soll öffentlich auf GitHub erscheinen. Wer Muxo verändert weitergibt, auch gegen Geld, muss den Quellcode unter derselben Lizenz offenlegen; ein geschlossenes Produkt auf Basis von Muxo ist nicht möglich. Vergleichbare Tools halten es genauso (MKVToolNix, HandBrake, mpv), und Muxo arbeitet mit GPL-Tools. „or-later“ erlaubt künftige GPL-Versionen, wie bei den meisten GPL-Projekten.
  - Zuerst war MIT OR Apache-2.0 gewählt (Commit `d68ddff`, am selben Tag ersetzt, solange das Repo privat war). Dieser Stand bleibt in der Git-Historie; wird das Repo mit ihr öffentlich, steht dieser eine Stand mit MIT-Dateien darin. Ob die Historie vorher umgeschrieben wird, entscheidet der Nutzer.
  - Bestandsaufnahme am 2026-11-22 (`cargo metadata --format-version 1 --offline`): 482 Pakete, alle von crates.io, alle permissiv und mit GPL-3 kompatibel. Die Erlaubnisliste in `deny.toml` enthält genau die gefundenen Lizenzen. MPL-2.0 (7 Pakete über Tauri, z. B. `cssparser`) ist Copyleft nur auf Dateiebene und nach ihrem Abschnitt 3.3 mit der GPL kombinierbar; Muxo nutzt sie unverändert. GPL-2.0-only wäre nicht kompatibel und steht deshalb nicht in der Liste.
  - npm (`package-lock.json`, Pakete ohne `dev`): 12 Laufzeitpakete (Stand 2026-11-25; zuvor 11), alle MIT, Apache-2.0 oder ISC. Ohne CI wird das von Hand geprüft: `node -e "const l=require('./package-lock.json');for(const [k,p] of Object.entries(l.packages))if(k&&!p.dev)console.log(p.license,k)"`.
  - Mit `"all"` statt `"workspace"` meldet cargo-deny drei Einträge, alle indirekt und keine Sicherheitslücke: `paste` (nicht gepflegt, über `specta`/`tauri-specta`), `proc-macro-error` (nicht gepflegt, über `glib-macros`/`gtk3-macros`, nur Linux) und RUSTSEC-2024-0429 (`glib` 0.18, unsound in `VariantStrIter`, über GTK/WebKitGTK von Tauri, nur Linux; Muxo nutzt das nicht). Beheben können das nur Tauri und specta.
- **Folgen:**
  - Eine Dependency mit neuer Lizenz lässt `cargo deny check` scheitern, bis die Lizenz bewusst ergänzt und hier begründet ist.
  - Die RustSec-Datenbank wird bei jedem Lauf aktualisiert; die Prüfung kann ohne Codeänderung rot werden.
  - Noch offen vor der Veröffentlichung: README, CI, eigenes App-Icon; mit dem ersten Release die Lizenztexte der Dependencies in der Binary (z. B. `cargo-about`).
- **Nachtrag 2026-11-22 (MVP 6a):** `keyring` 4.2 (MIT OR Apache-2.0) für den TMDB-Key (D29), mit seinen Standard-Features: Windows Credential Manager und Secret Service über `zbus` (reines Rust, kein `libdbus` zum Bauen). `cargo deny check` bleibt grün, die neuen Abhängigkeiten tragen keine neue Lizenz.
- **Nachtrag 2026-11-24 (D57):** `notify` 8.2.2 beobachtet den offenen Ordner der Seitenleiste. Seine Lizenz **CC0-1.0** (Verzicht auf alle Rechte, nach FSF mit GPL-3 vereinbar) ist neu in `deny.toml`. Bewusst nicht Version 9.0.0: sie bringt `xxhash-rust` unter **BSL-1.0** mit, eine weitere Lizenz für nichts, was Muxo braucht (Wahl des Nutzers). Die übrigen neuen Pakete (`inotify`, `kqueue`, `mio`, `walkdir`, `notify-types`) stehen unter schon erlaubten Lizenzen; `cargo deny check` ist grün.
- **Nachtrag 2026-11-24 (D58):** `trash` 5.4.0 (MIT) für den Papierkorb der Seitenleiste; seine Abhängigkeiten (u. a. `windows`, `jiff`, `scopeguard`, `urlencoding`) stehen unter schon erlaubten Lizenzen, keine neue Lizenz. `cargo deny check` grün.
- **Nachtrag 2026-11-24 (D61):** RAR und 7z öffnet Muxo mit einem **externen 7-Zip**, wie die alte App. 7-Zip wird nur als eigenständiges Programm aufgerufen, nicht eingebunden und nicht mitgeliefert; das berührt Muxos GPL nicht (keine abgeleitete Arbeit), und die UnRAR-Einschränkung in 7-Zips Lizenz betrifft nur 7-Zip selbst. Ein Rust-Paket für RAR kam nicht in Frage: `unrar` steht unter der UnRAR-Lizenz, die nicht mit der GPL vereinbar ist.
- **Nachtrag 2026-11-24 (D66):** Die HI-Entfernung (`core/src/subtitles/hi.rs`) ist eine Portierung von Subtitle Edits „Remove text for HI“ (Nikolaj Olsson, **MIT-Lizenz**), über die TypeScript-Portierung der alten App. MIT ist mit der GPL vereinbar; der Urheber- und Lizenzhinweis steht im Kopf der Datei und muss dort bleiben. Kein neues Paket, also nichts für `deny.toml`.
- **Nachtrag 2026-11-24 (D69):** `tar` 0.4 (MIT OR Apache-2.0, ohne Standard-Features) mit `filetime` (MIT OR Apache-2.0) und `flate2` direkt (schon über `zip` da) entpacken Muxos Python; keine neue Lizenz, `cargo deny check` grün. Auf Knopfdruck lädt Muxo Python von **python-build-standalone** (Build-Skripte MPL-2.0, Python selbst PSF-Lizenz, beide frei) und per pip **ffsubsync** und **autosubsync** (beide MIT) samt Abhängigkeiten. Sie werden nur als eigene Programme aufgerufen, nicht eingebunden und nicht mitgeliefert. Lizenzregel: Muxo lädt nur Software mit freier Lizenz automatisch herunter, nie ein Repository ohne Lizenz.
- **Nachtrag 2026-11-24 (D70):** Mit dem Schalter „silero for ffsubsync“ installiert pip **PyTorch** (CPU-Build von `download.pytorch.org/whl/cpu`; Apache-2.0 mit BSD-, MIT- und weiteren freien Lizenzen) und **silero-vad** (MIT, von PyPI) in Muxos Python; auch sie werden nur als eigene Programme genutzt, nicht mitgeliefert. Kein neues Rust-Paket. Die kleine `core/src/silero_hubconf.py` ist Muxos eigener Code (GPL-3.0-or-later wie Muxo), sie ruft silero-vad nur auf.
- **Nachtrag 2026-12-01 (D109):** `windows-sys` 0.61 (MIT OR Apache-2.0), nur unter Windows, nur in `core`, für das Kind-Fenster von mpv. Die Crate ist über Tauri schon im Baum; `Cargo.lock` bekommt nur die Kante `muxo-core → windows-sys`, keine neue Crate und keine neue Lizenz.
- **Nachtrag 2026-12-01 (D109):** `cargo deny check` schlug ohne Zutun von Muxo an: RUSTSEC-2026-0620, ein Rechenfehler im AVX-512-Teil von `curve25519-dalek` 5.0.0 (über `russh`, SSH zu Servern, D51). Betroffen ist nur ein Build mit `--cfg curve25519_dalek_backend="avx512"` oder mit `target_feature=+avx512ifma,+avx512vl` bzw. `-C target-cpu=native` auf einem AVX-512-Rechner; Muxo baut ohne diese Optionen. Deshalb steht die Meldung mit dieser Begründung in `deny.toml` unter `ignore`. Sobald `russh` eine Version ohne die Meldung nutzt, kommt die Ausnahme wieder raus.
- **Nachtrag 2026-12-05 (D154):** `cpal` 0.18.2 (Apache-2.0) gibt den Ton von Audio Sync aus (WASAPI unter Windows, ALSA unter Linux über `alsa` (Apache-2.0/MIT) und `alsa-sys` (MIT)), `rtrb` 0.4.1 (MIT OR Apache-2.0) ist der lock-freie Puffer zwischen Mischer und Callback. Keine neue Lizenz, `cargo deny check` grün. Unter Linux braucht der Build die ALSA-Header (`libasound2-dev`, README).
- **Nachtrag 2026-12-07 (D170):** `cargo deny check` läuft jetzt auch in der CI, als eigener Job bei jedem Push auf `main`.
- **Nachtrag 2026-12-07 (D170):** Der erste CI-Lauf war rot, ohne Zutun von Muxo: RUSTSEC-2026-0649 und RUSTSEC-2026-0650 betreffen `serde_json` 1.0.154 (Umgehung der Prüfung bei `RawValue` aus einer `Map` und der Tiefengrenze beim Parsen). `cargo update` hob es auf 1.0.157. Dabei kam auch `curve25519-dalek` von 5.0.0 auf 5.1.0, das RUSTSEC-2026-0620 behebt; die Ausnahme dafür ist aus `deny.toml` wieder raus (Nachtrag D109 oben). So ist der eigene `deny`-Job gedacht: eine neue Meldung fällt beim nächsten Push auf, nicht erst beim nächsten lokalen `cargo deny`.

## D22 – Spurvorschläge: Regel-Engine (MVP 3a)

*2026-11-22*

- **Entscheidung:**
  - Die Vorschläge berechnet `core/src/proposal.rs` als reine Funktion aus den analysierten Spuren und den Regeln (`core/src/rules.rs`). Ergebnis je Spur: behalten oder entfernen, Position, Flags (Default, Forced, HI, Commentary, Original) und zu jeder Entscheidung eine Begründung (Inventar 3.7). Der Vorschlag hängt an `FileStatus::Ready`, wird beim Laden und bei jedem Analyseergebnis neu berechnet und nie gespeichert.
  - **Profile statt fester Spalten (D12):** Jedes Profil nennt die Originalsprachen, für die es gilt, und Plätze für Audio (Sprache) und Untertitel (Sprache und Art), jeweils mit „darf Default werden“. Es gilt das erste Profil mit passender Originalsprache, sonst das Profil ohne Sprachen („alle anderen“). Der Platzhalter `{Original}` steht für die Originalsprache. Spuren ohne passenden Platz werden entfernt (`remove_unlisted`). Die Standardwerte sind die Regeln des Nutzers aus der alten App (`portable_data/config.json`, drei Spalten EN/DE/andere, `proposed_tab_remove_others: true`).
  - **Originalsprache:** bis 3c und MVP 6 die Sprache der ersten Audiospur mit Original-Flag, sonst unbekannt (dann gilt das Rückfall-Profil, `{Original}` passt auf nichts; seit D227 bleiben die übrigen Tonspuren dann vorerst). Später in dieser Reihenfolge: von Hand (3c), TMDB (MVP 6), Original-Flag.
  - **Sprachen** (`core/src/language.rs`): IETF-Tag vor altem Code; einheitliche Form (`ger`/`deu`/`de` → `de`, `de-ch` → `de-CH`, `yue` bleibt). Ein Platz „de“ passt zu `de-CH`, „pt-BR“ nicht zu `pt-PT`. Audio ohne Sprache zählt als Originalsprache, bekommt aber kein Original-Flag. ISO-Codes über `isolang` (Apache-2.0); die 20 ISO-639-2/B-Codes (`ger`, `fre` …) über eine eigene Tabelle.
  - **Art eines Untertitels:** Forced (Flag, Schlüsselwort, wenige Cues), sonst SDH (HI-Flag, Schlüsselwort), sonst Commentary (Flag, Schlüsselwort), sonst Full. Schlüsselwörter zählen nur als ganzes Wort („cc“ trifft nicht „Soccer“).
  - **Forced aus der Cue-Anzahl:** weniger als 20 % der Einträge des längsten Untertitels derselben Gruppe, der mindestens 100 hat. Eine Gruppe ist dieselbe Sprache und derselbe Codec: PGS speichert je Zeile etwa zwei Pakete (anzeigen, löschen), gemischte Formate würden das Verhältnis verfälschen. Vergleichswert und Gruppe stehen in je einer Funktion (`cue_value`, `cue_group`), damit ein späterer Vergleich über Formate hinweg nur dort ansetzt.
  - **Reihenfolge:** Video, Audio, Untertitel, Sonstiges, jeweils nach Platz; bei Audio auf demselben Platz zuerst Hauptspur vor Kommentar, dann mehr Kanäle, TrueHD/Atmos/DTS-HD, dann Dateireihenfolge. Entfernte Spuren am Ende.
  - **Flags:** Default bekommt je Art die erste behaltene Spur auf einem Default-Platz (Video: die erste Videospur), alle anderen nicht. Forced, HI, Commentary und Original setzt der Vorschlag nur, er nimmt nie ein in der Datei gesetztes weg (Ausnahme: Forced auf Audio oder Video).
  - **Nie alle Audiospuren entfernen:** passt keine, bleibt die beste (Kanäle, Format).
- **Begründung:**
  - Die alte App verteilte die Logik auf rund 20 Module; `flag_source_priority` hatte dort keine Wirkung (beide Reihenfolgen ergaben „Flag oder Titel“), SDH und Commentary zählten nur über den Titel, Schlüsselwörter trafen auch Wortteile, und der Audio-Schutz griff nur bei genau einer Audiospur. Diese Punkte sind hier bewusst anders.
  - Eine reine Funktion mit Begründungen lässt sich gegen die echten Testdateien prüfen (`core/tests/proposal.rs`) und bei geänderten Regeln sofort neu berechnen (Flow 5).
- **Folgen:**
  - Die meisten Testdateien und viele echte Dateien haben kein Original-Flag: Bis 3c bzw. MVP 6 bekommen sie das Rückfall-Profil, ein englischer Film ohne Flag also nur deutschen Ton.
  - `flag_source_priority` entfällt (s. Begründung). Der Dub-Filter, Format-Duplikate, Sprachkorrektur und Spurnamen fehlen noch (3b); manuelle Änderungen (3c); der Regel-Editor und das Speichern der Regeln in SQLite (3d). Bis dahin gelten die Standardregeln aus dem Code.
  - Jedes `LibraryChanged` trägt die Vorschläge mit; bei sehr großen Listen ist das Teil des Performance-Checks.
- **Nachtrag 2026-11-22: Originalsprache von Hand (3c-1).**
  - Reihenfolge der Quellen: von Hand für die Datei, von Hand für die Serie, Original-Flag, sonst unbekannt; TMDB (MVP 6) kommt zwischen Serie und Flag. Die Begründung im Vorschlag nennt die Quelle („Set by you for the series Test Show“).
  - Gespeichert in `library_files.original_language` (Tabelle v2) und in der neuen Tabelle `series_languages` (Serienschlüssel aus D18 → Sprache). Die Serieneinstellung bleibt, wenn alle Folgen entfernt werden, und gilt für später hinzugefügte Folgen. Ändert sich der Showname im Dateinamen, ist das ein anderer Schlüssel.
  - Eingaben prüft `LanguageTag::from_input` strenger als das Lesen aus der Datei (2–3 Buchstaben, dann Teile aus 1–8 Buchstaben oder Ziffern; „German“ und `und` werden abgelehnt); Fehlerart `InvalidInput`. Ein gespeicherter Code, der sich nicht mehr lesen lässt, wird ignoriert und als Warnung gemeldet.

## D23 – Änderungen je Spur von Hand (MVP 3c-2a)

*2026-11-22*

- **Entscheidung:**
  - Der Nutzer kann je Spur Behalten/Entfernen und die Flags Default, Forced, HI, Commentary, Original und aktiviert setzen oder auf den Vorschlag zurücksetzen (Revert je Spur, je Datei). Die Änderungen stehen in `core/src/edits.rs` (`FileEdits`), gespeichert als JSON in `library_files.edits` (Tabelle v3), sofort bei jeder Änderung.
  - **Die Änderung gewinnt, die Regeln rechnen um sie herum:** `propose_with` bekommt die Änderungen. Forced, HI und Commentary von Hand bestimmen auch die Art eines Untertitels; ausgeschaltet zählen Flag, Schlüsselwort und (bei Forced) die Cue-Regel für diese Spur nicht mehr. Damit folgen Platz, Behalten und Reihenfolge. Ein Default von Hand räumt das automatische Default seiner Art ab (wie in der alten App für Audio, `track-default-flags.ts`); ein ausgeschaltetes Default gibt es an die nächste passende Spur weiter.
  - **Default einmal je Art:** Ein Player nimmt je Art (Audio, Untertitel) eine Default-Spur. Setzt der Nutzer Default auf eine Spur, entfällt ein von ihm gesetztes Default einer anderen Spur derselben Art (`FileEdits::change`); das Default der Regeln weicht ohnehin. In der Tabelle ist Default deshalb ein runder Auswahlknopf, die übrigen Flags sind Häkchen.
  - **Zurück zum Vorschlag durch Zurückklicken:** Ein Wert, den die Regeln an dieser Stelle ohnehin setzen würden, ist keine Änderung des Nutzers. `Library::edit_track` rechnet den Vorschlag dafür einmal ohne diese Änderung (mit allen anderen Änderungen) und verwirft sie, wenn der Wert gleich ist. Sonst blieb nach „an, wieder aus“ ein Wert „aus von Hand“ stehen, gezählt als Änderung, obwohl die Tabelle aussah wie vorher (Fenstertest 3c-2a).
  - **Audio-Schutz nur für die Regeln:** Entfernt der Nutzer alle Audiospuren selbst, bleibt es dabei; der Vorschlag warnt („No audio track is kept.“). Der Schutz wählt nur unter Spuren, die der Nutzer den Regeln überlassen hat.
  - **Fingerabdruck:** Die Änderungen merken sich Spur-ID, Art, Codec und Sprache der Spuren, auf denen sie gemacht wurden. Findet eine neue Analyse andere Spuren, verwirft Muxo die Änderungen und zeigt bei der Datei einen Hinweis (nur bis zur nächsten Änderung, nicht gespeichert). Gleiche Spuren (z. B. „Re-analyse“) behalten sie. Unlesbare gespeicherte Änderungen werden verworfen und als Warnung gemeldet.
  - Jeder Wert des Vorschlags trägt `manual`; die Oberfläche zeigt ihn mit einem Punkt (Style-Guide „Flag-Spalten“, „Keep-Schalter“). Der Unterschied zur Datei („+“/„−“) steht nicht in der Tabelle, sondern kommt mit dem Vergleich in 3c-2b. Die Änderungen selbst gehen nicht an die Oberfläche (`#[serde(skip)]`), nur ihre Wirkung im Vorschlag.
- **Begründung:**
  - Brief, Flow 2 („Einzelne Werte kann er überschreiben. Das Backend speichert die Änderungen sofort.“) und Flow 5 (Änderungen bleiben, wenn die Regeln sich ändern): Änderungen sind Eingaben des Vorschlags, kein nachträgliches Überschreiben seines Ergebnisses.
  - Der Fingerabdruck ist bewusst grob, damit eine neue Analyse derselben Datei (andere Flags oder Namen) nichts verwirft.
- **Folgen:**
  - Reihenfolge von Hand und Tastaturbedienung: Nachtrag 3c-2b-2 unten.
  - Jede Änderung schickt die ganze Liste (`LibraryChanged`); bei sehr großen Listen ist das Teil des Performance-Checks.
- **Nachtrag 2026-11-22: Sprache, Name, Vergleich (3c-2b-1).**
  - Sprache und Name einer Spur lassen sich von Hand setzen (`TrackChange::Language`, `TrackChange::Name`). Das gilt auch für entfernte Spuren: gerade die Sprache entscheidet oft, ob eine Spur bleibt (`und` → `de`). Ihre Flags bleiben gesperrt, sie kommen nicht in die neue Datei. Die Sprache wird wie die Originalsprache geprüft (`LanguageTag::from_input`) und kanonisch gespeichert; sie gilt für die Regeln: Platz, Behalten, Original-Flag und die Cue-Gruppe. Ein Name ist eine Zeile ohne Steuerzeichen, höchstens 255 Zeichen, getrimmt; leer heißt „kein Titel“. Beide stehen im selben JSON wie die übrigen Änderungen; Änderungen aus 3c-2a ohne die Felder bleiben lesbar (`serde(default)`).
  - Die Regel „gleich dem Vorschlag, also keine Änderung“ vergleicht auch Text (`TrackProposal::shows`): wer den Wert der Datei wieder eintippt, ändert nichts.
  - Der Vorschlag trägt Sprache und Name als `TextDecision` mit dem Wert aus der Datei (`inFile`); daraus zeigt die Tabelle „was …“ neben dem Wert und je Zeile die Spalte „Changes“ (`src/lib/track-changes.ts`): alles auf einen Blick, ohne eigene Ansichten. Positionen zählen nur unter den behaltenen Spuren, damit Entfernen allein keine Verschiebung meldet. MVP 3b schreibt Namen aus Vorlagen in dieselbe `TextDecision`.
- **Nachtrag 2026-11-22: Reihenfolge von Hand, Tastatur (3c-2b-2).**
  - Eine behaltene Spur lässt sich innerhalb ihrer Art eine Stelle nach oben oder unten schieben (`Library::move_track`, `MoveDirection`); die Arten bleiben als Blöcke, entfernte Spuren lassen sich nicht schieben, am Rand passiert nichts. `FileEdits::order` hält die IDs, die der Nutzer sortiert hat, je Art zusammen; innerhalb einer Art stehen sie zuerst, die übrigen behaltenen Spuren (z. B. später behaltene) folgen nach den Regeln. Eine nicht leere Reihenfolge zählt als eine Änderung; „Reset this track“ nimmt die Spur heraus, „Revert all changes“ löscht sie. Das Default der Regeln folgt der Reihenfolge (erste behaltene Spur auf einem Default-Platz).
  - **Keine Änderung, wenn die Regeln dasselbe ergeben:** nach jeder Änderung (`after_edit` → `tidy_order`) wird die Reihenfolge einer Art gelöscht, wenn die Regeln ohne sie dieselbe Reihenfolge ergeben, etwa nach dem Zurückschieben oder einem Reset (Test: nach Reset blieb sonst eine überflüssige Reihenfolge stehen und zählte als Änderung).
  - Tastatur: die Spurtabelle ist ein Tab-Stopp wie die Dateiliste; ↑\/↓, Pos1\/Ende, Leertaste, F2, Strg+L, Alt+↑\/↓, Enter (Style-Guide „Tastatur in der Spurtabelle“). Ziehen mit der Maus ist bewusst noch nicht da.

## D24 – Spurnamen aus Vorlagen (MVP 3b-1)

*2026-11-22*

- **Entscheidung:**
  - Die Regeln schlagen für jede Spur einen Namen vor (`rules::Naming`, berechnet in `proposal::name_by_rules`), als `TextDecision` mit Begründung („Template "…"“, „The file name“). Ein Name des Nutzers gewinnt; wer den Vorlagen-Namen eintippt, ändert nichts (D23).
  - **Standardwerte = die Einstellungen des Nutzers aus der alten App:** Videospur = Dateiname (`filename_to_title`), Audio „{language} {type} {codec} {channels}“ (`{type}` = „SDH“ / „Commentary“ aus Flag oder Schlüsselwort, wie „rename from flag“), Untertitel „Forced/Full/SDH/Commentary {language}“ nach der Art, die Muxo bestimmt; Kanalnamen (6 → „5.1“ …) und Formatnamen (AC-3 → „AC3“, E-AC-3 → „EAC3“, DTS-HD Master Audio → „DTS-HD MA“ …).
  - **Videotitel ohne Endung** („Film (2020)“), anders als die alte App (`path.basename`): nach dem Remux kann aus `.mp4` eine `.mkv` werden.
  - **Sprachnamen** aus `isolang` (Feature `english_names`, gleiche Crate wie D22), Region bzw. Schrift in Klammern („Portuguese (BR)“, „Chinese (Hant)“); kürzer als ISO: Greek, Cantonese, Mandarin. Im Namen steht die Sprache der Spur (die des Nutzers, sonst der Datei), nie die erratene Originalsprache einer Audiospur ohne Sprache.
  - `{codec}` heißt in der alten App `{commercial_name}`; Muxo nimmt den Codec-Namen von mkvmerge, MediaInfo entfällt (D4).
- **Begründung:**
  - Der Vorschlag soll ohne Handarbeit eine fertige Datei beschreiben; Namen gehörten in der alten App zum Vorschlag (Inventar 5.6–5.8).
  - Die Namen hängen nur an Sprache, Art, Flags, Codec und Kanälen und werden mit dem Vorschlag neu berechnet, folgen also jeder Änderung (z. B. Forced aus → „Full English“).
- **Folgen:**
  - Fast jede Spur bekommt einen neuen Namen; die Spalte „Changes“ zeigt das.
  - Ob mkvmerge bei echten Dateien „DTS-HD Master Audio“ oder „TrueHD Atmos“ meldet, zeigen die synthetischen Testdateien nicht; die Formattabelle enthält diese Namen für den Fall. Sonst folgt eine Erkennung über ffprobe (`profile`).
  - **Nachtrag (2026-12-08):** mkvmerge meldet „TrueHD Atmos“ selbst, E-AC-3 mit Atmos aber nur als „E-AC-3“. Die Erkennung über ffprobe ist mit D178 umgesetzt.
  - Vorlagen, Tabellen und die Video-Regel werden mit dem Regel-Editor (3d) einstellbar.
- **Nachtrag 3d-3 (2026-11-22):** Vorlagen, Video-Regel, Kanal- und Codec-Namen sind auf der Seite „Track names“ einstellbar. Erlaubte Platzhalter je Spurart stehen in `rules::{VIDEO,AUDIO,SUBTITLE}_PLACEHOLDERS`; `RuleSet::checked` lehnt jeden anderen `{…}` ab, weil er sonst wörtlich in jedem Namen stünde (ein Tippfehler wie `{chanels}`). Leere Vorlagen bleiben erlaubt und bedeuten „kein Name“; eine Option „Namen aus der Datei behalten“ gibt es weiterhin nur für Video.

## D25 – Sprachkorrektur, Dub-Filter, doppelte Formate (MVP 3b-2)

*2026-11-22*

- **Entscheidung:**
  - **Sprachkorrektur:** Audio- und Untertitelspuren ohne Sprache (`und`) bekommen die Sprache, deren Schlüsselwort der Titel als ganzes Wort enthält; die erste passende Regel gilt, Video nie, eine Sprache in der Datei bleibt (auch eine falsche). Reihenfolge für die eigene Sprache einer Spur: von Hand, Datei, Korrektur (`proposal::own_language_of`). Die korrigierte Sprache zählt für Platz, Behalten, Original-Flag, Cue-Vergleich und Namen; die Begründung nennt das Schlüsselwort.
  - **Dub-Filter:** Untertitel mit einem Dub-Schlüsselwort im Titel werden entfernt, außer von Hand behalten.
  - **Doppelte Formate:** Von den Untertiteln, die die Regeln behalten, mit gleichem vorgeschlagenem Namen und gleicher Sprache bleibt einer: das Format mit dem besten Rang, bei gleichem Rang (oder ohne Rang) der erste in der Datei. Von Hand behaltene Spuren bleiben außen vor. Die Begründung unterscheidet „in a preferred format (SRT)“ und „same … format and comes first“ (ein Test hat die irreführende erste Fassung gezeigt).
  - Standardwerte = die Einstellungen des Nutzers aus der alten App: Schlüsselwörter für en, de, fr, es, it, ja; Dub „(dub)“, „dubbed“, „dubtitle“; Priorität SRT > ASS > PGS > VobSub > SSA; Formatnamen SubRip/SRT → SRT, SubStationAlpha → ASS, HDMV PGS → PGS, VobSub → VobSub.
- **Begründung:**
  - Wie in der alten App (Inventar 5.3–5.5), mit ganzen Wörtern überall (D22).
  - Der SDH-Doppelfilter der alten App war beim Nutzer abgeschaltet und entfällt; „unranked: remove all“ ebenso (der Nutzer hatte „keep first“).
- **Folgen:**
  - mkvmerge meldet ASS und SSA beide als „SubStationAlpha“; Muxo zählt beide als ASS. Getrennt ginge es nur mit der Codec-ID in der Analyse.
  - Zwei verschiedene Untertitel gleicher Sprache und Art (z. B. zwei deutsche Full-SRT aus verschiedenen Quellen) heißen nach den Vorlagen gleich, also bleibt nur der erste – wie in der alten App. Wer beide will, behält den zweiten von Hand.
  - „HDMV PGS“ und „VobSub“ als mkvmerge-Namen sind nicht mit Testdateien belegt (PGS lässt sich nicht synthetisch erzeugen).
- **Nachtrag 2026-12-04 (Dub-Filter allgemein benannt, Wunsch des Nutzers):** Die Regel tut nichts Dub-Spezifisches, sie entfernt Untertitel mit einem Wort aus der Liste im Titel. Deshalb heißt der Abschnitt jetzt „Remove by title“, die Zeile „Words that remove a subtitle“ (nicht nur „Keywords“, das gibt es schon auf „Subtitle kinds“), die Seite „Subtitle removal“ statt „Duplicates and dubs“; der Hinweis nennt Dub-Untertitel als Beispiel. Die Begründung in der Spurtabelle lautet nur noch „Removed: title contains "…"“, die Meldung beim Speichern „Words that remove a subtitle: …“. Interne Namen (`dubKeywords`, `ReasonSource::DubSubtitles`, Sprungziel `dub-subtitles`) bleiben, damit gespeicherte Regeln ohne Migration gelten.
- **Nachtrag 2026-12-05 (D158):** Die Seite „Language correction“ hat einen zweiten Abschnitt „Same language“: Codes, die als andere Sprache gelten (`nb` → `no`). Anders als die Sprachkorrektur gilt er auch für Spuren mit Sprache; die Sprachkorrektur bleibt bei `und`.

## D26 – Regeln speichern und bearbeiten (MVP 3d-1)

*2026-11-22*

- **Entscheidung:**
  - Die Regeln (`rules::RuleSet`) liegen als JSON in einer Zeile der Tabelle `rules` (Schema v1); ohne Zeile gelten die Standardwerte. Die Library hält sie als `Arc<RuleSet>` statt der festen `static RULES`; jeder Vorschlag entsteht unter der Library-Sperre mit den aktuellen Regeln, auch das Ergebnis eines Analyse-Jobs.
  - Fehlende Felder nehmen die Standardwerte (`#[serde(default)]` auf `RuleSet`), damit gespeicherte Regeln ein neues Feld überstehen.
  - `RuleSet::checked` prüft beim Speichern und beim Laden: Profilnamen getrimmt, nicht leer, nicht doppelt (ohne Groß-/Kleinschreibung); jede Sprache wie eine getippte (`LanguageTag::from_input`) und in Normalform (`ger` → `de`). Nötig, weil `LanguageTag` aus JSON ohne Prüfung gelesen wird.
  - **Speichern ausdrücklich** mit „Save rules“ und „Discard“ statt automatisch: Eine Regeländerung berechnet die Vorschläge aller Dateien neu; ein halb fertiges Profil soll das nicht beim Tippen tun. Der Entwurf lebt in der Oberfläche (`use-rules.ts`) über den Ansichten, ein Wechsel der Ansicht verliert ihn nicht; der Tab „Settings“ zeigt ungespeicherte Änderungen mit einem Punkt.
  - Nach dem Speichern oder „Reset to defaults“ werden alle Vorschläge neu berechnet; die Änderungen des Nutzers je Datei bleiben unverändert, auch wenn die neuen Regeln denselben Wert liefern (die Absicht bleibt, falls die Regeln zurückgeändert werden).
  - Unlesbare gespeicherte Regeln: Es gelten die Standardwerte, ein Banner sagt es; die Zeile bleibt, bis der Nutzer speichert.
  - Ohne Profil für „alle anderen“ bleiben bei Dateien ohne passendes Profil alle Spuren (D22); der Editor zeigt das als Hinweis, nicht als Fehler.
  - **Haupt-Tabs** (Fenstertest 3d-1): „Main“ (Dateiliste, Spurtabelle, Tools) und „Settings“ in einer Tab-Leiste wie in der alten App; im Settings-Tab ist die Dateiliste ausgeblendet (sie bleibt im DOM und behält ihre Scroll-Position), Knöpfe, Hinweise zur Dateiliste und Fußzeile gibt es nur in Main. Dateien, die im Settings-Tab abgelegt werden, wechseln nach Main. Weitere Tabs kommen später dazu; ob die Tools in die Settings wandern, entscheidet MVP 7.
  - **Reset je Teil** (Fenstertest 3d-1): Jedes Standardprofil trägt einen festen Schlüssel `preset` (`english`, `german`, `other`); damit findet „Reset“ im Profilkopf sein Standardprofil auch nach einer Umbenennung und setzt nur dieses Profil zurück (Name, Sprachen, Plätze), im Entwurf. Ein Punkt „Changed from default“ zeigt, welche Profile abweichen; dasselbe gilt für „Remove tracks no slot takes“. Eigene Profile haben keinen Schlüssel und keinen Reset. `checked` lehnt unbekannte oder doppelte Schlüssel ab. Die Standardwerte liefert das Backend (`default_rules`), die Oberfläche wiederholt sie nicht.
- **Begründung:**
  - Flow 5 im Brief: nach dem Speichern neu berechnen, manuelle Änderungen bleiben.
  - Eine Zeile JSON statt Tabellen je Profil und Platz: Die Regeln werden immer als Ganzes gelesen, geprüft und ersetzt; das hält Speichern und Migrationen einfach.
- **Folgen:**
  - Ein Archiv für Profile (ablegen, später wieder einsetzen) ist als Idee im GitHub-Ticket `gitrys/muxo#2` festgehalten, nicht Teil von 3d.
  - 3d-1 bearbeitet Profile und „Remove tracks no slot takes“; Schlüsselwörter, Forced nach Cues, Sprachkorrekturen und Formate (3d-2) sowie die Namensgebung (3d-3) folgen in derselben Ansicht.
  - Die Neuberechnung läuft beim Speichern synchron für alle Dateien; bei sehr langen Listen gehört sie zur offenen Performance-Prüfung.
  - Abweichung vom Style-Guide der alten App („Changes are saved automatically“), festgehalten im Style-Guide unter „Regel-Editor“.

**Nachtrag 3d-2 (2026-11-22): Schlüsselwörter, Cue-Regel, Sprachkorrektur, Duplikate im Editor**

- Settings › Rules hat vier Seiten: Profiles, Subtitle kinds (Schlüsselwörter, Forced nach Cue-Zahl), Language correction, Duplicates and dubs (Dub-Wörter, Format-Priorität, Formatnamen). Ein Entwurf für alle Seiten, ein „Save rules“; ein Punkt an der Seite zeigt ungespeicherte Änderungen dort. Die gewählte Seite bleibt beim Tab-Wechsel.
- `RuleSet::checked` prüft zusätzlich: Wortlisten (Schlüsselwörter, Dub-Wörter, Format-Priorität, Wörter der Sprachkorrektur) getrimmt, leere Einträge abgelehnt, Doppelte ohne Groß-/Kleinschreibung entfernt; eine Sprachkorrektur ohne Wort abgelehnt (passt auf nichts); `max_percent` 0–100 (0 schaltet die Cue-Regel ab; seit D140 1–100, abgeschaltet wird über `enabled`); Formatnamen mit Codec und Name, ein Codec höchstens einmal (sonst gälte stillschweigend nur die erste Zeile). Meldungen nennen den Abschnitt („Language correction 3: …“).
- **Reset je Abschnitt** wie der Reset je Profil: Punkt „Changed from default“ und „Reset“ im Abschnittskopf, auch bei Listen (abweichend vom Style-Guide der alten App, aus demselben Grund: ein Fehler in einem Teil soll nicht alles kosten).
- **Chip-Listen** nehmen mehrere Einträge auf einmal, durch Kommas getrennt, getippt oder eingefügt („sdh, cc, hearing impaired“ → drei Chips).
- **Testfeld für Titel** auf „Subtitle kinds“: Der Command `explain_subtitle_title(title, keywords)` ruft dieselbe Funktion `subtitle_kind` auf wie die Vorschläge (Untertitel ohne Flags, Cue-Hinweis und Änderung), mit den Schlüsselwörtern des Entwurfs. Ein Test stellt sicher, dass er dasselbe sagt wie `propose`. So sind Reihenfolge (Forced vor SDH vor Commentary) und „ganze Wörter“ sichtbar, ohne die Logik in TypeScript zu wiederholen.
- Nicht Teil von 3d-2: eine Vorschau, was eine Regeländerung an den geladenen Dateien ändert („ändert 12 Spuren in 4 Dateien“); sie braucht eine Probe-Berechnung aller Vorschläge und ist ein eigener Schritt (GitHub-Ticket `gitrys/muxo#3`).

**Nachtrag 3d-3 (2026-11-22): Spurnamen im Editor, Vorschau**

- Fünfte Seite „Track names“: Video-Regel als Segment-Umschalter (File name / Template / Keep; die zuletzt getippte Vorlage bleibt beim Umschalten erhalten), Audio-Vorlage, vier Untertitel-Vorlagen, Tabellen „Channel names“ und „Codec names“; Reset je Abschnitt wie auf den anderen Seiten.
- `RuleSet::checked` prüft die Platzhalter (D24, Nachtrag 3d-3), Kanalnamen (Zahl ≥ 1, jede einmal, Name nicht leer) und Codec-Namen (wie die Formatnamen, gemeinsame Prüfung `checked_codec_pairs`).
- **Vorschau** oben auf der Seite: Der Command `preview_track_names(naming)` berechnet mit `propose_with` die Namen einer festen Beispieldatei („Example Movie (2020)“: Video, drei Audio-, vier Untertitelspuren) mit den Namensregeln des Entwurfs und sonst den Standardregeln. Die Arten der Beispiel-Untertitel kommen aus Flags, hängen also nicht von den Schlüsselwörtern ab. Ein Tippfehler in einer Vorlage ist so vor dem Speichern sichtbar; die Oberfläche rechnet nichts nach.
- Mit 3d-3 ist der Regel-Editor und MVP 3 vollständig. Offen als eigene Tickets: Profilarchiv (`gitrys/muxo#2`), Vorschau der Wirkung auf die geladenen Dateien (`#3`).
- **Nachtrag 2026-11-23 (Platz für Reset):** Punkt und „Reset“ erschienen erst beim Ändern; dabei brach der Hinweistext daneben neu um oder eine Zeile wurde höher (Wunsch des Nutzers, das einheitlich zu beheben). `SettingRow`, `SettingsSection` und der Kopf eines Profils halten jetzt beides immer bereit, unsichtbar solange der Wert dem Standard entspricht (`onReset={null}`; weggelassen heißt weiter „kein Standard“); alle Aufrufer sind umgestellt. Geprüft mit der Oberfläche und nachgebildetem Backend im Browser auf allen neun Seiten mit Reset: in 10-px-Schritten von 640 bis 1800 px Breite sprangen mit dem alten Verhalten Zeilen auf fünf Seiten (bis 26 von 117 Breiten), mit dem neuen auf keiner; beim echten Ändern der Werte bei 1000 und 1400 px blieb jede Zeile gleich hoch.

## D27 – Remux als Job (MVP 4a)

*2026-11-22*

- **Entscheidung:**
  - Jede Datei wird als eigener Job `remux-file` geremuxt (Flow 3): mit Fortschritt aus `mkvmerge --gui-mode` (`#GUI#progress NN%`, gelesen mit `platform::run_streaming`, während mkvmerge läuft), Abbruch und Wiederholen. Ohne Zeitlimit, weil ein Remux Minuten dauern kann; abbrechbar ist er jederzeit. Der Job nimmt den Vorschlag, wie er bei seinem Start ist.
  - Der Aufruf kommt aus dem Vorschlag (`remux::arguments`): `--video-tracks`/`--audio-tracks`/`--subtitle-tracks` mit den behaltenen Spuren (sonst `--no-…`), je behaltene Spur `--language` (IETF-Tag; „und“, wenn die Sprache weggenommen wurde), `--track-name` (leer löscht den Namen), Default, Enabled und Original; Forced nur bei Untertiteln, Hearing impaired und Commentary nur bei Audio und Untertiteln (wie die alte App); `--track-order` in der vorgeschlagenen Reihenfolge. Kapitel, Anhänge (Schriften für ASS) und Tags bleiben, wie mkvmerge sie übernimmt. Ohne Shell, Argumente als Liste.
  - **Fester Ausgabeordner** (Entscheidung des Nutzers): einmal gewählt, in der neuen Tabelle `settings` gespeichert (Schlüssel/Wert, Schema v1; MVP 7 baut darauf auf). Vor dem ersten Remux fragt Muxo danach. Der Pfad aus der Oberfläche muss absolut sein und auf einen vorhandenen Ordner zeigen. Jeder Job merkt sich den Ordner, mit dem er angelegt wurde.
  - **Ziel existiert:** automatisch umbenennen (Entscheidung des Nutzers): „Film.mkv“, sonst „Film (2).mkv“, „Film (3).mkv“ … Die Quelle selbst ist nie frei, wird also nie überschrieben, auch wenn der Ausgabeordner ihr Ordner ist. Remux schreibt immer `.mkv` (D17).
  - **Zwischendatei:** mkvmerge schreibt in `Name.muxo-<Kennung>.partial.mkv` im Ausgabeordner; erst bei Exit 0 oder 1 wird sie auf den freien Namen umbenannt. Bei Fehler, Abbruch oder Absturz wird sie gelöscht (beim Absturz über `recover` beim nächsten Start; die Kennung steht in den Job-Parametern, weil `recover` keine Job-ID bekommt). Unter dem Zielnamen liegt so nie eine halbe Datei.
  - Exit 1 heißt „fertig mit Warnungen“: die Datei gilt als erledigt, die Warnungen (`#GUI#warning`) werden gezeigt. Exit 2 ist ein Fehler mit der Meldung von mkvmerge (`#GUI#error`).
  - **Erledigt:** Die Library merkt sich je Datei Ziel, Zeitpunkt und Warnungen (Spalte `remuxed`, `library_files` v4). Eine Änderung von Hand nimmt die Markierung weg (Entscheidung des Nutzers): Spuränderungen, Verschieben, Zurücksetzen und die Originalsprache der Datei oder ihrer Serie; ebenso eine neue Analyse. Geänderte Regeln nicht, sie sind keine Änderung an dieser Datei. „Remux N ready“ nimmt analysierte, nicht erledigte Dateien, die nicht schon in Arbeit sind; eine erledigte Datei lässt sich gezielt erneut remuxen (Inventar 6.7).
  - **Sperre** (Inventar 3.10): Solange eine Datei auf den Remux wartet oder geremuxt wird, lehnt das Backend Spuränderungen, Verschieben, Zurücksetzen und „Re-analyse“ ab (`remux::ensure_not_remuxing` über `JobManager::find_active`); die Spurtabelle ist dann `inert` mit Hinweis.
  - **Nachtrag 2026-12-06 (Fehler behoben, Audit ta09 B1): auch die Originalsprache.** `set_original_language` und `set_series_original_language` prüften die Sperre nicht, Undo derselben Änderung aber schon. Während mkvmerge lief, nahm das Backend eine neue Sprache an (Vorschlag neu, „Done“ weg). Der Remux schrieb trotzdem den beim Start gelesenen Plan, und `mark_remuxed` setzte danach „Done“. Die Datei galt also als erledigt, ohne die gewählte Sprache. Jetzt prüfen beide Commands unter dem Lock der Liste mit `remux::ensure_none_remuxing`: Wartet eine der Dateien bzw. Folgen der Serie oder ist sie in einem Remux, Quick-Edit oder Audio-Merge, wird die Änderung als Ganzes abgelehnt. Bei genau einer Datei kommt deren Grund, bei mehreren „N of these files …“. Die Auswahl zeigt die Meldung, der Sprach-Chip (Details und Gruppe) und der Menüeintrag „Original language…“ sind dann gesperrt (`work.locked`). Regeln und TMDB-Antworten ändern den Vorschlag weiterhin auch während eines Remux, wie bisher. Test: `a_change_to_several_files_is_refused_while_one_of_them_is_remuxed` (`core/tests/remux_job.rs`) und der Menüeintrag in `file-menu.test.ts`. Dass die Commands die Prüfung aufrufen, deckt kein automatischer Test ab, weil die App-Schicht für Commands mit Tauri-State keine Tests hat. Das steht in `docs/e2e-pending.md`.
- **Begründung:**
  - Ein Job je Datei gibt jeder Datei Fortschritt, Abbruch und Wiederholen, wie Flow 3 es verlangt; der Worker arbeitet sie nacheinander ab (D16), was für die Festplatte ohnehin günstiger ist.
  - Die alte App schrieb direkt in die Zieldatei und löschte sie bei Fehlern; nach einem Absturz blieb dort eine halbe Datei unter dem richtigen Namen liegen. Die Zwischendatei verhindert das.
- **Folgen:**
  - Lange Remux-Jobs halten neu angelegte Analysen auf (ein Worker, D16).
  - Der freie Name wird kurz vor dem Umbenennen gewählt. Legt ein anderes Programm genau dann eine gleichnamige Datei an, schlägt das Umbenennen unter Windows fehl; unter Linux würde `rename` sie ersetzen. Die Jobs selbst kommen sich nicht in die Quere.
  - Freier Speicherplatz wird vorher nicht geprüft; ein voller Ordner führt zu einem Fehler von mkvmerge, die Zwischendatei wird gelöscht.
  - Getestet gegen echte Fixtures: geremuxte Dateien werden mit `mkvmerge -J` zurückgelesen und mit dem Vorschlag verglichen (behaltene Spuren, Reihenfolge, Sprachen, Namen, Flags), auch mit Änderungen von Hand.
  - 4b: „Show done“ / „Clear done“ (Inventar 1.4), Hinweis auf Spuren ohne Sprache vor dem Start (6.6), „Ausgabeordner öffnen“.
- **Nachtrag 4b (2026-11-22): Done ausblenden, Sprachhinweis, Ausgabeordner öffnen.**
  - Erledigte Dateien sind in der Dateiliste standardmäßig ausgeblendet, wie in der alten App; eine Leiste unter der Liste zeigt „N done · hidden“ mit „Show done“/„Hide done“ und „Clear done“. Die Einstellung lebt nur im Fenster (nach einem Start wieder ausgeblendet). Eine Datei, die gerade erneut geremuxt wird, gilt nicht als erledigt. „Clear done“ nimmt die Dateien ohne Rückfrage aus der Liste, nicht von der Festplatte.
  - Spuren ohne Sprache (Inventar 6.6): Der Vorschlag nennt in `unknown_languages` die behaltenen Audio- und Untertitelspuren ohne eigene Sprache (von Hand, aus der Datei oder korrigiert) und warnt über der Spurtabelle. Video zählt nicht. Die Regeln nehmen eine solche Audiospur als Originalsprache, der Remux schreibt sie aber als „undetermined“; der Hinweis bittet, die Sprache zu setzen. Dateiliste („language unknown“) und Leiste („N need review“) zeigen ihn, blockieren aber nichts.
  - „Open“ öffnet den Ausgabeordner selbst (`platform::open_folder`: Explorer bzw. `xdg-open`); der Pfad kommt aus den gespeicherten Einstellungen.
- **Nachtrag 2026-11-24 (#8, ta_01 Punkt 7):** Der Dialog für den Ausgabeordner startet im bisher gewählten Ausgabeordner, ohne einen solchen im Ordner der offenen Datei bzw. beim ersten Remux im Ordner der ersten Datei (`outputDirDialogStart`, `defaultPath` des Dialogs). Ein fester Startordner wäre auf jedem Rechner anders falsch.
- **Nachtrag 2026-12-07 (ta09 B2): Die Sperre sitzt in der Library.** Jede Änderung von Hand holt sich ihren Verlaufsschritt über `before_change`/`before_file_change`; dort prüft die `Library` jetzt selbst, ob eine der Dateien (bei einer Serie: eine ihrer Folgen) auf einen Remux, Quick-Edit oder Audio-Merge wartet oder darin ist, und lehnt sonst ab. `step_history` prüft vor Undo/Redo genauso, jetzt auch die Folgen eines Serien-Schritts (vorher nicht gesperrt). Änderungen an mehreren Dateien (`edit_tracks`, `revert_all_edits`, `apply_edits`) lassen gesperrte Dateien mit Begründung aus (`split_free`). Die Library kennt dafür nur `ActiveJobs` (die Job-Datenbank), nicht den `JobManager`, der über die Job-Arten die Library hält; die App gibt sie nach dem Start der Jobs (`lock_during_jobs`), ohne Job-System ist nichts gesperrt. Weil die Prüfung jetzt unter der Library-Sperre läuft, unter der auch der Remux den Vorschlag liest, kann kein Remux mehr zwischen Prüfung und Änderung starten. Die Reihenfolge Library-Sperre → Datenbank gab es schon (Undo/Redo), keine Datenbank-Closure sperrt die Library. Die Untertitel-Commands prüfen weiter in der App, bevor sie Dateien kopieren oder Jobs einreihen. Test: `every_change_by_hand_is_refused_while_the_file_is_remuxed` (`core/tests/remux_job.rs`).

## D28 – Quick-Edit mit mkvpropedit (MVP 5)

*2026-11-22*

- **Entscheidung:**
  - Quick-Edit schreibt Namen, Sprachen und Flags mit `mkvpropedit` direkt in die Originaldatei (Flow 4), als Job `quick-edit-file` je Datei, nach einer Rückfrage in der Oberfläche.
  - **Wann es geht** entscheidet das Backend mit einer Regel für Anzeige und Ausführung (`Proposal.quick_edit`): keine Spur entfernt, die Reihenfolge wie in der Datei (die Spur-IDs aufsteigend) und mindestens eine Spur mit anderem Namen, anderer Sprache oder anderen Flags (`proposal::writes_change`, dieselben Werte je Spurart wie beim Remux). Sonst nennt es den Grund: entfernt, umsortiert (beides braucht einen Remux) oder nichts zu tun. Mit den Standardregeln werden meist Spuren entfernt; dann gibt es nur den Remux.
  - **Unmittelbar vor dem Schreiben** liest der Job die Datei neu ein (`mkvmerge -J`). Weichen Zahl, Art oder Codec der Spuren von der Analyse ab, schreibt er nichts („changed since it was analysed; re-analyse it first“). Die Spuren werden über ihre Matroska-Nummer angesprochen (`track:@N`, neu: `Track.number` aus `properties.number`; ältere gespeicherte Ergebnisse haben sie nicht, der Job liest ohnehin neu).
  - Geschrieben werden nur Spuren, die sich ändern: `name` (leer löscht ihn), `language` (IETF-Tag; mkvpropedit setzt damit auch den alten Code, geprüft mit v103; „und“ für eine weggenommene Sprache), `flag-default`, `flag-enabled`, `flag-original`, `flag-forced` nur bei Untertiteln, `flag-hearing-impaired` und `flag-commentary` bei Audio und Untertiteln.
  - **Kein Abbruch während des Schreibens:** `mkvpropedit` schreibt in die Originaldatei; ein Abbruch mittendrin könnte sie beschädigen. Abbrechen geht nur, solange der Job wartet. Zeitlimit 10 Minuten nur gegen einen hängenden Lauf.
  - Danach wird die Datei neu analysiert und als „Done · edited in place“ markiert (`Remuxed.in_place`, ohne Schemaänderung). Sie gilt damit als erledigt wie nach einem Remux (Show done / Clear done).
  - Remux und Quick-Edit derselben Datei schließen sich aus (`remux::busy_reason`); die Spursperre gilt für beide.
- **Begründung:**
  - Wie die alte App (`shared/quick-edit.ts`, `propedit-command.ts`): Sekunden statt Minuten, wenn nur Werte im Dateikopf falsch sind.
  - Das Neueinlesen direkt vorher verhindert, dass Werte bei einer inzwischen veränderten Datei auf die falschen Spuren treffen.
- **Folgen:**
  - Keine Sicherungskopie: bei großen Dateien würde sie den Zeitvorteil aufheben. Fällt der Strom genau beim Schreiben aus, kann die Datei Schaden nehmen; wie wahrscheinlich, ist nicht untersucht.
  - Eine Änderung der Datei in den Sekunden zwischen Neueinlesen und Schreiben fängt der Abgleich nicht ab.
  - Die gespeicherten Änderungen des Nutzers bleiben nach dem Schreiben stehen; die Datei hat dann dieselben Werte, Quick-Edit meldet „nothing to change“.
  - Getestet an Fixture-Kopien: geschriebene Werte mit `mkvmerge -J` zurückgelesen, abweichende und blockierte Dateien bleiben Byte für Byte gleich, eine schreibgeschützte Datei meldet den Fehler von mkvpropedit, Job mit Neuanalyse und Markierung, gegenseitiger Ausschluss mit dem Remux.
- **Nachtrag 2026-11-24 (#8, ta_01 Punkt 6):** Ist Quick-Edit gesperrt, steht der Grund nicht nur im `title` des Knopfs, sondern sichtbar in der Chip-Zeile der Details rechts unter den Knöpfen („Edit in place: Tracks are removed, which needs a remux.“, `QuickEditHint`). Die Knopfzeile bleibt, wie sie ist (D38); im Remux entfällt der Hinweis, dort sagt der Remux-Hinweis, warum alles gesperrt ist. Die alte App blendete den Knopf aus, ohne Grund.
- **Nachtrag 2026-11-25 (löst den vorigen ab, Wunsch des Nutzers):** Die Zeile unter den Knöpfen entfällt; der ausgegraute Knopf sagt genug, der Grund steht im Tooltip. Damit der Tooltip erscheint, ist der Knopf bei einem Grund aus dem Vorschlag nur `aria-disabled` (halb durchsichtig, kein Hover-Hintergrund, Klick ohne Wirkung, per Tastatur erreichbar, Screenreader: „not possible“ und der Grund) statt `disabled`: `Button` hat `disabled:pointer-events-none`, ein gesperrter Knopf bekam also nie den Zeiger und zeigte seinen `title` nie, darum gab es die Zeile überhaupt. Während eines Remux bleibt er echt gesperrt, wie alle Knöpfe der Datei.

## D29 – Originalsprache von TMDB (MVP 6a)

*2026-11-22*

- **Entscheidung:**
  - Ein Job `tmdb-lookup` sucht die Originalsprache bei TMDB (API v3): Filme über Titel und Jahr aus dem Dateinamen (`title.rs`, Regeln der alten App: „Film (2020)“, „Film.2020.1080p“; ein Jahr zählt nur, wenn es plausibel ist, „Blade Runner 2049“ bleibt ganz), erst als Film, dann als Serie; Episoden über den Seriennamen (D18), nur als Serie, einmal je Serie. Ohne Treffer mit Jahr wird ohne Jahr gesucht. Der Job läuft nach dem Hinzufügen, beim Start und nachdem ein Key gespeichert wurde, für alles ohne Antwort; Dateien und Serien mit Sprache von Hand werden übersprungen.
  - **Treffer:** der Titel mit der größten Ähnlichkeit ab 0,8 (Maß der alten App), sonst TMDBs erster Treffer, dann als „unsicher“ markiert und so in der Begründung genannt („TMDB, uncertain match: …“). Die Sprache kommt aus `original_language` der Suchergebnisse, ohne zweiten Aufruf; `cn` (Kantonesisch bei TMDB) wird `yue`, `xx` ist keine Sprache.
  - **Vorrang** (Entscheidung des Nutzers): von Hand für die Datei > von Hand für die Serie > TMDB > Original-Flag in der Datei. TMDB geht dabei als „gegebene“ Originalsprache in den Vorschlag ein, wie die Sprache von Hand.
  - **Speichern:** die Antwort je Film in `library_files.tmdb` (Schema v5), je Serie in der neuen Tabelle `series_tmdb` (bleibt wie `series_languages`, wenn die Folgen aus der Liste gehen); dazu ein Cache `tmdb_cache` je Suche (Art, Titel ohne Groß-/Kleinschreibung, Jahr): Treffer 30 Tage, „nicht gefunden“ einen Tag. Höchstens 10 Anfragen je Sekunde.
  - **Datenschutz:** An TMDB gehen nur Titel und Jahr bzw. der Serienname, nie Pfade (ein Test prüft die Anfragen). Fehlermeldungen nennen nur den Pfad der API, nicht die URL mit dem Key.
  - **API-Key** nur im System-Schlüsselbund (`keyring` 4: Windows Credential Manager, Secret Service unter Linux über `zbus`), nie in SQLite, Logs oder dem Frontend. Ohne Schlüsselbund (z. B. WSL ohne gnome-keyring) gilt der Key nur für die Sitzung, mit Hinweis (Entscheidung des Nutzers). „Save“ prüft den Key erst bei TMDB (`/configuration`). Ein v3-Key geht als Parameter `api_key`, ein v4-Token (`eyJ…`) als Bearer-Header.
  - Settings bekommt die Gruppe „Services“ mit der Seite „TMDB“; im Main-Tab ein schließbarer Hinweis, solange kein Key da ist, und der Fortschritt bzw. Fehler des Jobs mit „Retry“.
- **Begründung:**
  - D10: Die Regeln brauchen die Originalsprache; das Original-Flag fehlt in vielen Dateien oder ist falsch.
  - Ein Treffer je Serie statt je Folge spart Anfragen und gibt allen Folgen dieselbe Sprache.
- **Folgen:**
  - Gegen das echte TMDB ist das nur im Fenstertest geprüft; die automatischen Tests arbeiten mit einem Ersatz-Transport.
  - Unsichere oder falsche Treffer lassen sich erst mit 6b korrigieren (Suche nach Titel, Treffer wählen); bis dahin hilft die Sprache von Hand.
  - Ein Fehler (Key abgelehnt, TMDB nicht erreichbar, HTTP 429) beendet den Job; was schon gefunden war, bleibt, der Rest folgt mit „Retry“.

**Nachtrag 6b – Treffer korrigieren** (*2026-11-22*):

- **Entscheidung:**
  - In den Details einer Datei steht unter der Originalsprache die Zeile „TMDB“ mit dem Treffer (bei Episoden der Treffer der Serie, für alle Folgen). „Change…“ / „Search…“ öffnet darunter eine Suche (kein Dialog): Titel und Jahr sind mit dem vorbelegt, was Muxo gesucht hat, die Ergebnisse erscheinen sofort. Die Liste zeigt Filme und Serien gemischt, nach Ähnlichkeit sortiert (je Art höchstens 10, ohne Treffer mit Jahr noch einmal ohne Jahr), mit Sprache und Prozent.
  - **Wahl:** Die Oberfläche schickt nur Art und TMDB-ID; das Backend liest den Titel bei TMDB selbst nach (`/movie/{id}`, `/tv/{id}`) und speichert ihn als Antwort „von Hand“ (`by_hand`), nie als „unsicher“. „Not on TMDB“ speichert „nicht gefunden“ von Hand; dann entscheidet das Original-Flag der Datei.
  - Eine Antwort von Hand ersetzt der automatische Job nie. „Look up again“ verwirft die Antwort (auch eine von Hand) und lässt den Job neu suchen, ohne Cache für diesen Titel (Nachtrag Gleichstand). Die Suche von Hand fragt TMDB immer direkt, ohne Cache, aber mit derselben Anfragebegrenzung.
  - Keine Poster (Inventar 4.2, Entscheidung des Nutzers): Titel, Jahr, Art und Sprache reichen zum Unterscheiden, und es gehen keine Bilder von TMDB in die App. (Ersetzt durch D40: mit Postern.)
  - „Sprache direkt wählen“ aus dem alten Dialog bleibt die Originalsprache von Hand (D18), die vor TMDB gilt.
- **Folgen:** Die Ähnlichkeit kommt aus JSON als `number | null` (specta für `f64`); `null` zählt als 0 %.

**Nachtrag Gleichstand gleich ähnlicher Titel** (*2026-11-22*):

- **Anlass:** „The Intern (2015)“ bekam den koreanischen Film gleichen Titels und Jahres statt Nancy Meyers' Film. Die Auswahl nahm von gleich ähnlichen Titeln den letzten (`max_by` gibt bei Gleichstand das letzte Element zurück); die alte App nimmt den ersten (stabile Sortierung).
- **Entscheidung:**
  - Bei gleicher Ähnlichkeit gewinnt der erste Treffer in der Reihenfolge von TMDB (nach Relevanz und Beliebtheit, wie in der alten App). Keine Bevorzugung einer Sprache: Englisch zu bevorzugen wäre falsch bei jedem nicht-englischen Film mit einem englischen Namensvetter.
  - Haben gleich ähnliche Treffer (ab 0,8) eine andere Originalsprache als der gewählte, ist der Treffer „unsicher“: Die Zeile „TMDB“ in den Details zeigt „uncertain match“, und der Nutzer kann ihn mit „Change…“ korrigieren.
  - Migrationen: `tmdb_cache` v2 leert den Cache, `library_files` v6 und `series_tmdb` v2 löschen die automatischen Antworten; Antworten von Hand bleiben. Beim nächsten Start sucht der Job sie neu (eine Anfrage je Film bzw. Serie, mit der üblichen Anfragebegrenzung).
  - „Look up again“ löscht vorher den Cache des Titels (`Tmdb::forget`, Film und Serie, mit und ohne Jahr): Wer neu suchen lässt, will die Antwort von TMDB, nicht eine bis zu 30 Tage alte.
- **Folgen:** Dass TMDBs API den englischen Film vor den koreanischen setzt, war zuerst nur von der Website abgeleitet; der Fenstertest am 2026-11-22 hat es bestätigt. Läge er doch einmal hinten, steht der falsche Treffer wenigstens als „uncertain match“ da.

## D30 – Tool-Ordner und TMDB-Grenzen einstellbar (MVP 7a)

*2026-11-22*

- **Entscheidung:**
  - **Ein Ordner je Paket** (MKVToolNix, ffmpeg), nicht ein Pfad je Programm wie in der alten App: Die Programme eines Pakets liegen immer zusammen, so gibt es zwei Felder statt vier und weniger Fehler. `mkvextract` und `mpv` sind nicht dabei, bis eine Funktion sie braucht.
  - **Ein gewählter Ordner gilt allein:** Er geht vor Umgebungsvariable, `tools/` und `PATH`, und fehlt ein Programm darin, sucht Muxo nicht weiter, sondern meldet es mit dem Ordner („mkvpropedit is not in the folder chosen for MKVToolNix …“). Ein stiller Rückfall würde eine falsche Einstellung verdecken. Solange ein Ordner gewählt ist, bietet Muxo keine Installation an (sie landete in `tools/`, wo Muxo dann nicht sucht); der Hinweis nennt den Ordner und die automatische Suche.
  - **Prüfen beim Speichern:** absoluter, vorhandener Ordner mit allen Programmen des Pakets (`executable_name`, also mit `.exe` nur unter Windows). Liegen die ffmpeg-Programme im Unterordner `bin`, nennt die Meldung ihn. Ein gespeicherter Ordner, der später fehlt (z. B. ein Laufwerk), bleibt gewählt; die Programme stehen dann als „Missing“ da.
  - **`ToolLocator`** (`core/src/tools.rs`) hält Suchordner und gewählte Ordner und wird von den Jobs (Analyse, Remux, Quick-Edit) und der Tool-Prüfung geteilt; eine Änderung gilt ab ihrem nächsten Lauf. Danach analysiert Muxo Dateien mit Tool-Fehlern neu, wie nach einer Installation. Neue Quelle `ToolSource::Setting` („chosen folder“).
  - **TMDB-Grenzen** statt Konstanten (`TmdbLimits`): Treffer 1–365 Tage (Standard 30), „nicht gefunden“ 0–30 Tage (Standard 1, 0 = jedes Mal fragen), 1–20 Anfragen je Sekunde (Standard 10). Das Alter wird beim Lesen aus dem Cache geprüft, eine Änderung gilt also sofort, auch für schon gespeicherte Antworten.
  - **Speichern** in der Tabelle `settings` (Schlüssel `tool_folders`, `tmdb_limits`, JSON), ohne Migration. Unlesbare Werte und Grenzen außerhalb der Bereiche gelten beim Laden als nicht gesetzt.
  - **Oberfläche:** Settings › Tools (Gruppe „Services“) je Paket mit Ordner, „Choose folder…“ (Systemdialog), „Use automatic search“ und dem Status der Programme; die Tools-Ansicht im Main-Tab zeigt den gewählten Ordner und führt zur Seite. Auf Settings › TMDB der Abschnitt „Cache and limits“ mit Entwurf und „Save“, damit das Backend nicht jeden Tastendruck prüft.
- **Begründung:**
  - Brief, Abschnitt 2, Punkt 7: Tool-Pfade gehören zu den Einstellungen. Wer MKVToolNix nicht in `tools/` oder im `PATH` hat (z. B. `C:\Program Files\MKVToolNix`), konnte sonst nicht analysieren.
  - Inventar 4.5: Cache-Alter und Anfragebegrenzung waren in der alten App einstellbar.
- **Folgen:**
  - Die Umgebungsvariablen `MUXO_*` bleiben für Entwicklung und Tests; ein gewählter Ordner geht ihnen vor.
  - Der Ausgabeordner bleibt in der Remux-Leiste (D27) und steht nicht zusätzlich in den Einstellungen.
  - Ob der Ordnerdialog unter Linux (Wayland) sauber öffnet, zeigt der Fenstertest; er ist derselbe wie beim Ausgabeordner.
- **Nachtrag 2026-12-07 (Re-Audit, DS B9): Nicht lesbare Einstellungen lehnen Änderungen ab.** Scheiterte `Settings::load` beim Start, nahm Muxo still die Standardwerte im Speicher; jede Änderung meldete Erfolg und war nach dem Schließen weg. Jetzt `Settings::unsaved(reason)` (wie `Library::unsaved`): Standardwerte werden gezeigt, jede Änderung wird abgelehnt mit „Settings are not saved: they could not be read when Muxo started (…). Restart Muxo.“; die Anzeige bleibt beim alten Wert, weil die Setter erst schreiben und dann übernehmen. Gilt auch, wenn die Datenbank gar nicht geöffnet werden kann (dann warnt zusätzlich die Dateiliste). `Settings::in_memory()` bleibt für Tests. Auch das Speichern der Fensterlage beim Schließen scheitert dann; das steht im Log. Test: `unreadable_settings_refuse_changes_instead_of_losing_them` (`core/tests/settings.rs`, mit kaputter Tabelle `settings`).

## D31 – Ausschlüsse beim Einlesen (MVP 7b)

*2026-11-22*

- **Entscheidung:**
  - Zwei Listen in den Einstellungen (Settings › Files › Exclusions): **Ordnernamen** und **Dateinamen**. Ein Eintrag gilt für den ganzen Namen, ohne Groß-/Kleinschreibung; `*` steht für beliebig viele Zeichen, `?` für eines (Entscheidung des Nutzers: Platzhalter statt der regulären Ausdrücke der alten App). Ohne Platzhalter ist ein Eintrag ein genauer Name: „Extras“ trifft nicht „Extras.Collection“ (so auch die alte App seit ihrer Migration der Ordnerliste).
  - **Standard** aus der alten App: Ordner `Extras`, `Sample`, `samples`, `Behind the Scenes`, `Featurettes`, `bonus disc`, `.recyclebin`, `.trashes`; Dateien `*sample*`, `*trailer*`, `*behindthescenes*`, `._*`, `*extras*`. Ohne „Specials“ (Entscheidung des Nutzers: Muxo erkennt Staffel 0 als Specials, D18) und ohne die Endungen anderer Dateien (`.nfo`, `.txt`, Bilder), weil nur Videos eingelesen werden.
  - Die Ausschlüsse gelten nur **innerhalb** hinzugefügter Ordner. Was der Nutzer selbst wählt oder hineinzieht, kommt immer in die Liste, auch ein Ordner namens „Extras“ (seine Unterordner dann nach denselben Regeln). Dateien, die schon in der Liste stehen, bleiben.
  - Die Meldung nach dem Hinzufügen nennt, wie viele Dateien und Ordner ausgelassen wurden („Left out by the exclusions: 2 files and 1 folder.“). Ein ausgelassener Ordner wird nicht betreten, seine Dateien werden also nicht gezählt; eine Datei, die zugleich selbst gewählt wurde, zählt als hinzugefügt.
  - Speichern in `settings` (Schlüssel `exclusions`), bei jeder Änderung einer Liste; Einträge werden getrimmt, leere und doppelte (ohne Groß-/Kleinschreibung) fallen weg, Einträge mit `/` oder `\` oder über 200 Zeichen werden abgelehnt. Unlesbare gespeicherte Listen gelten als Standard.
- **Begründung:**
  - Inventar 1.2; Laufwerke mit Filmen enthalten oft Extras, Samples und Trailer, die nicht bearbeitet werden sollen.
  - Platzhalter versteht man ohne Regex-Kenntnisse, sie brauchen keine neue Dependency und gelten für beide Listen gleich.
- **Folgen:** Wer aus der alten App Regex-Muster kennt, muss sie umschreiben (`.*sample.*` → `*sample*`); eine Übernahme alter Einstellungen gibt es nicht.

## D32 – Darstellung: Farbschema, Fenster, entfernte Spuren, Tastenkürzel (MVP 7c)

*2026-11-22*

- **Entscheidung:**
  - **Farbschema** System, Light oder Dark (Standard System, wie bisher), gespeichert in `settings` (Schlüssel `appearance`). Die Seite schaltet die Klasse `dark`; das Backend gibt der Titelleiste dasselbe Schema (`set_theme`, bei System keins). Für den ersten Anstrich merkt sich die Seite das letzte Schema in `localStorage` (nur gegen ein Aufblitzen); maßgeblich ist der Wert aus dem Backend.
  - **Fenster:** Größe, Position und „maximiert“ werden beim Schließen gespeichert (Schlüssel `window`) und beim Start wiederhergestellt, wenn noch mindestens 100 × 30 Pixel der oberen Kante auf einem Bildschirm liegen (`WindowState::fits`); sonst gilt die Größe aus `tauri.conf.json`. Das Fenster startet unsichtbar und wird erst danach gezeigt, damit es nicht springt. Ein maximiertes Fenster behält Größe und Ort von vorher, ein minimiertes wird nicht gespeichert. Eigene Umsetzung statt `tauri-plugin-window-state`, weil das Plugin seine Datei außerhalb des portablen Datenordners ablegt.
  - **Entfernte Spuren:** Einstellung „Expanded“ (Standard, wie in der alten App) oder „Collapsed“; die Gruppe „Removed N“ ist ein Knopf (`aria-expanded`), der sie je Datei auf- und zuklappt. Zugeklappte Zeilen fallen aus der Tastaturnavigation.
  - **Tastenkürzel:** eine Liste `src/lib/shortcuts.ts`. Dateiliste und Spurtabelle lesen ihre Tasten daraus (`actionOf`), `aria-keyshortcuts` entsteht aus ihr, und Settings › Keyboard zeigt sie an (Entscheidung des Nutzers: Seite in den Settings). Die Übersicht nennt dazu die Tasten der Felder, Tabs und der TMDB-Suche, die dem üblichen Verhalten solcher Bedienelemente folgen.
  - Neue Settings-Gruppe „App“ mit den Seiten „Appearance“ und „Keyboard“; Änderungen werden sofort gespeichert.
- **Begründung:** Inventar 11.1, 11.4, 3.4 und 11.5.
- **Folgen:**
  - Die Pfeiltasten der Dateiliste wirken jetzt nur ohne Strg/Alt (vorher auch mit), wie in der Liste beschrieben.
  - Ob WebKitGTK unter Linux die Titelleiste mit `set_theme` umfärbt, zeigt der Fenstertest; die Seite selbst schaltet unabhängig davon.
  - Bei Bildschirmen mit verschiedener Skalierung kann ein wiederhergestelltes Fenster etwas anders groß sein; gespeichert wird in physischen Pixeln.
- **Nachtrag 2026-11-24 (Speichern beim Verschieben):** Nur beim Schließen zu speichern reichte nicht: Wird der Prozess hart beendet (Absturz, Task-Manager, `tauri dev` beim Neubau), kommt kein `CloseRequested`, und das Fenster sprang beim nächsten Start an die Stelle des letzten regulären Schließens. Jetzt melden `Moved` und `Resized` des Hauptfensters die Änderung an einen `Coalescer` (D36, Intervall 500 ms). Er speichert bei der ersten Änderung sofort, während des Ziehens höchstens alle 500 ms und den letzten Stand immer. Beim Schließen wird weiter direkt gespeichert. `save_window` fragt das Fenster ab, bevor es das Lock der Einstellungen nimmt: Diese Abfragen warten auf den Hauptthread, und dort warten synchrone Commands auf dasselbe Lock. Aus dem Thread des Coalescers wäre das sonst eine gegenseitige Blockade. Aus demselben Grund nutzt das Schließen nicht `Coalescer::now`.

## D33 – Logdatei, Meldungen, Rückfragen (MVP 7d)

*2026-11-22*

- **Entscheidung:**
  - **Logdatei** `logs/muxo.log` im Datenordner, eine Zeile je Meldung mit UTC-Zeit, Stufe und Quelle. Über das Crate `log` (ohnehin über Tauri im Baum) und einen eigenen kleinen Logger in `core/src/logging.rs`, ohne weitere Dependency. Stufen Error, Warn, Info (Standard), Debug, gespeichert in `settings` (Schlüssel `log_level`) und sofort wirksam. Muxos eigene Meldungen ab der gewählten Stufe, die der Bibliotheken (Tauri, ureq, zbus …) nur ab Warn, damit Debug die Datei nicht mit ihnen füllt. Ab 5 MB wird die Datei nach `muxo.log.1` verschoben (die ältere fällt weg). `crash.log` für Panics bleibt (D20).
  - **Was geloggt wird:** Start und Ende jedes Jobs (Info, Fehler als Warn), die bisherigen `eprintln!`-Meldungen, auf Debug jeder Programmlauf (Programm, Exit-Code, Dauer) und jede TMDB-Anfrage nur mit dem API-Pfad und dem HTTP-Status; nie der Key und nie der Titel (ein Test prüft es).
  - **Meldungen** (Entscheidung des Nutzers „Toasts + Copy“): Was eine Aktion begonnen oder getan hat („Added 3 files.“, „Remuxing 2 files.“), erscheint als Toast unten rechts; eine Info verschwindet nach 6 Sekunden, eine Warnung (etwas übersprungen oder nichts begonnen) bleibt bis zum Schließen und hat „Copy“. Höchstens vier Toasts zugleich. Fehler bleiben an ihrer Stelle (Banner, Hinweise, Job-Fehler) und bekommen „Copy“.
  - **Rückfragen in der App** (Inventar 11.9): schon erfüllt, ohne Code: Quick-Edit, „Reset to defaults“ und das Entfernen (zweimal Entf) fragen in der App; System-Dialoge gibt es nur für die Datei- und Ordnerwahl.
  - Settings › App › Logging mit der Stufe und „Open log folder“.
- **Begründung:** Inventar 11.10, 11.6, 11.9; Fehler sollen sich nachvollziehen und melden lassen.
- **Folgen:**
  - Der Logger startet vor dem Lesen der Einstellungen mit Info und übernimmt dann die gespeicherte Stufe.
  - In Entwicklungs-Builds gehen die Zeilen zusätzlich ins Terminal.
  - Pfade stehen im Log (lokale Datei); wer es weitergibt, sieht sie.

## D34 – Externe Untertitel (MVP 8)

*2026-11-22*

- **Entscheidung:**
  - **Formate** SRT, ASS, SSA und VTT (Entscheidung des Nutzers), wie die alte App bei Dateien neben dem Video; ohne VobSub (`.sub`/`.idx`). Seit D191 auch VobSub über die `.idx`.
  - **Kopie** statt Verweis (Entscheidung des Nutzers): Muxo kopiert jede Datei nach `subtitles/<Videoname, 10 Zeichen>_<8 Hex-Zeichen des Pfad-Hashs>/` im Datenordner. Das Original wird nie geändert; sein Pfad dient nur dazu, dieselbe Datei nicht zweimal hinzuzufügen. „Remove“ an der Spur löscht die Kopie; geht die Datei aus der Liste (auch „Clear done“), geht ihr Ordner mit.
  - **Dateinamen** nach den Regeln der alten App (`sidecar.rs`, ihre 32 Testfälle): Sprache (2–3 Buchstaben, die nächste zur Endung), `forced`, `sdh`/`cc`/`hi` (nie Hindi), „nonHI“/„no-hi“ heben HI auf, „commentary“ überall. Ein Untertitel gehört zu einem Video, wenn sein Name ohne diese Merkmale dem Videonamen gleicht.
  - **Automatisch** (Entscheidung des Nutzers, abschaltbar unter Settings › Files › Adding files, Schlüssel `sidecar_subtitles`): Beim Analysieren eines Videos (Einlesen, Neu-Analysieren, Start) kommen die passenden Dateien daneben dazu, nicht doppelt. Was nicht gelesen werden kann, steht als Hinweis an der Datei.
  - **Spur:** `mkvmerge -J` liest die Kopie (genau eine Untertitelspur); Sprache und Flags kommen aus dem Namen, die Cues zählt Muxo selbst. Jede bekommt eine feste ID ab 1000 (`Track.external`); sie läuft durch dieselben Regeln und Änderungen je Spur wie die eigenen Spuren. Der Fingerabdruck der Änderungen beachtet nur die eigenen Spuren, so bleiben Änderungen beim Hinzufügen und Entfernen. Gespeichert in `library_files.external_subtitles` (Schema v7); `tracks` bleibt bei den eigenen Spuren.
  - **Zeichensatz:** Ohne Angabe liest mkvmerge eine Datei in der Zeichenkodierung des Systems; unter UTF-8 wurden die Umlaute einer Windows-1252-Datei zu Ersatzzeichen (in WSL geprüft). Muxo bestimmt den Zeichensatz beim Hinzufügen (gültiges UTF-8 → `UTF-8`, UTF-16 mit BOM → mkvmerge selbst, sonst `windows-1252`) und gibt ihn immer als `--sub-charset` mit.
  - **Remux:** Jede behaltene externe Spur ist eine weitere Eingabe mit Zeichensatz, Sprache, Name und Flags; `--track-order` gilt über alle Eingaben. Fehlt eine Kopie, steht an der Spur „file not found“, und der Remux der Datei wird mit Grund abgelehnt (Entscheidung des Nutzers), bis sie zurück ist oder entfernt.
  - **Quick-Edit** ist gesperrt, solange eine externe Spur behalten wird („subtitle files are added, which needs a remux“); eine nicht behaltene externe Spur zählt nicht als entfernt.
  - Hinzufügen und Entfernen sind gesperrt, solange die Datei auf einen Remux wartet oder darin ist; beides nimmt „Done“ weg.
- **Begründung:** Brief, Abschnitt 2, Punkt 8; Inventar 7.1, 7.3, 1.9.
- **Folgen:**
  - Andere alte Kodierungen als Windows-1252 (z. B. kyrillisch, polnisch) werden nicht erkannt und falsch gelesen; dafür bräuchte es später eine Wahl je Spur.
  - Der Ordner der Kopien ist nicht einstellbar (anders als `added_subtitles_directory` der alten App).
  - Das Zuordnen zu Staffelfolgen (Inventar 7.2) bleibt „Später“.
- **Nachtrag 2026-12-06 (Re-Audit, DS B4): IDs beim gleichzeitigen Hinzufügen.** Alle Wege (Hinzufügen von Hand, Analyse, „Add as track“ des Exports, SubDL) holen die nächste ID unter der Sperre der Liste, lesen die Kopie ohne Sperre und tragen sie danach ein. Zwei Untertitel derselben Datei, die gleichzeitig gelesen wurden, bekamen so dieselbe ID; `add_external` übersprang den zweiten still, Export und SubDL meldeten trotzdem Erfolg, die Kopie blieb verwaist. Jetzt vergibt `add_external` einer schon vergebenen ID die nächste freie (`id` und `track.id`; der Name der Kopie hängt nicht an der ID). Einen Untertitel, dessen Datei des Nutzers schon hinzugefügt ist, gibt es zurück: Die Aufrufer löschen seine Kopie, „Add subtitle…“ nennt ihn unter „added already“, Export und SubDL scheitern mit „… is added to this file already.“ (`external::refuse_known`). Test: `subtitles_added_at_the_same_time_both_stay` (`core/tests/external.rs`; ohne die neue ID fehlt der zweite Untertitel).

## D35 – UX-Verbesserungen aus dem Audit ta_01

*2026-11-22*

- **Anlass:** Audit `audit/2026-11-22_ta01_ux-flows.md`, Punkte 1, 2, 3 und 5.
- **Entscheidung:**
  - **Nach dem Hinzufügen** (Dialog oder Ziehen) zeigt Muxo die erste neu aufgenommene Datei, wenn nichts ausgewählt ist; `add_paths` gibt sie als `firstAdded` zurück. Ist schon etwas ausgewählt, bleibt die Auswahl, damit Muxo die Arbeit nicht unterbricht.
  - **Ende einer Remux-Charge:** Eine Meldung sagt, wie viele Dateien wohin geschrieben wurden, welche mit welchem Grund fehlschlugen, welche Warnungen haben und wie viele abgebrochen wurden; mit „Open folder“, wenn etwas geschrieben wurde. Mit Fehlern oder Warnungen bleibt sie stehen. Nur für Chargen, die in dieser Sitzung liefen. Quick-Edit bekommt keine Endmeldung (Sekunden, Meldung beim Start).
  - **„Needs review“** umfasst eine behaltene Spur ohne Sprache und einen unsicheren TMDB-Treffer, der nicht von Hand gewählt wurde. Die Dateizeile zeigt „TMDB uncertain“; über der Liste filtert „Needs review · N“ auf diese Dateien; „N need review“ in der Leiste schaltet den Filter ein. Erledigte Fälle verlassen die gefilterte Ansicht von selbst.
  - **Remux-Knopf:** Ist eine einzelne Datei in den Details offen, heißt er „Remux all N ready“, weil er nicht die offene, sondern alle bereiten Dateien nimmt.
- **Begründung:** Jeder Punkt betrifft einen häufigen Durchgang (Einlesen, Prüfen, Remux) und spart einen Klick, ein Suchen oder ein Missverständnis; siehe Audit.
- **Folgen:** Toasts können eine Aktion tragen (`ToastAction`). Übertragen von Spuränderungen auf andere Dateien (Audit-Punkt 4) und die Punkte 6 und 7 sind nicht umgesetzt.

## D36 – Dateiliste gebündelt senden, alte Jobs löschen

*2026-11-23*

- **Anlass:** Audit `audit/2026-11-22_ta07_performance.md`, P1, P2-a und N1. Messung im Fenster mit 451 Dateien: Der Analyse-Job war nach 12,2 s fertig, die Oberfläche hatte den Endstand erst nach 16,3 s.
- **Entscheidung:**
  - **`LibraryChanged` über einen Sammler** (`core/src/coalesce.rs`): Hintergrundarbeit (Analyse, Remux, Quick-Edit, TMDB-Abgleich) meldet eine Änderung nur noch mit `soon()`. Ein Sende-Thread schickt nach einer Ruhephase sofort, danach höchstens alle 150 ms, und am Ende immer den letzten Stand. Commands senden mit `now()` weiter sofort, bevor sie antworten.
  - **Der Stand wird beim Senden gelesen:** Der Sender holt die Liste selbst unter dem Lock, während er die Sende-Sperre hält. Auf einen neueren Stand folgt so nie ein älterer (N1). Die Snapshots, die die Job-Kinds mitgeben, werden nicht mehr gesendet.
  - **Alte Jobs:** Beim Start bleiben die neuesten 200 Jobs (`KEEP_JOBS`) und alle wartenden. Ältere beendete Jobs werden gelöscht, außer ein fehlgeschlagener oder unterbrochener Job, der der neueste seiner Datei bzw. seines Tool-Pakets ist (`subject`): Die Oberfläche zeigt ihn mit „Retry“.
- **Begründung:**
  - Die Webview wertet jedes Event als Skript aus (~15 ms je MB). Bei N Dateien schickte eine Analyse N wachsende Listen, also quadratisch viel. Gebündelt hängt die Zahl der Events von der Dauer ab, nicht von N.
  - Teil-Events (nur geänderte Dateien, P1-b) wären wirksamer, brauchen aber eine zweite Event-Art und Zusammenführen im Frontend. Erst, wenn die Messung nach dieser Änderung noch Bedarf zeigt.
  - Alte Jobs nach Alter statt Anzahl zu löschen könnte einen neueren Job einer Datei entfernen und einen älteren „failed“ stehen lassen; die Oberfläche nimmt den neuesten Job einer Datei als ihren Zustand. Gelöscht werden deshalb immer nur die ältesten.
- **Folgen:**
  - Zwischenstände der Hintergrundarbeit erscheinen bis zu 150 ms später; die Fußzeile „Analysis“ kann um so viel später enden.
  - Fertige Jobs jenseits der neuesten 200 verschwinden aus der Jobliste. „Done“ einer Datei bleibt, es steht in der Liste, nicht im Job.
  - `JobsChanged` sendet weiter bei jedem Fortschrittsschritt alle Jobs; die Tabelle bleibt aber klein.
  - Die Job-Kinds bauen ihren Snapshot weiter unter dem Lock (einige ms je Datei bei großen Listen); ihn wegzulassen ändert die Schnittstelle von vier Kinds und bleibt offen.

## D37 – Ordner-Seitenleiste, Teil 1: Favoriten und Navigation

*2026-11-23*

- **Anlass:** Der Nutzer will Muxo erst benutzen, wenn es kann, was die alte App konnte, und hat dafür die Ordner-Seitenleiste vorgezogen (Inventar 2, im Brief unter „Soll später kommen“). Sie kommt in Teilen: 1 Favoriten und Navigation; 2 Ziehen auf Dateiliste, Datei und Spurtabelle, Kontextmenü; 3 Beobachten, „neu seit dem letzten Besuch“, Status der Dateien, Papierkorb; 4 Archive. Untertitel einer Staffel zuordnen (7.2) ist eigenständig.
- **Entscheidung:**
  - **Favorit plus Pfad darin:** Die Oberfläche nennt einen Ordner nie mit vollem Pfad, nur als Favorit-ID und relativen Pfad. `folders::listing::resolve` lehnt `..`, Wurzel und Laufwerk ab. Links innerhalb eines Favoriten werden verfolgt, wie in der alten App; sie können also aus dem Favoriten führen. Das ist die eigene Ablage des Nutzers.
  - **Favoriten** in der Tabelle `favorite_folders` (eigene Schema-Version): Name, Pfad, Reihenfolge und der zuletzt geöffnete Unterordner (Idee 4). Ist der gemerkte Unterordner weg, öffnet der Favorit oben. Ein Ordner ist nur einmal Favorit (unter Windows ohne Groß-/Kleinschreibung).
  - **Eine Ebene je Aufruf** (`folders::listing::list`): Ordner, Video, Untertitel, Archiv, Sonstiges (Endungen wie `scan` und `sidecar`); Punkt-Dateien, `desktop.ini` und `thumbs.db` fallen weg; Ordner zuerst, dann natürliche Reihenfolge ohne Groß-/Kleinschreibung; höchstens 2000 Einträge.
  - **Kein Einfrieren** (Wunsch des Nutzers): Auflisten, Favorit hinzufügen, „Show in folder“ und „Open“ sind `async`-Commands und berühren die Platte nur im Hintergrund. Beim Lesen ist weder die Favoritenliste noch eine andere Sperre gehalten; ein Test prüft das mit einem hängenden Lesen. `Lister` wartet höchstens 5 s und meldet dann „did not answer“ (`AppError::Io`); ein Ordner, der noch hängt, bekommt keinen zweiten Thread. Im Fenster gewinnt der neueste Klick (`createRequestGate`), eine späte Antwort wird verworfen. Ein Favorit, dessen Laufwerk nicht antwortet, ist markiert, bis er wieder antwortet.
  - **Bedienung** wie in der alten App: Kopf mit Filter nach Art, Sortierung (Name bzw. neueste zuerst nach Änderungszeit), Favorit hinzufügen, Favoriten bearbeiten (umbenennen, verschieben, entfernen); Pfad zum Anklicken, „Hoch“, Namensfilter; Tastatur (Pfeile, Pos1/Ende, Umschalt, Strg+A, Enter, Rücktaste, Esc); Maustasten Zurück/Vor; Breite 220–560 px ziehbar; eingeklappt eine schmale Leiste mit den Kürzeln der Favoriten. Neu: Tippen springt zum Namen (Idee 5), ein wiederholter Buchstabe geht zum nächsten Treffer.
  - **Layout:** Im Main-Tab drei Spalten (Seitenleiste, Dateiliste, Details); Knopf „Folders“ im Kopf; in Settings ausgeblendet. Offen oder eingeklappt, Breite, sichtbare Arten, Sortierung und der zuletzt aktive Favorit stehen in `settings` (`folder_sidebar`).
  - **Neue Abhängigkeit** `@radix-ui/react-dropdown-menu` für das Filter-Menü, als `ui/dropdown-menu.tsx` aus der alten App (ohne Animationsklassen, Muxo hat kein Animations-Plugin). Neu ist dadurch die Lizenz 0BSD (`tslib`), permissiv und mit GPL-3 vereinbar; die übrigen neuen Laufzeitpakete sind MIT. Die Tokens `--chart-1` bis `--chart-5` kommen unverändert aus der alten App (Kennung der Dateiart).
- **Begründung:** Die Seitenleiste ist der Weg der alten App, Dateien und Untertitel aus Download- und Untertitelordnern in die App zu holen. Die Aufteilung hält jeden Plan prüfbar. Favorit plus Pfad statt freier Pfade begrenzt, was die Oberfläche lesen lassen kann. Die Zeitgrenze folgt der alten App (5 s); ohne sie würde ein schlafendes NAS das Fenster sperren.
- **Folgen:**
  - Das JS-Bundle wächst von 440 auf 552 kB (gzip 126 → 163 kB), vor allem durch Radix; Vite warnt ab 500 kB. Das Kontextmenü in Teil 2 nutzt dieselben Pakete.
  - Ein Thread, der an einem schlafenden Laufwerk hängt, endet erst, wenn es antwortet; je Ordner höchstens einer.
  - Liegt der gemerkte Unterordner auf einem schlafenden Laufwerk, versucht Muxo danach den Favoriten selbst; „not reachable“ erscheint dann erst nach etwa 10 s. Das Fenster bleibt bedienbar.
  - Archive werden nur angezeigt (Teil 4), gezogen wird noch nichts (Teil 2). Kennzeichen für Sprache, forced und HI bei Untertiteln fehlen noch.
- **Nachtrag 2026-11-23 (erster Anstrich):** Nach einem Neustart zeigte das Fenster die Leiste erst eingeklappt und klappte sie einen Moment später auf, weil der gespeicherte Wert asynchron vom Backend kommt. Wie beim Farbschema (D32) merkt sich die Seite jetzt „offen“ und die Breite in `localStorage` (`muxo-folder-sidebar`, nur für den ersten Anstrich); maßgeblich bleibt der Wert aus dem Backend. Ohne Speicher oder mit ungültigem Wert gilt der Standard. Beim ersten Start nach dem Update ist der Zwischenspeicher noch leer. Die Namen der Favoriten kommen weiter einen Moment später vom Backend; sie werden bewusst nicht zwischengespeichert, damit keine zweite Kopie der Pfade veralten kann.
- **Nachtrag 2026-11-23 (Ein- und Ausklappen links):** Auf Wunsch des Nutzers gibt es den Knopf „Folders“ rechts oben im Kopf nicht mehr. Ein- und ausgeklappt wird an derselben Stelle links: eingeklappt mit „Show folders“ oben in der schmalen Leiste, offen mit „Hide folders“ (`PanelLeftClose`) ganz links im Kopf der Leiste, mit demselben Abstand zum Rand.
- **Nachtrag 2026-11-23 (Kopf bei schmaler Leiste):** Bei 220 px lief der Kopf über, der Stift „Edit favorites“ ragte in die Dateiliste. Der Titel „Folders“ kürzt sich jetzt, die vier Knöpfe rechts sind 28 px groß, der Kopf schneidet ab; „Hide folders“ bleibt 32 px an der Stelle von „Show folders“.
- **Nachtrag 2026-11-23 (Favoriten als Raster):** Auf Wunsch des Nutzers nehmen die Favoriten weniger Höhe ein: ein Raster mit so vielen Kacheln je Zeile, wie zu je mindestens 7,5 rem passen (`repeat(auto-fill, minmax(7.5rem, 1fr))`), also zwei bei der Standardbreite, eine bei der kleinsten (220 px, damit Namen lesbar bleiben), mehr bei breiter Leiste. Feste zwei Spalten wären bei 220 px zu eng. Hinzufügen ist die letzte Kachel „Add folder“ (gestrichelt) statt eines Knopfs im Kopf, der dadurch einen Knopf weniger hat. Der Bearbeiten-Modus bleibt einspaltig (Namensfelder brauchen die Breite; „hoch/runter“ ist die Leserichtung des Rasters). Ohne Favoriten bleibt der Leerzustand mit „Add folder“.
- **Nachtrag 2026-11-23 (Zurück nach Neustart):** Der Verlauf für die Maustasten Zurück/Vor lebt nur im Speicher. Nach einem Neustart öffnete der Favorit im gemerkten Unterordner, „Zurück“ tat aber nichts. Ist der Verlauf leer (beim Start, nach dem Entfernen des offenen Favoriten), kommen jetzt die Ordner darüber davor (`ancestorPaths`): Startet die App in `movie › Season 1`, führt „Zurück“ zu `movie`, „Vor“ wieder zurück. Der Verlauf selbst wird bewusst nicht gespeichert.

## D38 – Nichts verschiebt sich: Fortschritt unten, Hinweise als Toasts, feste Fußzeile der Liste

*2026-11-23*

- **Anlass:** Wunsch des Nutzers: Beim Hinzufügen, Remuxen und Auswählen sprang die Oberfläche, weil oben Banner und in der Dateiliste Zeilen kamen und gingen. In der alten App stand der Fortschritt in einer Leiste unten, wo sich nichts verschiebt.
- **Entscheidung:**
  - **Laufende Arbeit unten:** Die Leiste unten im Main-Tab zeigt links, was gerade läuft: Remux-Charge („Remuxing 2 of 5 files“), Analyse und TMDB-Abgleich, je mit Spinner, Meldung des Jobs, kurzem Balken und „Cancel“ bzw. „Cancel all“ (`lib/activity.ts`). Ohne laufende Arbeit bleibt der Platz leer. Die Banner „Analysis“, „Remuxing“ und „TMDB lookup“ oben entfallen, ebenso die Messwerte des Machbarkeitstests (D14) in der Leiste und die Zeitmessung dazu.
  - **Hinweise statt Banner:** „Analysis stopped“ (mit Retry), „TMDB lookup stopped“ (mit Retry), „No TMDB key“ (mit „Add a key“) und „Missing tools“ (mit „Show tools“) sind Toasts. Ein Hinweis (`showNotice`) hat kein Zeitlimit und wird von neueren Toasts nie verdrängt. Er schließt sich selbst, sobald sein Grund weg ist; schließt ihn der Nutzer, kommt er erst bei einem neuen Anlass wieder (z. B. dem nächsten fehlgeschlagenen Job). Das ersetzt das Banner aus D29 und das „Dismiss“ für die Sitzung.
  - **Feste Fußzeile der Dateiliste:** immer da, gleich hoch: „420 files · 2 selected · 3 done hidden“, bei Suche „12 of 420 files“, mit Filter „3 need review“; rechts bei Bedarf „Show all“, „Show done“/„Hide done“, „Clear done“. Die Zeilen „Needs review · N“ und „N selected / N of M files“ unter der Suche entfallen (D35, Nachtrag 4b). Der Filter wird über „N need review“ in der Leiste unten eingeschaltet und in der Fußzeile ausgeschaltet.
  - **Unverändert:** Fehler eines Befehls (z. B. Remux nicht gestartet, Liste nicht gespeichert, Regeln nicht lesbar, Jobs nicht verfügbar) bleiben als Banner, wo sie entstehen (D33); sie sind selten und gehören zum gerade Getanen.
- **Begründung:** Eine Oberfläche, die beim Arbeiten springt, lässt Klicks danebengehen. Fortschritt und Zählungen haben deshalb feste Plätze; Hinweise über einen Zustand liegen über dem Inhalt in der Ecke, wo die Toasts schon sind, statt ihn zu schieben. Ein Overlay oben hätte dauerhaft den Kopf der Details verdeckt.
- **Folgen:** Bei 800 px Breite und drei gleichzeitigen Arbeiten wird die Leiste unten eng; die Meldungen kürzen sich, Zähler und „Cancel“ bleiben. Bei schmaler Dateiliste wird der Text der Fußzeile gekürzt (ganzer Text im `title`). Toasts unten rechts können kurz einen Teil der Details verdecken.
- **Nachtrag 2026-11-23 (Strg+A):** Ein Klick ins Leere der Dateiliste gibt ihr den Fokus (`tabIndex` −1, kein Tab-Stopp); Strg+A wählt dort alle gezeigten Dateien, Esc hebt die Auswahl auf, wie auf einer Zeile. Außerhalb von Textfeldern markiert Strg+A keinen Seitentext mehr (`useNoPageSelectAll`, `lib/select-all.ts`); Listen, die Strg+A selbst nutzen (Dateiliste, Seitenleiste), behandeln es vorher.
- **Nachtrag 2026-11-23 (Größe, Klick ins Leere, Review):** Auf Wunsch des Nutzers nennt die Fußzeile die Größe der gezählten Dateien („8 files · 12.4 GB“, bei Suche oder Filter die der gezeigten). Sie kommt aus dem Backend (`LibraryFile.size`, Bytes der letzten Analyse, die schon für den Analyse-Cache gespeichert waren), nicht von einem neuen Lesen der Platte; eine Datei vor ihrer ersten Analyse zählt noch nicht. `LibraryFile` und `LibrarySnapshot` sind dafür nur noch `PartialEq` (Größe als `f64` wie bei `FolderEntry`, kein `u64` in den Bindings). Ein Klick ins Leere der Dateiliste hebt die Mehrfachauswahl auf wie Esc; die offene Datei bleibt. „N need review“ in der Leiste unten fällt weg, weil der Schnellfilter „Review“ (D41) dieselbe Zahl zeigt; dort steht statt des Punkts ein `TriangleAlert`.
- **Nachtrag 2026-11-23 (Seite scrollte):** Unterhalb einer bestimmten Fensterbreite bekam die ganze Seite eine waagerechte Leiste, und deren Höhe ließ sich dann senkrecht scrollen, egal wie hoch das Fenster war. Ursache (im Browser mit nachgebildetem Backend gemessen): die `sr-only`-Texte der Spurtabelle sind absolut positioniert; weil der Scrollbereich `main` nicht positioniert war, bezogen sie sich auf das äußerste App-Element, entkamen dem Scrollbereich und machten die Seite so breit wie die Tabelle (1496 px bei jeder Fensterbreite). `main` ist jetzt `relative`; danach war bei 21 Dateien und vier Breiten (800–1700 px) nichts mehr zu scrollen.

## D39 – Spurtabelle: Flag-Buchstaben, Legende hinter einem Knopf, Stift nur bei Bedarf

*2026-11-23*

- **Anlass:** Wunsch des Nutzers: Die sechs Flag-Spalten waren zu breit, die Legende über der Tabelle nahm Platz, und die Stifte waren zu groß und immer sichtbar.
- **Entscheidung:**
  - **Flag-Spalten** heißen D, F, HI, C, O, E (`FLAGS[…].short` in `lib/track-flags.ts`) statt „Default“, „Forced“, „HI“, „Comm.“, „Orig.“, „Enabled“; der volle Name steht im Tooltip und für Screenreader. Jede Spalte ist `2rem` statt `4.25rem` breit, die Tabelle rund 200 px schmaler. „Changes“ und die Begründungen nennen die Flags weiter ausgeschrieben (`label`).
  - **Legende** hinter dem Knopf „Legend“ neben „Revert all changes“: ein Popover mit den Marken (an, Default-Spur, „set by you“, „VI“), den Flag-Buchstaben (aus derselben Liste wie die Spaltenköpfe), dem Hinweis zum Ändern und den Tasten einer Zeile. Neu dafür `@radix-ui/react-popover` (MIT, keine neue Lizenz) als `ui/popover.tsx` aus der alten App.
  - **Stift** zum Umbenennen: 20 px statt 24 px, Symbol 12 px; sichtbar nur in der aktiven Zeile, beim Darüberfahren und bei Tastaturfokus, wie die Pfeile zum Verschieben. Unsichtbar behält er seinen Platz, damit nichts springt. F2 öffnet das Feld wie bisher.
- **Begründung:** Die Tabelle ist das Wichtigste in den Details; was man nur am Anfang nachschlägt (Legende) oder nur an einer Zeile braucht (Stift), soll keinen dauernden Platz kosten.
- **Folgen:** Wer die Buchstaben nicht kennt, braucht anfangs den Tooltip oder die Legende. Der Stift ist für Mausnutzer erst beim Darüberfahren zu sehen.
- **Nachtrag 2026-11-23 (Codec und Cues unter Type, LANG, Wörter enger):** Auf Wunsch des Nutzers stehen Codec und bei Untertiteln die Cues als zweite Zeile unter der Art in „Type“ (9 rem statt 7,5 rem); die Spalten „Codec“ (10 rem) und „Cues“ (4,5 rem) fallen weg, die Tabelle wird rund 13 rem schmaler, jede Zeile dafür zweizeilig. Das Sprachkürzel ist 12 px statt 11 px; es bleibt niedriger als die 20 px hohe Zeile. Die Wörter der Flags (D42) haben Plätze nach ihrer Breite (2,5–3,5 rem, Abstand 4 px; zusammen 20 rem statt 22,25 rem), gemessen in Segoe UI 11 px mit etwas Luft für breitere Linux-Schriften; ein Versuch mit 2 px Abstand war dem Nutzer zu eng. Gemeint hatte er vor allem die Kästchen der Buchstaben-Ansicht: die sechs Kästchen stehen jetzt in einer Spalte „Flags“ mit eigenem Raster (je 1 rem, 8 px Abstand), 24 px statt 44 px von Kästchen zu Kästchen (Zwischenschritte mit eigenen Spalten von 1,5 und 1,25 rem waren dem Nutzer noch zu weit, weil der Spaltenabstand der Tabelle von 12 px dazwischen lag); der Kopf nutzt dasselbe Raster, der Punkt „set by you“ sitzt dafür auf der Ecke des Kästchens wie bei den Wörtern.
- **Nachtrag 2026-11-23 (Spalten fest, Bezeichnungen der Regeln):** Auf Wunsch des Nutzers ist die Tabelle enger (Abstand 8 statt 12 px; #, Action, ID, Ch. schmaler) und hat eine feste Mindestbreite statt `min-w-max`; vorher richtete sich die Titelspalte nach dem längsten Titel der Datei, sodass die Spalten von Datei zu Datei woanders standen. Lange Titel werden in der Mitte gekürzt. Nach den Flags bleibt 1 rem Luft vor „Changes“ (nur der Spaltenabstand war dem Nutzer zu knapp). Codec und Kanäle stehen nach den Namen der Regeln (D24: „AC3“, „5.1“), wie in den vorgeschlagenen Spurnamen; dafür trägt jede Spur sie im Vorschlag (`TrackProposal.codec`, `.channels`). Der Codec ist der von mkvmerge, nicht der „Commercial Name“ von MediaInfo; eigene Namen wie „Dolby Digital Plus“ gibt man unter Settings › Track names › Codec names ein. Geprüft im Browser mit nachgebildetem Backend und den echten Analysen der Testdateien: bei allen 21 Dateien eine einzige Spaltenanordnung, in Buchstaben- und Wort-Ansicht nichts abgeschnitten außer der dafür gedachten Spalte „Changes“.

## D40 – Originalsprache als Chip, ein Dialog mit Sprachwahl und TMDB-Suche mit Postern

*2026-11-23*

- **Anlass:** Wunsch des Nutzers, wie in der alten App (`video-inspector.tsx`, `language-selection-modal.tsx`): TMDB schlägt die Originalsprache vor; wer sie ändern will, klickt darauf und wählt in einem Dialog. Die Entscheidung „keine Poster“ (D29, 6b) war ihm nicht bewusst; er will sie wie in der alten App.
- **Entscheidung:**
  - **Details:** Statt der Zeilen „Original language“ (mit der Auswahl) und „TMDB“ (mit eingeklappter Suche) eine Zeile: Chip „Original language: EN ▾“ und daneben die Herkunft, wie das Backend sie für den Vorschlag nennt (`originalLanguageReason`, vor der Analyse aus Hand-, Serien- oder TMDB-Wert, `languageSource`); ein unsicherer Treffer in `text-warning` mit Symbol. Die Wiederholung über der Spurtabelle entfällt.
  - **Dialog** (`original-language-dialog.tsx`, `@radix-ui/react-dialog`, MIT, als `ui/dialog.tsx`): „Pick directly“ (bei Episoden „This file / Whole series“, Automatic, Sprachen der Profile, „Other…“) und, für eine Datei, der Abschnitt TMDB (`TmdbSection`): jetziger Treffer mit „Look up again“ und „Not on TMDB“, Suche „Title“/„Year“ (vorausgefüllt), Ergebnisliste mit kleinem Poster, Titel, Jahr, Art, Sprache, Trefferquote; ein Klick übernimmt sofort, rechts eine Vorschau mit großem Poster und „Use“ (ab 1024 px Fensterbreite). Ohne Key „Add a key“. Eine Wahl, die klappt, schließt den Dialog; Fehler bleiben darin.
  - **Mehrfachauswahl:** Chip „Original language of N files: EN / mixed / automatic ▾“ öffnet denselben Dialog nur mit „Pick directly“; ein TMDB-Treffer für mehrere Dateien zugleich passt nicht.
  - **Poster:** `TmdbOption.poster` trägt den Pfad aus TMDBs Antwort, nur in der Form `/name.jpg` (Buchstaben, Ziffern, `._-`; jpg, jpeg, png, webp), sonst nichts (`tmdb::checked_poster`). Das Fenster setzt `https://image.tmdb.org/t/p/` und die Größe davor (w92 Liste, w342 Vorschau) und lädt ohne Referrer. Gespeicherte Treffer bleiben ohne Poster, keine Migration.
- **Begründung:** Ein Ort für die Originalsprache statt zwei Zeilen und einer Wiederholung; die Herkunft steht dabei, wo man sie liest. Poster helfen, gleichnamige Titel auseinanderzuhalten. Nur geprüfte Pfade, damit eine TMDB-Antwort keine fremde Adresse ins Fenster bringt.
- **Folgen:**
  - Für Poster ruft das Fenster selbst TMDBs Bildserver ab; TMDB sieht dabei die IP-Adresse wie bei jeder Anfrage, aber keinen Key und keinen Titel, nur den Bildpfad. Settings › TMDB sagt es unter „What Muxo sends“.
  - Ohne Netz fehlen die Bilder („No image“), alles andere geht.
  - Neue Laufzeit-Abhängigkeit `@radix-ui/react-dialog` (MIT, keine neue Lizenz).

## D41 – Kopf der Dateiliste wie in der alten App: Hinzufügen, Suche, Schnellfilter

*2026-11-23*

- **Anlass:** Wunsch des Nutzers nach der alten App (`main-queue.tsx`): „Add files“ und „Add folder“ in der Spalte der Liste statt rechts oben, dazu die Schnellfilter All / Review / Ready / In place.
- **Entscheidung:**
  - **Kopf der Dateiliste**, drei feste Zeilen: „Add files“ und „Add folder“ (`outline`, je halbe Breite), das Suchfeld, die Filter-Chips. Die obere Leiste behält rechts nur „Tools“.
  - **Schnellfilter** (`lib/file-filter.ts`): Review = `needsReview` (behaltene Spur ohne Sprache oder unsicherer TMDB-Treffer); Ready = analysiert, nichts zu prüfen, nicht erledigt; In place = Quick-Edit kann den Vorschlag schreiben (`quickEditable`); All = alles. Die Zahlen gelten nach Suche und Ausblenden erledigter Dateien, vor dem Filter, wie in der alten App. Der Filter ändert nur die Anzeige, nie, was geremuxt wird.
  - **Ersetzt den Review-Schalter** aus D35/D38: „N need review“ in der Leiste unten schaltet den Chip „Review“ ein, ausgeschaltet wird mit „All“. Die Fußzeile zeigt bei aktivem Filter „3 of 420 files“; ihr „Show all“ entfällt. Leer: „No file matches this filter.“ mit „Show all files“.
- **Begründung:** Hinzufügen gehört zur Liste, in die es geht; die Chips machen die häufigen Sichten mit einem Klick erreichbar und zeigen, wie viele es jeweils sind.
- **Folgen:** Die Chips stehen in einer Zeile ohne Umbruch, damit eine Zahl mit einer Stelle mehr nichts verschiebt; der Punkt bei „Review“ hat immer seinen Platz. Bei der Listenbreite von 320 px ist die Zeile fast voll; sehr große Zahlen können den letzten Chip abschneiden.

## D42 – „was …“ unter dem Titel zum Übernehmen, Flags als Buchstaben oder Wörter

*2026-11-23*

- **Anlass:** Wünsche des Nutzers nach der alten App (`track-row.tsx`, `track-flags-cell.tsx`): Der Titel aus der Datei steht unter dem Titel und lässt sich mit einem Klick übernehmen; die Flags wahlweise wie jetzt als Buchstaben (D39) oder wie in der alten App als Wörter.
- **Entscheidung:**
  - **Titel:** Unterscheidet sich der Titel von dem in der Datei, steht darunter in derselben Spalte `was “…”` in `text-warning` als Knopf; ein Klick setzt den Titel aus der Datei, als wäre er von Hand eingegeben (`editTrack`, `name`). Hat die Datei keinen Titel, steht dort „no title in the file“ ohne Klick. Das kehrt die Anordnung aus dem Fenstertest 3c-2b-1 bewusst um (dort stand „was …“ in derselben Zeile, damit die Zeilen gleich hoch bleiben): Der Nutzer will es wie in der alten App. Die Sprache behält ihr „was …“ in derselben Zeile, ohne Klick (die alte App hatte dort keinen).
  - **Einstellung „Flags“** in Settings › Appearance (`Appearance.flag_style`, `letters` oder `words`, Standard `letters`): `letters` wie D39; `words` eine Spalte „Flags“ mit sechs festen Plätzen (Default, Forced, SDH, Comm., Original, Enabled; `FLAGS[…].word`), je ein Knopf mit dem Wort, eingeschaltet getönt (`border-primary/45 bg-primary/10 text-primary`), „set by you“ als Punkt in der Ecke; ein Flag, das zur Spurart nicht passt, lässt seinen Platz leer. „Enabled“ hat einen eigenen Platz, weil Muxo kein Zeilenmenü hat wie die alte App. Die Legende zeigt die Form, die gilt. Eine gespeicherte Darstellung ohne das Feld liest sich als `letters`; keine Migration.
- **Begründung:** Den Wert aus der Datei zurückzuholen ist mit einem Klick schneller als Tippen. Wörter lesen sich ohne Legende, Buchstaben sparen Platz; der Nutzer will beides.
- **Folgen:** Zeilen mit geändertem Titel sind höher. Mit „Words“ ist die Tabelle wieder breiter (eine Spalte von rund 22 rem statt sechs zu 2 rem).

## D43 – Ordner-Seitenleiste, Teil 2a: aus der Seitenleiste in die App ziehen

*2026-11-23*

- **Anlass:** Wunsch des Nutzers, Ordner, Filme und Untertitel aus der Seitenleiste in die App zu ziehen, „auf die Spuren oder auf die Filme“, wie in der alten App (`lib/app-drag.ts`, `lib/app-drag-source.ts`, `app-drag-preview.tsx`).
- **Entscheidung:**
  - **Mechanik:** Ziehen innerhalb der App mit Pointer-Events statt nativem HTML-Drag-and-Drop, aus der alten App übernommen. Dort ging unter Windows ein nativer Drop verloren, wenn die Maustaste innerhalb von etwa 10–30 ms nach der letzten Bewegung losgelassen wurde; ein `pointerup` hat dieses Fenster nicht. Drops aus dem Dateimanager bleiben nativ (`useFileDrop`, Tauri) und laufen nicht hierüber. Ziele melden sich mit `appDropZoneRef` an; das innerste Ziel unter dem Zeiger bekommt den Drop.
  - **Was sich ziehen lässt:** Ordner, Videos und Untertitel (Archive und Sonstiges nicht). Gehört die Zeile zu einer Auswahl mit mehreren Einträgen, wird die ganze Auswahl gezogen, sonst nur die Zeile; höchstens 200 Einträge, darüber eine Warnung. Erst ab 4 px Bewegung wird aus dem Drücken ein Ziehen, so bleiben Klick, Doppelklick und Strg/Umschalt wie bisher. Esc, Fensterwechsel und `pointercancel` brechen ab; der Klick nach dem Loslassen wird geschluckt. Kein Ziehen mit Touch.
  - **Wohin was geht** (`lib/drop-plan.ts`): Videos und Ordner kommen immer in die Dateiliste, egal wo sie landen (wie „Add files“/„Add folder“, mit Ausschlüssen D31 und der ersten neuen Datei D35). Untertitel gehen nur an eine Datei: eine Zeile der Dateiliste oder die offene Datei in den Details mit Spurtabelle, wie „Add subtitle…“ (D34). Auf die Liste als solche oder auf eine Datei, die auf einen Remux wartet oder darin steckt, nimmt nichts Untertitel an; der Cursor zeigt dann „nicht erlaubt“. Ein gemischter Drop teilt sich auf.
  - **Rückmeldung:** Name bzw. „3 subtitles“ neben dem Zeiger, Cursor `grabbing` bzw. `not-allowed`, ein gestrichelter Rahmen um das Ziel: die Dateizeile bzw. die Details, wenn Untertitel dorthin gehen, sonst die Liste.
- **Begründung:** Verhalten und Mechanik der alten App sind erprobt; die Regeln stehen in einer reinen Funktion und sind getestet (`drop-plan.test.ts`).
- **Folgen:** Ohne Maus gibt es noch keinen Weg, einen Untertitel aus der Seitenleiste einer Datei zu geben; Kontextmenü und Alt+Enter kommen in Teil 2b.

## D44 – Ordner-Seitenleiste, Teil 2b: Kontextmenü, Hinzufügen ohne Ziehen, passende Untertitel

*2026-11-23*

- **Anlass:** Rest von Teil 2 (D37): das Kontextmenü und Alt+Enter der alten App (`folder-sidebar.tsx`, `entry-display.ts`, `shared/subtitle-video-match.ts`) sowie die Ideen 2 und 3 aus der Planung von Teil 1 (passende Untertitel hervorheben; Hinzufügen per Doppelklick/Enter und „Add this folder“), die die alte App nicht hatte.
- **Entscheidung:**
  - **Kontextmenü** (`@radix-ui/react-context-menu`, `ui/context-menu.tsx`): Rechtsklick, Menütaste oder Umschalt+F10 auf einen Eintrag; ein Rechtsklick außerhalb der Auswahl wählt nur diese Zeile. Einträge: bei Untertiteln „Add to ‹offene Datei›“ (Alt+Enter) und „Add to file ▸“ mit allen Dateien der Liste, die passende oben mit „Suggested“, Dateien im Remux gesperrt; bei Videos und Ordnern „Add to list“; immer „Show in folder“ (nur bei einem Eintrag) und „Copy path(s)“. Der Papierkorb bleibt in Teil 3.
  - **Ohne Ziehen hinzufügen:** Enter oder Doppelklick auf ein Video fügt es hinzu, bei einer Auswahl alle ausgewählten Videos; Enter auf einen Ordner öffnet ihn wie bisher. **Alt+Enter** gibt die ausgewählten Untertitel an die Datei, die rechts offen ist (wie in der alten App); ist keine einzelne Datei offen oder steckt sie im Remux, sagt ein Toast warum. „Add this folder“ (`ListPlus`) in der Fußzeile fügt den aktuellen Ordner mit Unterordnern hinzu, wie „Add folder“. Dafür liefert die Auflistung den Pfad des Ordners (`Listing.path`, `FavoriteListing.path`). Settings › Keyboard nennt jetzt alle Tasten der Seitenleiste.
  - **Kennzeichen:** Die Auflistung gibt Untertiteln die Kennzeichen ihres Namens mit (`FolderEntry.subtitle`, aus `sidecar::read_name`, also derselbe Parser wie beim Hinzufügen, D34). Die Zeile zeigt höchstens drei Chips (`EN`, `forced`, `HI`, `comm.`), der Rest steht im Tooltip.
  - **Passende Untertitel:** `sidecar::sure_videos` (aus `findConfidentVideoForSubtitle` übernommen, mit dessen Testfällen) nennt je Untertitel die eine Datei der Liste, zu der er sicher gehört: gleiche Staffel und Folge (`series::detect`), sonst gleicher Name oder einer beginnt mit dem anderen, je mindestens 6 Buchstaben/Ziffern; passen mehrere, keine. Ein Command `suggest_videos` rechnet nur mit Namen; die Seitenleiste fragt neu, wenn sich Ordner oder Liste ändern (neueste Antwort gewinnt). Untertitel, die zur offenen Datei passen, bekommen den Chip „fits“ mit Tooltip; im Untermenü steht die passende Datei oben.
- **Begründung:** Ziehen allein reicht nicht für die Tastatur und ist bei langen Listen mühsam. Die Zuordnung ist streng, weil ein falscher Vorschlag schlimmer ist als keiner (wie in der alten App). Die Regeln stehen im Backend, damit es nur einen Namensparser gibt.
- **Folgen:** Die Zuordnung braucht vor SxxEyy einen Seriennamen („S01E02.de.srt“ allein zählt nicht als Folge). Das Untermenü „Add to file ▸“ listet bei vielen Dateien lang, es scrollt. Neue Abhängigkeit `@radix-ui/react-context-menu` 2.4.1 (MIT), nutzt dasselbe `@radix-ui/react-menu` wie das Dropdown-Menü.

## D45 – Eine Liste „Subtitle formats“ (gitrys/muxo#26)

*2026-11-23*

- **Anlass:** Format-Priorität und Formatnamen (D25, D26) waren zwei getrennte Abschnitte, obwohl sie nur gemeinsam wirkten: die Namen übersetzten mkvmerges Codec in einen Schlüssel, die Priorität ordnete diese Schlüssel. Die Tabelle zeigte bei Untertiteln trotzdem mkvmerges Rohnamen. Der Nutzer wollte, dass die Tabelle das Format zeigt, und Ticket #26 umgesetzt.
- **Entscheidung:**
  - `SubtitleDuplicates.formats` ist eine geordnete Liste „mkvmerge-Codec → Format“; die Reihenfolge ist der Rang (`rank`). Teilen sich mehrere Codecs ein Format (SubStationAlpha und ASS → ASS), zählt die oberste Zeile mit diesem Format; der Editor nennt solche Formate in einem Hinweis. Nicht gelistete Codecs behalten mkvmerges Namen und kommen nach allen gelisteten; unter ihnen bleibt der erste in der Datei. `format_priority` gibt es nicht mehr.
  - **Gespeicherte Regeln** aus der Zeit davor werden beim Lesen umgebaut (`rules::migrate_stored`): die Zeilen folgen dem alten Rang ihres Formats, nicht gerankte kommen danach in alter Reihenfolge. Ränge, zu denen kein Codec führte (in den alten Standards „SSA“, weil mkvmerge SSA als „SubStationAlpha“ meldet), hatten keine Wirkung und fallen weg. Eine kleine Änderung: Formate, die vorher keinen Rang hatten und deshalb gleich zählten, haben jetzt den Rang ihrer Zeile. Gespeichert wird die neue Form beim nächsten „Save rules“.
  - **Tabelle:** Untertitel zeigen unter „Type“ das Format („SRT“, „PGS“, D39); mkvmerges Name steht im Tooltip. Audio und Video bleiben bei den Codec-Namen (D24).
  - **Editor:** Settings › Duplicates and dubs hat statt „Format priority“ und „Format names“ den Abschnitt „Subtitle formats“: Rang, Codec → Format, hoch/runter, entfernen, „Add format“, „Reset“ (`PairTable` mit `ranked`).
- **Begründung:** Eine Liste ist leichter zu verstehen als ein Schlüssel, der in zwei Abschnitten zusammenpassen muss; das Format ist zudem der Name, unter dem man Untertitel kennt.
- **Folgen:** Punkt 3 aus #26 (Hinweis, wenn eine Analyse einen Untertitel-Codec ohne Format findet) kommt mit der Liste der gesehenen Werte ohne Namen (D46).

## D46 – Gesehen, aber ohne Namen: Kanäle, Codecs und Untertitel-Formate

*2026-11-23*

- **Anlass:** Wunsch des Nutzers: sehen, welche Kanalzahlen und Codecs in seinen Dateien vorkamen, aber in den Namenstabellen fehlen, mit der Zahl der Dateien; und ein Hinweis, wenn eine Analyse eine neue Kanalzahl ohne Namen findet. Punkt 3 aus #26 (neuer Untertitel-Codec ohne Format) gehört dazu.
- **Entscheidung:**
  - **Gemerkt wird alles, was je analysiert wurde** (Wahl des Nutzers, nicht nur die aktuelle Liste): Tabelle `seen_track_values` (eigene Schema-Version, `core/src/seen.rs`) mit Art (Kanalzahl einer Audiospur oder Codec), Spurart, Wert und Datei-Pfad. Jede Analyse ersetzt die Werte ihres Pfads; gezählt wird je Pfad, eine neue Analyse oder dieselbe Datei noch einmal zählt also nicht doppelt, eine Kopie unter anderem Pfad (etwa die geremuxte Ausgabe) zählt extra. Die Einträge bleiben nach „Remove from list“. Beim Start werden schon analysierte Dateien ohne Hinweis nachgetragen. Ohne Datenbank gibt es keine Liste.
  - **Einstellungen:** Rechts neben Channel names, Codec names (Audio und Video) und Subtitle formats steht „Seen without a name“: je Wert „in N files“ und „+“, das eine Zeile mit dem Wert anlegt (der Name wird eingetragen). Ob ein Wert benannt ist, entscheidet der Entwurf im Editor, eine angelegte Zeile nimmt ihn also sofort aus der Liste. „Forget…“ fragt in der Zeile nach und leert alle Listen.
  - **Hinweis:** Findet eine Analyse eine Kanalzahl ohne Kanal-Namen oder einen Untertitel-Codec ohne Format, die vorher in keiner Datei vorkam, erscheint ein Hinweis (D38) mit „Add names“; der Knopf öffnet Settings an der Tabelle (zuerst Channel names, sonst Subtitle formats; `SettingsSection id`, Sprung in `SettingsView`) und quittiert den Hinweis. Werte, die durch gespeicherte Regeln einen Namen bekommen, fallen aus dem Hinweis. Audio- und Video-Codecs ohne Namen stehen nur in der Liste, ohne Hinweis (Vorschlag, vom Nutzer nicht verlangt).
- **Begründung:** Fehlende Zuordnungen fielen bisher erst in fertigen Spurnamen auf („14 ch“). Nur Neues zu melden hält den Hinweis selten; alles Weitere steht dauerhaft in der Liste.
- **Folgen:** Ein von Hand geschlossener Hinweis kommt erst mit einem weiteren neuen Wert wieder (D38) und nennt dann alle noch nicht quittierten. Die Tabelle wächst mit jeder Datei um wenige kleine Zeilen. Geprüft im Browser mit nachgebildetem Backend und den echten Analysen der Testdateien: Hinweis, Sprung zur Tabelle, „+“, Rang und Hinweis bei doppeltem Format, „Forget…“, kein Überstand bei 1000 und 1400 px.

## D47 – Keine eigenen Tasten in der Spurtabelle

*2026-11-23*

- **Anlass:** Der Nutzer braucht die Tastensteuerung der Spurtabelle nicht („brauch ich nicht, tastatursteuerung kann raus / auch aus der tabelle / auch aus der legende“) und hat AGENTS.md dafür freigegeben. Gefragt nach dem Umfang: nur die Spurtabelle; Dateiliste und Seitenleiste behalten ihre Kürzel, auch Strg+A und Entf (zweimal) in der Dateiliste.
- **Entscheidung:** Die Spurtabelle verliert ↑/↓, Pos1/Ende, Leertaste, F2, Strg+L, Alt+↑/↓ und Enter („Why“) sowie das Modell „eine Zeile ist der Tab-Stopp“ (D23, D39): Zeilen sind nicht mehr fokussierbar, Tab erreicht alle Bedienelemente der Reihe nach, auch die Verschieben-Pfeile, die vorher nur per Alt+↑/↓ erreichbar waren. Enter/Esc in Feldern bleiben (Grundbedienbarkeit); danach geht der Fokus auf den Öffner des Felds zurück statt auf die Zeile. `lib/track-keys.ts` und `TRACK_ROW_SHORTCUTS` entfallen, ebenso der Tasten-Satz der Legende und der Abschnitt „Track table“ in Settings › Keyboard. AGENTS.md Teil B, Abschnitt 11 sagt das jetzt so.
- **Begründung:** Was niemand nutzt, macht die Tabelle nur schwerer zu verstehen (Tooltips mit Tasten, eigene Fokuslogik).
- **Folgen:** Eine Datei mit vielen Spuren hat viele Tab-Stopps (bei 251 Spuren weit zu tabben); mit der Maus ändert sich nichts.

## D48 – Dialog „Original language“ neu: feste Größe, Sprachen der Profile, TMDB-Tabelle

*2026-11-23*

- **Anlass:** Der Dialog öffnete klein und wurde groß, sobald die TMDB-Ergebnisse mit Poster kamen. Der Nutzer wollte ihn von Anfang an in voller Größe und im Aufbau der alten App: oben, was gerade gilt; Pillen in der Reihenfolge seiner Profile statt „Automatic“ und Codes aus den Tonspuren; eine Tabelle mit Titel, Jahr, Typ, Sprache und Match; rechts Poster mit Jahr, Typ, TMDB-ID und Originalsprache. Mockup abgestimmt, dazu „Undo“ statt „Automatic“, „This file / Whole series“ im Kopf, bei mehreren Dateien nur „Pick directly“. Keine eigenen Tasten (D47).
- **Entscheidung:**
  - **Feste Größe:** Für eine Datei `h-[42rem] w-[60rem]` (vom Fenster begrenzt); die Vorschau rechts ist von Anfang an da (Platzhalter), die Tabelle scrollt in sich. Unter `lg` fällt die Vorschau weg wie bisher.
  - **Kopf:** Datei-Chip, bei Folgen „This file / Whole series“, Chip „Now: … · Herkunft“ (`languageSource`), „Undo“ solange die Sprache (für Datei bzw. Serie) von Hand gesetzt ist; „Undo“ macht sie wieder automatisch und lässt den Dialog offen.
  - **Pick directly:** die Originalsprachen der gespeicherten Profile in Profil-Reihenfolge, je einmal (`profileLanguages`), mit englischem Namen; die geltende ist markiert. „Other language“ sucht in allen Sprachen mit zweistelligem Code nach Name oder Code (Backend `all_languages` aus `isolang`, einmal je Start geholt); Enter nimmt den ersten Treffer, sonst den Text als Code, den das Backend prüft. Die Vorschläge aus den Tonspuren (`choicesForFile`) und „Automatic“ entfallen.
  - **TMDB:** Suche, Filter All/Movies/Series mit Anzahl, Sortierung Best match/Newest/Title (`shownResults`), Tabelle mit Poster, Titel und TMDB-ID, Jahr, Typ, Sprache (Code und Name), Match; Klick nimmt. Die Zeile mit dem aktuellen Treffer, „Look up again“ und „Not on TMDB“ steht unter der Tabelle.
  - **Mehrere Dateien:** kompakt (`w-[40rem]`), „N files“, „Now: EN / mixed / automatic“ mit „Undo“, wenn eine von ihnen von Hand gesetzt ist; nur „Pick directly“.
- **Begründung:** Ein Dialog, der beim Laden wächst, verschiebt, wohin man klicken will. Die Sprachen der Profile sind die, für die es Regeln gibt; Namen statt nackter Codes lesen sich schneller.
- **Folgen:** Eine Sprache außerhalb der Profile wählt man über „Other language“. Die Sprachliste kennt nur zweistellige Codes; dreistellige (z. B. `yue`) tippt man als Code. Geprüft im Browser mit nachgebildetem Backend (echte Analysen der Testdateien, nachgebildete TMDB-Treffer mit 1,2 s Verzögerung): gleiche Größe vor und nach der Suche (960 × 672 px bei 1400 × 900), Pillen „EN English“/„DE German“ aus den Standardprofilen, „Other language“ („jap“ → Japanese), Filter, Sortierung, Folge, mehrere Dateien, ohne Key, 1000 × 700 px.

## D49 – Kopf der Details wie in der alten App, Hell/Dunkel-Knopf, kein Rand für die Scrollleiste

*2026-11-23*

- **Anlass:** Wunsch des Nutzers: den Kopf der Details wie in der alten App (Titel, Jahr, Status, Chips für Originalsprache, Spuren und Größe, Pfad darunter), einen Hell/Dunkel-Schalter oben in der Leiste, und weg mit dem schmalen dunklen Streifen am rechten Fensterrand.
- **Entscheidung:**
  - **Streifen:** `html { scrollbar-gutter: stable }` entfällt. Die Regel hielt rechts dauerhaft Platz für eine Scrollleiste frei, damit die Seite beim Öffnen eines Menüs nicht springt. Seit `<main>` `relative` ist, scrollt die Seite selbst nie (nur Bereiche darin); der freie Platz war nur noch ein leerer Streifen, und die Scroll-Sperre von Radix hat ohne Seiten-Scrollleiste nichts zu verschieben.
  - **Hell/Dunkel:** ein Knopf rechts in der Kopfleiste auf jedem Tab. Ein Klick schaltet auf das Gegenteil dessen, was gerade zu sehen ist (bei „System“ nach dem System), und speichert es wie Settings › Appearance; „System“ bleibt dort wählbar. Was zu sehen ist, folgt dem System auch während die App läuft (`useSyncExternalStore` auf die Media-Query).
  - **Titel und Jahr** kommen aus dem Backend (`LibraryFile.title`, `title::heading`), mit denselben Regeln wie die TMDB-Suche; abgeleitet aus dem Namen, nicht gespeichert, wie `series`. Eine Folge behält ihren Dateinamen ohne Jahr, weil der Serienname allein die Folgen nicht unterscheidet (wie in der alten App).
  - **Kopf:** Zeile 1 Titel, Jahr, Status (dieselbe Anzeige wie in der Dateiliste, auch Remux-Zustand); Zeile 2 Chips „Original language“, Videoformat, „N audio · N subtitles“ (behaltene Spuren laut Vorschlag, `keptTracks`) und Größe, danach die Herkunft der Originalsprache; Zeile 3 der Pfad. Die Knöpfe der Datei stehen rechts daneben und brechen um. Die eigene Zeile der Originalsprache (D40) entfällt.
- **Begründung:** Der Titel sagt schneller als der Pfad, welche Datei offen ist; die Chips fassen zusammen, was sonst nur die Tabelle zeigt. Den Titel im Backend zu bilden, hält die Regeln an einer Stelle.
- **Folgen:** Die Größe steht wie in der Fußzeile der Dateiliste mit einer Nachkommastelle („160.9 MB“, alte App: zwei). Vor der Analyse fehlen Spur- und Größen-Chips.
- **Nachtrag: Kopf ohne doppelte Warnungen, Knöpfe in der Titelzeile (2026-11-24):** „TMDB uncertain“ stand dreimal da (Liste, neben dem Titel, Herkunft der Sprache), „language unknown“ ebenso doppelt (neben dem Titel und über der Tabelle). Der Status neben dem Titel zeigt keine Warnungen mehr (`FileStatusLine` mit `quiet`); in den Details stehen sie je einmal, ausführlich: der unsichere TMDB-Treffer neben dem Sprach-Chip, Spuren ohne Sprache über der Tabelle; die Liste behält beide. Die Knöpfe stehen nur noch rechts in der Titelzeile statt als Spalte neben dem ganzen Kopf, die die Chips in einen Umbruch zwang; Chips und Pfad haben die volle Breite.

## D50 – Server: Liste, Online-Status, Wake on LAN (Plan 2a)

*2026-11-23*

- **Anlass:** Wunsch des Nutzers: oben neben „Tools“ ein Knopf für seine Server mit Anzeige online/offline; ein Klick zeigt die Server mit „Send Wake on LAN“ und „Suspend“. Inventar 10.1 und 10.3. Suspend per SSH folgt als Plan 2b.
- **Entscheidung:**
  - **Tabelle `servers`** (eigene Schema-Version, `core/src/servers/`): Name, Adresse (Hostname oder IP), MAC, Broadcast-Adresse, WoL-Port, Prüf-Port, Reihenfolge. Geprüft wird beim Speichern und beim Lesen gleich (`ServerInput::check`); eine Zeile, die die Prüfung nicht besteht, wird beim Lesen mit Log-Eintrag ausgelassen. Die MAC wird als `AA:BB:CC:DD:EE:FF` gespeichert (`:`, `-` oder ohne Trenner werden angenommen). Die Spalten für SSH (Benutzer, Port, Fingerabdruck) kommen mit 2b als eigener Migrationsschritt, nicht schon leer jetzt.
  - **Wake on LAN:** Magic Packet (6 × `FF`, 16 × MAC) per UDP an Broadcast-Adresse und WoL-Port (Standard `255.255.255.255`, 9), mit der Standardbibliothek, ohne Sonderrechte. Erfolg heißt nur: das Paket hat den Rechner verlassen.
  - **Online:** Ein Thread im Backend (`ServerMonitor`) baut alle 15 s eine TCP-Verbindung zum Prüf-Port jedes Servers auf (2 s Zeitlimit, alle Server gleichzeitig), nach Wake on LAN drei Minuten lang alle 3 s, nach Anlegen, Ändern oder Löschen sofort. Zustände „checking“ (noch nicht oder mit alter Adresse geprüft), „online“, „offline“. Änderungen gehen als Event `ServerStatusChanged` ans Fenster. Port statt Ping, weil Ping unter Linux Sonderrechte braucht.
  - **Oberfläche:** Settings › Services › Servers (Liste, Formular, Löschen mit Rückfrage) und der Server-Knopf in der Kopfleiste auf jedem Tab (Punkt für alle zusammen, Menü je Server). „Suspend“ steht schon im Menü, gesperrt mit „not set up yet“, bis 2b es einrichtet.
- **Begründung:** Das Backend besitzt Liste und Status, die Oberfläche zeigt nur. Ein TCP-Port sagt auch, ob der Dienst bereit ist, den man braucht (SSH, Dateifreigabe).
- **Folgen:** Ob ein Server wirklich aufwacht (WoL im BIOS, Router), lässt sich nur am echten Gerät prüfen. Geprüft: Tests gegen echte Datenbank und echte lokale Sockets (UDP-Empfänger, offener und geschlossener TCP-Port, Monitor meldet Änderung); im Browser mit nachgebildetem Backend Anlegen (auch falsche MAC), Ändern mit Esc, Löschen, Menü mit einem und zwei Servern, Hinweis nach Wake on LAN.
- **Nachtrag: Wake on LAN über den richtigen Adapter (2026-11-24):** Beim Nutzer kam das Paket nicht an, obwohl Muxo es laut Log an 255.255.255.255:9 schickte; ein anderes Skript weckte den Server. Ursache: Der Rechner hat acht IPv4-Adapter (Ethernet, WLAN, zwei VPN, WSL/Hyper-V), und für 255.255.255.255 wählt Windows „vEthernet (Default Switch)“ (geprüft mit `Find-NetRoute`), das Paket blieb im virtuellen Netz. Jetzt fragt Muxo vor dem Senden die Routing-Tabelle, über welche eigene Adresse der Server erreichbar ist (UDP-`connect` ohne zu senden, `wol::local_address_toward`), bindet den Socket an diese Adresse und sendet von dort; ohne Route oder Namensauflösung wie bisher. Das Log nennt die Absenderadresse. `wake_server` läuft deshalb im Hintergrund-Thread (Namensauflösung). Im Formular rät der Hinweis bei mehreren Adaptern zur Broadcast-Adresse des eigenen Netzes (z. B. 192.168.178.255). Dass Windows einen Broadcast über den Adapter der gebundenen Adresse schickt, ist am echten Server zu bestätigen. Tests: Absender des Pakets ist die Adresse Richtung Server, Route zu 127.0.0.1, unauflösbarer Name.

## D51 – Suspend per SSH: eigener Schlüssel, Passwort nur einmal (Plan 2b-1, Backend)

*2026-11-24*

- **Anlass:** Wunsch des Nutzers: Server per Klick in den Ruhezustand schicken, „nach einmaligem Eintragen passt es“, keine erneute Frage nach Benutzer und Passwort. Entscheidungen aus der Nebensitzung (eigener Schlüssel, polkit, Anleitung in der App). Inventar 10.2 und 10.4.
- **Entscheidung:**
  - **Abhängigkeiten:** `russh` 0.65 (Apache-2.0, reines Rust) ohne Standard-Features, nur mit `ring`: kein `aws-lc-rs` (C-Bibliothek, braucht CMake und NASM), kein `rsa` (RUSTSEC-2023-0071). `ring` und `tokio` kamen schon über rustls und Tauri mit, `rand` 0.10 über russh. Je SSH-Aktion eine kleine tokio-Laufzeit, damit `core` blockierend bleibt und ohne Tauri auskommt.
  - **Einrichten:** Muxo erzeugt einen ed25519-Schlüssel (Kommentar `muxo-server-<id>`), legt ihn zuerst in den Schlüsselbund (ohne Schlüsselbund wird nichts am Server geändert), fragt den Server nach seinen Anmeldemethoden (Anmeldung „none“), meldet sich mit dem Passwort an (`password` oder `keyboard-interactive`) und hängt `restrict,command="systemctl suspend" ssh-ed25519 … muxo-server-<id>` an `~/.ssh/authorized_keys`, nur wenn die Zeile fehlt (POSIX sh, `umask 077`). Danach meldet es sich zur Probe mit dem neuen Schlüssel an; erst dann gilt der Server als eingerichtet. Scheitert etwas, wird der Schlüssel wieder aus dem Schlüsselbund gelöscht. Das Passwort wird nie gespeichert oder geloggt.
  - **Suspend über:** polkit (Standard, `systemctl suspend`) oder sudo (`sudo -n systemctl suspend`), je Server. Muxo schreibt keine Regeln auf den Server; die Anleitung dafür kommt mit 2b-2.
  - **Host-Schlüssel:** beim ersten Kontakt gemerkt (`host_key`, OpenSSH-Format), danach nur derselbe angenommen; ein anderer bricht mit Warnung und beiden Fingerabdrücken ab. Seit D250 bestätigt der Nutzer ihn vorher. Ändern sich Adresse, SSH-Benutzer, SSH-Port oder „Suspend über“, ist die Einrichtung hinfällig: `ssh_ready` und `host_key` werden gelöscht, der Schlüssel aus dem Schlüsselbund auch. Beim Löschen eines Servers ebenso.
  - **Test** meldet sich nur an und trennt: Der Schlüssel darf nur Suspend, jeder Befehl würde den Server schlafen legen. Ob die polkit-Regel greift, zeigt nur ein Suspend.
  - **Suspend:** Exit 0 = bestätigt; endet die Verbindung ohne Antwort, gilt das als „Verbindung verloren“ (der Server schläft meist sofort ein), die Online-Prüfung sagt es sicher. Ein Fehler nennt die Ausgabe des Servers und bei „Interactive authentication required“ bzw. „a password is required“ den fehlenden Schritt.
  - **Datenbank:** Schritt 2 der Tabelle `servers`: `ssh_user`, `ssh_port`, `suspend_via`, `host_key`, `ssh_set_up_at`. Benutzernamen nur aus Buchstaben, Ziffern, `_`, `-`, `.` (gehen in Shell-Befehle und Regeln).
  - **Schlüsselbund:** `KeyringStore` hat jetzt benannte Einträge (`tmdb-api-key`, `ssh-key-server-<id>`), `SecretVault` liefert sie (Attrappe in Tests).
- **Begründung:** Ein eigener, eingeschränkter Schlüssel statt eines gespeicherten Passworts: Liegt er offen, kann er nur den Server schlafen legen. „Trust on first use“ wie OpenSSH, statt die Prüfung abzuschalten wie die alte App.
- **Folgen:** Zeilen früherer Einrichtungen bleiben auf dem Server, bis man sie entfernt (sie dürfen nur Suspend). Nur RSA-Host-Schlüssel ohne ed25519/ECDSA werden nicht angenommen (ohne `rsa`-Feature); OpenSSH bietet seit Jahren ed25519. Getestet gegen einen echten SSH-Server im Test (russh-Server auf 127.0.0.1): Passwort und keyboard-interactive, falsches Passwort, Server ohne Passwort-Anmeldung, kein Schlüsselbund, eingeschränkte Zeile, Anmeldung mit Schlüssel, geänderter Host-Schlüssel, Suspend bestätigt/abgelehnt/Verbindung weg, Zurücksetzen; dazu Migration und das Hinfälligwerden der Einrichtung. Ein echter Server bleibt dem manuellen Test (2b-2).
- **Nachtrag 2b-2 (Oberfläche, 2026-11-24):**
  - **Settings › Servers:** Formular mit „SSH user“, „SSH“-Port und polkit/sudo; je Server darunter Status („Ready“/„Not set up“), „Set up…“ (Passwortfeld, einmal), „Test“, „Reset“ mit Rückfrage und die aufklappbare Anleitung (`lib/ssh-guide.ts`): systemd prüfen, polkit-Regel (`login1.suspend` und `login1.suspend-multiple-sessions`, nur für den Benutzer) bzw. sudoers-Regel mit `visudo -cf`, auf dem Server testen, „Set up…“, „Test“ – jeder Befehl mit „Copy“ und eingesetztem Benutzer.
  - **Ohne Passwort-Anmeldung:** „Show the line“ legt den Schlüssel an (Schlüsselbund) und zeigt die authorized_keys-Zeile; „Check“ meldet sich damit an, merkt sich den Host-Schlüssel und macht den Server bereit (`ssh::key_line`, `ssh::confirm`). „Set up…“ nimmt einen schon gezeigten Schlüssel weiter, damit eine verteilte Zeile gültig bleibt. Dazu der Befehl, der Muxos Zeile wieder entfernt (`sed -i '/ muxo-server-<id>$/d'`; seit D228 nur Zeilen, die mit `restrict,command=` beginnen).
  - **Server-Knopf:** „Suspend“ aktiv, wenn eingerichtet und online; feuert sofort. Nur wenn Remux- oder Quick-Edit-Jobs warten oder laufen, fragt ein Dialog („Suspend anyway“). Ob sie auf genau diesen Server schreiben, prüft Muxo nicht: bei verbundenen Laufwerken (Windows) oder Mounts (Linux) ist das nicht verlässlich zu erkennen. Ergebnis als Toast: „NAS is going to sleep.“, bei abgerissener Verbindung „Suspend sent …“, eine Ablehnung als Warnung mit dem fehlenden Schritt.
  - Geprüft im Browser mit nachgebildetem Backend: SSH-Benutzer eintragen, falsches und richtiges Passwort, Test, Anleitung, Suspend ohne und mit laufendem Remux (Dialog), Reset, Zeile zeigen und „Check“. Der echte Server bleibt dem manuellen Test.
- **Nachtrag: Anleitung immer sichtbar (2026-11-24):** Wunsch des Nutzers: die Anleitung von Anfang an sehen, nicht erst nach Eintragen eines SSH-Benutzers und Klick auf „Guide“. Settings › Servers ist jetzt zweispaltig (ab `xl`, darunter untereinander; die Seite darf dafür `80rem` breit werden): rechts „Suspend by SSH – setup guide“ für den gewählten Server (Standard der erste, Wahl per Klick auf die Namensfläche der Zeile). Oben zwei Sätze zu polkit (empfohlen) und sudo und welchen Weg der Server nutzt; die Befehle folgen ihm. Ohne SSH-Benutzer stehen `<user>` in den Befehlen und ein Hinweis darüber, ohne Server „Add a server first“. Der Knopf „Guide“ entfällt; Status, „Set up…“, „Test“ und „Reset“ bleiben in der Zeile. Geprüft im Browser mit nachgebildetem Backend bei 1400 × 900 (zwei Spalten, Wechsel zwischen polkit- und sudo-Server), 1000 × 700 (untereinander, keine waagerechte Überbreite) und ohne Server.
- **Nachtrag: ein Ort für Benutzer und Passwort, Anleitung darunter (2026-11-24):** Der Nutzer fand es unverständlich, den SSH-Benutzer im Formular, das Passwort aber nach dem Speichern unter „Set up…“ einzugeben, und wollte die Anleitung unter der Liste statt rechts daneben. Jetzt hat das Formular „Edit“/„New server“ ein Feld „SSH password“; „Save“ speichert den Server und richtet mit eingegebenem Passwort gleich Suspend ein (bei einem neuen Server mit der ID aus der zurückgegebenen Liste). Scheitert die Einrichtung, ist der Server gespeichert, das Formular bleibt offen (jetzt als „Edit“) und nennt den Grund; ein zweites „Save“ versucht es erneut. Ein Passwort ohne SSH-Benutzer wird vor dem Speichern abgewiesen. „Set up…“ und das Passwortfeld unter der Zeile entfallen; „Test“ und „Reset“ bleiben dort. Die Anleitung steht unter der Liste in voller Breite, die Seite ist wieder so breit wie die anderen (`52rem`); Schritt 4 heißt „Enter the password in Muxo“. Geprüft im Browser mit nachgebildetem Backend: neuer Server mit falschem, dann richtigem Passwort, Hinweis beim Bearbeiten eines eingerichteten Servers, Esc, 1000 × 700.
- **Nachtrag: Login und Erlaubnis getrennt (2026-11-24):** Nach Benutzer, Passwort und Save zeigte die Zeile „Ready“ und „Test“ „Suspend is ready“; der Nutzer hielt sich für fertig, auf dem Server fehlte aber noch die polkit-Regel. „Ready“ hieß nur: Muxo kommt per Schlüssel hinein. Jetzt zwei Zustände: „Login“ (Schlüssel eingerichtet) und „Suspend permission“ (`SuspendPermission`: `unknown`/`ok`/`missing`, Spalte `suspend_permission`, Schritt 3 der Tabelle `servers`). Nur ein Suspend aus Muxo kann die Erlaubnis prüfen (der Schlüssel darf nichts anderes): bestätigt oder abgerissene Verbindung → `ok`; Ablehnung mit „Interactive authentication required“, „access denied“, „a password is required“ oder „not allowed“ → `missing`; andere Fehler (keine Verbindung, Zeitlimit) ändern nichts; Reset und eine hinfällige Einrichtung setzen `unknown`. Nach einem Suspend liest die Oberfläche die Liste neu. „Test“ meldet „Login works …“. Die Anleitung hat drei Teile mit Häkchen (In Muxo / On the server, once / Then: einmal Suspend oben klicken); der systemd-Check wurde ein Halbsatz, „Set up“ und „Test“ als Schritte entfallen; die Wege ohne Passwort-Login und zum Entfernen des Schlüssels sind zugeklappt. Im Menü zeigt Suspend nach einer Ablehnung „permission missing“ und bleibt klickbar. Abgerissene Verbindung gilt als bestätigt: in der Praxis das Einschlafen, die Online-Prüfung zeigt es danach. Tests gegen den Test-SSH-Server (unknown nach Einrichtung, missing nach Ablehnung, ok nach Verbindungsabbruch und Bestätigung, unknown nach Reset und hinfälliger Einrichtung), Migration auf Version 3; im Browser mit nachgebildetem Backend: not checked yet → Ablehnung → missing (Zeile, Menü, Warnung) → Suspend → checked, Anleitung mit Häkchen.
- **Nachtrag 2026-12-06 (Re-Audit, ta01 B3): Die Rückfrage zählt alle schreibenden Jobs.** Sie fragte nur bei wartenden oder laufenden Remuxen und Quick-Edits; seit D167 zählt auch der Audio-Merge (D141, auch „Replace source“ auf dem NAS). Der Export eines Untertitels (D65) zählte weiter nicht: Das NAS schlief ohne Rückfrage ein, und der Export scheiterte. `WorkView::writing` zählt jetzt `WRITING_KINDS` (Remux, Quick-Edit, `audio-merge`, `subtitle-extract`); `WriteKind`, das den Stand je Datei trägt, bekommt den Export nicht, weil er die Datei nicht sperrt. Text: „A job that writes files is …“ bzw. „N jobs that write files are …“, mit den Arten in Klammern. Test: `writing_counts_audio_merges_and_exports` (`core/src/work.rs`).
- **Nachtrag 2026-12-06 (Re-Audit, ta08 B2): Erneutes Einrichten prüft den gemerkten Host-Key.** `set_up` verband sich immer ohne bekannten Schlüssel. Nach der Meldung „host key has changed“ hätte ein erneutes „Save“ mit Passwort dieses Passwort dem fremden Rechner geschickt. Ist ein Host-Key gemerkt, verbindet sich `set_up` jetzt wie Suspend nur mit ihm (`connect_trusted`). Erst „Reset“ oder ein geändertes SSH-Ziel (Adresse, Benutzer, Port, Weg) verwirft ihn; dann gilt wieder Vertrauen beim ersten Kontakt. Ein neu aufgesetzter Server braucht also erst „Reset“; die Meldung sagt das schon. Test: `setting_up_again_sends_no_password_to_a_changed_host` (`core/tests/ssh.rs`, der Test-Server zeichnet dafür die Passwort-Versuche auf).

## D52 – Kontextmenü in der Dateiliste

*2026-11-24*

- **Anlass:** gitrys/muxo#10, Inventar 6.1: Die alte App hatte ein Rechtsklick-Menü an Datei- und Staffelzeilen (`queue-row-menu.tsx`); der Nutzer will Muxo erst nutzen, wenn es der alten App entspricht.
- **Entscheidung:**
  - **Ein Menü für die ganze Liste** wie in der Seitenleiste (D44): ein `ContextMenu` um den Listenbereich, die Zeile über `data-path`, die Kopfzeile über `data-group`. Ziele (`rowMenuTargets`): Rechtsklick auf eine Zeile der Auswahl → die ganze Auswahl; auf eine andere Zeile → nur diese, sie wird ausgewählt (wie im Explorer); auf die Kopfzeile von Filme/Serie/Staffel → alle ihre gezeigten Dateien, die Auswahl bleibt. Die Menütaste/Shift+F10 auf einer Zeile mit Fokus wirkt wie ein Rechtsklick darauf.
  - **Einträge** (`fileMenu`) wie in der alten App, mit Muxos Namen: bei einer Datei „Add subtitle…“, „Show in folder“; dann „Original language…“ (der vorhandene Dialog, für eine Datei mit TMDB, für mehrere kompakt), „Revert all changes“ (nur Dateien mit Änderungen von Hand), „Remux“ (analysierte, nicht gesperrte), „Edit in place“ (Quick-Edit-fähige; sonst gesperrt mit Grund), „Re-analyse“, „Remove from list“ (rot, ohne Rückfrage wie der Knopf in den Details). Jeder Eintrag wirkt auf die Dateien, für die er geht, und nennt deren Anzahl.
  - **Rückfrage vor „Edit in place“** in einem Dialog, wie die alte App (`use-quick-edit-handler.ts`) und D28: es schreibt in die Originaldateien, Revert macht es nicht rückgängig. Abweichung vom Plan, der die Rückfrage nicht nannte.
  - **Dialoge erst nach dem Menü** (`afterMenuCloses`): Öffnet ein Dialog, während das Menü schließt, kann Radix' Seitensperre (`pointer-events: none`) zurückbleiben, wie in der alten App (`menu-wait.ts`).
  - Keine neuen Abhängigkeiten, keine Backend-Änderung; Strg+Enter für Remux nicht ohne Rückfrage (AGENTS.md §11).
- **Begründung:** Dieselben Befehle wie die Knöpfe der Details und der Mehrfachauswahl, nur schneller erreichbar; eine reine Funktion entscheidet, was aktiv ist, damit Menü und Tests übereinstimmen.
- **Folgen:** Geprüft mit Tests (`file-menu.test.ts`: Ziele, aktive Einträge, gesperrte Datei, Grund für Quick-Edit) und im Browser mit nachgebildetem Backend: Zeile außerhalb der Auswahl, Auswahl von zwei Dateien („(2)“), Staffel mit drei Folgen, Sprachdialog öffnen und schließen ohne zurückbleibende Sperre, Rückfrage vor Edit in place. Shift+F10 ließ sich im Browser-Test nur als `contextmenu`-Ereignis auf der Zeile mit Fokus prüfen; eine echte Taste prüft der manuelle Test.

- **Nachtrag (2026-12-06, UI-Audit P10, D3): Einträge als Daten, „⋯“ an Gruppenköpfen.**
  - **Eine Liste:** `fileMenuEntries` in `file-list-menu.tsx` liefert die Einträge als `MenuEntry` (D94), mit Einträgen, Reihenfolge, Zählungen und Sperren wie bisher. „Edit in place“ ohne passende Datei ist mit Grund gesperrt (Tooltip), „Remove from list“ rot. `FileListMenu` (Rechtsklick) zeichnet sie nur noch. Neue Einträge (z. B. Audio sync, P4) stehen damit an einer Stelle.
  - **„⋯“ an den Köpfen in Main:** Movies, Serie und Staffel tragen rechts neben der Zahl ein „⋯“ (`FileMenuButton`) mit demselben Menü wie der Rechtsklick auf den Kopf: auf die gezeigten Dateien, mit „Expand/Collapse all“ und den Staffeleinträgen. Wie der Stift der Spurtabelle (D39) ist es nur beim Darüberfahren, bei Fokus und offen sichtbar und hält seinen Platz. Die Einträge entstehen erst beim Öffnen.
  - **„⋯“ im Kopf der Staffelansicht** (D126), rechts neben Episodes/Bulk edit: dasselbe Menü für alle Folgen der gezeigten Staffel bzw. Serie, ohne „Expand/Collapse all“ (die Ansicht hat eigene Knöpfe für die Folgen). Die Knöpfe „Edit in place“, „Add subtitles…“ und „Search online“ bleiben.
  - Ein Klick im Menü eines Kopfes gilt in der Dateiliste nicht als Klick ins Leere (React lässt ihn durch das Portal bis zur Liste steigen), die Mehrfachauswahl bleibt.
  - Tests: `file-list-menu.test.ts` (Reihenfolge für eine Datei und für einen Kopf, Zählungen, Sperren, Grund bei „Edit in place“). Aussehen und Bedienung: `docs/e2e-pending.md`.

## D53 – Größe und Änderungsübersicht in der Dateiliste

*2026-11-24*

- **Anlass:** gitrys/muxo#9: Die alte App zeigte je Datei die Größe und eine Übersicht der Änderungen („Ready · −6 tracks · 3 renamed“), damit man nicht jede Datei öffnen muss; Muxo zeigte nur „N tracks“.
- **Entscheidung:**
  - **Eine Quelle für die Regeln:** Der Vergleich je Spur (verschoben, Sprache, Name, Flags) steht in `diffOf` (`src/lib/track-changes.ts`); die Spalte „Changes“ (`changesOf`) und die Übersicht (`changeSummary`) nutzen ihn beide, Liste und Tabelle zählen also gleich. Die Spalte zeigt unverändert dasselbe (die vorhandenen Tests laufen unverändert).
  - **Zählung wie in der alten App** (`shared/track-change-summary.ts`): entfernte Spuren der Datei, behaltene hinzugefügte Untertitel („added“, ohne weiteren Vergleich), umbenannte, verschobene (nur unter den behaltenen, `keptPositions`), Spuren mit mindestens einem geänderten Flag, geänderte Sprache. Text: „−2 tracks · +1 added · 3 renamed · 1 moved · 2 flags · 1 language“, ohne Änderungen „no changes“.
  - **Zeile:** „✓ 7 tracks · …“ in der zweiten Zeile, gekürzt mit ganzem Text im Tooltip; „language unknown“ und „TMDB uncertain“ dahinter, nie gekürzt. Remux-Zustände wie bisher. Die Größe rechts in der ersten Zeile, Platz immer reserviert (D38). In den Details-Kopf kommt die Übersicht nicht, dort zeigt die Tabelle die Änderungen je Spur.
  - **Kein „…“-Menü im Listenkopf** (im Issue vorgeschlagen): Anzahl, Gesamtgröße, „Show done“ und „Clear done“ stehen schon in der Fußzeile (D38); auf Wunsch des Nutzers weggelassen.
- **Begründung:** Was eine Datei braucht, sieht man in der Liste; dieselbe Funktion für Liste und Tabelle verhindert widersprüchliche Zahlen.
- **Folgen:** In der 20rem breiten Liste wird die Übersicht bei vielen Änderungen gekürzt (im Browser-Test 9 von 21 Testdateien); der Tooltip zeigt den ganzen Text. Tests: Zählung je Art mit hinzugefügtem Untertitel, keine Übersicht vor der Analyse, „no changes“. Geprüft im Browser mit nachgebildetem Backend (21 Testdateien, Filme und Folgen).
- **Nachtrag: Übersicht wieder raus, Details-Kopf schlanker (2026-11-24):** Der Nutzer fand die Änderungsübersicht in der Liste überladen und braucht sie dort nicht; die zweite Zeile zeigt wieder „N tracks“ und die Warnungen, die Größe rechts bleibt. `changeSummary`/`summaryParts` und ihre Tests sind entfernt; `diffOf` als einzige Stelle der Regeln für die Spalte „Changes“ bleibt. Im Details-Kopf (D49) entfallen „Add subtitle…“ und „Show in folder“ (beide im Kontextmenü der Liste, D52; Untertitel auch per Ziehen, D43); „Re-analyse“ und „Remove from list“ sind Symbol-Knöpfe mit Namen als `aria-label` und Tooltip.
- **Nachtrag: „Changes“ in den Why-Bereich (2026-11-24):** Der Nutzer will eine schmalere Spurtabelle. Die Spalte „Changes“ (16rem) entfällt; die aufgeklappte Zeile zeigt links die Gründe („Why“) und rechts die Änderungen („Changes“, ohne Änderung „No changes“), der Why-Knopf nennt sie im Tooltip. Die Mindestbreite sinkt von 82,25rem auf 65,75rem (Wörter 93,75rem → 77,25rem). In der zugeklappten Zeile bleiben „was …“ bei Sprache und Name und der Schalter „Remove“ sichtbar; Verschiebungen und von der Datei abweichende Flags sieht man nur noch im Tooltip oder aufgeklappt (vom Nutzer so freigegeben, ohne eigene Markierung). `changesOf` und `diffOf` bleiben unverändert.
- **Nachtrag: Änderung und Begründung je Zeile (2026-11-24):** Der Nutzer will links die Änderung und rechts daneben, in derselben Zeile, ihre Begründung statt zweier getrennter Listen. `changeRows` liefert je Wert eine Zeile (Wert, geändert ja/nein, Begründung); `changesOf` (Tooltip) ist ihr geänderter Teil, beide sagen also dasselbe. `reasons()` in `track-table.tsx` entfällt. Die Position hat keine Begründung im Vorschlag; „Moved“ nennt „Set by you“ oder die Sortierregel als festen Text. Als Folgeplan gewünscht: hinter jeder Begründung ein Link zur Einstellung, aus der sie kommt; dafür muss das Backend zu jeder Entscheidung ihre Quelle liefern (Text erraten wäre zerbrechlich).

## D54 – Links von der Begründung zur Einstellung

- **Wunsch des Nutzers:** hinter jeder Begründung im Why-Bereich der Spurtabelle (D53-Nachtrag) ein kleines Link-Symbol, das direkt zur Einstellung führt, die für die Änderung verantwortlich ist.
- **Quelle aus dem Backend, nicht aus dem Text:** Jede Entscheidung trägt neben `reason` ihre `source` (`ReasonSource` in `core/src/proposal.rs`): `Decision.source`, `TextDecision.source`, `keep_source`, `subtitle_kind_source`, dazu `Proposal.profile_index` für „Moved“. Im Frontend aus dem Text zu raten wäre zerbrechlich: jede Umformulierung im Backend hätte die Links still gebrochen. Intern trägt `Why { text, source }` Begründung und Quelle zusammen; die Texte sind unverändert. Vorschläge werden nicht gespeichert, also keine Migration.
- **Zuordnung:** Profil-Slots, Default auf einem Default-Slot, „no default slot“, „Moved“ nach den Regeln → das angewandte Profil (seine Stelle in der Liste; Profile haben keine ID); „no profile applies“ und „unlisted tracks are not removed“ → „All profiles“ (dort steht der Schalter); Schlüsselwörter für Forced/SDH/Commentary und „No forced, SDH or commentary hint“ → Subtitle kinds › Keywords in the title; Cue-Zahl → Forced by cue count; Sprache aus dem Titel → Language correction; Dub → Duplicates › Subtitles for a dub; Formatdubletten → Subtitle formats; Namensvorlagen und „The file name“ → Track names › Video track / Audio tracks / Subtitles; Original-Flag → der Dialog „Original language“ der Datei. Keine Quelle: „Set by you“, Werte aus der Datei, „video tracks are always kept“, „First kept video track“, „Track N is the default …“, „Forced applies to subtitles only“. `src/lib/reason-source.ts` ordnet jeder Quelle Seite, Sprungziel (`SettingsSection id`, Profil `profile-<n>`) und Namen zu; `FileActions.openSetting` öffnet sie wie der Hinweis „Add names“ (D46).
- **Grenze:** Der Link führt zum Abschnitt bzw. Profil, nicht zum einzelnen Slot oder Schlüsselwort. Hat der Nutzer Profile umsortiert und nicht gespeichert, zeigt die Stelle auf den gespeicherten Stand.
- **Nichts springt auf „Track names“:** Der Sprung landete 188 px zu tief, weil die Vorschau oben erst nach dem Sprung vom Backend kam und von 117 auf 305 px wuchs (gemessen; derselbe Fehler traf den Hinweis „Add names“ aus D46). Behoben an der Ursache: `useRules` holt die Vorschau der gespeicherten Regeln beim Start, nach dem Speichern und nach einem Reset vorab (`prefetchNamePreview`), `useNamePreview` zeigt eine bekannte Antwort sofort und beim Tippen die alten Zeilen, bis die neuen da sind (vorher klappte die Liste bei jeder Änderung kurz zusammen). Zusätzlich als Absicherung für Seiten, die künftig nachladen: `keepAtTop` in `settings-view.tsx` hält den angesprungenen Abschnitt bis zu einer Sekunde oben (ResizeObserver auf die Seite) und hört sofort auf, wenn der Nutzer scrollt, tippt oder klickt.
- **Nachtrag: Markierung am Ziel und Weg zurück (2026-11-24):** Auf einer vollen Einstellungsseite fand der Nutzer den angesprungenen Abschnitt nicht sofort, und zurück zur Spur ging es nur über „Main“, mit zugeklappter Zeile (der Main-Inhalt wird beim Tabwechsel ausgebaut; nur die Auswahl liegt in `App`). Jetzt: der Abschnitt trägt 2 s einen Rahmen in der Akzentfarbe (`markLinked`, ein `data-linked`-Attribut, das `SettingsSection` und die Spurzeile per `data-[linked]:` zeichnen). `openSetting` bekommt den Herkunftsort (`ReturnPoint`: Datei, Titel, Spur-ID), `App` merkt ihn sich; „Back to …“ über der Einstellungsseite und die Maustaste Zurück dort (Muster der Seitenleiste, D37; `MOUSE_BACK` jetzt in `src/lib/mouse.ts`) wählen die Datei wieder, `TrackTable` startet mit der Zeile offen (`revealedStart`, auch die Gruppe der entfernten Spuren), scrollt sie mittig und umrandet sie kurz. Ist die Datei nicht mehr in der Liste, geht es nur zurück auf Main. Ein Tabwechsel durch den Nutzer (oder ein Drop) verwirft den Rückweg. Abweichend vom Plan bekommt auch der Sprung über den Hinweis „Add names“ (D46) den Rahmen, weil er denselben Weg (`keepAtTop`) nimmt; einen Zurück-Knopf hat er nicht, weil er nicht von einer Spur kommt. Alt+← gibt es bewusst nicht (neues Tastenkürzel, nicht angefragt).
- **Nachtrag zu D34 und D42, Issue #1 (2026-11-24):** (1) **Alle Spurzeilen gleich hoch** (`h-12`): Der Nutzer will das ausdrücklich; D42 hatte nur Zeilen mit geändertem Titel höher werden lassen. Inzwischen haben ohnehin alle Zeilen zwei Zeilen (Titel und „was …“ bzw. „no title in the file“, Art und Codec), nur eine hinzugefügte Datei brachte eine dritte. (2) **Kanäle unter der Art** („AC3 · 5.1“), die Spalte „Ch.“ entfällt; Mindestbreite 62,25rem (Wörter 73,75rem). (3) **Hinzugefügte Untertitel werden immer behalten** (`propose_with`, nach Regeln und Änderungen): Der Nutzer hat sie bewusst hinzugefügt, wie in der alten App. Vorher liefen sie auch fürs Behalten durch die Regeln (Slots, Dub, Formatdubletten) und kamen per Schalter zurück; jetzt entscheiden die Regeln nur Sprache, Art, Name und Flags, Begründung „Kept: a subtitle file you added“ ohne Link. Statt des Schalters steht ein Mülleimer mit „Added“ (fehlt Muxos Kopie: „Missing“), die dritte Zeile mit Dateiname und × entfällt. Ein früher von Hand gesetztes „Remove“ für eine hinzugefügte Spur zählt nicht mehr. Damit ist Issue #1 erledigt; „was GER“ bei der Sprache bleibt in derselben Zeile.

## D55 – Status in der Ordner-Seitenleiste (Teil 3, Abschnitt 1)

- **Ziel:** In der Seitenleiste sehen, was schon erledigt ist, ohne in die Dateiliste zu wechseln (Issue #4, Teil 3 aufgeteilt; dies ist der erste Abschnitt).
- **Was gezeigt wird:** Videos „In the file list“ oder erledigt („Remuxed“ bzw. „Edited in place“, wie die Dateiliste „done“ zählt, Inventar 1.4; während eines erneuten Remux wieder nur „in der Liste“). Untertitel „Already added to ‹Titel›“ mit allen Dateien, denen eine gleichnamige Datei hinzugefügt wurde, wie in der alten App (`folder-entry-row.tsx`, `addedSubtitleNames`). Den Video-Status hatte die alte App nicht; er kommt aus dem TODO.
- **Nur im Frontend:** `sidebarStatus` (`src/lib/sidebar-status.ts`) baut aus Dateiliste und Jobs einmal je Änderung zwei Zuordnungen (Pfad → Status, Untertitelname → Titel); `App` reicht sie über `SidebarTargets.status` durch. Eine Datei, die per „Clear done“ die Liste verlassen hat, bleibt „erledigt“, solange ihr letzter erfolgreicher Remux- oder Quick-Edit-Job gespeichert ist (die neuesten 200, D36); ein dauerhaftes Gedächtnis wäre eine eigene Historie im Backend.
- **Vergleich:** Videos über den genauen Pfad. [INFERRED] Die Liste speichert den Pfad, wie er hereinkommt (`path_key`), aus der Seitenleiste also genau ihren Eintrag; abweichen kann es nur, wenn dieselbe Datei auf anderem Weg anders geschrieben wurde (z. B. Netzwerkpfad statt Laufwerksbuchstabe). Untertitel über den Dateinamen ohne Groß-/Kleinschreibung, weil Muxo von hinzugefügten Untertiteln nur den Namen der Datei des Nutzers kennt (`ExternalSource.file_name`); zwei gleichnamige in verschiedenen Ordnern gelten beide als hinzugefügt.
- **Nicht nur über Farbe:** drei verschiedene Symbole, der Text im Tooltip und im `aria-label` der Zeile.

## D56 – Neu seit dem letzten Besuch (Teil 3, Abschnitt 2)

- **Wie in der alten App** (`folder-sidebar-state.ts`, `isNewSinceVisit`): je Ordner (Favorit und Unterordner) die Zeit des letzten Besuchs, höchstens 300 Ordner. Ein Ordner gilt erst beim **Verlassen** als besucht (ein anderer Ordner öffnet, oder das Fenster schließt); Aktualisieren lässt die Punkte stehen. „Neu“ ist eine Datei, deren Erstell- oder Änderungszeit danach liegt, nie ein Ordner, beim ersten Besuch nichts.
- **Im Backend statt im Fenster** (Architekturregel): Tabelle `folder_visits` (eigene Schema-Version, in `Favorites` gespiegelt, auch ohne Datenbank nutzbar). `Favorites::visit` merkt sich den offenen Ordner und markiert den vorigen als besucht; `list_favorite_with` setzt `FolderEntry.is_new`. Beim Schließen des Fensters (`CloseRequested`, neben dem Speichern der Fensterlage) gilt der offene Ordner als besucht. Nach einem Absturz fehlt dieser letzte Besuch: dann eher zu viele Punkte als zu wenige. Ein Fehler beim Speichern eines Besuchs wird geloggt, die Liste kommt trotzdem. Wird ein Favorit entfernt, gehen seine Besuche mit.
- **Erstellzeit dazu** (`FolderEntry.created_ms`): Windows behält beim Kopieren die alte Änderungszeit, eine hineinkopierte Datei wäre sonst nicht neu. Dateisysteme ohne Erstellzeit (manche Netzlaufwerke, Linux ohne `btime`) geben 0, dann zählt nur die Änderungszeit.
- **Grenze:** Die Punkte erscheinen beim Öffnen oder Aktualisieren des Ordners; dass die Seitenleiste neue Dateien von selbst bemerkt, ist der nächste Abschnitt („Ordner beobachten“).

## D57 – Den offenen Ordner der Seitenleiste beobachten (Teil 3, Abschnitt 3)

- **Wie in der alten App** (`folder-sidebar-watch.ts`): genau der eine offene Ordner, ohne Unterordner; ein anderer Ordner ersetzt die Beobachtung; mehrere Änderungen kurz nacheinander geben eine Aktualisierung.
- **Backend:** `FolderWatcher` (`core/src/folders/watch.rs`, `notify` 8.2.2 mit ReadDirectoryChangesW bzw. inotify) meldet über eine Rückruffunktion, die App macht daraus das Event `FolderChanged { favoriteId, relPath }`. Bündeln mit dem vorhandenen `Coalescer` (500 ms): die erste Änderung sofort, dann höchstens eine je 500 ms, immer eine nach der letzten. Lesezugriffe zählen nicht. Beobachtet wird erst, nachdem `list_favorite_folder` den Ordner gelesen hat (ein schlafendes Laufwerk ist dann wach), auf dessen Hintergrund-Thread; `FavoriteListing.watching` sagt, ob es geklappt hat. Entfernter Favorit und Schließen des Fensters beenden die Beobachtung.
- **Frontend:** `useFolderSidebar` lädt bei `FolderChanged` den gezeigten Ordner neu, leise (`quiet`: Namensfilter bleibt, kein Ladekreis); ein Event eines inzwischen verlassenen Ordners wird ignoriert (`samePlace`). Punkte „neu“ und Status bleiben wie beim Knopf „Refresh“. Ohne Beobachtung sagt die Fußzeile „· manual refresh“ (Tooltip „Changes here are not picked up automatically · use Refresh“), sonst im Tooltip „Updates by itself when files change here“.
- **Anders als die alte App:** Netzlaufwerke werden nicht vorab ausgeschlossen. Sie sicher zu erkennen ginge unter Windows nur per Systemaufruf, und `unsafe` ist verboten. Schlägt die Beobachtung fehl, gibt es „manual refresh“; auf manchen Freigaben startet sie, meldet aber nichts, dann hilft nur „Refresh“.
- **Tests:** echter Ordner (neue Datei meldet; Wechsel ersetzt; der alte Ordner meldet nichts mehr; Schließen beendet; fehlender Ordner wird nicht beobachtet, ohne Fehler). Unter WSL melden Ordner auf `/mnt/c` keine Änderungen (9p); der Test läuft im Linux-Temp-Ordner.

## D58 – Papierkorb in der Seitenleiste (Teil 3, Abschnitt 4)

- **Wie in der alten App** (`handleTrashFavoriteEntries`, `drive-type.ts`): „Move to Recycle Bin“ im Kontextmenü (mit Anzahl, `text-destructive`, Kürzel „Del“) und die **Entf-Taste** (vom Nutzer freigegeben, in Settings › Keyboard), **ohne Rückfrage** (Entscheidung des Nutzers in der alten App: der Papierkorb ist die Sicherung). Dateien und Ordner, nie der Favorit selbst. Danach eine Meldung („Moved to the Recycle Bin. Restore from there if needed.“, bei Fehlern je Eintrag der Grund) und die Liste lädt leise neu.
- **Backend:** `folders::trash_entries` (`trash` 5.4.0: Windows-Papierkorb, unter Linux der freedesktop-Papierkorb) prüft jeden Pfad wie `listing::resolve` (im Favoriten, nicht der Favorit selbst), lehnt Netzlaufwerke und Verschwundenes ab und meldet je Eintrag; höchstens 1000 auf einmal. `FavoriteListing.can_trash` sperrt Menüeintrag und Taste vorab.
- **Netzlaufwerke** (`platform::is_network_path`), wo Löschen endgültig wäre: unter Windows UNC-Pfade, sonst der Laufwerkstyp per PowerShell (`Get-CimInstance Win32_LogicalDisk`, wie die alte App, ohne `unsafe`), je Laufwerk zwischengespeichert; unter Linux der Dateisystemtyp aus `/proc/mounts` (nfs, cifs, smb3, sshfs, WSLs 9p/drvfs, …). Im Zweifel (Fehler, keine Antwort) gilt ein Pfad als Netzlaufwerk: der Papierkorb wird dann verweigert, nie riskiert.
- **Tests** mit nachgebautem Papierkorb (Verschieben in einen Testordner), damit kein Testlauf den echten Papierkorb füllt: Datei und Ordner, Favorit selbst, Pfad außerhalb, Verschwundenes, Netzlaufwerk, Grenzen; die echte Erkennung des lokalen Temp-Ordners (PowerShell bzw. `/proc/mounts`); `/proc/mounts` mit verschachtelten Mounts und `\040`. Der echte Papierkorb ist nur im E2E-Eintrag.
- **Grenze:** Ein Video, das in der Dateiliste steht, bleibt dort als fehlend stehen, wie beim Löschen im Explorer.

## D59 – ZIP-Archive in der Seitenleiste (Teil 4)

- **Wie in der alten App** (`archive-listing.ts`, `splitArchivePath`): Ein ZIP öffnet sich per Doppelklick oder Enter wie ein Ordner, auch mit Unterordnern; der Pfad läuft einfach weiter (`Subs/film.zip/English`). Darin gilt **nur lesen**: kein Papierkorb, keine Beobachtung, keine Punkte „neu“, kein „Add to list“ und kein „Add this folder“; Fußzeile „· in archive, read only“. „Show in folder“ und der Knopf „Open in file manager“ zeigen das ZIP selbst. **Nur Untertitel** lassen sich daraus verwenden: ziehen, „Add to file ▸“, Alt+Enter, Ablegen auf Datei oder Spurtabelle.
- **Einfacher als in der alten App:** Kein Entpacken in einen Temp-Ordner. Ein Eintrag hat als Pfad den Archivpfad plus den inneren Pfad (`D:\Subs\film.zip\English\film.srt`); `external::import` (D34), über den jeder Untertitel hereinkommt, liest ihn mit `archive::read_entry` direkt aus dem ZIP und schreibt ihn wie jeden anderen in Muxos Ablage. So bleibt nichts zum Aufräumen, und Ziehen, Menüs und Kennzeichen („fits“, „Already added“) brauchten keine Änderung. `ExternalSubtitle.original` ist dann dieser Pfad.
- **Backend:** `core/src/folders/archive.rs`: `locate` findet das ZIP in einem Pfad (nur Teile namens `*.zip`, die Dateien sind; ein Ordner `x.zip` bleibt ein Ordner), `list` liefert die Ebene wie einen Ordner (Ordner zuerst, Art nach Endung, Größe, Zeit aus dem ZIP; `__MACOSX` und versteckte Namen ausgeblendet), `read_entry` einen Eintrag. `read_folder` wählt zwischen Ordner und Archiv und läuft wie jede Ordnerliste im `Lister` mit Zeitlimit. `FolderEntry`/`Listing`/`FavoriteListing` tragen `in_archive`.
- **Schutz:** nur Namen, die `enclosed_name` des `zip`-Pakets annimmt (kein `..`, keine absoluten Pfade); höchstens 10.000 Einträge gelesen (sonst „truncated“); ein Eintrag höchstens 20 MB (Zip-Bombe), gelesen mit `take`; ein beschädigtes ZIP gibt eine Meldung, keinen Absturz. Unser `zip` ist nur mit Deflate gebaut: das Verzeichnis jedes ZIPs ist lesbar, entpackt werden ungepackte und Deflate-Einträge, sonst kommt eine Meldung.
- **RAR und 7z** bleiben abgeblendet mit „RAR and 7z can't be opened yet“; dafür braucht es ein Werkzeug, dessen Lizenz noch zu klären ist.

## D60 – Untertitel auf eine Staffel (Issue #6, Inventar 7.2)

- **Wie in der alten App** (`allocate-subtitles-modal.tsx`): mehrere Untertitel auf einmal den Folgen einer Staffel geben, jeder vorbelegt mit der Folge, die sein Name nennt, änderbar, mehrere pro Folge erlaubt.
- **Wege hinein:** Untertitel aus der Seitenleiste (auch aus einem ZIP, D59) auf einen **Staffelkopf** der Dateiliste ziehen (`DropTarget` „season“, `DropPlan.toSeason`, Rahmen am Kopf); oder Rechtsklick auf den Staffelkopf, „Add subtitles to episodes…“, mit der Dateiauswahl (für Dateien aus dem Explorer).
- **Zuordnung im Backend:** `sidecar::episode_matches` (Kommando `match_episodes`) liest Staffel und Folge mit `series::detect` auf beiden Seiten (`S02E03`, `2x03`); eine Doppelfolge (`S02E02-E03`) nimmt beide Nummern; ohne Nummer oder bei zwei passenden Dateien keine Vorbelegung. Eine Folge im Remux ist gesperrt.
- **Dialog** (`season-subtitles-dialog.tsx`): je Untertitel Name (Folgencode hervorgehoben wie in der alten App) und eine Auswahl der Folge („— not added“ lässt ihn weg), „N of M assigned“, „Add N subtitles“. Hinzugefügt wird je Folge über den bekannten Weg (`add_subtitles`, D34), danach eine Sammelmeldung (`mergeAdded`).
- **Vereinfachung gegenüber der alten App:** Sprache und Flags werden nicht im Dialog bearbeitet. Sie kommen wie bei jedem hinzugefügten Untertitel aus dem Dateinamen und werden danach in der Spurtabelle geändert – ein Ort zum Bearbeiten statt zwei.

## D61 – RAR und 7z mit externem 7-Zip (Issue #5, Rest)

- **Wie in der alten App:** RAR und 7z öffnen sich in der Seitenleiste wie ZIP (D59), mit 7-Zip als externem Programm (Lizenz: Nachtrag D21). Für Benutzer ist es dasselbe: Ordner im Archiv, nur lesen, Untertitel daraus auf Dateien und Staffeln (D60).
- **7-Zip ist optional:** `tools::SEVEN_ZIP` (`7z`, `tools/7zip/`, `MUXO_7ZIP`), unter Linux auch `7zz` (Paket `7zip`), unter Windows zusätzlich `%ProgramFiles%\7-Zip\7z.exe`, wohin der Installer es legt, ohne den `PATH` zu ändern (neue Quelle `ToolSource::Installed`, „installed“). Muxo installiert es nicht selbst: das volle 7-Zip mit RAR gibt es nur als Installer. `ToolsStatus.seven_zip` (`OptionalToolStatus`) zeigt es in Settings › Tools und im Tools-Panel als „optional“; fehlt es, steht dort „Not installed“ mit Bezugsquelle, ohne Warnung und ohne Hinweis im Main-Tab. Ohne 7-Zip bleiben RAR und 7z abgeblendet mit „RAR and 7z open with 7-Zip, which was not found (Settings › Tools)“.
- **Lesen:** `7z l -slt -ba -sccUTF-8` liefert das Inhaltsverzeichnis (`parse_seven_zip_listing`: Namen mit `..`, `.`, Laufwerk oder Wurzel fallen weg; höchstens 10.000 Einträge), `7z e -so -spd` einen Eintrag (`-spd`: Platzhalter im Namen treffen nichts anderes). 7-Zip endet auch bei einem unbekannten Namen ohne Fehler, darum wird der Eintrag zuerst im Inhaltsverzeichnis gesucht; verschlüsselte Einträge werden abgelehnt. Die 20 MB gelten zweifach: nach der Größe im Inhaltsverzeichnis und beim Lesen selbst (`platform::run_capped` liest höchstens so viel und beendet 7-Zip sonst), falls ein Archiv über die Größe lügt. Zeitlimit 30 s.
- **Verdrahtung:** `list_favorite_using` und `external::import_all` bekommen den Pfad aus `ToolLocator::seven_zip()`; die Seitenleiste erfährt über `SidebarTargets.sevenZip`, ob RAR/7z öffnen.
- **Tests:** Parsen der Liste ohne 7-Zip (auch gefährliche Namen); echt mit 7-Zip: ein `.7z` erzeugen, wie einen Ordner öffnen, einen Eintrag lesen, fehlenden Eintrag und fehlendes 7-Zip melden, Größe im Inhaltsverzeichnis und Kappung beim Lesen. Diese Tests brauchen 7-Zip wie andere `mkvmerge` (unter WSL `apt install 7zip`). **RAR selbst ist nicht getestet:** ein RAR lässt sich ohne WinRAR nicht erzeugen; der Weg über 7-Zip ist derselbe, RAR steht im E2E-Eintrag.

## D62 – Spuränderungen auf Dateien mit gleichen Spuren übertragen (Issue #7, ta_01 Punkt 4)

- **Wozu:** Bei zehn gleich aufgebauten Folgen musste man dieselben Klicks zehnmal machen, wenn die Regeln den Fall nicht abdecken (ta_01, Punkt 4). Jetzt: Änderungen an einer Datei machen, dann „Apply to other files…“ neben „Revert all changes“.
- **„Gleiche Spuren“** heißt dasselbe wie beim Behalten der Änderungen nach einer neuen Analyse (D23): der Fingerabdruck der eigenen Spuren (ID, Art, Codec, Sprache, IETF-Sprache), Namen und Flags dürfen abweichen. Hinzugefügte Untertitel (D34) zählen nicht mit. Die Regel steht nur im Backend (`edits::layout_difference`), das auch den ersten Unterschied in Worten nennt („2 audio tracks instead of 3“, „Audio track 1: eng instead of ger“, „The tracks are in another order“); die Oberfläche rechnet nicht selbst nach.
- **Was übertragen wird** (`FileEdits::copy_to`): alle Änderungen an den eigenen Spuren und die eigene Reihenfolge, **ohne** den Namen der Videospur (er nennt diesen einen Film bzw. diese Folge; die Vorlage macht ihn sonst aus dem Dateinamen) und **ohne** Änderungen an hinzugefügten Untertiteln, die zu dieser Datei gehören. Die übertragenen Änderungen **ersetzen** die der Zieldatei; der Dialog sagt das je Datei („replaces N changes made there“).
- **Wie von Hand:** Jede Zieldatei geht danach denselben Weg wie eine Änderung von Hand: Werte, die die Regeln dort ohnehin geben (etwa weil dort eine andere Originalsprache gilt), fallen weg und zählen nicht als Änderung (`drop_edits_the_rules_give`, wie in `edit_track`); Reihenfolge aufräumen, neuer Vorschlag, „remuxed“ zurückgesetzt, Hinweis weg. Alle Zieldateien werden in **einer** Transaktion gespeichert; zurücknehmen geht je Datei mit „Revert all changes“.
- **Commands:** `same_tracks(path)` liefert für jede andere Datei der Liste `LayoutCheck { path, difference }` (nicht analysierte, fehlerhafte und fehlende Dateien mit Grund); `apply_edits(source, targets)` liefert `EditsApplied { applied, skipped }`. Dateien im Remux lässt der Command aus („Waits for or is in a remux“), wie jede Datei, die inzwischen nicht mehr passt; das Backend prüft beim Anwenden jede Datei neu.
- **Dialog** (`apply-edits-dialog.tsx`): „Apply N changes to files with the same tracks“; die passenden Dateien gruppiert wie in der Dateiliste (Filme, dann Serie · Staffel), alle vorausgewählt, „Select all“/„Select none“; Dateien im Remux gezeigt, aber nicht wählbar; zugeklappt „Different tracks (N)“ mit Grund; unten „N of M chosen“, „Cancel“, „Apply to N files“. Danach eine Meldung („Applied 3 changes to 6 files.“, mit „Left out: …“ als Warnung).
- **Tests:** Unit-Tests für den Unterschied in Worten und die Kopie (Videoname und hinzugefügte Untertitel bleiben weg); mit echten Fixtures: gleiche Spuren werden übernommen und ersetzen eigene Änderungen, andere Sprachen und nicht analysierte Dateien werden mit Grund ausgelassen, gespeichert über einen Neustart, Zurücknehmen je Datei, ein Wert, den die Regeln in der Zieldatei ohnehin geben, zählt dort nicht (schlägt ohne `drop_edits_the_rules_give` fehl). Das Auslassen von Dateien im Remux steht im App-Command und ist nicht automatisch getestet; die Oberfläche sperrt sie zusätzlich.

## D63 – Undo und Redo der Änderungen von Hand (Issue #14, Inventar 3.9)

- **Wie in der alten App:** eine Historie über **alle Dateien**, nur **im Speicher** (die Änderungen selbst sind gespeichert; die Schritte enden mit der App), höchstens 100 Schritte (`MAX_STEPS`, die ältesten fallen weg). Eine neue Änderung beendet die Schritte nach vorn, wie in jedem Editor. Undo nimmt die letzte Änderung zurück, egal in welcher Datei; danach zeigt Muxo die (erste) betroffene Datei und eine Meldung („Undone: Change audio track 2 · a.mkv“).
- **Schritte** (`core/src/library/history.rs`): Ein Schritt hält den Zustand seiner Dateien vor der Änderung: die Änderungen von Hand (`FileEdits`) und die von Hand gesetzte Originalsprache; bei der Seriensprache nur Serie und Sprache, nicht die Folgen, damit ein Undo spätere Änderungen an den Folgen nicht überschreibt. Aufgezeichnet werden `edit_track`, `move_track`, `revert_edits` (Spur oder Datei), `apply_edits` (D62, ein Schritt für alle Dateien), `revert_all_edits` (mehrere Dateien aus dem Kontextmenü, neu, ein Schritt statt einer Schleife im Frontend), `set_original_language` und `set_series_language`. Eine Aktion, die nichts ändert (ein Klick zurück auf den Regelwert, Verschieben am Rand), wird kein Schritt. Die Namen der Schritte zählen die Spuren je Art in der Reihenfolge der Datei („audio track 3“), wie `layout_difference` (D62).
- **Nicht** in der Historie: Untertitel hinzufügen oder entfernen (D34). Beim Entfernen löscht Muxo seine Kopie; ein Undo müsste sie wiederherstellen. Änderungen an einem inzwischen entfernten Untertitel fallen beim Undo weg (`FileEdits::keep_known`).
- **Undo/Redo** (`step_history`) gehen den Weg einer Änderung von Hand: Vorschlag neu, „remuxed“ zurückgesetzt, Hinweis weg, alle Dateien eines Schritts in **einer** Transaktion. Eine Datei, die nicht mehr in der Liste ist, nicht analysiert ist oder inzwischen andere Spuren hat (`fits`), wird mit Grund ausgelassen. Ist eine Datei des Schritts im Remux, lehnt der Command den ganzen Schritt ab (`ensure_not_remuxing`), wie jede Änderung von Hand.
- **Commands:** `undo_change`, `redo_change` (→ `HistoryStepped { label, paths, skipped }`), `revert_all_edits(paths)`; der Snapshot trägt `history: { undo, redo }` mit den Namen der nächsten Schritte.
- **Oberfläche:** zwei Symbolknöpfe „Undo“ und „Redo“ (`Undo2`, `Redo2`) vor „Revert all changes“, mit dem Namen des Schritts im `title` und `aria-label`, gesperrt ohne Schritt. **Tasten** (auf Wunsch in #14 freigegeben, AGENTS.md Teil B Abschnitt 11): Ctrl+Z, Ctrl+Y und Ctrl+Shift+Z im Main-Tab, auch ohne Fokus in der Liste; nicht in Textfeldern (die behalten ihr Ctrl+Z, `selectsText`), nicht bei offenem Dialog oder Menü, eine Taste gedrückt halten wiederholt nicht. In Settings › Keyboard unter „Main tab“.
- **Tests:** mit Fixtures Undo/Redo über zwei Dateien, Speichern über einen Neustart (Werte bleiben, Historie leer), kein leerer Schritt, „Apply“, „Revert all changes“ für mehrere Dateien und die Originalsprache je ein Schritt, Seriensprache ohne die Änderungen der Folgen, Auslassen bei entfernter Datei und geänderten Spuren, die Grenze von 100 Schritten; im Frontend die Tasten (auch in Textfeldern, bei offenem Dialog) und die Meldung. Die Ablehnung im Remux steht im App-Command und ist nicht automatisch getestet.

## D64 – Vorschau mit mpv (Issue #13, Inventar 8.1 und 8.3)

- **Wie in der alten App:** An jeder Untertitelspur (auch entfernten und hinzugefügten) startet ein kleiner Knopf mit Play-Symbol mpv mit dieser Spur, in mpvs eigenem Fenster (D6), `960x540`, `--force-window=immediate --keep-open=yes`. Muxo wartet nicht auf mpv und steuert es nicht (`platform::spawn_detached`, im Ordner von mpv gestartet, wo ein portables mpv seine Einstellungen hat; unter Windows ohne Konsolenfenster).
- **Welche Spur** (`core/src/preview.rs`): eine eigene Spur mit `--sid` = Platz unter den Untertitelspuren der Datei in Dateireihenfolge, ab 1; ein hinzugefügter Untertitel (D34) mit `--sub-file` (Muxos Kopie) und `--sid` = Zahl der eigenen Untertitel + 1, damit eine `mpv.conf` mit Sprachvorlieben (`slang`) nicht eine andere Spur wählt. Die Datei steht nach `--`, damit kein Dateiname als Option gelesen wird. `[VERIFIED]` mit mpv 0.42 an `test-subtitle-types.mkv`: `--sid=2` wählt die zweite Untertitelspur, `--sub-file` mit `--sid=11` die Datei, auch mit `--slang=fr`; der Start über `preview::play` kehrte nach 3,5 ms zurück, mpv lief mit den erwarteten Argumenten.
- **mpv ist optional, wie 7-Zip (D61):** `tools::MPV` (`mpv`, `tools/mpv/`, `MUXO_MPV`, sonst der `PATH`), Version aus `mpv --version` („mpv v0.42.0-38-g…“ → „0.42.0“), `ToolsStatus.mpv` in Settings › Tools und im Tools-Panel als „optional“. Kein eigener Installer: Die Windows-Builds gibt es nur als 7z (shinchiro auf GitHub); Entpacker und neue Downloadquelle gehören zu #15. Hinweis ohne mpv: unter Windows „über mpv.io einen Windows-Build holen und mpv.exe nach tools/mpv/ in Muxos Ordner legen oder mpv in den PATH installieren“ (bis 2026-12-02 stand dort ein Verweis auf die alte App, der nur bei der Entwicklung half), unter Linux das Paket `mpv`. Ohne mpv sind die Knöpfe gesperrt, mit Grund im `title`; ebenso, wenn Muxos Kopie eines hinzugefügten Untertitels fehlt.
- **Nachtrag 2026-12-02 (D115):** mpv ist jetzt ein Paket, das Muxo unter Windows per Knopf installiert und aktualisiert, aus den offiziellen ZIP-Builds von `mpv-player/mpv`; `ToolsStatus.mpv` gibt es nicht mehr.
- **Geschwindigkeit** (8.3): Einstellung `playback_speed` (0,25–4, Standard 1, beim Laden geprüft) in Settings › Tools › mpv als Segment-Umschalter 0,5× bis 2× mit „Reset“; `--speed` nur, wenn nicht 1.
- **Command** `play_with_subtitle(path, trackId)`; Fehler (mpv fehlt, keine Untertitelspur, Datei oder Kopie fehlt, mpv startet nicht) kommen in die Fehlerzeile des Fensters.
- **Abweichung vom Plan:** Während eines Remux ist die ganze Spurtabelle gesperrt (`inert`, D27), also auch der Play-Knopf; geplant war, Abspielen dann zu erlauben. Die Sperre der Tabelle dafür aufzubrechen, lohnt nicht.
- **Hinweis:** Unter Windows erbt mpv die vererbbaren Handles von Muxo (Rusts `Command` startet mit `bInheritHandles`). In der fertigen App ist das folgenlos; läuft Muxo mit umgeleiteter Ausgabe (`tauri dev`, Tests), hält ein offenes mpv diese Pipe offen. Abhilfe bräuchte `unsafe` (Handle-Liste) und ist es nicht wert.
- **Tests:** mit Fixture die `--sid` jeder Untertitelspur, ein hinzugefügter Untertitel und eine fehlende Kopie, die Argumente, die Grenzen der Geschwindigkeit, Abbruch vor dem Start (fehlende Datei, Audiospur, fehlende Kopie, falsche Geschwindigkeit) und ein nicht startbares Programm; die Einstellung über einen Neustart; Version aus `mpv --version`. Der echte Start öffnet ein Fenster und ist kein automatischer Test (einmal von Hand geprüft, siehe oben; Linux/Wayland im E2E-Eintrag).

## D65 – Untertitelspur als SRT speichern (Issue #11 Teil 1, Inventar 7.4)

- **Teil von #11:** Die Untertitel-Werkzeuge kommen in vier Teilplänen: (1) als SRT speichern (dieser), (2) HI-Entfernung in Rust (Portierung von Subtitle Edits „Remove text for HI“, MIT), Speichern ohne HI, „ohne HI als Spur hinzufügen“, Einstellungen mit Vorschau, (3) Sync (D4 noch offen), (4) Untertitel-Tab und Vorschaufenster.
- **Wie in der alten App** mit **ffmpeg** (`-map 0:<id> -c:s srt`), das Muxo schon hat; ffmpeg macht auch aus ASS/SSA, WebVTT und Timed Text ein SRT. Nur Text-Untertitel: `extract::TEXT_SUBTITLE_CODECS` (mkvmerge-Namen „SubRip/SRT“, „SubStationAlpha“, „WebVTT“, „Timed Text“), auch als Konstante der Bindings, damit das Fenster dieselben anbietet; Bilduntertitel (PGS, VobSub) werden mit Grund abgelehnt, hinzugefügte Untertitel (D34) sind schon Dateien.
- **Wohin:** neben das Video als `<Video>.ID<n>.<Sprache>.srt` (IETF-Sprache, sonst die alte, sonst „und“), wie in der alten App; anders als dort wird **nie überschrieben**: `….2.srt`, `….3.srt` (`free_path`). ffmpeg schreibt erst in `.<Name>.muxo-part` und die Datei bekommt ihren Namen erst fertig; ein Abbruch, ein Fehler oder ein Absturz (`recover`) hinterlässt nichts.
- **Sicherung:** Vor ffmpeg prüft ffprobe, dass Stream `<id>` ein Untertitel ist (Spur-ID = Stream-Nummer, D19); sonst eine Meldung statt einer falschen Spur.
- **Als Job** (`subtitle-extract`, eine Spur je Job; lange Aktionen laufen als Jobs): Abbrechen und Retry wie andere Jobs; in der Leiste unten ein Teil „Saving a subtitle“ bzw. „Saving N subtitles“ ohne Prozent (Muxo kennt die Dauer nicht). Fertig: Die Meldung des Jobs ist der Pfad der neuen Datei; das Fenster zeigt „Saved Film.ID3.de.srt“ mit „Show in folder“ (`reveal_saved_subtitle(jobId)` zeigt nur, was ein solcher Job geschrieben hat, nie einen Pfad aus dem Fenster); ein Fehler als Warnung mit Grund.
- **Oberfläche:** an jeder eigenen Untertitelspur hinter dem Play-Knopf (D64) ein „⋯“-Menü mit „Save as SRT“; bei Bilduntertiteln gesperrt, der Grund steht im Menü. Dort kommen in Teil 2 die HI-Aktionen dazu.
- **Tests** mit Fixtures (brauchen ffmpeg und ffprobe): SRT mit allen Cues (Zahl wie ffprobe), ASS wird SRT, zweites Speichern mit neuem Namen ohne die erste Datei anzurühren, Abbruch ohne Rest, Ablehnung von Audio-, Bild- (über den Codec-Namen, keine Fixture hat einen Bilduntertitel) und hinzugefügten Spuren, Name und Nummerierung; im Frontend Sperre, Meldungen und der Teil der Leiste.

## D66 – HI-Entfernung, Speichern ohne HI, Speicherort (Issue #11 Teil 2, Inventar 7.4 und 7.7)

- **HI-Entfernung in Rust** (`core/src/subtitles/hi.rs`, `srt.rs`): Portierung der alten App (Subtitle Edit, MIT, Nachtrag D21) mit ihren Regeln und Korrekturen; kein `regex`-Paket, die wenigen Muster sind kleine Funktionen. Positionen zählen in Zeichen wie die TypeScript-Fassung in (BMP-)Code-Units. Regeln als ein Struct `HiRules` mit den Standardwerten der alten App ([ ], ( ), { }, Sprecher vor „:“ nur in Großbuchstaben, reine Musikzeilen, danach leere und reine Musik-Cues weg); die Zwischenschicht „UI-Zustand → Engine“ der alten App entfällt, „max parallel extractions“ auch (Jobs laufen nacheinander).
- **Tests:** die Fälle der alten App (`remove-text-hi.test.ts`, `remove-text-hi-options.test.ts`) als Rust-Tests in `core/tests/hi.rs`: jede Regel einzeln von „alles aus“, „alles aus ändert nichts“, Nachbearbeitung der Cues, Standardregeln. Nicht übernommen: die Tests der Zwischenschicht, die es in Muxo nicht gibt.
- **Speichern ohne HI** (Job `subtitle-extract`, `ExtractMode`): „Save as SRT without HI“ schreibt `<Video>.ID<n>.<Sprache>.no-hi.srt`; „Add as track without HI“ speichert so und fügt die Datei wie „Add subtitle…“ hinzu (D34). „no-hi“ liest Muxo als „HI entfernt“, die neue Spur ist also keine HI-Spur, die Sprache kommt aus dem Namen. Die Datei bleibt am Speicherort liegen (sichtbar, die Seitenleiste zeigt sie als hinzugefügt). Während eines Remux lehnt der Command „Add“ ab. Speicherort und Regeln gehen beim Auftrag in die Job-Parameter, ein „Retry“ tut also dasselbe. Meldung: „Saved …“ bzw. „Added … as a track“.
- **Speicherort** (Wunsch des Nutzers): Einstellung „Save subtitles to“: **neben dem Video** (Standard; Player wie mpv, Jellyfin, Kodi finden sie dort) oder **Unterordner `_subtitles`** (wird angelegt). Gilt für alle drei Arten; weiter nie überschreiben, weiter über `.muxo-part`; „Show in folder“ zeigt die Datei auch im Unterordner. In der alten App lagen extrahierte SRTs ohne eigenen Basisordner ebenfalls neben dem Video; `_subtitles` war dort die Ablage *hinzugefügter* Untertitel, die Muxo im Datenordner hält (D34).
- **Oberfläche:** „⋯“-Menü der Untertitelspur mit „Save as SRT“, „Save as SRT without HI“, „Add as track without HI“ (bei Bilduntertiteln alle gesperrt, mit Grund). Neue Seite **Settings › Files › Subtitle files**: „Save subtitles to“ (Segment-Umschalter), die Regeln in „Remove text between“, „Line rules“, „After removal“ (je Zeile Schalter und „Reset“, Texte gespeichert beim Verlassen oder Enter), und eine **Live-Vorschau** an Beispiel-Cues plus eigenen Cues (`remove_hi_preview` mit den Regeln, wie sie gerade stehen). Die Vorschau mit den echten Cues einer Datei kommt mit dem Untertitel-Tab (Teil 4).
- **Commands:** `subtitle_folder`/`set_subtitle_folder`, `hi_rules`/`default_hi_rules`/`set_hi_rules` (Trennzeichen höchstens 10, Fragmente höchstens 200 Zeichen, je eine Zeile), `remove_hi_preview`, `extract_subtitle(path, trackId, mode)`.
- **Tests** mit Fixtures: ohne HI (`edge/real-world-titles.mkv`, „[door creaks] SDH line“ → „SDH line“, Name `.no-hi.srt`), Unterordner angelegt, hinzugefügt als Spur ohne HI mit Sprache en; Einstellungen über einen Neustart; im Frontend Vorschau-Helfer und Meldungen.

## D67 – Install und Update per Knopf; alass als Paket (Issue #11 Teil 3a-0)

- **Wunsch des Nutzers:** Die Programme, die Muxo braucht oder anbietet, per Knopf installieren und aktualisieren, wie in der alten App. Vorbereitung für den Sync (#11 Teil 3): Jede Engine soll Installation und Update mitbringen.
- **Ein System für alle Pakete:** Der vorhandene Installer (D15: feste HTTPS-Hosts, SHA-256, Sicherung, Rückrollen, Probe) installiert auch Updates: **Update ist derselbe Job** (`enqueue_update`, Titel „Update …“). Die alten Programme bleiben in der Sicherung, bis die neuen ihre Version melden; sonst kommen sie zurück.
- **Nach Updates suchen nur auf Knopfdruck** („Check for updates“ in der Tools-Ansicht, `check_tool_updates`): Muxo geht nicht von selbst ins Netz. Je Paket, das Muxo installieren darf, die neueste Version gegen die gefundene (`tools::is_newer`, nur Zahlen, sonst kein Update auf Verdacht); ein Paket, dessen Quelle nicht antwortet, hält die anderen nicht auf und steht in der Zeile „Could not check: …“. Pakete in einem selbst gewählten Ordner (D30) aktualisiert Muxo nicht. „Update to X“ erscheint, solange die gefundene Version nicht X ist, verschwindet also nach dem Update.
- **alass** (`ToolPackage::Alass`, Programm `alass-cli` in `tools/alass/`, `MUXO_ALASS`): **optional** (`PackageStatus.optional`: fehlt es, steht „Not installed · optional“ ohne Warnung, und es zählt nicht zu „Missing tools“) und **überall installierbar** (`everywhere`: auch unter Linux, wo keine Distribution es hat). Quelle: GitHub-Releases von `kaegi/alass` (GPL-3.0, Version 2.0.0 von 2019): unter Windows `alass-windows64.zip`, daraus nur `bin/alass-cli.exe` (das mitgelieferte ffmpeg von 2019 nicht: Muxo gibt alass sein eigenes); unter Linux `alass-linux64`, die Datei ist das Programm (`Release.binary`). **Prüfsumme:** GitHub hat für diese alten Dateien keine; Muxo hinterlegt die SHA-256 von 2.0.0 fest (am 2026-11-24 heruntergeladen); eine neuere Version braucht GitHubs eigene Prüfsumme (`digest`), sonst installiert Muxo sie nicht. Neue Hosts: `api.github.com`, `github.com`, `release-assets.githubusercontent.com`, `objects.githubusercontent.com`. `[VERIFIED]` einmal echt installiert: Version 2.0.0, Prüfsumme, nur `alass-cli.exe`, Probe „alass-cli 2.0.0“.
- **Nicht in diesem Schritt (bleibt bei #15):** mpv und 7-Zip installieren (mpv gibt es für Windows nur als 7z), Versionswahl, Änderungsprotokolle, Verlauf, Sicherungen verwalten.
- **Tests:** alass-Releaseliste (bekannte Prüfsumme, GitHubs Prüfsumme, keine Prüfsumme → abgelehnt, Tag als Version geprüft), GitHub-Hosts erlaubt, eine Programmdatei statt Archiv installiert, `check_updates` (neuere Version, Fehler einer Quelle, nicht installierbare übersprungen), Versionsvergleich; im Frontend „Update to X“ bis zur neuen Version und die Zeile nach der Suche.

## D68 – Untertitel zur Audiospur synchronisieren, Engines als Beschreibung (Issue #11 Teil 3a, Inventar 7.6 und 8.2)

- **Ablauf** (Job `subtitle-sync`, `core/src/sync.rs`): nur für **hinzugefügte SRT-Untertitel** (D34), deren Kopie im Datenordner da ist; eine eigene Spur zuerst als SRT speichern und hinzufügen (D65/D66). Muxo liest die Kopie (UTF-8, windows-1252 oder UTF-16 mit BOM), lässt leere Cues weg, schreibt sie als UTF-8 in einen Arbeitsordner `temp/subtitle-sync/` im Datenordner, schneidet die gewählte Audiospur mit ffmpeg als WAV aus (mono, 16 kHz), lässt die Engine laufen, prüft das Ergebnis und ersetzt die Kopie über `.muxo-part`. Der Arbeitsordner wird immer gelöscht, auch bei Abbruch und nach einem Neustart (`recover`). Danach ist die Kopie UTF-8, Cue-Zahl und Vorschlag werden neu berechnet (`external_synced`). Das Original neben dem Video bleibt unverändert.
- **Plausibilitätsprüfung** (`core/src/subtitles/drift.rs`, portiert aus `analyzeSrtTimingDrift`/`evaluateSyncedSubtitle` der alten App): Bewegt die Engine die Cues gleichmäßig (Streuung der Verschiebungen höchstens 3 s, kein Wert mehr als 1,5 s vom Median, höchstens 5 % Cues verloren), wird das Ergebnis übernommen; sonst bleibt der Untertitel, wie er war, und die Meldung sagt das und wie man es abschaltet. Unter 5 Cue-Paaren lässt sich nichts beurteilen, das Ergebnis gilt. Anders als die alte App vergleicht Muxo mit den Cues, die die Engine bekommen hat (ohne leere), damit das Entfernen leerer Cues die Paare nicht verschiebt. Einstellung „Reject implausible sync“ (Standard an). Folge: Ein absichtlich geteilter Sync (z. B. fehlende Werbepause) wird bei eingeschalteter Prüfung abgelehnt; der Hinweis dazu steht an der Einstellung.
- **Engines als Beschreibung** (Wunsch aus der Planung): Jede Engine ist ein Datensatz `Engine` mit Name, Lizenz, Paket (D67), Optionen (`Toggle`, `Number` mit Bereich, `Choice`, je mit Standard), Befehl und Fortschritts-Parser. Die Oberfläche baut Einstellungen und Dialog aus `sync_engines`; eine neue Engine braucht nur ihren Datensatz und ihr Paket. Gespeicherte Werte werden gegen die Beschreibung geprüft (`resolved_values`), unbekannte oder ungültige fallen auf den Standard. **Lizenzregel:** Muxo lädt nur Engines und Pakete mit einer freien Lizenz automatisch herunter, nie ein Repository ohne Lizenz.
- **alass** (GPL-3.0) als erste Engine: `alass-cli <Ton> <Untertitel> <Ziel>`, Optionen „Split penalty“ (0–1000, Standard 7), „Without splits“ (`--no-split`), „Guess frame rate“ (aus: `--disable-fps-guessing`); Muxos ffmpeg/ffprobe über `ALASS_FFMPEG_PATH`/`ALASS_FFPROBE_PATH`; Fortschritt aus der Ausgabe „n / total“ (Zeilen mit `\r` getrennt: `platform::run_streaming_with` teilt jetzt auch an `\r` und nimmt Umgebungsvariablen). `[VERIFIED]` mit dem echten alass 2.0.0 unter Windows: 2 s Verschiebung auf ±50 ms korrigiert.
- **Oberfläche:** „⋯“ an der hinzugefügten Untertitelspur › „Sync to audio…“ (gesperrt mit Grund, wenn die Kopie fehlt oder kein SRT ist) → Dialog mit Audiospur (vorgewählt die erste behaltene) und Engine (vorgewählt die aus den Einstellungen; eine nicht installierte steht mit „(not installed)“ da, „Sync“ ist dann mit Grund gesperrt). Leiste unten „Syncing a subtitle“ mit Fortschritt und Abbrechen; am Ende eine Meldung „Synced … shifted by +1.2 s“ mit **„Play“** (mpv mit dieser Spur, D64, Inventar 8.2) bzw. „Not applied: …“. Settings › Subtitle files › **Sync**: Engine, „Reject implausible sync“, je Engine ihre Optionen, jede Zeile mit „Reset“. Während eines Remux der Datei lehnt der Command ab.
- **Commands:** `sync_engines`, `sync_settings`/`set_sync_settings`, `sync_subtitle({path, trackId, audioTrackId, engine})` (prüft Remux-Sperre, Engine installiert, hinzugefügte Spur mit Kopie, Audiospur der Datei). Die Werte der Engine gehen beim Auftrag in die Job-Parameter, ein „Retry“ tut also dasselbe.
- **Nicht in diesem Schritt:** ffsubsync und autosubsync mit Muxos Python-Umgebung (#11 Teil 3b), silero als zuschaltbare Option danach, Sync mehrerer Untertitel und der Untertitel-Tab (#11 Teil 4).
- **Tests:** mit dem echten alass an einer erzeugten Datei (Ton nur während der 30 Cues): 2 s verschoben → korrigiert, Kopie UTF-8 mit 30 Cues; windows-1252 → UTF-8 mit Umlauten; ungleich verschoben (2 s / 12 s) → abgelehnt, ohne Prüfung übernommen; Abbruch → nichts geändert, kein Arbeitsordner; Spurprüfung. Unit-Tests für Prüfung, Fortschritt, Zeichensätze, Optionswerte; im Frontend Audiospur-Auswahl und Meldungen.
- **Nachtrag 2026-11-25 (Beobachtungen 13, 14, 16):** Abgleich mit `alass-cli 2.0.0 --help`. Neu bei alass „Speed optimization“ (an, wie alass; aus: `--speed-optimization 0`), wie in der alten App. „Parallelism“ der alten App gibt es bei alass nicht: alass kennt die Option nicht, die alte App baute daraus kein Argument (übernommen aus AutoSubSync, wo sie zu autosubsync gehört). Bewusst weggelassen: `--interval` (Genauigkeit gegen Tempo, selten nötig), `--allow-negative-timestamps` (kann kaputte Dateien erzeugen), `--encoding-inc/-ref` (Muxo regelt den Zeichensatz), `--sub-fps-inc/-ref` (nur MicroDVD, Muxo synct SRT), `--statistics-required-tag` (Fehlersuche). Jede Engine bringt einen Satz zu sich mit (`Engine.summary`, wie die alte App). Settings › Sync zeigt unter „Engine“ diesen Satz und nur die Optionen der gewählten Engine; die Werte der anderen bleiben gespeichert. Eine Auswahl mit mehr als drei Werten erscheint als Liste statt als Segmente.
- **Nachtrag 2026-12-06 (Re-Audit, DS B5): Entfernen gesperrt, solange ein Sync oder eine HI-Entfernung läuft.** „Sync by hand“, „Restore original“ und das Entfernen eines Untertitels ohne Video prüften schon, ob ein Sync oder eine Verarbeitung dieses Untertitels wartet oder läuft; das Entfernen eines hinzugefügten Untertitels (`remove_subtitle`) nicht. Fügte der Nutzer dieselbe Datei danach neu hinzu, bekam sie dieselbe ID und denselben Kopie-Namen, und der alte Job schrieb sein Ergebnis in die frische Kopie. Jetzt lehnt `remove_subtitle` ab („This subtitle is being synced or processed; wait for it or cancel it first.“), die Prüfung steht in `core` (`subtitle_process::ensure_no_subtitle_job`). In Main ist der Mülleimer an der Spur dann gesperrt, der Grund im Tooltip (`removeBlocked` aus `subtitle-batch.ts`, dieselben Jobs wie im Untertitel-Tab). Tests: `a_subtitle_being_synced_is_locked_until_the_job_ends` (`core/tests/jobs.rs`), „locks the trash in Main …“ (`subtitle-batch.test.ts`). Dass `remove_subtitle` die Prüfung aufruft, zeigt nur die laufende App: `docs/e2e-pending.md`.

## D69 – ffsubsync und autosubsync mit Muxos eigenem Python (Issue #11 Teil 3b, Inventar 7.6 und 9.3)

- **Python-Quelle geändert (mit Freigabe des Nutzers):** Geplant war das Windows-Paket von python.org mit `get-pip.py` und unter Linux ein venv. `[VERIFIED]` python.org nennt für das Paket 3.12.10 nur MD5, `get-pip.py` gar keine Prüfsumme (die alte App installierte deshalb ungeprüft); 3.12.10 war die neueste 3.12-Fassung mit Windows-Paket. WSL (Ubuntu 26.04) hat Python 3.14.4 ohne `venv`/`ensurepip`. Stattdessen **python-build-standalone** (astral-sh): dasselbe Python 3.12 unter Windows und Linux, verschiebbar, mit pip, von GitHub-Releases mit GitHubs SHA-256 (`digest`), über die schon für alass erlaubten Hosts (D67). Ohne Prüfsumme installiert Muxo nicht.
- **Paket „Python (sync engines)“** (`ToolPackage::Python`, `core/src/python_env.rs`): optional, Windows und Linux, Installation und Update als derselbe Job (D67). Ablauf: neueste 3.12-Fassung für das System aus der Release-Liste → Download → Prüfung → Entpacken in einen **eigenen Ordner** `tools/python/<Version>-<Zeit>/`. Übernommen werden nur Dateien, Ordner und (Linux) relative Links, die im Ordner bleiben; ein Pfad mit `..`, ein absoluter Pfad oder Link, ein harter Link brechen ab. Danach `pip install ffsubsync autosubsync` (ohne pip-Cache, ohne Konfiguration und site-packages des Nutzers), Probe (Version und Import beider Engines). Erst dann zeigt `tools/python/current.txt` auf den neuen Ordner (eine Datei, in einem Schritt ersetzt); der vorige Ordner wird gelöscht. Fehler, Abbruch oder Absturz lassen höchstens einen Ordner zurück, den die nächste Installation löscht; das Python in Gebrauch bleibt bis dahin.
- **Keine Ordner umbenennen:** `[VERIFIED]` Ein Tausch per Umbenennen (`python.new` → `python`) scheiterte im Projektordner unter Windows dauerhaft mit „Access is denied“: dort lässt sich **kein** Ordner mit Unterordnern umbenennen, auch kein alter (`tools/ffmpeg`), außerhalb des Projekts schon. Ein Programm, das den Ordner beobachtet, hält die Unterordner offen. Ein Sync-Programm oder Virenscanner im Ordner des Nutzers kann dasselbe tun. Deshalb der Zeiger statt eines Tausches.
- **Suchen:** Muxos Python über `MUXO_PYTHON` oder `tools/python/current.txt`, **nie aus dem PATH** (dort fehlen die Engines); ein gewählter Ordner (D30) geht wie bei den anderen Paketen. Größe nach der Installation `[VERIFIED]` 238 MB (Windows), 329 MB (Linux); Dauer etwa 30 s bzw. 56 s.
- **Update:** „Check for updates“ vergleicht die Python-Version (3.12.x). Ein Update installiert neu und bringt dabei auch die neuesten Engines. **Abweichung vom Plan:** Ein `pip install -U` an Ort und Stelle, wenn Python aktuell ist, gibt es nicht. Es ließe sich nicht zurückrollen und bräuchte eine eigene Suche auf PyPI; ffsubsync und autosubsync erscheinen selten neu.
- **Engines** (Beschreibungen wie D68, Aufruf über `python -c` mit dem Einstiegspunkt, weil die von pip geschriebenen Starter den absoluten Pfad enthalten):
  - **ffsubsync** (MIT): „Speech detection“ WebRTC/auditok, „Largest shift (s)“ 1–3600 (60), „Guess frame rate“ (aus: `--no-fix-framerate`), „Fine frame rate search“ (`--gss`); `--ffmpeg-path` auf Muxos ffmpeg; Fortschritt aus dem Balken auf stderr (`platform::Streams::StdoutAndStderr`, neu: `run_streaming_with` liest auf Wunsch beide Ausgaben). `[VERIFIED]` 2 s Verschiebung auf ±50 ms korrigiert, Windows und Linux.
  - **autosubsync** (MIT): „Largest shift (s)“ 1–600 (20), „Guess frame rate“ (aus: `--fixed_skew 1`), „Parallel processes“ 1–16 (3); Muxos ffmpeg vorn im PATH. Es prüft sein Ergebnis selbst: Exit-Code 1 mit geschriebenem Ergebnis heißt „keine gute Passung“ (`Engine.doubt_exit_code`) und gilt wie ein unplausibles Ergebnis. Meldung „Not applied: autosubsync found no good fit …“, mit „Reject implausible sync“ aus wird es übernommen. `[VERIFIED]` Auf dem Brummton der Tests (keine Sprache) findet es −1,65 s und meldet Qualität 0,13 < 0,75.
  - Fehlt Python, zeigt der Dialog „ffsubsync needs "Python (sync engines)"; install it in the Tools view.“
- **pip und Netz:** Muxo selbst spricht nur mit den Hosts aus D15/D67; pip lädt von PyPI (`pypi.org`, `files.pythonhosted.org`) über HTTPS und prüft die Pakete selbst. Die Versionen waren anfangs nicht festgeschrieben, seit D252 sind sie es.
- **Nicht in diesem Schritt:** silero (als Schalter, lädt beim Einschalten PyTorch für CPU und das Modell), Untertitel-Tab und Stapel (#11 Teil 4).
- **Tests:** Release-Liste (neueste 3.12 für das System, ohne Prüfsumme abgelehnt), Entpacken (Pfade und Links außerhalb, harte Links, Abbruch), Zeiger (Suchen, ungültiger Zeiger, Aufräumen), Engine-Aufrufe und Fortschritt; echte Läufe beider Engines über Muxos Sync (`core/tests/sync.rs`, brauchen Muxos Python). Die echte Installation über `python_env::install` lief einmal unter Windows (zweimal, auch als Ersetzen) und unter Linux (WSL), mit einem vorübergehenden Test, der nicht im Repository ist.
- **Nachtrag 2026-11-25 (Beobachtung 16):** Abgleich mit der Hilfe der installierten ffsubsync 0.5.1 und autosubsync 1.0.2; der Nutzer hat nur die klar sinnvollen Ergänzungen gewählt. Neu bei ffsubsync: „Split penalty“ 0–100 (0, Standard: kein Schalter, ein Versatz für alle Cues; darüber `--split-penalty <Wert>`, abschnittsweiser Sync, üblich 4–20) und die Spracherkennungen `fused`, `fused:weighted`, `fused:intersection`, `fused:union` (WebRTC und silero kombiniert); sie brauchen silero wie `silero` selbst (D70): nur angeboten, wenn silero nutzbar ist, ein gespeicherter Wert fällt sonst beim Lauf auf WebRTC zurück (`needs_silero`). Vorerst nicht (optional, nach Nutzen): `--split-length-penalty`/`--split-subsample`, Stichproben-Sync (`--multi-segment-sync`, `--segment-count`, `--skip-intro-outro`, `--parallel-workers`), ffsubsyncs eigene Qualitätsprüfung (`--skip-sync-on-low-quality` u. a.; Muxo hat „Reject implausible sync“ für alle Engines), `--max-subtitle-seconds`, `--skip-infer-framerate-ratio`, `--start-seconds`/`--max-duration-seconds`; bei autosubsync ein fester Faktor (`--fixed_skew`). Eigene Funktionen statt Optionen, vorerst nicht: an einer anderen Untertitelspur ausrichten (`--reference-stream`, `--pgs-ref-stream`) und Ausrichten per whisper. Weggelassen, weil intern, Fehlersuche oder von Muxo geregelt: `--apply-offset-seconds`, `--frame-rate`, `--non-speech-label`, die `--*encoding`-Schalter, `--merge`, `--make-test-case`, `--serialize-speech`, `--extract-subs-from-stream`, `--overwrite-input`, `--suppress-output-if-offset-less-than`, `--log-dir-path`, `--strict`; bei autosubsync `--model_file`, `--silent`.
- **Nachtrag 2026-12-06 (Re-Audit, ta08 B3): Kein Modul aus dem Arbeitsordner.** Muxo startet sein Python mit `-c` und `-m` (pip, Silero-Probe, Sync-Engines); dabei steht der Arbeitsordner vorn in `sys.path`, und eine dort liegende `json.py` liefe statt der echten. `python_env::run_env`, das alle diese Starts nutzen, setzt jetzt `PYTHONSAFEPATH=1` (ab Python 3.11; Muxo installiert 3.12). `probe_engines` nutzte schon `-I`. Test: `muxos_python_ignores_modules_in_the_working_directory` (`core/tests/sync.rs`).

## D70 – silero für ffsubsync, zuschaltbar, mit Adapter (Issue #11, Wunsch des Nutzers)

- **Wunsch des Nutzers:** silero optional, an- und abschaltbar; eingeschaltet lädt Muxo es automatisch herunter. Settings › Subtitle files › Sync › **„silero for ffsubsync“** (aus als Standard). Einschalten startet den Job „Install silero for ffsubsync“ (`python_env::SileroInstallKind`, Fortschritt in der Zeile und in der Leiste unten). Danach bietet ffsubsyncs „Speech detection“ die Wahl „silero“. Ausschalten behält die Dateien; eine gespeicherte Wahl „silero“ wird zu WebRTC. Ohne Muxos Python (Paket D69) lässt sich der Schalter nicht einschalten und sagt, warum. silero kommt nur in Muxos eigenes Python, nicht in eines über `MUXO_PYTHON` oder einen gewählten Ordner.
- **Was installiert wird:** PyTorch für die CPU aus `download.pytorch.org/whl/cpu`. Der Linux-Build von PyPI brächte CUDA mit: allein torch 539 MB, dazu NVIDIA-Pakete von mehreren GB. Dazu `silero-vad` von PyPI, beides mit pip. `[VERIFIED]` torch 2.15.0+cpu; das Python wächst unter Windows von 238 auf 912 MB, unter Linux (WSL) von 330 auf 1268 MB; Dauer jeweils etwa 1 min.
- **Woher ffsubsync silero holt:** ffsubsync lädt es mit `torch.hub.load("snakers4/silero-vad")`, also zur Laufzeit von GitHub (`master`, ohne Prüfsumme) in den torch-Cache im Benutzerordner. `[VERIFIED]` PyTorch 2.15 fragt dabei auf stdin, ob man dem Repository vertraut; ohne Eingabe hängt der Lauf oder bricht mit `EOFError` ab. Stattdessen (Wahl des Nutzers, „PyPI + Shim“): `TORCH_HOME` liegt im Python-Ordner (`<env>/torch`). Muxo schreibt dort seine `hubconf.py` (`core/src/silero_hubconf.py`) für `main` und `master` und trägt das Repository in `trusted_list` ein. torch nimmt den Cache, lädt nichts von GitHub und fragt nichts. Das Modell kommt aus dem geprüften pip-Paket.
- **Adapter:** `[VERIFIED]` ffsubsync 0.5.1 fragt je 10 ms (480 Samples bei 48 kHz) nach Sprache, aktuelle silero-Modelle (v5/v6) verlangen mindestens 512 Samples bei 16 kHz. Jeder Aufruf scheiterte („Input audio chunk is too short“), alles galt als Stille, das Ergebnis lag 5 bis 13 s daneben; upstream gibt es weder Fix noch Issue. Muxos Shim gibt ffsubsync deshalb ein umhülltes Modell (`MuxoChunked`): Es sammelt die Fenster, rechnet silero auf jedem vollen Block (1536 Samples bei 48 kHz) der Reihe nach und gibt jedem Fenster die Wahrscheinlichkeit des letzten Blocks (Auflösung 32 statt 10 ms). `[VERIFIED]` An gesprochener Sprache (Windows-Sprachausgabe, 30 Sätze, Untertitel 2 s verschoben): ohne Adapter 4,7 bis 13,4 s daneben, mit Adapter alle Cues 110 ms nach Sprachbeginn wie bei WebRTC und auditok (100 ms); über Muxos Sync −1,89 s, Streuung 0, übernommen.
- **Python-Update:** Hat das bisherige Python silero, richtet die Neuinstallation es im neuen Ordner gleich mit ein, bevor der Zeiger umspringt (D69).
- **Bereit** heißt: Muxos Shim liegt so im Cache, wie diese Muxo-Version ihn schreibt; er wird erst nach den Paketen geschrieben und nach einem Fehlschlag der Probe wieder gelöscht. Die Probe lädt silero wie ffsubsync und lässt es 10-ms-Fenster rechnen.
- **Commands:** `silero_status`, `set_silero(on)`; `set_sync_settings` ändert den Schalter nicht. `sync_engines` blendet „silero“ aus, solange es nicht nutzbar ist, und `sync_subtitle` nimmt dann den Standard (`sync::usable_values`).
- **Tests:** Unit-Tests für Shim, `trusted_list`, `TORCH_HOME`, Ausblenden und Rückfall der Wahl, Status ohne Python; im Frontend die Zeile unter dem Schalter und die Leiste. Echt in Muxos Python (`core/tests/sync.rs`, braucht silero): Ein Stand-in-Modell bekommt ganze Blöcke in Reihenfolge, das echte Modell über `torch.hub` nimmt ffsubsyncs 10-ms-Fenster. Ohne Adapter scheitern beide. Sprache liegt nicht als Testdatei bei: die Testdateien bleiben synthetisch, ohne Rechtefrage, und WSL hat keine Sprachausgabe. Der Lauf mit Sprache ist oben als einmalig `[VERIFIED]` vermerkt.
- **Nachtrag 2026-12-07 (Re-Audit, T1): Der Shim hat in jedem Checkout dieselben Bytes.** `silero_ready` vergleicht die geschriebene `hubconf.py` byte-genau mit `SILERO_SHIM` (`include_str!`). Mit `core.autocrlf=true` checkt ein Worktree (oder ein frischer Klon) die Datei mit CRLF aus, eine aus dem Hauptordner gebaute Muxo schrieb LF: Silero galt dann als nicht eingerichtet, und ein Build aus so einem Checkout hätte nach einem Update erneut installieren lassen. `.gitattributes` legt `core/src/silero_hubconf.py` auf LF fest. Test: `the_silero_shim_has_the_same_bytes_in_every_checkout` (`core/src/python_env.rs`); im CRLF-Worktree ohne die Regel rot.

## D71 – Online-Untertitel über SubDL, Teil 1: Key, Suche, Cache, Tab (Issue #12, Inventar 7.9)

- **Zwei Teile:** (1) Key, Suche, Cache und der Tab „Online subtitles“ mit Treffern und Details (dieser); (2) Download als Job. Nach Entscheidung des Nutzers speichert „Add to file“ den Untertitel am Ort aus „Save subtitles to“ (D66) als `Film.de[.forced][.sdh].srt`, nie überschreibend, und fügt ihn wie „Add subtitle…“ (D34) als Spur hinzu; „Save only“ speichert nur. Dazu die Auswahl im Archiv und die Kontingentanzeige über `/me`.
- **API wie die alte App** (`electron/subdl/client.ts`, SubDL API v1): `GET https://api.subdl.com/api/v1/subtitles` mit `api_key` als Query-Parameter, `subs_per_page=30`, `releases=1`, `comment=1`; bis zu 5 Seiten nacheinander, weil die Sprachen über die Seiten gemischt sind. Scheitert eine spätere Seite, bleiben die Treffer bis dahin, mit Grund („Only 2 of 3 pages …“); ein solches Ergebnis wird nicht gespeichert. Antworten werden nachsichtig gelesen (Zahlen auch als Text, unbekannte Felder egal, `releases` als Texte oder Objekte). „Not found“ mit `status: false` ist ein leeres Ergebnis. **Abweichend von der alten App** zählt eine Meldung, die den Key nennt, immer als Key-Fehler, auch wenn sie „not found“ enthält („API key not found“).
- **Datenschutz wie TMDB (D29), anders als die alte App:** An SubDL gehen nur Titel, Jahr, Film/Serie, Staffel, Folge, Sprachen oder eine TMDB-/IMDb-/SubDL-ID, **nie ein Pfad oder Dateiname** (die alte App schickte den Release-Namen als `file_name`). „Fits your file“ rechnet Muxo selbst: Release-Name oder eine gelistete Release ist der Dateiname (ohne Endung, Groß/klein und `. _ -` egal, streng wie in der alten App). Settings › SubDL sagt das unter „What Muxo sends“.
- **Key** (`secrets.rs`): Eintrag `subdl-api-key` im Keyring, ohne Keyring nur für die Sitzung, wie TMDB. `Secrets` ist dafür nicht mehr auf TMDB festgelegt (`Secrets::load_for("SubDL", …)`, Methoden `key`/`set_key`/`remove_key`; Verhalten für TMDB gleich). Beim Speichern prüft Muxo den Key mit `GET /me` (nur `status` wird gelesen; die Antwort enthält Konto- und Nutzerdaten und wird nie geloggt). Der Key geht nie ans Fenster, nie in Logs: Netzwerkfehler, deren Text die URL oder den Key enthält, werden ersetzt; SubDL hängt den Key an seine Download-Links, Muxo entfernt ihn (`api_key`, `apikey`, `key`, auch `%5F`), und ein Link, der ihn danach noch enthält, wird verworfen.
- **Cache in SQLite** (Tabelle `subdl_cache`, Schema v1): Schlüssel aus allen Suchparametern (Sprachen sortiert, Titel klein), 24 h gültig, höchstens 500 Einträge (die ältesten gehen). Statt nur im Speicher wie in der alten App, damit dieselbe Suche nach einem Neustart keine Anfrage kostet. „Refresh“ fragt neu und ersetzt den Eintrag. Ein neuer oder entfernter Key leert den Cache (anderes Konto). Ein Fehler des Caches kostet nur eine Anfrage, er bricht keine Suche ab.
- **Suche als Command, nicht als Job** (wie `tmdb_search`): interaktiv, höchstens 5 × 15 s, ändert keinen Zustand. Der Download in Teil 2 wird ein Job.
- **Vorbelegung je Datei im Backend** (`library/subdl.rs`, `subdl_files`): Mit TMDB-Treffer (Film bzw. Serie der Folge) sucht Muxo per TMDB-ID, Typ, Staffel und Folge; findet die ID nichts, einmal per Name (Hinweis „No results for TMDB 27205; searched by name.“), nur wenn die ID die der Datei ist. Ohne Treffer per Name: Titel und Jahr aus dem Dateinamen bzw. die Serie mit Staffel und Folge (wie der TMDB-Abgleich). **Sprachen aus den Regeln statt einer eigenen Liste** (die alte App hatte „preferred languages“, Muxo hat Profile): die Untertitel-Slots des Profils, das der Vorschlag für die Datei gewählt hat, „Original“ aufgelöst, ohne Commentary; an SubDL als zwei Buchstaben (`de-CH` → `DE`). Sprachen ohne Zwei-Buchstaben-Code (z. B. `yue`) werden nicht gesucht, weil SubDLs Codes dafür nicht dokumentiert sind. **„Missing“**: jede Sprache eines Full- oder SDH-Slots ohne behaltene volle oder SDH-Spur (`de` gilt durch `de-CH`); hat die Datei sie nur als Forced, steht „only forced“. Gezählt werden die Spuren, die der Vorschlag behält.
- **Hinweise Forced/HI** (Port von `subtitleFlagHints`, ohne `regex`-Paket wie D66): aus Uploader-Notiz, Release-Name und SubDLs Archivnamen, in dieser Reihenfolge, mit Quelle; „HI removed“, „non-HI“, „ohne HI“ … heben HI auf; in Notizen zählt nur großes „HI“/„CC“ (sonst ist „hi“ ein Gruß). Nur Vorschläge, die Oberfläche zeigt sie umrandet mit Fragezeichen („Forced?“), SubDLs eigenes HI gefüllt.
- **Oberfläche:** Haupt-Tab „Online subtitles“ zwischen Main und Settings, beim Wechseln versteckt statt abgebaut (Suche und Treffer bleiben). Links die Dateien der Liste (Name, „Movie“ bzw. „Show · S01E02“, Untertitelsprachen als Kürzel, Forced mit „F“, eine Warn-Pill „Missing: EN · DE only forced“); Klick sucht sofort. Mitte das Suchformular (Titel, `tmdb:ID` oder `tt…`; daneben der TMDB-Titel, solange die Vorbelegung steht; Movie/Series; Jahr; Staffel und Folge nur bei Series), Sprach-Chips aus den Regeln, abschaltbar, eigene per „+ code“ und Enter; darunter Zahl, Seiten, „From the cache … · no request used“, „Refresh“, Hinweise, weitere von SubDL gefundene Titel als Chips (Suche per SubDL-ID), Filter All / Fits your file / HI / Without HI mit Zahlen, die Treffer nach Sprache gruppiert (gewählte Sprachen zuerst). Rechts die Details des gewählten Treffers. Ohne Key ein Hinweis mit „Open Settings › SubDL“. Neue Seite **Settings › Services › SubDL** (Key wie TMDB, „What Muxo sends“). Im Kontextmenü der Dateiliste „Search subtitles online“ für eine Datei. Keine neuen Tastenkürzel; Enter im Suchfeld sucht, Enter in „+ code“ fügt die Sprache hinzu.
- **Commands:** `subdl_status`, `set_subdl_key`, `remove_subdl_key`, `subdl_files`, `subdl_search(query, path, refresh)`. **Abweichung vom Plan:** statt `subdl_query_of(path)` für eine Datei liefert `subdl_files` alle Dateien auf einmal, weil die linke Liste ohnehin für jede Datei Sprachen und „Missing“ braucht.
- **Externe Links:** Muxo öffnet bisher keine Webseiten; Settings nennt den Ort des Keys als Text („account panel on subdl.com“), ohne neue Abhängigkeit.
- **Tests:** `core/tests/subdl.rs` mit einem Transport-Stand-in und echter SQLite-Datei: Antwort mit Key in Links (Key nirgends im Ergebnis, kein `file_name` gesendet), Seiten bis 5, Teilergebnis ohne Cache, Fehlerantworten, Cache (gleiche Suche, Refresh, Ablauf, Neustart, Key-Wechsel), Key-Prüfung mit `/me`, Rückfall auf den Namen, Netzwerkfehler; Vorbelegung an Fixtures mit und ohne TMDB-Treffer (braucht mkvmerge). Unit-Tests: Hinweise (die Fälle der alten App), Release-Vergleich, Key aus Links, Anfrageprüfung, „Missing“, Fehlertexte ohne Key. Frontend: Suchtext, Formular → Anfrage, Filter, Beschriftungen. `[UNKNOWN]` gegen die echte API: nicht von mir ausgeführt (kein Key), steht in `docs/e2e-pending.md`.

## D72 – Online-Untertitel über SubDL, Teil 2: Download (Issue #12, Inventar 7.9)

- **Nummern:** Teil 1 war im Branch zuerst D70; `main` vergab D70 inzwischen an silero, deshalb heißt Teil 1 jetzt D71 (beim Rebase umbenannt). Der Worktree `subtitle-batch` (#11 Teil 4a) nutzt ebenfalls D70 und muss beim Zusammenführen umnummerieren.
- **Commands statt Job (abweichend von der Ankündigung in D71, im Plan mit Begründung freigegeben):** Ein Treffer ist ein ZIP von wenigen KB; bei mehreren Untertiteln darin muss das Fenster mitten im Ablauf fragen, was ein Job nicht kann; „Add subtitle…“ (D34) ist ebenfalls ein Command. Zwei Schritte: `subdl_download(url, path)` lädt das Archiv und nennt die Untertitel darin mit Vorschlag, `subdl_take(request)` nimmt einen. Folge: kein Abbrechen und kein Retry in der Leiste unten; Spinner am Knopf, Fehler mit „Try again“.
- **Laden wie die alte App:** nur `/subtitle/<Name>.zip` (Name aus Buchstaben, Ziffern, `._-`, ohne `..`, höchstens 200 Zeichen) unter `https://dl.subdl.com`, höchstens 3 Weiterleitungen, 30 s, 20 MB. Erst mit Key; 401/403 → einmal ohne (SubDL zählt anonyme Downloads getrennt). 404/410 „SubDL no longer has this subtitle“, 429 Download-Limit, keine ZIP-Kennung `PK` → Meldung. Der Key steht nie in Log oder Meldung (wie D71).
- **Ablage** im Datenordner `temp/subdl/<SHA-256 des Links>.zip`, eine Stunde wiederverwendet (keine zweite Zählung, wenn man einen anderen Untertitel daraus nimmt oder es noch einmal versucht), über `.part` geschrieben; älteres und Reste gehen vor jedem Download, beim Start alles. Ein Archiv, das sich nicht lesen lässt, wird gelöscht.
- **Einträge:** alle Dateien des ZIPs ohne Ordner und Verschlüsselte (`archive::zip_files`, Schutz wie D59), davon SRT, ASS, SSA und VTT (wie D34). Vorschlag ohne Frage: der einzige, sonst der einzige mit Staffel und Folge des Videos (`series::detect`); sonst wählt der Nutzer aus der Liste im Detailbereich.
- **Speichern:** im Ordner aus „Save subtitles to“ (D66) als `<Video ohne Endung>.<Sprache>[.forced][.sdh].<Endung>`, so liest Muxo die Datei als Sidecar dieses Videos wieder (D34; Test mit `sidecar::read_name`/`belongs_to`). **Nie überschreiben, auch nicht bei einem Wettlauf:** Der freie Name (`extract::free_path`, jetzt für jede Endung: `Film.de.2.ass`; bei `.srt` wie bisher) wird erst mit einer leeren Datei belegt (`create_new`), der Inhalt geht über `.<Name>.muxo-part` und ersetzt nur diese eigene leere Datei. `fs::rename` allein würde unter Windows eine Datei ersetzen, die zwischen Prüfung und Umbenennen entsteht. Fehler lassen nichts zurück.
- **Sprache:** SubDLs Code, wenn er 2–3 Buchstaben hat (`DE` → `de`), sonst die aus dem Namen im Archiv, sonst keine (dann prüft der Vorschlag die Spur wie jede ohne Sprache). **Forced/HI:** die Wahl im Detailbereich (vorbelegt aus den Hinweisen aus D71), aber was der Name im Archiv sagt, gewinnt (wie F3 der alten App: „deu forced.srt“, „….sdh.srt“, „….nonhi.srt“); die Meldung sagt es dann („Taken as forced, as its name in the archive says.“).
- **„Add to file“** prüft Liste und Remux-Sperre vor dem Speichern und fügt die gespeicherte Datei über `external::import` + `add_external` hinzu (`download::add_saved`). Klappt das Hinzufügen nicht, bleibt die Datei gespeichert und die Meldung sagt beides. **„Save only“** speichert nur. „Show in folder“ im Toast zeigt nur Dateien, die SubDL in dieser Sitzung gespeichert hat (`reveal_downloaded_subtitle`, wie D65).
- **Kontingent:** `GET /me`, nur `apiAccount` (Requests und Downloads heute/Limit/übrig, Reset), Nutzerdaten werden nicht gelesen. Gelesen beim Öffnen des Tabs mit Key und nach jedem echten Download; Suchen zählen im Fenster mit (`requestsUsed`, aus dem Cache 0, mit Rückfall beide Suchen), weil `[UNKNOWN]` ist, ob `/me` selbst eine Anfrage kostet. Zeile unter dem Suchformular, ab 90 % oder leer in Warnfarbe mit Symbol.
- **Oberfläche:** im Detailbereich Abschnitt „Download“: Schalter Forced und HI mit Herkunft des Vorschlags, Hinweis auf den Speicherort, „Add to file“ (Hauptknopf) und „Save only“, ohne Datei der Liste oder ohne Key gesperrt mit Grund; bei mehreren Untertiteln eine Liste zum Wählen mit Größe und „Cancel“.
- **Nicht übernommen:** das Ziel „Untertitel-Tab“ der alten App; Muxos Untertitel-Tab ist #11 Teil 4.
- **Tests:** `core/tests/subdl.rs` mit Stand-in und selbst gebauten ZIPs: Key, dann ohne; 404, 429, kein ZIP, zu groß, zweimal abgelehnt, ZIP ohne Untertitel, fremde Links ohne Download; Ablage eine Stunde, danach neu, beim Start leer; Staffelpaket mit Vorschlag, Film ohne; Namen, Nummerierung bei `.srt` und `.ass`, Flags aus dem Namen, `_subtitles`, keine Reste, nur eigene Pfade zeigbar, fremder Eintrag abgelehnt; „Add to file“ an einer Fixture mit Sprache `de` und Forced, zweimal ohne zweite Spur (braucht mkvmerge); `/me` ohne Nutzerdaten; Anfragezähler. Unit-Tests für Link-Prüfung, Vorschlag, Name, Flags, Sprache, nie überschreiben. Frontend: Vorbelegung, Sperrgrund, Meldung, Kontingent. Die Remux-Sperre steckt im Command (`Jobs::ensure_not_remuxing`, vorhanden und getestet), ein eigener Test dafür fehlt. `[UNKNOWN]` gegen die echte API: nicht von mir ausgeführt (kein Key), steht in `docs/e2e-pending.md`.

## D73 – Online-Untertitel: Treffer als Tabelle wie in der alten App

- **Anlass:** Wunsch des Nutzers, das Design der alten App zurückzuholen (Screenshot der Trefferliste). Rein Frontend; Backend und Commands unverändert.
- **Tabelle** (`subtitle-results.tsx`) wie `online-subtitles-tab/subtitle-results.tsx` der alten App: Grid-Zeilen, klebender Kopf (wie die Spurtabelle), Spalten [Fit] · Lang · Release · Flags · [Episode] · [FPS] · [Note] · Author · [Knöpfe]. Fit und Knöpfe nur, wenn die Suche für eine Datei der Liste war; Episode, FPS und Note nur, wenn ein Treffer einen Wert hat, **berechnet aus allen Treffern** (`resultColumns`), damit ein Filter keine Spalte verschiebt. Je Sprache eine Gruppenzeile („GERMAN 3“). Flags: SubDLs HI gefüllt in Warnfarbe, „HI?“/„Forced?“ umrandet, „No HI“ als schlichter Text, sonst „—“. Klick auf die Zeile oder den Release-Namen (Knopf, Tastatur) wählt sie; gewählt `bg-primary/10` wie die Dateiliste plus Balken links.
- **Knöpfe in der Zeile:** „Save only“ und „Add to file“ wie im Detailbereich (D72), mit dessen Forced/HI. Dafür liegt der Download-Zustand jetzt im Tab (`hooks/use-subdl-downloads.ts`, je Suche und Treffer-Link), nicht mehr im Abschnitt „Download“; beide Knöpfe teilen ihn, ein Treffer lädt nie zweimal gleichzeitig. Status in der Zeile: Spinner, „Added“, „Saved“, „Pick file“, „Failed“. Braucht das Archiv eine Wahl oder schlägt es fehl, wird die Zeile gewählt und der Detailbereich zeigt Liste bzw. Fehler mit „Try again“. Eine späte Antwort einer älteren Suche landet bei deren Einträgen und ändert die gezeigte nicht. Verschiedene Treffer dürfen gleichzeitig laden (jeder hat sein eigenes Archiv, gespeichert wird nie überschreibend, D72). **Nicht übernommen:** der dritte Knopf der alten App „Open in Subtitles tab“; Muxos Untertitel-Tab (#11 Teil 4) ist noch nicht in `main`.
- **Kopf über der Tabelle:** Titel, Jahr, „Movie · 41 subtitles“, IMDb-ID; Cache-Hinweis und „Refresh“ rechts; der Filter als Segment-Umschalter statt Chips (genau einer ist aktiv).
- **Detailbereich** im Aufbau der alten App: „Selected subtitle“, Release, Chips (Sprache, SubDL, Episode, fps, Hearing impaired), Uploader, Archivname, Kasten „Same release“, „Fits these releases“, Notiz; darunter „Download“. Die Liste der Releases markiert die eigene Datei **nicht** einzeln (Abweichung vom Plan): der Vergleich steckt im Backend (`hints::normalize_release`) und würde sonst doppelt gepflegt; der Kasten „Same release“ sagt es.
- **Layout und Scrollleiste:** Detailbereich erst mit Treffern, ab `2xl` rechts (22.5rem), darunter unter der Tabelle (höchstens 45 % der Höhe). Die alte App wechselte bei `xl`; Muxo nimmt `2xl`, weil die Tabelle mit allen Spalten rund 45–54rem braucht und neben Dateiliste und Details bei 1280 px sonst seitlich scrollen würde. Dateiliste, Tabelle und Detailbereich reservieren den Platz der Scrollleiste (`scrollbar-gutter-stable`), damit beim Ändern der Fenstergröße nichts springt.
- **Tests:** `resultColumns` (nur bei Werten, unabhängig vom Filter, leere Notiz zählt nicht) und `titleLine`. Die Oberfläche prüft der Nutzer (`docs/e2e-pending.md`).

## D74 – Untertitel-Tab: hinzugefügte Untertitel im Stapel (Issue #11 Teil 4a, Inventar 7.5)

*2026-11-24*

- **Zeilen = hinzugefügte Untertitel** (Wahl des Nutzers): Der Tab „Subtitles“ (zwischen Main und Settings) zeigt jeden hinzugefügten Untertitel (D34) der analysierten Dateien als Zeile, auch die automatisch neben dem Video gefundenen (Inventar 1.9). Anders als in der alten App gibt es keine eigene Stapelliste mit Arbeitskopien in `_subtitles`, die mit Main abgeglichen werden müsste: Die Zeile *ist* die Spur; Entfernen, Sprache und Flags sind dieselben wie in der Spurtabelle. Was angehakt ist (HI, Sync, Audiospur, Auswahl), hält das Fenster (`useSubtitleBatch`, übersteht den Tab-Wechsel, nicht den Neustart); Untertitel und Ergebnisse besitzt das Backend.
- **Hinzufügen:** „Add files…“, „Add folder…“ (mit Unterordnern, `sidecar::subtitle_files`, Kommando `subtitle_files`), Ziehen aus dem Dateimanager (auf diesem Tab gehen Untertitel und Ordner nicht in die Dateiliste) und aus der Ordner-Seitenleiste, die dafür auch auf diesem Tab sichtbar ist. Jede Datei geht erst in den Dialog „Add N subtitles to videos“ (wie D60, aber über alle analysierten Dateien, vorbelegt mit `sidecar::sure_videos` über `match_subtitles`; Dateien im Remux gesperrt). Nicht Zugeordnete werden nicht hinzugefügt, es gibt also keine „nicht zugeordneten“ Zeilen. Hinzugefügt wird über `add_subtitles` je Video mit einer Sammelmeldung. Kein Knopf „Auto match“: Der Dialog ordnet beim Hinzufügen zu.
- **Ein Job je Zeile** (`subtitle-process`, `core/src/subtitle_process.rs`): erst HI (Regeln aus D66, auf Muxos Kopie, über `.muxo-part` in einem Schritt ersetzt, UTF-8, Cue-Zahl neu), dann Sync (der Kern aus D68, `sync::sync`, eigener Arbeitsordner `temp/subtitle-process/`). Ein Job statt zweier, damit ein fehlgeschlagener HI-Schritt nicht in den Sync läuft und ein abgelehnter Sync den HI-Schritt behält. HI-Regeln, Engine-Werte und Prüfung gehen beim Auftrag in die Parameter (Retry tut dasselbe). Meldung z. B. „Removed HI from X: 10 of 30 cues changed. Synced X of Y with alass: shifted by −2.0 s.“ bzw. mit „Not applied: …“ (Warnung). Ein Abbruch im Sync lässt den schon erledigten HI-Schritt stehen; die Kopie ist immer ganz.
- **Commands:** `process_subtitles(requests)` prüft je Zeile Remux-Sperre, hinzugefügte SRT-Spur mit Kopie, Audiospur, installierte Engine und ob die Zeile schon wartet oder läuft; reiht die gültigen ein und gibt für die anderen den Grund zurück. `stop_subtitle_processing` bricht alle wartenden und den laufenden `subtitle-process`-Job ab (`JobManager::cancel_kind`). Dazu `match_subtitles` und `subtitle_files`.
- **Jobs kennen die Spur:** Spalte `track` in `jobs` (Migration 3), `Job.track`, `enqueue_for_track`. Der Status einer Zeile ist der neueste `subtitle-process`- oder `subtitle-sync`-Job mit Datei und Spur; ein Einzel-Sync aus der Spurtabelle erscheint also auch hier. Beim Aufräumen alter Jobs (D36) zählt „neuester Job“ jetzt je Datei und Spur.
- **Oberfläche:** Werkzeugleiste mit „Add files…“, „Add folder…“, „Sync with“ (Engine, vorgewählt aus den Einstellungen; nicht installierte mit „(not installed)“), „Settings…“ (Settings › Subtitle files), „Stop“ während etwas läuft, „Process N“ bzw. „Process N selected“ (gesperrt mit Grund). Tabelle: Auswahl, Untertitel (Name, Sprache), Video, „Audio for sync“ (vorgewählt die erste behaltene, wie D68), HI, Sync, Status (Symbol, Text, Fortschritt), „Process“ und „⋯“ (Play in mpv, Show in Main, Retry, „Remove from the video…“ mit Rückfrage, weil die Kopie mit HI-Entfernung und Sync verloren geht). Kopf-Häkchen mit drei Zuständen, Shift+Klick für Bereiche wie in der alten App. Nicht-SRT und fehlende Kopien: HI/Sync gesperrt mit Grund. Fußzeile mit Zählern. Am Ende eines Laufs eine Sammelmeldung („Subtitles processed (N subtitles): … done · … sync not applied · … failed · … stopped“).
- **Nicht in diesem Schritt (Teil 4b):** Vorschau der HI-Entfernung mit den echten Cues einer Zeile (Auge, Hinweis „würde ändern“) und das Vorschaufenster mit Cue-Liste (Inventar 7.8). Kein „Rückgängig“ der HI-Entfernung: entfernen und neu hinzufügen.
- **Tests:** `core/tests/subtitle_process.rs` über den echten Job-Worker (brauchen mkvmerge, ffmpeg, alass): nur HI (Meldung, Kopie, Cue-Zahl, UTF-8, Original unverändert), HI und Sync in einem Job, abgelehnter Sync behält HI und Timing, Stopp ohne halbe Kopie oder Arbeitsordner, Prüfung (nichts zu tun, kein SRT, eigene Spur, fehlende Kopie), Untertitel in Ordnern; `core/tests/jobs.rs`: Spur, `cancel_kind`, Migration auf Version 3; Frontend `subtitle-batch.test.ts` (Zeilen, Sperrgründe, Ziele, Bereiche, Status, Zähler, Sammelmeldung).

## D75 – HI-Vorschau mit echten Cues, Cue-Liste mit gesteuertem mpv (Issue #11 Teil 4b, Inventar 7.7, 7.8)

*2026-11-25*

- **HI-Vorschau** (wie die alte App, `remove-hi-preview-dialog.tsx`): Im Untertitel-Tab steht neben dem HI-Häkchen jeder SRT-Zeile ein Augen-Knopf; ein Punkt `bg-warning` zeigt, dass die aktuellen Regeln dort etwas ändern würden, die Zahl steht im `title`/`aria-label` (nicht nur Farbe). Gezählt wird für alle Zeilen auf einmal (`hi_change_counts`), neu, wenn sich Cue-Zahl oder neuester Job einer Zeile ändern oder der Tab wieder gezeigt wird (er wird beim Wechsel abgebaut, also auch nach geänderten Regeln). Der Dialog zeigt nur die geänderten Cues: Nummer, Zeit, „Before“ mit gestrichenen Teilen (Wort-LCS `removed-segments.ts`, aus der alten App), „After“, und ob der Cue entfällt (leer/Musik). „Remove HI now“ reiht die Zeile nur mit HI ein (D74), „Rules…“ öffnet Settings › Subtitle files. Statt „Save“/„Save as …-nonHI“ der alten App: Muxo arbeitet auf seiner Kopie (D74); „Save as SRT without HI“ gibt es an Spuren (D66).
- **Eine Quelle für Vorschau und Entfernen:** `hi::cue_outcome` entscheidet je Cue über neuen Text und „entfällt“; `remove_counted` und `subtitles::cues::hi_preview` nutzen es beide (Test: Vorschau = Ergebnis).
- **Cue-Liste** (Inventar 7.8, Wahl des Nutzers: Seitenleiste statt eigenem Fenster): rechts im Tab eine feste Leiste `w-96` mit Filter (Text, Zeit, Nummer) und allen Cues der Kopie (`subtitle_cues`); Doppelklick oder Enter spielt ab diesem Cue. Die Leiste liest neu, wenn sich die Kopie ändert.
- **Nachtrag (nach dem Handtest, Wunsch des Nutzers): feste, einklappbare Leiste.** Die Cue-Liste steht immer rechts, sobald es Zeilen gibt, und zeigt den **aktuellen Untertitel**: Ein Klick auf eine Zeile (nicht auf Häkchen, Knöpfe oder Menü) macht ihn aktuell (Rahmen `outline-primary/50` wie die aktuelle Datei der Dateiliste, `aria-current`); die Häkchen bleiben davon getrennt die Stapelauswahl. Der aktuelle Untertitel liegt in `useSubtitleBatch` und übersteht den Tabwechsel, nicht den Neustart. „⋯ › Cues…“ und der Doppelklick auf den Dateinamen machen die Zeile aktuell und klappen die Leiste auf (Weg per Tastatur). Eingeklappt ist sie eine schmale Leiste `w-11` mit `PanelRightOpen`, gespiegelt zur Ordnerleiste (D37); offen/zu speichert das Backend (`cue_panel_open`, Standard offen). Esc klappt sie nicht mehr zu, weil sie kein Overlay mehr ist. Ohne aktuellen Untertitel, bei Nicht-SRT oder fehlender Kopie nennt sie den Grund. Der Ladehinweis erscheint erst nach 300 ms (`useDelayed`), damit schnelles Laden nicht aufblitzt; dasselbe gilt in der HI-Vorschau, deren Knöpfe beim Laden schon unten stehen.
- **Gesteuertes mpv** (Wahl des Nutzers, wie die alte App): mpv mit `--input-ipc-server` (D64 bleibt für den Play-Knopf der Spurtabelle unverändert). `platform::mpv_command` schickt einen JSON-Befehl und liest die Antwort mit derselben `request_id` (Zeitlimit 3 s über einen Lese-Thread, weil eine Named Pipe ohne `unsafe` kein Lese-Zeitlimit hat); „niemand hört zu“ ist `Ok(None)`. Kanal: Windows Named Pipe `\\.\pipe\muxo-mpv-<pid>` (`[VERIFIED]` mit `std::fs::OpenOptions`, ohne `unsafe`, mpv 0.42), sonst ein Socket im Temp-Ordner des Systems (Abweichung vom Plan: nicht im Datenordner, weil Socket-Pfade auf etwa 108 Zeichen begrenzt sind; unter Linux noch nicht geprüft). `preview::play_at`: Zeigt Muxos mpv noch dieselbe Datei mit derselben Spur, springt es (`seek … absolute`, `pause` aus); sonst wird es beendet (`quit`) und ein neues startet mit `--start`. mpv meldet seinen Pfad normalisiert (`[VERIFIED]`: `..` aufgelöst, `\`), deshalb vergleicht Muxo beide Pfade über `canonicalize`. Was gerade läuft, merkt sich die App-Schicht (`CueMpv`).
- **Commands:** `subtitle_cues`, `hi_preview_of`, `hi_change_counts`, `play_subtitle_at`.
- **Tests:** `core/tests/mpv_ipc.rs` mit echtem mpv ohne Fenster (`--vo=null --ao=null`): Antwort, Sprung, abgelehnter Befehl, `play_at` springt im laufenden mpv statt neu zu starten, nach `quit` „niemand hört zu“ (braucht mpv und mkvmerge); `preview.rs`: Argumente mit `--start` und `--input-ipc-server`; `subtitles::cues`: Zeilen, Vorschau = Entfernen; Frontend: Markierung, Filter. Der Neustart-Zweig öffnet ein Fenster und bleibt dem Handtest.

## D76 – Farbschemas der alten App (Issue #17 Teil 1, Inventar 11.2)

*2026-11-24*

- **Entscheidung:**
  - **Zehn Schemas** wie in der alten App: Default, Warm, Nord, Catppuccin, Graphite, High contrast, Everforest, Rosé Pine, Solarized, Tokyo Night, je hell und dunkel. Die CSS-Dateien kommen unverändert nach `src/themes/` (Ausnahme Nord, siehe unten), die Liste mit Name und Beschreibung steht in `src/themes/index.ts`. Hell/Dunkel bleibt getrennt davon wie in D32 (System, Light, Dark; die alte App kannte kein System).
  - **Gespeichert** als Feld `scheme` der Darstellung (`Appearance`, Schlüssel `appearance`), ein Enum `ColorScheme` mit IDs in kebab-case, die die Seite direkt als Klasse `theme-<id>` nutzt. Kein neuer Command, `set_appearance` nimmt es mit. Ohne Feld (gespeichert vor D76) gilt Default. Eine unbekannte ID (von einer neueren Version) macht die gespeicherte Darstellung unlesbar und damit zum Standard, wie schon ein unbekanntes `theme`.
  - **Anwenden:** `use-appearance.ts` setzt die Klasse am `<html>`; für den ersten Anstrich merkt sich die Seite das Schema in `localStorage` (`muxo-scheme`), wie das Theme (D32). Eine Startfarbe je Schema wie in der alten App (`STARTUP_BACKGROUNDS`) braucht Muxo nicht: das Fenster startet unsichtbar (D32).
  - **Auswahl:** Settings › Appearance › „Color scheme“ unter „Theme“, Kacheln mit drei Farbstreifen (Grund, Karte, Akzent) in der gerade sichtbaren Fassung, Häkchen an der gewählten, Beschreibung als Hinweis, „Reset“ auf Default. Radio-Gruppe wie der Segment-Umschalter, die Pfeiltasten wechseln.
  - **Standard-Schema** in `src/index.css` als `:where(:root), .theme-default`: ohne Spezifität gewinnt jede Schema-Klasse unabhängig von der Ladereihenfolge (in der alten App zeigte ein schlichtes `:root` sonst in jedem hellen Schema die Standardfarben); `.theme-default` lässt eine Vorschau das Standard-Schema in einem anderen zeigen.
  - **Schatten als Token** wie `--radius`: `--shadow-sm` … `--shadow-xl` stehen im Schema-Block, `@theme inline` verweist darauf. Vorher standen sie fest im `@theme`-Block (D11); Graphite, Catppuccin und Nord haben eigene. Die Standardwerte sind die bisherigen.
  - **Nord ohne `none`:** `[VERIFIED]` im gebauten CSS stehen Schatten und Fokusring in derselben `box-shadow`-Liste (`.shadow-sm{--tw-shadow:var(--shadow-sm);box-shadow:…var(--tw-ring-shadow), var(--tw-shadow)}`). `none` in einer Liste macht sie ungültig, mit Nords `--shadow-sm: none` verschwände der Fokusring z. B. am gewählten Segment. Nord nimmt `0 0 #0000` (sieht gleich aus).
- **Begründung:** Wunsch des Nutzers: dieselbe Auswahl wie in der alten App. Ein Enum statt freiem Text hält die IDs im Backend, in `bindings.ts` und in `src/themes/index.ts` gleich (`Record<ColorScheme, …>`, ein fehlender Eintrag scheitert am Typecheck). `#[serde(other)]` für unbekannte IDs wurde verworfen: `tauri-specta` macht daraus getrennte Typen für Lesen und Schreiben, der Lesetyp wird zu `string`.
- **Folgen:**
  - Tests: `src/themes/registry.test.ts` (jede Datei vollständig, Form-Tokens nur im hellen Block, kein Schatten `none`, `:root` nur in `:where()`), `src/themes/contrast.test.ts` (alle Paare des Style-Guides für jedes Schema, hell und dunkel), Rust: Speichern und Laden, alte Darstellung ohne Feld, unbekannte ID.
  - Die Tests lesen das CSS über Vite (`import.meta.glob` mit `?raw`), weil `src/` keine Node-Typen hat. `[VERIFIED]` Vitest ersetzt CSS sonst auch mit `?raw` durch einen leeren String; `test.css.include` in `vite.config.ts` lässt die Schema-Dateien und `src/index.css` durch.
  - Style-Guide Abschnitt 3 beschreibt jetzt Muxo (Pfade, Backend-Variante, Tests).
  - Noch offen in #17: „Custom“ (Farbbasis, Schrift, Ecken, Pillen; Teil 2), Zoom (Teil 3) und die Galerie „Preview“ der alten App, die alle Bausteine in jedem Schema zeigt.

## D77 – Schema „Custom“: Farbbasis, Schrift, Ecken, Pillen (Issue #17 Teil 2, Inventar 11.2)

*2026-11-24*

- **Entscheidung:**
  - **Wie in der alten App:** die Farben eines der zehn Schemas (D76) mit eigener Schrift (System, Segoe UI Variable, Arial, Verdana, Tahoma, Trebuchet MS, Calibri, Bahnschrift, Cascadia Mono, Consolas), Ecken (As scheme, Square, Slight, Normal, Round) und Pillen (Round, Like corners). Letzte Kachel „Custom“ in „Color scheme“, mit den Streifen der Farbbasis; ist sie gewählt, folgen die Zeilen Base colours, Font (natives Auswahlfeld, jede Option in ihrer Schrift), Corners (Kacheln mit Eck-Vorschau) und Chips and pills, je mit Punkt und „Reset“.
  - **Gespeichert** als Feld `custom: CustomLook { on, base, font, radius, pills }` der Darstellung, Enums mit kebab-case-IDs. `scheme` bleibt daneben die Wahl unter den zehn; mit `on` zeigt die App `custom.base`. Die Werte bleiben, wenn ein anderes Schema gewählt wird, wie in der alten App; zusätzlich bleibt auch das zuletzt gewählte Schema, wenn Custom an ist. Keine Variante „custom“ in `ColorScheme`, weil dessen IDs CSS-Klassen sind. Kein neuer Command. Ohne Feld (vor D77) ist Custom aus; ein unbekannter Wert macht die Darstellung zum Standard (wie D76).
  - **IDs der Ecken** nach den Bezeichnungen (`scheme`, `square`, `slight`, `normal`, `round`) statt `none/small/medium/large` der alten App; eine Rust-Variante `None` läse sich wie `Option::None`. Muxo übernimmt keine Einstellungen der alten App.
  - **Anwenden:** `resolveLook` macht aus der Darstellung Schema plus `data-font`/`data-radius`/`data-pills` (nur für Wahl, die etwas ändert), `applyLookTo` setzt Klasse und Attribute und entfernt übrige. Der Zwischenspeicher für den ersten Anstrich heißt jetzt `muxo-look` (JSON) statt `muxo-scheme` (D76 war noch nicht gemergt), `parseLook` prüft ihn Feld für Feld.
  - **Schrift als Token:** `--font-sans` im `@theme`-Block ist jetzt `var(--font-sans-system)`, ein neues Token im Standard-Block. `[VERIFIED]` im gebauten CSS: `.font-sans{font-family:var(--font-sans)}` und `--default-font-family:var(--font-sans)`, Tailwinds Wert steht in `@layer theme`; die Custom-Regeln und die Abschirmung der Vorschauen stehen außerhalb jedes Layers (geprüft mit einem Skript über das gebaute CSS).
  - **Schriften unter Linux:** dieselbe Liste; dort fehlen die Windows-Schriften meist, die App zeigt dann die Systemschrift (Hinweis an der Zeile). Die Option heißt „System“ statt „System (Segoe UI)“.
- **Begründung:** Wunsch des Nutzers: dieselben Möglichkeiten wie in der alten App. `on` statt eines Schemas „custom“ hält `ColorScheme` frei von einem Wert, der keine Datei hat.
- **Folgen:**
  - Tests: `src/themes/look.test.ts` (Auflösung, Zwischenspeicher, Attribute setzen und entfernen, ohne DOM mit kleinem Ersatzobjekt), `registry.test.ts` (eine Regel je ID und keine sonst, gleiche Werte wie die Vorschau, `:root[data-…]` als einzige Ausnahme von `:where(:root)`), Rust: Speichern und Laden, alter Stand, unbekannte Schrift.
  - `TilePicker` (Kacheln mit Vorschau) dient für Schemas und Ecken; `SchemePicker` baut darauf auf.
  - Style-Guide 3.3 beschreibt jetzt Muxo.
  - Noch offen in #17: Zoom (Teil 3) und die Galerie „Preview“.

## D78 – Zoom der Oberfläche (Issue #17 Teil 3, Inventar 11.3)

*2026-11-25*

- **Entscheidung:**
  - **70 bis 130 %** in Schritten von 5, Standard 100 (die alte App: 70–150; auf Wunsch des Nutzers bis 130, darüber wurde es zu groß). Gespeichert als `zoom` der Darstellung; ohne Feld (vor D78) 100. `set_appearance` lehnt Werte außerhalb mit Meldung ab und speichert nichts; ein Wert außerhalb in der Datenbank (von Hand, oder Grenzen später enger) zeigt beim Laden 100, der Rest der Darstellung bleibt (wie bei den TMDB-Grenzen, nur dieser Wert).
  - **Das Backend wendet ihn an:** `WebviewWindow::set_zoom` beim Speichern und beim Start, bevor das Fenster sichtbar wird (es startet unsichtbar, D32), so öffnet es ohne Sprung im gespeicherten Zoom. Scheitert `set_zoom`, bleibt die Einstellung gespeichert, die Warnung steht im Log (wie beim Theme der Titelleiste).
  - **Bedienung:** Strg + Mausrad (ein Rastschritt eine Stufe, kleine Touchpad-Bewegungen summiert, Logik der alten App), **Strg + Plus / Minus / 0** (0 = 100 %; neue Tastenkürzel mit Zustimmung des Nutzers: in Desktop-Apps üblich, ohne Maus sonst nur über die Settings erreichbar) und in Settings › Appearance „− 110 % +“ mit „Reset“ (**Stufenschalter** statt des Reglers der alten App, auf Wunsch des Nutzers: 13 Stufen auf einem schmalen Regler sind fummelig, ein Klick ist eine Stufe wie am Mausrad). Die Tasten wirken überall, auch in Textfeldern (dort ohne andere Bedeutung), nach `event.key`, also Hauptfeld und Ziffernblock, `=` auch (Plus ohne Umschalt auf US-Tastatur), mit Alt nie (AltGr). Settings › Keyboard zeigt sie unter „Whole app“.
  - **Anzeige** bei Mausrad und Tasten: „Zoom 110 %“ mittig über dem Kopf der App, an der Grenze mit „(max)“/„(min)“, nach 1,5 s ausgeblendet, `role="status"` (Style-Guide „Kurzanzeige“).
  - **Schnelle Schritte:** `changeZoom` in `use-appearance.ts` merkt sich den zuletzt angeforderten Wert, bis die Antwort des Backends ihn zeigt; so gehen zwei schnelle Rastschritte zwei Stufen weiter statt zweimal dieselbe. Lehnt das Backend ab, gilt wieder der gezeigte Wert.
  - `[VERIFIED]` In wry 0.57.3 ist `zoom_hotkeys_enabled` standardmäßig aus, WebView2 zoomt also nicht selbst (`SetIsZoomControlEnabled(false)`); Muxo behandelt Rad und Tasten allein.
- **Begründung:** Inventar 11.3 und Wunsch des Nutzers.
- **Folgen:**
  - Die Grenzen stehen in Rust (`ZOOM_MIN`/`ZOOM_MAX`/`ZOOM_DEFAULT`) und in `src/lib/zoom.ts`; `zoom.test.ts` liest `core/src/settings.rs` und vergleicht, `tauri-specta` exportiert keine Konstanten.
  - Tests: Rust (speichern und laden, Grenzen beim Speichern, Wert außerhalb beim Laden, alter Stand), `zoom.test.ts` (Stufen und Raster, Grenzen, Tasten, Mausrad mit Pause und Richtungswechsel). Ob `set_zoom` unter WSLg wirkt, ist noch nicht geprüft.
  - Style-Guide: „Stufenschalter“ neu, „Kurzanzeige“ mit Muxo-Pfaden, Segment-Umschalter nennt 130 % als größten Zoom.
  - Damit ist #17 bis auf die Galerie „Preview“ der alten App umgesetzt.

## D79 – Settings scrollen getrennt, Profile als Klappkarten, ein Default-Slot

*2026-11-25*

- **Entscheidung:**
  - **Getrenntes Scrollen:** In Settings scrollen die Navigation links und die Seite rechts je für sich (`settings-view.tsx`); die Speicherleiste der Regelseiten steht fest unter der Seite statt `sticky`. Vorher scrollten beide als ein Block in `<main>`, die Navigation lief beim Scrollen einer langen Seite mit weg.
  - **Profil als Klappkarte:** Jedes Profil ist eine eigene Karte mit dem Kopf in der Karte: Klappknopf, Nummer, Name in Überschriftgröße (`text-base font-semibold`), „Fallback“, Änderungspunkt, Reset und Verschieben/Entfernen. Vorher stand der Name als kleines Feld in der grauen Abschnittszeile über der Karte und wirkte wie eine Unterschrift. Zugeklappt fasst der Kopf das Profil in einer Zeile zusammen (Sprachen · Audio mit Default · Zahl der Untertitel-Slots mit Default, `profileSummary`). Über der Liste „Collapse all“ / „Expand all“.
  - **Klappzustand bleibt:** gespeichert im Backend unter `collapsed_profiles`, als Liste der Profilnamen (Namen sind eindeutig, D22), über Seiten- und Tabwechsel und Neustarts. Ein umbenanntes, zugeklapptes Profil bleibt zugeklappt; Namen gelöschter Profile fallen beim nächsten Umklappen heraus. Ein Link aus dem „Why“ einer Spur (D54) auf ein zugeklapptes Profil klappt es auf. Der Klappzustand ist Ansicht, kein Teil der Regeln: er macht keine Vorschläge neu und zählt nicht als ungespeicherte Änderung.
  - **Ein Default-Slot pro Art:** Ein Häkchen „Default“ nimmt es den anderen Audio- bzw. Untertitel-Slots desselben Profils (`withDefaultSlot`); keins bleibt möglich (dann setzt das Profil keinen Default dieser Art). `RuleSet::checked` behält beim Laden und Speichern nur den ersten Default-Slot je Art.
- **Begründung:** Wunsch des Nutzers; die alte App erlaubte ebenso genau einen Default je Art (`ensureExclusiveDefaults`). Mehrere Default-Slots ergaben schon vorher nur einen Default-Track (der erste behaltene auf irgendeinem Default-Slot), die Häkchen versprachen aber mehr.
- **Folgen:**
  - Gespeicherte Regeln mit mehreren Default-Slots einer Art behalten nur den ersten. Fand dieser Slot keinen Track, wurde bisher ein Track des nächsten Default-Slots Default, jetzt keiner. Die Standardregeln haben je Art genau einen Default-Slot und ändern sich nicht.
  - Tests: Rust (`the_check_keeps_one_default_slot_per_kind`, auch über gespeichertes JSON; `folded_profiles_are_tidied_and_survive_a_restart`), `rule-draft.test.ts` (Default exklusiv, Klappen, Umbenennen, Zusammenfassung).
  - Style-Guide: „Klappkarte“ neu.

## D80 – Sprünge mit Rückweg, Maus Zurück/Vor, Rahmen für jedes Ziel, neue Links

*2026-11-25*

- **Entscheidung:**
  - **Ein Weg für alle Sprünge:** Jeder Link in einen anderen Teil der App geht über `jump` in `App.tsx` (vorher setzten neun Stellen Seite und Tab je für sich). Ein Ort (`Place`, `src/lib/navigation.ts`) ist eine Settings-Seite mit Abschnitt, die Tools-Ansicht mit Karte, oder die Datei in Main mit Spur und offenem Dialog. Der Verlauf hat Zurück und Vor wie ein Browser (ein neuer Sprung nimmt das Vor), höchstens 20 Orte.
  - **Zurück:** „Back to …“ in der Kopfzeile der Settings-Seite und der Tools-Ansicht, rechts neben dem Titel (Nachtrag auf Wunsch des Nutzers: zuerst stand er als eigene Zeile darüber und schob beim Erscheinen den Inhalt etwa 40 px nach unten; die Beschreibung der Settings-Seite steht jetzt in einer eigenen Zeile, damit sie neben dem Knopf nicht neu umbricht) und die Maustaste Zurück überall im Fenster; Vor mit der Maustaste Vor. Ausgenommen: die Ordnerleiste (ihr eigener Ordnerverlauf, D37) und solange ein Dialog oder Menü offen ist. Zurück zeigt die Datei wieder (falls noch in der Liste), rahmt die Spur, an der der Link stand, und öffnet den Dialog wieder, aus dem er kam („Original language“ → TMDB-Key, Sync-Dialog → Tools oder Optionen). Ein Tab von Hand gewählt beginnt neu, wie bisher. Die Settings-Ansicht hat keine eigene Behandlung der Maustaste mehr.
  - **Jedes Ziel wird gerahmt:** neue Anker für TMDB › API key, Servers, Subtitle files › Remove text between und › Sync, die Karten der Tools-Ansicht (je Paket, mpv, 7-Zip); ohne passenden Abschnitt der Seitenkopf. „Show tools“ öffnet bei der ersten fehlenden Komponente, „Show rules“ bei der Regelseite.
  - **Einstellung „Highlight link targets“** unter Appearance › Links, Standard an; ohne Feld (vor D80) an. Aus: kein Rahmen, Scrollen und Rückweg bleiben.
  - **Neue Links:** Play-Knopf bei fehlendem mpv → mpv in Tools (der Knopf bleibt bedienbar, halb durchsichtig); Spurmenü „Rules for “without HI”…“ → Subtitle files › Remove text between; Sync-Dialog „Engine options…“ → Subtitle files › Sync und, bei fehlender Engine, „Show in Tools“ → ihr Paket. Bewusst nicht verlinkt: Zoom-Anzeige, Theme-Knopf, Erfolgsmeldungen. „Show log“ an Fehlermeldungen folgt mit dem Live-Log.
- **Begründung:** Wunsch des Nutzers: aus einem Dialog zu einer Einstellung geleitet, führte kein Weg zurück, und nur der Link aus dem „Why“ rahmte sein Ziel.
- **Folgen:**
  - `keepAtTop` liegt jetzt in `linked.ts` (Settings und Tools-Ansicht); `returnPath` entfällt, `goTo` prüft die Liste selbst.
  - Settings › Keyboard nennt Maus Zurück/Vor unter „Whole app“.
  - Tests: `navigation.test.ts` (Zurück, Vor, mehrere Schritte, neuer Sprung nimmt Vor, Grenze, Namen); Rust (Standard an, alter Stand an, gespeichert aus). Maustasten, Dialoge und Rahmen sind nicht automatisch geprüft (kein DOM in den Tests).
  - Style-Guide: „Sprungziel und Rückweg“ neu.
- **Nachtrag (2026-11-25, Merge der Branches für #11 Teil 4, #12 und #17):** Die Tabs „Subtitles“ (D74, D75) und „Online subtitles“ (D71–D73) entstanden parallel und kannten die Sprünge nicht; beim Zusammenführen angeglichen:
  - **Tabs:** Main | Subtitles | Online subtitles | Settings, die Reihenfolge der alten App. Die Ordner-Seitenleiste fehlt auf Online subtitles (eigene Dateiliste), im Subtitles-Tab bleibt sie (Ziehen in den Tab, D74).
  - **Orte:** `Place` kennt beide Tabs als Ort ohne weitere Angaben, sie behalten ihren Zustand selbst. `placeHere` bestimmt den aktuellen Ort nach dem Tab zuerst; vorher hätte die in Main offene Tools-Ansicht auch auf einem anderen Tab als Ort gegolten (Regressionstest in `navigation.test.ts`).
  - **Links mit Rückweg:** Subtitles › „Settings…“ → Subtitle files (Seitenkopf); HI-Vorschau › „Rules“ → Remove text between, der Dialog öffnet sich beim Zurück nicht wieder (sein Zustand liegt im Tab); Zeilenmenü „Show in Main“ → die Spur; bei fehlendem mpv wird „Play in mpv“ zu „Show mpv in Tools“ (die Cue-Liste behält den Hinweis); Online subtitles › „Open Settings › SubDL“ → API key (neuer Anker); Dateimenü „Search subtitles online“ ist jetzt ein Sprung statt eines Tabwechsels von Hand, zurück führt zur Datei.
  - **„Back to …“** im Subtitles-Tab vorn in der rechten Knopfgruppe, im Online-Tab rechts neben „Files“ (Zeile so hoch wie der Knopf); nichts verrückt, wenn er erscheint.
  - Settings › Keyboard: „Switch between the tabs“ statt „Main and Settings“.

- **Nachtrag (2026-12-06, UI-Audit P8, C5, C6, C8, C9): Main und Subtitles-Tab verbunden.**
  - **Main → Subtitles-Tab:** Das Spurmenü eines hinzugefügten Untertitels beginnt mit „Edit in Subtitles tab…“; es öffnet dessen Editor im Subtitles-Tab (Timing, HI-Vorschau), über `subtitleBatch.setEditing` in `App.tsx`. Im Bulk edit beginnt das Zeilenmenü eines Untertitels mit „Open N added subtitle(s) in Subtitles tab“, wenn Folgen der Zeile dort gelistet sind (`addedKeys` in `subtitle-batch.ts`): der Tab öffnet sich mit genau diesen Zeilen ausgewählt.
  - **„Show in Main“ bleibt in der Gruppe:** Gehört die Datei zur gezeigten Staffel oder Serie, springt „Show in Main“ dorthin statt in die Einzelansicht (`placeForTrack` in `navigation.ts`). Die Gruppenansicht wird dazu neu aufgebaut (Zähler im `key`), mit der Folge und ihrer Staffel aufgeklappt (`initiallyOpen`, `initiallyOpenSeasons`), die Spur wird wie in der Einzelansicht gerahmt; Bulk edit schaltet sich ab. Sonst wie bisher die Datei allein.
  - **Querverweise statt doppelter Einträge (C9):** Das Zeilenmenü im Subtitles-Tab bekommt „Rules for “without HI”…“ unter „Preview HI removal…“, wie in Main. „Compare cues“ bleibt in Main, „Edit“ bleibt im Subtitles-Tab; beide Seiten führen über die neuen Einträge zueinander.
  - **Leerzustand (C8):** Der Subtitles-Tab sagt, dass Untertitel im Video selbst dort nicht erscheinen, und nennt „Add as track without HI“ in Main.
  - **Nebenwirkung:** Ein Rückweg aus Settings zu einer Spur in einer eingebetteten Folgenkarte (`fromFile` mit der gezeigten Gruppe) klappt die Folge jetzt ebenfalls auf und rahmt die Spur.
  - Tests: `navigation.test.ts` (Gruppe nur, wenn die Datei dazugehört), `group-view.test.ts` (gezeigte Folge und ihre Staffel offen), `subtitle-batch.test.ts` (`addedKeys`). Scrollen und Rahmen in der Gruppenansicht sind nicht automatisch geprüft (kein DOM), siehe `docs/e2e-pending.md`.

## D81 – Start ohne weißes Fenster, Tailwind sucht nur in `src/`

*2026-11-25*

- **Anlass:** Video des Nutzers, `npm run tauri dev`: etwa 8–10 s weißes Fenster, dann die dunkle App.
- **Gemessen** (WebView2 über den DevTools-Port, Skript außerhalb des Repos):
  - Release: Fenster nach 0,27 s sichtbar, React zeichnet nach 0,39 s, 28 Dateien.
  - Dev: Fenster nach 1,4 s, React nach 10–11 s, 236 Dateien, davon 181 Module.
  - Die Wartezeit in Dev ist das Übersetzen des Modulbaums durch einen frisch gestarteten Vite-Server (`DEBUG=vite:time`, rund 8,5 s), ohne einzelnen Hauptschuldigen (`react-dom`, `lucide-react`, `App.tsx`, `index.css`). Ein Neuaufbau des Abhängigkeits-Caches ist widerlegt (zweiter Lauf gleich langsam).
- **Ursache des Weiß:** Das Backend zeigt das Fenster am Ende seines Starts (D32), die Seite hat dann noch kein CSS, und WebView2 malt sein Standard-Weiß.
- **Entscheidung:**
  - **Fensterhintergrund vor dem Zeigen** aus dem gespeicherten Theme (`Theme::start_background`, `apply_start_background`): dunkel `rgb(22, 22, 24)`, hell weiß; „System“ nach dem Betriebssystem. Andere Farbschemata haben einen etwas anderen Ton, nur bis zum ersten CSS. WebView2 zeigt diese Farbe, bis die Seite selbst malt. Geprüft mit Bildschirmproben des Fensters (ffmpeg `gdigrab`): Dev vorher ~9 s weiß, jetzt vom Erscheinen an dunkel.
  - **Tailwind nur in `src/`** (`@import "tailwindcss" source(".")`): Ohne Angabe durchsuchte es das ganze Repository samt nicht ignorierter Tool-Ordner (`tools-01/`, 4.563 Dateien, 108.836 statt 3.801 Kandidaten, ~0,43 s statt 0,03 s je Durchlauf, jede Datei als Watch-Datei bei Vite). Das gebaute CSS verliert 87 Selektoren (73,5 → 65,9 KB), keiner davon wird in `src/` als Klasse benutzt.
- **Verworfen:**
  - Fenster erst nach dem ersten Bild zeigen: In Dev wären dann ~10 s gar nichts zu sehen, und ein JavaScript-Fehler ließe die App unsichtbar.
  - Lade-Hinweis, Vite-Warmup, `lucide-react` als Einzel-Icons: Aufwand ohne klaren Nutzen, Dev bleibt Dev.
- **Offen:** Beim Erscheinen zeigte eine Probe einmal Schwarz (unter 0,5 s); vermutlich die Einblend-Animation von Windows, nicht geklärt. Linux (WebKitGTK) nicht geprüft.

## D82 – Jobs melden ihr Ergebnis als Feld (Audit Frontend-Logik, A2)

*2026-11-25*

- **Anlass:** Audit `audit/2026-11-25_frontend-logik.md`, Punkt A2: Das Fenster las Ergebnisse aus Texten des Backends. „Not applied“ in der Meldung hieß „Sync abgelehnt“ (`subtitle-batch.ts`, `subtitle-sync.ts`), `title.startsWith("Add ")` hieß „als Spur hinzugefügt“, die Meldung eines Extract-Jobs war der Pfad (`subtitle-extract.ts`; auch `reveal_saved_subtitle` las ihn so), und `title.startsWith("Update")` unterschied Update und Installation (`tools-panel.tsx`). Eine umformulierte Meldung hätte einen abgelehnten Sync als Erfolg gemeldet.
- **Entscheidung:**
  - `Job` bekommt `outcome: Option<JobOutcome>`, gespeichert als JSON in der neuen Spalte `outcome` (`jobs` v4). `JobOutcome` ist `SubtitleSaved { path, added }` (Extract) oder `SyncEnded { applied }` (einzelner Sync und Stapel mit Sync). Arten ohne mehr als „erfolgreich“ melden keins, auch der Stapel nur mit HI-Entfernung.
  - `JobContext::finish(message, outcome)`. Nur ein erfolgreicher Job behält es; Start und Retry leeren das Feld, Abbruch und Fehler schreiben keins.
  - Die Meldung bleibt der Text zum Anzeigen und wird nicht mehr ausgewertet. Das Tools-Panel zeigt den Jobtitel („Update MKVToolNix failed“) statt ihn zu zerlegen.
  - **Migration:** Ältere beendete Jobs bekommen das Feld einmalig aus ihren Texten, nach denselben Regeln, die das Fenster bisher anwandte (`LIKE '%not applied%'`, Titel `Add %`, Meldung als Pfad). Das ist die letzte Stelle, die diese Texte dafür liest.
  - Ein Ergebnis, das nicht gelesen werden kann (z. B. aus einer neueren Muxo-Version), wird geloggt und weggelassen; die Jobliste lädt trotzdem.
- **Begründung:** D7: Das Backend weiß, was passiert ist (`SyncOutcome.applied`, Pfad, `ExtractMode`), und sagt es; das Fenster rät es nicht aus Wörtern.
- **Folgen:**
  - Tests: Ergebnis gespeichert und nach Neustart gelesen, Retry leert es, unlesbares Ergebnis, Migration alter Zeilen (`core/tests/jobs.rs`); Stapel und einzelner Sync (`subtitle_process.rs`), Extract als Job (`extract.rs`); im Fenster gilt eine Meldung „Not applied“ ohne Feld nicht mehr als abgelehnt.
  - Ältere Muxo-Versionen öffnen die Datenbank nicht mehr (Schema `jobs` v4 ist neuer, wie bei jeder Migration).

## D83 – Den Remux-Stand bestimmt das Backend (Audit Frontend-Logik, A3 Remux)

*2026-11-25*

- **Anlass:** Audit `audit/2026-11-25_frontend-logik.md`, Punkt A3 (Teil Remux): Das Fenster bestimmte aus Jobs und Liste selbst, wo eine Datei mit Remux und Quick-Edit steht (`latestRemuxJobs`, `remuxOf`, `isRemuxing`, `isDone`), den laufenden Remux-Lauf (`remuxBatch`), die Zahl für „Remux N ready“ (`App.tsx`, dieselbe Regel wie `remux::ready_to_remux`), welche Dateien Quick-Edit schreiben kann (`quickEditable`) und wie viele Jobs gerade schreiben (`writingJobs`). Anlass war der Plan für den Fortschritt in der Taskleiste, der den Lauf sonst ein zweites Mal hätte rechnen müssen.
- **Entscheidung:**
  - `core/src/work.rs`: `work_view(jobs, files) -> WorkView` mit `files` (je Datei `FileWork`: `Waiting`, `Running` mit Fortschritt und Meldung, `Failed` mit Fehler und „unterbrochen“, `Done` mit dem Eintrag der Liste; Art Remux oder Quick-Edit, Job-ID), `ready`, `quickEditable`, `batch` (`RemuxBatch`) und `writing`. Vorrang wie bisher: Ein wartender oder laufender Job gewinnt, dann „erledigt“, dann ein fehlgeschlagener Versuch. Eine Datei, die nicht mehr in der Liste ist, gilt als erledigt, solange ihr letzter erfolgreicher Job gespeichert ist (D55).
  - **Eine Regel „bereit“:** `remux::ready_for_remux(file, busy)` gilt für „Remux all ready“ und für die Zahl im Fenster.
  - **Eigenes Event:** `WorkChanged(WorkView)` über einen eigenen `Coalescer` (höchstens alle 150 ms wie die Liste) und das Command `work_view` für das erste Bild. Angestoßen von jeder Job-Änderung (der Callback merkt sich die Jobs) und direkt nach jedem `LibraryChanged`, also auch, wenn eine Änderung von Hand „Done“ wegnimmt. Der Sender liest erst die gemerkten Jobs, dann die Liste, nie beide Locks zugleich.
  - Das Fenster liest nur noch nach (`src/lib/work.ts`: `of`, `locked`, `quickEditable`). Gelöscht: `latestRemuxJobs`, `remuxOf`, `isRemuxing`, `isDone`, `remuxBatch`, `quickEditable`, `writingJobs`. Die Formulierung der Meldungen (`describeRemuxFinished` u. a.) bleibt im Fenster.
- **Begründung:** D7. Die Regeln standen teils doppelt (`ready_to_remux`, Sperre über `busy_reason`). Danach kann der Fortschritt in der Taskleiste `WorkView.batch` im selben Sender lesen, ohne eigene Rechnung.
- **Folgen:**
  - Der Fortschritt in Zeile, Details und Banner kommt gebündelt höchstens alle 150 ms statt bei jedem Prozent.
  - Der Schnellfilter „Ready“ zeigt eine Datei im Remux weiter (wie vorher); nur „erledigt“ kommt jetzt aus dem Backend.
  - Tests: die Fälle aus `remux-jobs.test.ts` als Unit-Tests in `work.rs`; `remux_job.rs` prüft an drei Stellen, dass `WorkView.ready` gleich `ready_to_remux` ist.
  - Offen aus A3 (eigener Plan): Fähigkeiten im Kontextmenü (`fileMenu`), `needsReview`, Untertitel in der Seitenleiste, Aktivitäten außer Remux, Installationsstand, `pendingUpdate`, `languageSource`.

## D84 – Fakten je Datei und der übrige Arbeitsstand aus dem Backend (Audit Frontend-Logik, A3 Rest)

*2026-11-25*

- **Anlass:** Audit `audit/2026-11-25_frontend-logik.md`, Rest von A3: Das Fenster entschied selbst, ob eine Datei einen Blick braucht (`needsReview`, `tmdbUncertain`), woher ihre Originalsprache kommt (`languageSource`, auch vor der Analyse), welche Untertitel schon hinzugefügt sind (Seitenleiste), was das Kontextmenü erlaubt (`fileMenu`), was unten läuft und was abgebrochen ist (`activities`, Hinweise), wie die Installation eines Tools steht und ob ein Update aussteht (`pendingUpdate`).
- **Entscheidung:**
  - **Fakten je Datei** (`core/src/library/facts.rs`): `LibraryFile.facts` mit `needs_review`, `tmdb_uncertain` und `original` (Code, Grund, unsicher). Sie entstehen an einer Stelle, in `Library::snapshot()`; im Backend gelten die Methoden (`needs_review()`, `original_source()`), nicht das Feld. `original` kommt bei analysierten Dateien aus dem Vorschlag, sonst aus `given_original` (von Hand, für die Serie, TMDB). `LibrarySnapshot.added_subtitles`: Untertitel-Dateiname ohne Groß-/Kleinschreibung → Dateien, zu denen er hinzugefügt wurde.
  - **Arbeitsstand** (`work.rs`, D83) erweitert: `actions` je Datei (Remux, Re-analyse, Revert, Untertitel hinzufügen, Zeigen, Grund gegen Quick-Edit als `QuickEditRefusal`; ersetzt `quick_editable`), `activities` (Analyse, TMDB, Untertitel speichern, Sync, silero mit Anzahl, angezeigtem Job, Fortschritt und IDs für Cancel), `analysing`, `analysis_stopped` mit `pending`, `tmdb_stopped` und `tool_jobs` (neuester Installationsjob je Paket).
  - **Updates:** Die App merkt sich das letzte Ergebnis von „Check for updates“; jeder Tools-Status trägt je Paket `pending_update` (`tool_install::pending_update`). `check_tool_updates` gibt Ergebnis und Status zusammen zurück.
  - Das Fenster formuliert nur noch: Beschriftungen der Leiste, Hinweise, Texte im Menü und im Tools-Panel.
- **Begründung:** D7. Die Commands prüfen beim Ausführen weiter selbst (Sperre); die Anzeige folgt jetzt denselben Fakten des Backends.
- **Folgen:**
  - Sichtbar: Die Herkunft der Originalsprache vor der Analyse nutzt die Texte des Backends („Set by you for this file“, „TMDB: Inception (2010)“ ohne „· Movie“), wie schon bei analysierten Dateien.
  - Der Listen-Snapshot wird je Datei um einige Felder größer (nicht gemessen).
  - Tests: die Fälle der früheren Frontend-Tests als Rust-Tests in `facts.rs`, `work.rs` und `core/tests/tool_install.rs`; die Frontend-Tests prüfen nur noch die Texte.
  - Bleibt im Fenster: Nachschlagen des Untertitelnamens ohne Groß-/Kleinschreibung in der Seitenleiste (gegen die Liste des Backends); `tmdbOfFile` zum Anzeigen der TMDB-Antwort.

## D85 – Standard-Audiospur, Untertitel-, Archiv- und Kontingent-Fakten aus dem Backend (Audit Frontend-Logik, A4)

*2026-11-25*

- **Anlass:** Audit `audit/2026-11-25_frontend-logik.md`, Punkt A4: Fachliche Standardwerte und Fähigkeiten standen nur im Fenster. Die Standard-Audiospur eines Syncs (`defaultAudio`, `rowAudio`; das Backend verlangte eine feste Spur-ID), ob ein Untertitel SRT ist und warum HI-Entfernung, Sync oder „Save as SRT“ nicht gehen (`batchRows` mit Regex, `blockedReason`, `saveBlocked`, `AddedSubtitleMenu`), welche Archive sich öffnen lassen (`opensLikeFolder`, `archiveHint`) und das SubDL-Kontingent nach einer Suche (`withRequests`).
- **Entscheidung:**
  - **Sync-Audio:** `sync::default_audio(tracks, proposal)`: die erste behaltene eigene Audiospur in der vorgeschlagenen Reihenfolge, sonst die erste entfernte (seit D120 zuerst eine in der Sprache des Untertitels, je Untertitel). `facts.sync_audio` zeigt sie; `SyncRequest.audio_track_id` und `ProcessSyncRequest.audio_track_id` sind jetzt optional, ohne Angabe wählt das Backend dieselbe Spur („The video has no audio track to sync to.“, wenn keine da ist).
  - **Untertitelspuren:** `facts.subtitles` je Untertitelspur mit `srt`, `process_blocked` (`subtitle_process::process_blocked`, ohne Festplattenzugriff aus `external.missing`) und `save_blocked` (`extract::extractable`). Die Spurtabelle bekommt sie als `subtitleChecks`.
  - **Archive:** `FolderEntry.opens` und `closed_reason`, gesetzt an einer Stelle (`archive::mark_openable` in `folders::read_folder`): Ordner und ZIP immer, RAR und 7z nur mit 7-Zip.
  - **SubDL:** `Subdl` merkt sich das zuletzt von `/me` gelesene Konto und zählt die Anfragen jeder Suche dazu (`subdl::with_requests`); `SubdlResult.account` trägt es zurück.
  - Die Konstante `TEXT_SUBTITLE_CODECS` geht nicht mehr an das Fenster; nur `saveBlocked` hatte sie gebraucht.
- **Begründung:** D7. Die Regeln standen teils doppelt (`subtitle_process::check`, `extract::extractable`, `archive::is_openable`).
- **Folgen:**
  - Sichtbar: Die Gründe übernehmen die Texte des Backends (z. B. „Muxo's copy of a.srt is missing; add the subtitle again.“, „HDMV PGS is an image subtitle; it cannot become text.“).
  - Wird 7-Zip installiert, öffnen sich RAR und 7z erst nach dem nächsten Lesen des Ordners (vorher: sofort mit dem Tools-Status).
  - Tests: die früheren Frontend-Fälle als Rust-Tests (`facts.rs`, `core/tests/folders.rs`, `core/tests/subdl.rs`); die Frontend-Tests prüfen nur noch die Anzeige.

## D86 – Zoom-Grenzen, SSH-Schlüsselname und Folgen-Kennung aus dem Backend (Audit Frontend-Logik, A5)

*2026-11-25*

- **Anlass:** Audit `audit/2026-11-25_frontend-logik.md`, Punkt A5: kleine Doppelungen. Die Zoom-Grenzen standen in `zoom.ts` und `settings.rs` (ein Test las die Rust-Quelle als Text), der Name von Muxos Schlüssel auf dem Server (`muxo-server-<id>`) im Leitfaden, und die Folgen-Kennung im Namen (S02E03, 2x03) wurde mit einem eigenen Regex markiert.
- **Entscheidung:**
  - `settings::ZOOM_LIMITS` und `ssh::KEY_COMMENT_PREFIX` gehen als Konstanten `ZOOM_LIMITS` und `SSH_KEY_COMMENT_PREFIX` über die Bindings an das Fenster; `key_comment` nutzt den Präfix. Die Schrittweite (5) bleibt im Fenster, sie betrifft nur die Bedienung.
  - `series::episode_code_span(name)` findet die Kennung wie `series::detect` und gibt ihre Stelle in UTF-16-Einheiten zurück (wie JavaScript-Strings zählen). `match_episodes` liefert je Untertitel `EpisodeMatch { episode, code }`; der Zuordnen-Dialog des Untertitel-Tabs fragt die Stellen über das neue Command `episode_codes` ab. `episodeCodeParts` zerschneidet nur noch an dieser Stelle.
- **Begründung:** D7; eine Quelle für Grenzen, Namen und die Erkennung der Folge.
- **Folgen:**
  - Markiert wird nur noch die Kennung, die auch die Zuordnung benutzt (vorher markierte der Regex auch weitere Treffer im Namen).
  - Der Test, der `settings.rs` als Text las, entfällt; die Konstanten kommen aus dem Backend.
  - Tests: `series.rs` (Stellen, auch mit Umlaut), `sidecar.rs` (`episode_matches_with_codes`); im Fenster nur noch das Zerschneiden.

## D87 – Kleine Korrekturen aus dem Regel-Audit (Punkte 2, 4, 5, 14)

*2026-11-25*

- **Anlass:** `audit/2026-11-25_regeln-2-15.md`.
- **Entscheidung:**
  - **Keine stillen Fehler mehr** (Punkt 5): Die Engines der Sync-Einstellungen, der Speicherort im Download-Abschnitt der Online-Untertitel und die Standard-HI-Regeln für „Reset“ werden über `useBackendValue` gelesen; ein Fehler steht mit Grund da (die Sync-Seite zeigte vorher dauerhaft „Reading…“). Schlägt die Zählung „würde ändern“ im Untertitel-Tab fehl, nennt der Tooltip des Vorschau-Knopfs den Grund, statt dass der fehlende Punkt „ändert nichts“ sagt.
  - **`default_hi_rules`** liefert `Result<HiRules, AppError>` wie jeder Command (Punkt 4).
  - **Startwerte aus dem Backend** (Punkt 2), als Konstanten der Bindings wie `ZOOM_LIMITS` (D86): `SIDEBAR_WIDTHS` und `FILTERABLE_KINDS` (`core/src/folders/mod.rs`), `NEW_SERVER` (`ServerInput::new_server`, dafür `Serialize`). `src/lib/folder-sidebar.ts` und `src/lib/servers.ts` behalten ihre Namen, holen die Werte aber aus den Bindings.
  - **Doku** (Punkt 14, Nebenbefund): Prüfschritte für entfernte Tasten der Spurtabelle aus `docs/e2e-pending.md` gestrichen; D21 nennt 12 npm-Laufzeitpakete.
- **Nicht entschieden:** Punkt 7 (Plattform-Weichen außerhalb von `platform.rs`) und Punkt 11 (Tests bei Layout-Fixes) betreffen die Regeln selbst; offen beim Nutzer.
- **Folgen:**
  - Tests: Standardbreite zwischen den Grenzen (`folders`), „New server“ braucht nur Name, Adresse und MAC (`servers`). Die Fehleranzeigen in Komponenten haben keinen automatischen Test (kein Renderer, wie `e769646`); sie stehen in `docs/e2e-pending.md`.

## D88 – Systemverhalten nur in `platform.rs` (Regel-Audit, Punkt 7)

*2026-11-25*

- **Anlass:** `audit/2026-11-25_regeln-2-15.md` Punkt 7 und die neu gefasste Regel in AGENTS.md §10: Unterschiede im Verhalten des Systems stehen nur in `platform.rs`; Name, Ort und Installationshinweis eines Tools je System bleiben mit `cfg!` bei der Beschreibung des Tools.
- **Entscheidung:** Vier Stellen ziehen um, ohne Änderung im Verhalten:
  - `platform::paths_equal` (vorher `same_path` in `folders/favorites.rs`): unter Windows ohne Groß- und Kleinschreibung, unter Linux genau; ein Trenner am Ende zählt nicht.
  - `platform::NULL_DEVICE` (vorher in `python_env::run_env`): `nul` bzw. `/dev/null`.
  - `platform::SYMLINKS` und `platform::make_symlink` (vorher `cfg!(unix)` und zwei `make_symlink` in `python_env.rs`): Links aus Tool-Archiven nur unter Unix.
  - Bleiben, weil sie ein Tool beschreiben: `tools.rs` (Python-Name, Fundorte und Hinweise für 7-Zip und mpv), `tool_install.rs` (Name des alass-Downloads), `python_env.rs` (Layout `Scripts` bzw. `bin` der Python-Umgebung).
- **Folgen:**
  - Tests: `platform.rs` (Pfadvergleich je System, Gerät und Links); die vorhandenen Tests für Favoriten und Python-Archive laufen unverändert.
  - Der Unix-Zweig von `make_symlink` wird unter Windows nicht kompiliert (kein Linux-Ziel installiert); er ist derselbe Aufruf wie vorher und wird beim nächsten Linux-Test unter WSL gebaut.

## D89 – Spuränderungen, Flags, Verschieben und SubDL-Vorschläge aus dem Backend (Audit Frontend-Logik, A1)

*2026-11-25*

- **Anlass:** `audit/2026-11-25_frontend-logik.md`, Punkt A1. Welche Flags eine Spurart hat, stand viermal (Fenster `flagsFor`, `writes_change`, `remux::track_options`, `quick_edit.rs`); was sich an einer Spur ändert (`diffOf`, `keptPositions`), wohin sie sich verschieben lässt (`movable`) und Forced/HI eines SubDL-Treffers (`isHearingImpaired`) rechnete das Fenster selbst. Der im Audit vermutete Fehlerfall (leerer Name gegen keinen Namen) tritt nicht auf: Datei, Hand-Änderung und Vorlage liefern nie einen leeren Namen.
- **Entscheidung:**
  - `TrackFlag` mit `applies(kind)` ist die eine Liste; Remux und Quick-Edit schreiben danach (in unveränderter Reihenfolge der Argumente), `writes_change` liest sie. Für das Fenster als Konstante `TRACK_FLAGS` (Liste je Art), nicht je Spur.
  - Jede Spur im Vorschlag hat `changes` (entfernt, Position in der Datei / vorgeschlagen, verschoben, Sprache, Name, geänderte Flags) und `movable` (hoch/runter nach `kept_of_kind`, derselben Regel wie `move_track`). `writes_change` ist dieselbe Rechnung.
  - SubDL: `FlagHints::take` ist die Regel für Forced/HI (ein Hinweis setzt, „no HI“ gewinnt); `download::flags_for` und `present` nutzen sie, jeder Treffer hat `suggested`.
  - Das Fenster formuliert nur noch (`changeRows`, `changesOf`) und schlägt nach (`carries`).
- **Abweichung, die jetzt sichtbar wird:** Für Spuren der Art „other“ schrieben Remux und Quick-Edit schon immer Default, Original und Enabled; die Tabelle zeigte dafür keine Flags. Jetzt zeigt sie sie.
- **Größe:** Gemessen über 27 Fixtures mit 419 Spuren (`serde_json`, Standardregeln): Mit Flags je Spur wären die Vorschläge um 21,6 % gewachsen (217 B je Spur). Mit den Flags als Konstante je Art sind es **+14,0 %** (139 B je Spur, `changes` und `movable`). Hochgerechnet auf 450 Dateien mit durchschnittlich 15,5 Spuren rund 1 MB mehr je `LibraryChanged` (Schätzung, nicht in der App gemessen). Noch kleiner ginge es durch Weglassen leerer Werte; das lohnt erst, wenn große Listen spürbar langsam werden.
- **Folgen:**
  - Tests: Flags je Art und dieselben Listen in der Konstante, Positionen, verschoben/entfernt, Ränder beim Verschieben, `writes_change` gleich `changes` (`proposal.rs`); Forced/HI mit Hinweisen und „no HI“ (`subdl/hints.rs`), `suggested` im Suchergebnis (`core/tests/subdl.rs`); im Fenster nur noch die Texte und das Nachschlagen.
  - Behoben nebenbei: `use-folder-sidebar.test.ts` ließ sich seit D87 nicht laden (die Attrappe der Bindings kannte die neuen Konstanten nicht); sie nimmt jetzt die echten Konstanten.

## D90 – Remux-Probelauf und Fortschritt in der Taskleiste (Inventar 6.8, 6.9)

*2026-11-25*

- **Anlass:** Wunsch des Nutzers (Migration aus MKV Track Worker): „Remux: Probelauf, Fortschritt in der Taskleiste“.
- **Entscheidung:**
  - **Probelauf als Anzeige, nicht als Schalter:** Ein Symbol-Knopf „Show mkvmerge command“ in der Titelzeile der Details öffnet einen Dialog mit dem Befehl, den „Remux“ jetzt ausführen würde (Monospace, „Copy“). Nichts wird ausgeführt oder geschrieben. Die alte App hatte `processing.dry_run` als Einstellung, mit der „Remux“ still nur den Befehl loggte; vergessen, schreibt der Remux nichts. Ohne Ausgabeordner fragt das Fenster wie beim Remux zuerst danach.
  - **Eine Prüfung für Job und Probelauf:** `remux::remux_input` (in der Liste, analysiert, hinzugefügte Untertitel vorhanden) mit denselben Meldungen wie bisher im Job. `remux::command` baut den Aufruf mit `remux::arguments` und dem freien Endnamen (`target_path`), nicht der `.partial.mkv`; der Hinweis im Dialog nennt die Zwischendatei. Die Liste ist nur für die Eingabe gesperrt, die Suche nach dem freien Namen geht ohne ihren Lock auf die Platte.
  - **Quoting im Plattform-Modul** (Regel D88): `platform::command_line` mit `quote_windows` (Regeln von `CommandLineToArgvW`: Leerzeichen und Anführungszeichen, Backslashes davor verdoppelt) bzw. `quote_posix` (einfache Anführungszeichen, `'` als `'\''`). Der Hinweis im Dialog warnt, dass in cmd.exe ein `%` in einem Spurnamen anders wirken kann.
  - **Taskleiste aus dem Arbeitsstand:** Der Sender von `WorkChanged` (D83) setzt nach jedem Senden den Fortschritt am Taskleisten-Knopf des Hauptfensters: „Normal“ mit dem Prozent des Remux-Laufs (`work::taskbar_percent`, aus `WorkView.batch`), solange einer wartet oder läuft, danach ausgeblendet; nur bei einer Änderung. Quick-Edit und Analyse zeigen dort nichts, wie in der alten App. `set_progress_bar` schickt nur eine Nachricht an die Ereignisschleife und wartet nicht (tauri-runtime-wry), darf also aus dem Sender-Thread kommen. Ein Fehler wird geloggt und nicht wiederholt.
- **Folgen:**
  - Tests: Quoting beider Regeln und `command_line` (`platform.rs`); Taskleiste nur für Remux-Läufe, 0 % beim Warten, aus ohne Lauf (`work.rs`); Befehl gleich `arguments` mit „Film (2).mkv“ als Ziel, nichts geschrieben, dieselben Ablehnungen wie der Job (`core/tests/remux_job.rs`).
  - Nicht automatisch testbar: der Taskleisten-Knopf selbst und der Dialog (laufende App, kein Renderer für Komponenten); Prüfschritte in `docs/e2e-pending.md`.
  - Linux: Der Fortschritt erscheint nur mit libunity (z. B. GNOME mit Dock); unter WSLg vermutlich nicht, das ist kein Fehler.
- **Nachtrag 2026-12-06 (Sicherheitsfehler behoben, Audit ta08 B1):** Der Dialog versprach eine Zeile für PowerShell, gequotet war sie aber nach `CommandLineToArgvW`. PowerShell wertet `$(…)` auch in doppelten Anführungszeichen aus und kennt `\"` nicht als Escape. Ein Spurname wie `Commentary" ; Start-Process calc #` oder ein Dateiname mit `$(…)` aus einer heruntergeladenen Datei lief beim Einfügen also als Befehl. Jetzt quotet `platform::quote_powershell` unter Windows: harmlose Zeichen bleiben stehen, alles andere kommt in einfache Anführungszeichen, in denen PowerShell nichts auswertet. `'` und U+2018 bis U+201B werden verdoppelt, weil PowerShell sie alle als einfaches Anführungszeichen liest. Ein Argument, das mit `-` beginnt, bleibt nur mit Buchstaben, Ziffern und `-` ungequotet, weil PowerShell `-o.mkv` für Programme zerteilt. Das Programm steht hinter dem Aufrufoperator `&`, damit auch ein Pfad mit Leerzeichen läuft. `quote_windows` entfällt, es hatte keinen anderen Nutzer.
  - `[VERIFIED]` von Hand mit Python als Zielprogramm: In PowerShell 7 kommen alle Argumente unverändert an, einschließlich `"`, `$(…)`, `'`, Backtick, `;` und `-o.mkv`. In Windows PowerShell 5.1 wird ebenfalls nichts ausgeführt. Ein `"` in einem Argument bringt dort aber die folgenden Argumente durcheinander (alte Argumentübergabe von 5.1), und ein leeres Argument fällt weg. Windows-Dateinamen enthalten kein `"`, betroffen sind also nur Spurnamen. Der Hinweis im Dialog sagt das („a “"” in a track name needs PowerShell 7“) und dass die Zeile in cmd.exe nicht funktioniert.
  - Test: `powershell_arguments_are_quoted_so_nothing_in_them_runs` und `command_line` mit einem Programmpfad mit Leerzeichen (`platform.rs`). Das Einfügen in PowerShell steht in `docs/e2e-pending.md`.

## D91 – Seitenleiste ohne Überlappen, klappbare SSH-Anleitung, Schalter in der Akzentfarbe (Beobachtungen 6, 10, 11)

*2026-11-25*

- **Anlass:** Beobachtungen beim Benutzen (`docs/beobachtungen.md`, Punkte 6, 10, 11).
- **Entscheidung:**
  - **Name in der schmalen Ordner-Seitenleiste:** Der Behälter des Namens schneidet ab. Der Anfang schrumpft zuerst (D37); ist er weg, wird auch das Ende (die Endung) mit „…“ gekürzt, statt über Pillen, Status-Symbol und Größe zu laufen. Unter 260 px Breite der Liste fallen die Pillen („fits“, Sprache, forced, HI) weg; gemessen wird die Liste (Container-Query `@container`), nicht das Fenster. Alle Pillen stehen dafür als eine Zeile im Tooltip (vorher nur die über drei hinaus). Status-Symbol und Größe bleiben immer. Die kleinste Breite bleibt 220 px.
  - **SSH-Anleitung (D51) klappbar:** Die Überschrift ist ein Knopf mit Pfeil und `aria-expanded`. Offen oder zu hält das Backend als Einstellung `server_guide_open` (wie `cue_panel_open`, D75), damit es einen Neustart übersteht; Standard offen. Ein Klick auf eine Serverzeile („Show the setup guide for …“) klappt eine zugeklappte Anleitung auf, weil die Zeile sonst nichts Sichtbares bewirkte. Nicht gewählt: „offen, solange kein Server eingerichtet ist“; mehr Logik für wenig Nutzen.
  - **Schalter der Einstellungen in der Akzentfarbe:** „An“ ist `bg-primary` statt `bg-success`, wie in der alten App; in Graphite also orange. Grün bleibt beim Keep-Schalter der Spurtabelle, weil er „behalten“ meint, nicht „eingeschaltet“. Nicht gewählt: alle Schalter in der Akzentfarbe (Keep verlöre seine Bedeutung) oder `--success` je Farbschema (der Eindruck „falsche Farbe“ bliebe). Style-Guide ergänzt.
- **Folgen:**
  - Test: `server_guide_open` (Standard, Speichern, nach Neustart, ohne Datenbank) in `core/tests/settings.rs`.
  - Nicht automatisch testbar (Layout und Farben in der laufenden App, kein Renderer für Komponenten): Prüfschritte in `docs/e2e-pending.md`.

## D92 – Codec-Namen getrennt nach Video und Audio (Beobachtung 15)

*2026-11-25*

- **Anlass:** Settings › Track names hatte eine Tabelle „mkvmerge codec → Name“ für Video und Audio gemischt (D24, Nachtrag 3d-3); der Nutzer wünscht zwei Tabellen mit Überschrift.
- **Entscheidung:**
  - **Datenmodell:** `Naming.codecs` wird zu `video_codecs` und `audio_codecs`. `Naming::codec_label(kind, codec)` sucht in der Liste der Spurart; Untertitel (Formate, D45) und andere Spuren behalten mkvmerges Namen. `{codec}` in der Audio-Vorlage nimmt die Audio-Liste. Der Standard bleibt: die Audio-Namen wie bisher, keine Video-Namen (Video zeigt weiter mkvmerges Namen). Eine Spur der Art „other“ nahm früher einen passenden Namen aus der gemeinsamen Liste; jetzt behält sie mkvmerges Namen.
  - **Prüfung beim Speichern:** wie bisher (`checked_codec_pairs`), je Liste mit ihrem Namen in der Meldung („Video codec names, row 3: …“). Derselbe Codec in beiden Listen ist erlaubt (zwei Arten, kein Doppel).
  - **Migration gespeicherter Regeln** (`rules::migrate_stored`, einziger Ladeweg `library::read_rules`): Eine alte Liste `codecs` wird geteilt. Zeilen mit einem Video-Codec-Namen von mkvmerge kommen in die Video-Liste, alle anderen in die Audio-Liste, je in alter Reihenfolge. Die Video-Namen stammen aus der Codec-Tabelle von mkvmerge v103 `[VERIFIED]` (im Programm die Namen vor „AAC“: AV1, AVC/H.264/MPEG-4p10, Bitfields, Cinepak, Dirac, HEVC/H.265/MPEG-H, MPEG-1/2, MPEG-4p2, ProRes, RLE4, RLE8, RealVideo, Sorenson v1, Sorenson v3, Theora, Uncompressed, VC-1, VP8, VP9). Die gesehenen Werte (D46) zieht die Migration nicht heran: Sie arbeitet nur auf dem gespeicherten JSON, ohne Datenbank, und bleibt so beim Laden immer gleich. Gibt es die neuen Listen schon, fällt eine alte weg. Ein zweiter Lauf ändert nichts.
  - **Editor:** zwei Abschnitte untereinander, „Video codec names“ und „Audio codec names“, je mit eigenem „Reset“ und „Seen without a name“ nur mit Codecs dieser Art. Untereinander statt nebeneinander, weil neben jeder Tabelle schon „Seen without a name“ steht.
- **Folgen:**
  - Tests: Migration (Teilung, Leerzeichen wie zuvor beim Prüfen entfernt, zweiter Lauf, alte neben neuer Liste), `codec_label` je Art, Prüfung je Liste (`rules.rs`); alte Regeln über den echten Ladeweg ohne Hinweis gelesen (`core/tests/library.rs`).
  - Nicht automatisch testbar: der Editor in der laufenden App; Prüfschritte in `docs/e2e-pending.md`.

## D93 – HI- und Sync-Einstellungen im Untertitel-Tab (Beobachtung 12)

*2026-11-25*

- **Anlass:** Die HI-Regeln und die Sync-Optionen standen nur in Settings › Subtitle files; im Untertitel-Tab gab es nur „Sync with“ und „Settings…“. Die alte App hatte sie im Tab, als Chips mit Panel (`subtitles-tools-settings.tsx`).
- **Entscheidung:**
  - **Chips und Panel wie in der alten App:** In der Werkzeugleiste „Remove HI · N of 9 rules“ und „Sync · ‹Engine›“. Ein Klick öffnet darunter ein Panel auf diesem Werkzeug, ein Klick auf das offene schließt es. Im Panel wechselt ein Segment-Umschalter zwischen „Remove HI“ und „Sync“ (vorhandenes Muster, keine neuen Tasten). Das Panel ist höchstens 45 % der Fensterhöhe hoch und scrollt selbst, damit die Tabelle sichtbar bleibt. Unter der Werkzeugleiste statt als Popover: Es bleibt beim Arbeiten offen, und man sieht Zeilen und Einstellungen zugleich.
  - **Eine Quelle:** Panel und Settings-Seite nutzen dieselben Bausteine (`HiRulesSections`, `SyncSettings` mit `useSyncSettings`) und dieselben Werte im Backend; jede Änderung wird sofort gespeichert. Die Vorschau mit Beispiel-Cues bleibt nur in den Settings, sonst würde das Panel zu hoch.
  - **Eine Engine:** „Sync with“ im Tab entfällt. Der Tab synct mit der Engine aus den Sync-Einstellungen, die der Chip zeigt und das Panel ändert. Zwei Engine-Auswahlen nebeneinander (Tab und Panel) wären widersprüchlich. Folge: Eine Engine-Wahl im Tab ändert auch die Standard-Engine, mit der „Sync to audio…“ beginnt; der Dialog lässt dort weiter je Sync eine andere wählen. Fehlt die gewählte Engine, nimmt der Tab nicht mehr still eine andere: „Process“ ist dann mit dem Grund gesperrt.
  - **Zählung im Backend:** Welche Regeln als die 9 Hauptregeln zählen, weiß `HiRules::rule_count` (Command `hi_rule_count`), nicht die Oberfläche; Zusätze („only separate lines“, „only if it is uppercase“ …) und „After removal“ zählen nicht, wie in der alten App.
  - **Zustand im Backend:** Offen oder zu und der Reiter sind die Einstellung `subtitle_tools` (`SubtitleTools { open, tab }`, Commands `subtitle_tools`/`set_subtitle_tools`); Standard zu, Reiter „Remove HI“.
  - **Folgen im Tab:** Die Zahl geänderter Cues je Zeile (D75) wird neu gezählt, wenn sich die Regeln ändern (die Regeln gehören zur Signatur der Zählung). „Settings…“ bleibt und führt zu Speicherort und Vorschau. Der Scrollbereich des Panels ist `relative`, damit `sr-only`-Texte der Änderungspunkte nicht herausragen (wie Plan 3a in den Settings).
- **Folgen:**
  - Tests: `rule_count` (keine, Standard 5, nur Zusätze 0, alle 9; `core/tests/hi.rs`), `subtitle_tools` (Standard, nach Neustart, ohne Datenbank; `core/tests/settings.rs`).
  - Nicht automatisch testbar: Chips, Panel und ihr Zusammenspiel in der laufenden App; Prüfschritte in `docs/e2e-pending.md`.
- **Nachtrag 2026-11-25 (nach dem Test):** Der Segment-Umschalter im Panel-Kopf entfällt, auf Wunsch des Nutzers: Die Chips schalten schon um. Der Kopf nennt nur das offene Werkzeug, daneben der Hinweis, dass ein schon gestartetes „Process“ seine Einstellungen behält. `[VERIFIED]` (`process_subtitles`): Engine, ihre Optionen, „Reject implausible sync“ und die HI-Regeln gehen beim Klick in die Parameter jedes Auftrags; spätere Änderungen gelten erst für das nächste „Process“, ein „Retry“ wiederholt die alten Werte. Das Panel wird deshalb während eines Laufs nicht gesperrt.
- **Nachtrag 2026-11-25 (zweiter Test):** Auch die übrige Kopfzeile des Panels entfällt (Name, Hinweis, „X“), auf Wunsch des Nutzers: Die Chips öffnen, wechseln und schließen das Panel. Der Hinweis (sofort gespeichert; ein gestartetes „Process“ behält seine Einstellungen) steht im Tooltip der Chips; das Panel trägt als Namen „Remove HI settings“ bzw. „Sync settings“.
- **Nachtrag 2026-11-25 (dritter Test):** Im Sync-Reiter des Panels blieb die rechte Hälfte leer. Die Sync-Einstellungen sind jetzt zwei Abschnitte: „Sync“ (Engine, „Reject implausible sync“) und „Options for ‹Engine›“ (deren Optionen, bei ffsubsync auch silero). Das Panel stellt sie nebeneinander, solange jede Spalte mindestens 30rem breit sein kann, sonst untereinander. Settings › Subtitle files zeigt dieselben zwei Abschnitte untereinander; die Zwischenüberschrift aus Plan 3a wird so zum Abschnittstitel.
- **Nachtrag 2026-11-25 (vierter Test, Video des Nutzers):** Beim Engine-Wechsel sprang die Oberfläche. Drei Ursachen `[VERIFIED]`: Die Scrollleiste des Panels erschien nur bei langen Engines und machte die Spalten schmaler; das Panel wuchs mit seinem Inhalt und schob die Tabelle (dazu die nachgeladene Statuszeile von silero); der Satz zur Engine war eine oder zwei Zeilen hoch. Jetzt ist das offene Panel immer 45 % des Fensters hoch (Leerraum bei wenig Inhalt in Kauf genommen, Wahl des Nutzers), Panel und Settings-Seite halten den Platz der Scrollleiste frei (`scrollbar-gutter: stable`, wie die alte App), und der Satz zur Engine hat immer Platz für zwei Zeilen.
- **Nachtrag 2026-11-25 (fünfter Test):** Die Zeile „Engine“ hat kein „Reset“ und keinen Änderungspunkt mehr, auf Wunsch des Nutzers; die Standard-Engine (die erste der Liste aus dem Backend) trägt im Umschalter „(default)“, eine fehlende zusätzlich „not installed“. Die übrigen Einstellungen behalten „Reset“ und Punkt.

## D94 – Rechtsklick: kein Browser-Menü, Zeilenmenüs wie „⋯“ (Beobachtung 5)

*2026-11-30*

- **Anlass:** Wo Muxo kein eigenes Menü hatte, kam beim Rechtsklick das Menü des Browsers (Back, Refresh, Save as, Print, More tools, Inspect); auf einer Zeile des Untertitel-Tabs fehlten die Einträge aus „⋯“.
- **Entscheidung:**
  - **Browser-Menü nur, wo es hilft:** `useNoBrowserMenu` (in `App`) verhindert es am Dokument, außer in Textfeldern (Ausschneiden, Kopieren, Einfügen) und auf markierbarem Text (`select-text`, z. B. Fehlermeldungen: Kopieren). Die Regel steht in `lib/browser-menu.ts` (`keepsBrowserMenu`). Ein eigenes kleines Menü „Copy“ statt des Browser-Menüs: nicht gewählt, mehr Code für dasselbe.
  - **Eine Liste für „⋯“ und Rechtsklick** (wie D52 in der Dateiliste): Einträge sind Daten (`MenuEntry`: Text, Symbol, gesperrt mit Grund, Tooltip, gefährlich, Trenner, Hinweiszeile) und werden von `DropdownMenuEntries` und `ContextMenuEntries` gezeichnet; sie können nicht auseinanderlaufen.
  - **Untertitel-Tab:** Ein Rechtsklick auf eine Zeile macht sie aktuell (wie ein Klick, die Cue-Liste folgt) und öffnet dieselben Einträge wie „⋯“; außerhalb der Zeilen öffnet sich nichts.
  - **Spurtabelle:** Ein Rechtsklick auf eine Untertitelspur der Datei (Save as SRT …) oder eine hinzugefügte (Sync to audio…) öffnet deren Menü (`ContextMenuArea` um die Zeile); andere Spuren haben keins.
  - **Textstellen in Menü-Zeilen:** Ein Textfeld (Name, Sprache) oder markierbarer Text in einer solchen Zeile behält das Browser-Menü (`skipInTextPlaces` hält das Ereignis vor dem Zeilenmenü an).
  - **Nicht in diesem Schritt:** Menüs für Bereiche ohne „⋯“ (Cue-Liste, Online-Untertitel, Kopf der Details) und das Öffnen mit Menütaste oder Umschalt+F10 in diesen Zeilen (wären neue Tasten, AGENTS §11: nur nach Rückfrage). Dateiliste und Seitenleiste behalten ihre Tasten.
- **Folgen:**
  - Test: `keepsBrowserMenu` (`src/lib/browser-menu.test.ts`).
  - Nicht automatisch testbar (Menüs der laufenden App, kein Renderer für Komponenten): Prüfschritte in `docs/e2e-pending.md`.
  - Unter Linux (WebKitGTK) ist `contextmenu` ebenso abschaltbar `[INFERRED]` (Web-Standard), unter WSL nicht geprüft.

## D95 – Letzte Logzeilen in Settings › Logging (Beobachtung 9)

*2026-11-30*

- **Anlass:** Wunsch des Nutzers: in den Einstellungen die letzten Logzeilen sehen, statt erst den Ordner zu öffnen. Die alte App hatte das nicht (nur Pfad und „Open log folder“), also ein neuer Wunsch.
- **Entscheidung:**
  - **Backend** (`logging::recent_lines`, Command `recent_log`, auf einem Hintergrund-Thread): liest von `muxo.log` höchstens das letzte 1 MB (`RECENT_BYTES`) und gibt die letzten 2000 ganzen Zeilen (`RECENT_LINES`, als `RECENT_LOG_LINES` in den Bindings), eine vom Byte-Limit angeschnittene erste Zeile fällt weg; reicht das nicht, kommt der Rest vom Ende von `muxo.log.1`. Die ganze Datei (bis 5 MB) wird nie gelesen. Fehlt eine Datei, ist das kein Fehler (noch nichts geloggt); ist sie nicht lesbar, kommt eine Meldung. Bytes, die kein UTF-8 sind, werden ersetzt. Die Stufe jeder Zeile bestimmt das Backend aus dem Format von `format_line`, damit die Oberfläche das Format nicht kennen muss. Dazu, ob eine `crash.log` da ist.
  - **Oberfläche:** Abschnitt „Recent log lines“ unter „Log file“: fester Bereich (24rem hoch), neueste Zeile unten und beim Öffnen sichtbar, „Refresh“, „Copy“ (die gezeigten Zeilen), Warnungen und Fehler eingefärbt (die Stufe steht auch im Text), Hinweis auf eine vorhandene `crash.log`.
  - **Gewählt (Empfehlungen des Plans):** Aktualisieren nur auf Knopfdruck, nicht laufend, damit die Zeilen beim Lesen stillstehen; kein Filter nach Stufe; `crash.log` nicht mitlesen, nur der Hinweis mit „Open log folder“.
  - **Datenschutz:** Das Log enthält Pfade (D33); angezeigt wird es nur lokal, der Hinweis sagt, dass sie beim Kopieren mitgehen.
- **Folgen:**
  - Tests (`logging.rs`): neueste ganze Zeilen mit Stufe, `\r`, unfertige letzte Zeile, angeschnittene erste Zeile beim Byte-Limit, keine Datei = keine Zeilen, Nachfüllen aus `muxo.log.1`, `crash.log`, ungültiges UTF-8.
  - Nicht automatisch testbar: der Bereich in der laufenden App; Prüfschritte in `docs/e2e-pending.md`.
- **Nachtrag 2026-11-30 (Wunsch des Nutzers):** Checkbox „Auto-refresh“ im Kopf des Abschnitts: an, liest die Seite die Zeilen alle 2 s neu, solange sie offen ist, nie zwei Abfragen zugleich; gemerkt als Einstellung `log_auto_refresh` (Commands `log_auto_refresh`/`set_log_auto_refresh`, Standard aus). Dazu das übliche Verhalten von Log-Ansichten („am Ende kleben“): Steht die Ansicht am Ende, folgt sie neuen Zeilen (auch bei „Refresh“); weiter oben bleibt sie stehen, und bei neuen Zeilen erscheint „Jump to newest“, der ans Ende führt und das Folgen wieder einschaltet. Test: `log_auto_refresh` (Standard, nach Neustart, ohne Datenbank) in `core/tests/settings.rs`.

## D96 – Untertitel: ein Arbeitsort, Export statt Speichern (Beobachtungen 7, 8)

*2026-11-30*

- **Anlass:** Der Nutzer verlor den Überblick, wo Untertitel liegen: Arbeitskopien im Datenordner (D34), dazu Dateien neben dem Film oder in `_subtitles` aus „Save as SRT“, „Add as track without HI“ und den Online-Untertiteln (D65, D66, D72), und zwei ähnliche Einstellungen auf zwei Seiten. „Add …“ legte sogar Datei **und** Kopie an.
- **Entscheidung (mit dem Nutzer):** Zwei Arten von Untertitel-Dateien, jede mit einem Ort.
  - **Arbeitskopien** liegen nur in Muxos Datenordner (`subtitles/<Film>_<Hash>/`, D34); damit arbeiten HI-Entfernung, Sync und Remux. „Add as track without HI“ und Online „Add to file“ schreiben in einen Arbeitsordner (`temp/subtitle-extract/<Job>` bzw. `temp/subdl/take/<Zeit>`), legen die Kopie an und löschen den Arbeitsordner, auch bei Fehler; Reste nach einem Absturz räumen `recover` bzw. der Start. Danach gibt es kein „Show in folder“, die Meldung sagt „Added … as a track“ (`reveal_saved_subtitle` lehnt Hinzugefügte ab, `Saved.path` ist leer).
  - **Exporte** legt der Nutzer ab, wohin er will: „Export as SRT…“, „Export as SRT without HI…“ und Online „Export…“ öffnen einen Speichern-Dialog im Ordner des Films mit freiem Namen vom Backend (`subtitle_export_path`, `subdl_export_place`); das Backend prüft das Ziel (voller Pfad, Endung, vorhandener Ordner, `extract::checked_target`) und schreibt über eine Zwischendatei genau dorthin, eine vorhandene Datei ersetzt es (der Dialog hat gefragt). Berechtigung `dialog:allow-save` dazu; schreiben darf weiter nur das Backend. Ein alter Export-Auftrag ohne Ziel bricht mit „Export it again and choose where to save it.“ ab.
  - **„Save subtitles to“ und `_subtitles` entfallen** (Einstellung, Commands, Abschnitt „Saving“, Anzeige in den Online-Untertiteln). Ein gespeicherter Wert bleibt ungelesen in der Datenbank. Vorhandene `_subtitles`-Ordner und frühere Dateien neben dem Film bleiben liegen; Muxo löscht keine Nutzerdateien.
  - **Übernahme neben dem Film nur beim Hinzufügen** (ändert D34 „bei jeder Analyse“): Nur ein neuer Film nimmt die passenden Dateien neben sich mit, also hinzugefügt (oder nach „missing“ wieder hinzugefügt) und seitdem nicht analysiert; beim Start gilt ein nie analysierter Film als neu. „Re-analyse“, eine Tool-Installation oder eine geänderte Datei nehmen nichts mehr dazu, so wird ein Export neben dem Film keine zweite Spur. Nur im Speicher (`Library::takes_sidecars`), keine Datenbankänderung. Später daneben gelegte Dateien kommen per Drag & Drop oder „Add subtitle…“.
  - **Aufräumen beim Start:** Ordner im Kopien-Ordner, die zu keinem Film der Liste gehören, werden gelöscht (`external::remove_orphans`), nur wenn die Liste gelesen werden konnte (sonst sähe jeder Ordner verwaist aus). Bisher gingen Kopien nur beim Entfernen der Spur oder des Films (auch „Clear done“); ein fehlgeschlagenes Löschen blieb liegen.
  - **„Open working folder“** im Zeilenmenü des Untertitel-Tabs und im Menü einer hinzugefügten Spur (Command `open_working_folder`; ohne hinzugefügten Untertitel mit Grund abgelehnt).
- **Nicht gewählt:** `_subtitles` beim Film als Arbeitsort (Muxo schriebe in Medienordner, auch Zwischenstände; Staffeln teilten sich einen Ordner; Netzlaufwerke ohne Schreibrecht); Export ohne Dialog direkt neben den Film; Übernahme weiter bei jeder Analyse.
- **Folgen:**
  - Tests: Übernahme nur für neue Filme, auch über einen Neustart (`core/tests/external.rs`); verwaiste Ordner (ebenda); Export genau ans Ziel, ersetzt eine Datei, falsche Ziele abgelehnt, alter Auftrag ohne Ziel, „Add as track“ ohne Datei beim Film und mit leerem Arbeitsordner (`core/tests/extract.rs`); Online-Export und „Add to file“ ohne Datei, Arbeitsordner beim Start weg (`core/tests/subdl.rs`); Meldung je Art (`subtitle-extract.test.ts`).
  - Nicht automatisch testbar: Speichern-Dialog, Menüs und „Open working folder“ in der laufenden App; Prüfschritte in `docs/e2e-pending.md`.

## D97 – Untertitelmenü, Flags an entfernten Spuren, „View cues…“ (Wunsch des Nutzers)

*2026-11-30*

- **Anlass:** Der Nutzer wollte im Menü einer Untertitelspur „Add as track without HI“ oben und die Exporte darunter. An entfernten Spuren ließen sich Sprache und Name ändern, aber kein Flag (Default, Forced, SDH, Commentary, Original). Und er wollte die Cues einer Spur ansehen, auch einer entfernten, um zu prüfen, ob Muxo sie richtig als Forced, SDH oder Commentary eingeordnet hat.
- **Entscheidung (mit dem Nutzer):**
  - **Menü:** „Add as track without HI“ zuerst, nach einer Linie „Export as SRT…“ und „Export as SRT without HI…“, dann „View cues…“, zuletzt die Regeln für „without HI“. Bei einer hinzugefügten Spur „Sync to audio…“, „View cues…“, „Open working folder“.
  - **Flags an entfernten Spuren:** klickbar wie an behaltenen. Ein Klick speichert nur das Flag, **kein automatisches Keep**; danach rechnen die Regeln neu. Forced, SDH und Commentary entscheiden bei Untertiteln die Art (vor Datei-Flag und Stichwörtern) und können der Spur so einen Platz im Profil geben, dann bleibt sie; Default, Original und Enabled ändern die Einordnung nicht. Entfernte Spuren zeigen die Entscheidungswerte samt Punkt „set by you“ (`TrackProposal::unchanged` zeigt die von Hand gesetzten Flags statt nur die der Datei); der Tooltip sagt, dass ein Flag erst mit dem Behalten wirkt.
  - **„View cues…“** für jede Untertitelspur, auch entfernte, über den Command `read_track_cues`:
    - Hinzugefügte Spur: sofort aus Muxos Arbeitskopie gelesen.
    - Spur der Datei: ffmpeg muss die ganze Datei lesen, deshalb als Auftrag `subtitle-cues` (`core/src/track_cues.rs`) mit Stand und „Cancel“, wie „Export as SRT“ über `extract::extract`. Das SRT landet im Zwischenspeicher `temp/subtitle-cues/`, benannt nach Pfad, Spur, Größe und Änderungszeit der Datei; eine geänderte Datei wird also neu gelesen. Der Start leert den Ordner. Läuft für die Spur schon ein Auftrag, wird er nicht doppelt angelegt.
    - Gesperrt mit Grund (`SubtitleCheck.cuesBlocked`): Bild-Untertitel, hinzugefügte Nicht-SRT, fehlende Kopie.
    - Anzeige: Dialog mit Nummer, Zeit, Text und Filter (`cues-dialog.tsx`); er beobachtet den Auftrag über die Jobliste und liest nach dem Ende aus dem Zwischenspeicher.
  - Nebenbei: Die Notiz unter einem gesperrten Menüeintrag hängte an den Grund einen zweiten Punkt an („…text..“, seit D94); jetzt steht der Grund unverändert.
- **Bekanntes Verhalten:** Ein von Hand gesetzter Default bleibt je Art exklusiv (`edits.change`). Default an einer entfernten Spur nimmt also einen von Hand gesetzten Default einer anderen Spur derselben Art weg, wie an behaltenen Spuren.
- **Nicht gewählt:** Keep beim Klick auf ein Flag automatisch setzen (der Nutzer will die Einordnung der Regeln sehen); die Cues einer Spur der Datei ohne Auftrag lesen (blockiert bei großen Dateien minutenlang ohne Abbruch); den Zwischenspeicher über Neustarts behalten (wächst unbemerkt).
- **Folgen:**
  - Tests: Flag an entfernter Spur gibt Platz bzw. bleibt entfernt, Anzeige „set by you“ (`proposal.rs`); Auftrag liest wie der Export, Zwischenspeicher, Leeren, geänderte Datei, Sperrgründe, `recover` (`core/tests/track_cues.rs`); `cuesBlocked` in den Spur-Angaben (`library/facts.rs`).
  - Nicht automatisch testbar: Menüs, Flag-Klicks und der Dialog in der laufenden App; Prüfschritte in `docs/e2e-pending.md`.
- **Nachtrag (2026-11-30, nach dem Test des Nutzers):** „Kein automatisches Keep“ passte nicht zu dem, was ein Klick meint. Default, Original und Enabled wirken nur in der fertigen Datei; schaltet der Nutzer eines davon an einer entfernten Spur **ein**, will er die Spur. Dieselbe Änderung setzt deshalb Keep von Hand (`TrackChange::asks_for_the_track`, `Library::edit_track`); ein Rückgängig nimmt beides zurück, weil die History die Edits der Datei vor der Änderung sichert. Ausschalten behält nichts. Forced, SDH und Commentary bleiben wie oben: Sie sagen, was die Spur ist (etwa nach einem Blick in „View cues…“), und die Regeln ordnen sie neu ein. Test: `default_on_a_removed_track_keeps_it` (`core/tests/library.rs`).
- **Nachtrag 2 (2026-11-30, nach dem nächsten Test):** Ein zweiter Klick auf Default schaltete das Flag aus, das mitgesetzte Keep blieb stehen („1 change by you“, Spur weiter behalten). Ein Keep, das ein Flag mitbringt, ist jetzt markiert (`TrackEdits::keep_by_flag`, nur gespeichert, wenn gesetzt; ältere Edits lesen sich als Keep des Nutzers) und geht wieder, sobald an der Spur kein von Hand eingeschaltetes Default, Original oder Enabled mehr steht (`FileEdits::release_flag_keeps`, nach jeder Änderung und nach „Apply to other files…“, das die Markierung mitkopiert). Das gilt auch, wenn eine andere Spur derselben Art den Default übernimmt: Die erste Spur ist dann wieder entfernt. Schaltet der Nutzer Keep selbst um, gehört es ihm, die Markierung entfällt. Die Prüfung „setzen die Regeln das ohnehin?“ entfällt für ein Flag, das die Spur behält, weil der Wert der entfernten Spur dort nichts sagt. Tests: `a_keep_from_a_flag_goes_with_the_flag` (`core/tests/library.rs`, auch über einen Neustart), `a_keep_for_a_flag_goes_with_the_flag` (`core/src/edits.rs`).
- **Nachtrag 3 (2026-12-29, D224):** Eingeschaltete Flags einer entfernten Spur sind grau statt blau; Werte, Punkt „set by you“ und Klick bleiben.

## D98 – Eine Spur ist höchstens Forced, SDH oder Commentary (Wunsch des Nutzers)

*2026-11-30*

- **Anlass:** Der Nutzer setzte an einer Untertitelspur Forced und SDH zugleich und fragte, ob das Sinn ergibt. Fachlich nicht: Forced sind nur die fremdsprachigen Stellen, SDH ist alles Gesprochene samt Geräuschen, Commentary ein Kommentar. Matroska erlaubt die Flags zusammen, und Muxo ließ sie zu, auch ohne den Nutzer: Die Regeln nahmen ein Flag aus der Datei nie weg (`add_flag`), so bekam eine Spur mit SDH in der Datei und „Forced“ im Titel beide Flags. Für Audio gilt dasselbe für SDH und Commentary.
- **Entscheidung (mit dem Nutzer):**
  - **Regeln:** Untertitel haben genau eine Art (Forced, SDH, Commentary oder Full, Reihenfolge wie bisher in `subtitle_kind`), Audio jetzt auch (`audio_kind`: SDH, sonst Commentary, sonst Hauptton). Eine behaltene Spur bekommt nur das Flag ihrer Art; die anderen schalten die Regeln aus, **auch wenn die Datei sie hat** (`one_kind_flag`, Grund „Taken for …: a track is only one of Forced, SDH and Commentary“). Das ist eine bewusste Ausnahme von „Flags aus der Datei bleiben“ (D22). Ohne Profil bleibt alles wie in der Datei. Die Art bestimmt bei Audio auch Sortierung (Kommentar hinter dem Hauptton) und `{type}` im Namen, nie mehr „SDH Commentary“.
  - **Klicks:** Schaltet der Nutzer eines der Flags ein, gehen die anderen aus (`TrackChange::other_kinds`, `Library::edit_track`). Ein Aus, das die Regeln ohnehin geben, zählt nicht als Änderung (`LibraryFile::drop_if_rules_give`, dieselbe Prüfung wie beim Einzelwert und bei „Apply to other files…“); muss ein Flag aus der Datei überstimmt werden, bleibt das als „set by you“. Ausschalten ändert die anderen nicht. Ein Undo nimmt alles aus einem Klick zurück.
- **Bekannt:** Forced wird auch aus der Cue-Zahl geschätzt, vor dem SDH-Flag der Datei. Eine echte SDH-Spur mit auffällig wenigen Cues verliert damit ihr SDH-Flag; der Grund steht in „Changes“, ein Klick auf SDH korrigiert es. Ältere gespeicherte Änderungen mit zwei von Hand gesetzten Flags bleiben, bis der Nutzer eines anklickt.
- **Nicht gewählt:** Nur die Klicks ausschließen und Dateiflags lassen (die Kombination käme weiter aus den Dateien); Reihenfolge Dateiflag vor Stichwort und Cue-Schätzung (eigene Änderung, nicht verlangt).
- **Folgen:** Dateien mit zwei dieser Flags zeigen nach dem Update eine Änderung, die Remux bzw. „Edit in place“ schreibt. Tests: `a_track_is_one_of_forced_sdh_and_commentary` (`proposal.rs`), `switching_on_forced_sdh_or_commentary_switches_the_others_off` (`core/tests/library.rs`); beide schlagen ohne ihren Teil fehl.

## D99 – Bewegung in der Spurtabelle (Wunsch des Nutzers)

*2026-11-30*

- **Anlass:** Ändert der Nutzer eine Spur (verschieben, behalten/entfernen, Flags, Undo/Redo), steht sie sofort am neuen Platz. Welche Zeile wohin gegangen ist, war kaum zu erkennen.
- **Entscheidung:**
  - **Was sich bewegt:** Zeilen der Spurtabelle mit `data-motion` (`track-<id>`, die aufgeklappte „Changes“-Zeile `why-<id>`, die Kopfzeile `removed-group`) gleiten nach einer Änderung in 200 ms an den neuen Platz (`cubic-bezier(0.2, 0, 0, 1)`); neue Zeilen (aufgeklappte „Changes“, aufgeklappte Gruppe „Removed“, hinzugefügte Spur) blenden in 150 ms ein, bis zu ihrer eigenen Deckkraft (eine entfernte Spur bleibt gedimmt).
  - **Wie (FLIP):** `RowMotion` (`src/components/row-motion.tsx`) liest die Positionen direkt vor der Änderung des DOM (`getSnapshotBeforeUpdate`, deshalb eine Klasse: ein Effekt käme erst danach) und direkt danach, `rowShifts` (`src/lib/row-motion.ts`) rechnet aus, wie weit jede Zeile versetzt starten muss; animiert wird mit der Web Animations API. Eine Zeile wird über ihren Schlüssel wiedergefunden, nicht über ihr Element: wechselt eine Spur zwischen Kept und Removed, baut React sie in der anderen Gruppe neu.
  - **Schnelle Folgeänderungen:** Gemessen wird die Position auf dem Bildschirm samt laufender Animation; die alten Animationen werden abgebrochen und die neuen starten von dort. Gemessen wird nur im Moment einer Änderung, Scrollen, Zoom und Fenstergröße bewegen nichts. Beim Wechsel der Datei baut sich die Tabelle neu (`key={file.path}`) und erscheint ohne Bewegung.
  - **Einstellung:** Settings › Appearance › Motion „Animate changes“, Standard an (`Appearance.animations`, ohne Feld gespeichert: an). Meldet das System „weniger Bewegung“ (`prefers-reduced-motion`, unter Windows „Animationseffekte“ aus), bewegt sich auch bei eingeschaltetem Schalter nichts.
- **Nicht gewählt:** `framer-motion` (große Abhängigkeit; der Wechsel zwischen den Gruppen bräuchte dort ohnehin `layoutId`); Ausblenden verschwindender Zeilen (sie müssten eine Weile weiterleben, wenig Nutzen); die Dateiliste (sortiert nach Name und Gruppe, springt bei Änderungen nicht).
- **Folgen:** `rowShifts` hat Vitest-Tests (`src/lib/row-motion.test.ts`); ob die Bewegung in der App flüssig aussieht, prüft nur der Test in der laufenden App (`docs/e2e-pending.md`).
- **Nachtrag 2026-12-04 (neue Zeilen ziehen sich auf, Beobachtung des Nutzers):** Beim Aufklappen von „Why“ war das Feld schneller da, als die Zeilen darunter Platz machten: Es stand sofort in voller Höhe und blendete in 150 ms ein, die Zeilen darunter starteten über ihm und glitten in 200 ms nach unten; da Spurzeilen keinen Hintergrund haben, war der Text des Felds durch sie hindurch zu sehen. Jetzt zieht sich jede neue Zeile zusätzlich von oben auf (`clip-path`), mit Dauer und Kurve des Gleitens (`appear` in `src/lib/row-motion.ts`): ihr unterer Rand läuft genau mit der nächsten Zeile mit. Kommen mehrere Zeilen auf einmal dazu (Gruppe „Removed“ aufklappen), gleiten die Zeilen darunter um alle zusammen; dort passt es nicht pixelgenau, aber besser als vorher. Test: `appear` hat dieselbe Dauer und Kurve wie `glide`; das Aussehen prüft `docs/e2e-pending.md`.
- **Nachtrag 2026-12-05 (D157, Beobachtung des Nutzers im Bulk-Editor):** Mehrere neue Zeilen auf einmal ziehen sich jetzt als ein Block auf: `appearSpans` fasst neue Zeilen, die direkt aufeinander folgen, zusammen und gibt jeder ihren Anteil am Block (`from`–`to`); `appear(from, to)` hält sie verborgen, bis der Rand des Blocks sie erreicht, und offen, sobald er sie passiert hat. Das Easing liegt auf der ganzen Animation, die Keyframes dazwischen sind linear, darum läuft der Rand genau mit der Zeile darunter. Eine einzelne Zeile (0–1) verhält sich wie vorher. Tests: `row-motion.test.ts` (`appear` im Block, `appearSpans`).

## D100 – Eine Audiospur für Sync und Abspielen im Untertitel-Tab (Beobachtung des Nutzers)

*2026-11-30*

- **Anlass:** Im Untertitel-Tab spielte „Play in mpv“ (Rechtsklick) und der Play-Knopf der Cue-Liste immer die deutsche Audiospur, egal welche in „Audio for sync“ gewählt war. Ursache: Muxo gab mpv nur `--sid`, nie `--aid`; mpv nahm die Standardspur der Datei.
- **Entscheidung:**
  - **Backend:** `preview::play` und `play_at` nehmen eine optionale Audiospur; `audio_choice` gibt mpvs `--aid` (Platz unter den eigenen Audiospuren der Datei in Dateireihenfolge, wie `--sid` bei den Untertiteln; dieselbe Zählung wie „Audio track N“ in der Auswahl). Ohne Wahl kein `--aid`, mpv nimmt die Standardspur wie bisher. Eine ID, die keine Audiospur der Datei ist, startet nichts (`InvalidInput`). Die Commands `play_with_subtitle` und `play_subtitle_at` nehmen dafür ein `PlayRequest` (Datei, Untertitel, Audiospur; wie `SyncRequest`, sonst hätte `play_subtitle_at` mehr Parameter, als Clippy erlaubt). Der Cue-Player merkt sich die Audiospur (`Shown.audio_id`): eine andere Spur startet ihn an der Cue neu, statt im alten Fenster nur zu springen.
  - **Untertitel-Tab:** Die Spalte heißt „Audio“ (Tooltip „Used for the sync and for playing in mpv“); „Play in mpv“ und die Cue-Liste spielen mit der Audiospur der Zeile (Wahl des Nutzers, sonst `facts.syncAudio`, `rowAudio`).
  - **Main-Tab:** „Play“ in der Meldung nach einem Sync spielt mit der Audiospur, gegen die gesynct wurde. Der Play-Knopf der Spurtabelle bleibt ohne Audiospur (dort gibt es keine Wahl): mpv nimmt die Standardspur der Datei.
- **Folgen:** Test `the_chosen_audio_track_gets_its_place_among_the_audio_tracks` (`core/tests/preview.rs`, `test-en-movie.mkv` mit EN/DE/FR) schlägt ohne `--aid` fehl. Ob mpv die Spur wirklich spielt, prüft der Test in der App (`docs/e2e-pending.md`).

## D101 – Ausgeschnittene Audiospur für weitere Sync-Versuche behalten (Wunsch des Nutzers)

*2026-11-30*

- **Anlass:** Schlug ein Sync fehl oder wurde er nicht übernommen, schnitt jeder weitere Versuch (andere Engine, andere Optionen) die Audiospur neu aus: `sync::sync` leerte seinen Arbeitsordner vorher und nachher, die WAV war immer weg.
- **Entscheidung:**
  - Die WAV (Mono, 16 kHz, 16 Bit; alle Engines lesen dieselbe) liegt in `temp/subtitle-audio/<Schlüssel>.wav` (`sync::cut_out_audio`). Der Schlüssel ist der der Cues (D97): Pfad, Audiospur, Größe und Änderungszeit des Videos (`file_cache::key`, aus `track_cues` herausgezogen); ein geändertes Video (z. B. nach einem Remux) wird neu ausgeschnitten.
  - Liegt sie schon da, kein ffmpeg; der Fortschritt sagt „Using the audio cut out before…“, die Datei gilt als gerade benutzt.
  - ffmpeg schreibt in `<Schlüssel>.wav.muxo-part` (mit `-f wav`) und benennt erst die fertige Datei um; Abbruch oder Fehler entfernen den Teil. Eine halbe Spur wird nie genommen.
  - Es bleiben die **3 zuletzt benutzten** (etwa 115 MB je Stunde Film, gemessen: 199 MB für 104 min), ältere gehen; die gerade benutzte nie. Beim Start leert Muxo den Ordner (wie die Cues), auch übrig gebliebene Teile nach einem Absturz; eine eigene Wiederherstellung je Auftrag braucht es dafür nicht.
  - Beide Aufträge nutzen ihn: Sync aus dem Main-Tab und „Process“ im Untertitel-Tab.
- **Nicht gewählt:** Grenze nach Größe (aufwendiger, nicht verlangt); Behalten über einen Neustart (der Ordner wüchse unbemerkt).
- **Folgen:** Tests `the_cut_out_audio_is_kept_for_the_next_sync` und `only_the_last_three_cut_out_audio_tracks_are_kept` (`core/tests/sync.rs`, beide schlagen ohne ihren Teil fehl), der Abbruchtest prüft, dass kein Teil liegen bleibt.
- **Nachtrag 2026-12-03 (D122):** Das gilt jetzt nur noch mit der Einstellung „Until Muxo closes“. Standard ist „Until the file is done“: die WAV bleibt auch über einen Neustart, bis die Datei fertig ist oder die Liste verlässt, bis zu einer Größengrenze.

## D102 – Die Sync-Prüfung erkennt Bildratenkorrekturen (Beobachtung des Nutzers)

*2026-11-30*

- **Anlass:** Bei einem Film verwarf „Reject implausible sync“ die Ergebnisse aller drei Engines („moved the cues unevenly, by up to 5.8–8.9 s apart“). Nachgeprüft mit ffsubsync auf einer Kopie: Versatz 3,02 s, Bildraten-Faktor 1,001 (24/23,976); die Verschiebung wächst von 3,07 s auf 8,83 s auf einer Geraden, Abweichung ≤ 0,5 ms. Eine richtige Korrektur, die die Prüfung aus D68 nicht kannte: sie verlangte einen festen Versatz (Streuung ≤ 3 s, Abweichung vom Median ≤ 1,5 s), obwohl „Guess FPS“ bei allen Engines an ist.
- **Entscheidung:**
  - `drift::timing_drift` legt eine Gerade durch die Verschiebungen (kleinste Quadrate). Liegt ihr Faktor innerhalb von 0,0002 bei einem Verhältnis zweier Bildraten aus 23,976, 24 und 25 (ffsubsyncs Verhältnisse), wird die Streckung um genau dieses Verhältnis herausgerechnet; was bleibt, misst dieselbe Prüfung mit denselben Grenzen wie bisher.
  - Ein anderer Faktor (z. B. 1,02) oder ein Sprung unter einer echten Streckung wird weiter verworfen.
  - Die Meldung nennt die Korrektur: „shifted by +3.1 s, frame rate adjusted from 24 to 23.976 fps“ (die Bildrate des Untertitels, dann die des Videos), auch wenn die Prüfung aus ist.
- **Nicht gewählt:** jede Steigung zulassen (ein verschmiertes Ergebnis ginge durch); die Grenzen anheben (ließe auch falsche Schnitte durch); weitere Bildraten wie 29,97 oder 30 (bieten die Engines hier nicht an).
- **Folgen:** Tests in `drift.rs` (Streckung mit den Zahlen des Films übernommen, auch 23,976 → 25; Faktor 1,02 und Sprung verworfen) und `sync.rs` (Meldung); die Gegenprobe ohne Erkennung schlägt fehl.

## D103 – „Restore original“ für hinzugefügte Untertitel (Wunsch des Nutzers)

*2026-11-30*

- **Anlass:** Nach einem Sync, der laut Muxo passte, in mpv aber nicht stimmte (oder nach einer HI-Entfernung), gab es keinen Weg zurück: HI-Entfernung und Sync überschreiben Muxos Kopie. Der Pfad des Originals reicht nicht, es kann weg sein (SubDL-Downloads liegen in einem temporären Ordner, Dateien werden verschoben).
- **Entscheidung:**
  - **Sicherung beim Hinzufügen:** `external::import` legt neben der Kopie `<Name>.muxo-original` mit dem Inhalt ab, wie er hinzugefügt wurde (alle Wege: Datei, SubDL, „Add as track without HI“). Schlägt das fehl, wird nichts hinzugefügt. `remove_copy` löscht sie mit; das Aufräumen beim Start (D96) betrifft nur ganze Ordner.
  - **`ExternalSubtitle.changed`:** `external_synced` (Sync und HI-Entfernung) setzt es, `external_restored` löscht es. Gespeicherte Untertitel ohne das Feld gelten als geändert (sie können es sein).
  - **Wiederherstellen** (`external::restore`, Command `restore_subtitle`): die Sicherung über die Kopie, als Teildatei geschrieben und umbenannt; Cue-Zahl und Zeichensatz neu gelesen. Ohne Sicherung (vor D103 hinzugefügt) aus der Datei des Nutzers (auch aus einem Archiv), die dann gesichert wird. Abgelehnt, solange die Datei im Remux ist oder auf der Spur ein Sync bzw. „Process“ wartet oder läuft.
  - **Sperrgrund** `SubtitleCheck.restore_blocked`: Kopie fehlt; „Unchanged since it was added.“; „Muxo kept no original of it, and … is gone.“
  - **Oberfläche:** „Restore original“ (`Undo2`) im Menü der hinzugefügten Spur im Main-Tab (unter „Sync to audio…“) und im Zeilenmenü des Untertitel-Tabs (unter „Preview HI removal…“), gesperrt mit Grund im Tooltip; danach Meldung „Restored the subtitle as it was added.“. Die Cue-Liste liest neu: ihre Version enthält den Sperrgrund, weil Cue-Zahl und Auftrag gleich bleiben können.
- **Nicht gewählt:** Nur aus dem Original wiederherstellen (oft weg); Sicherung erst vor der ersten Änderung (zwei Aufträge müssten daran denken).
- **Folgen:** Tests `restoring_puts_the_subtitle_back_as_it_was_added` und `a_subtitle_added_before_is_restored_from_the_users_file_while_it_is_there` (`core/tests/external.rs`); ohne Sicherung, ohne Markierung oder ohne Mitlöschen schlagen sie fehl. Die Sicherung erscheint im Arbeitsordner („Open working folder“).

## D104 – Manueller Sync: Unterbau und „Shift“ (Wunsch des Nutzers)

*2026-12-01*

- **Anlass:** Die Sync-Engines treffen nicht immer. Der Nutzer will wie in Subtitle Edit von Hand verschieben und über zwei Punkte synchronisieren („Visual sync“), mit dem Video zum Prüfen. Ein Player im Muxo-Fenster geht mit der Webview-Oberfläche nur über Umwandlung (Formate des Browsers; mpv/VLC lassen sich nicht einbetten, unter Wayland gar nicht). Entschieden mit dem Nutzer: **Muxo ist die Fernbedienung, das Video läuft in mpv** (eigenes Fenster, jedes Format, gewählte Audiospur, keine Umwandlung). Plan 16 baut den Unterbau und den Modus „Shift“; Visual sync (Plan 17), Tasten in mpv (Plan 18) und die Wellenform (Stufe 2) folgen.
- **Entscheidung:**
  - **Umrechnung** (`core/src/retime.rs`): `Retime::Shift { ms }` oder `Retime::Points { a, b }` (je `from` → `to` in ms) ist eine Gerade `neu = Faktor × alt + Versatz` für Start und Ende jeder Zeile; nichts unter 0, keine Zeile endet vor ihrem Anfang; zwei Punkte in falscher Reihenfolge oder ein Faktor außerhalb 0,5–2 werden abgelehnt. Die erkannte Bildrate nennt `drift::frame_rates_for` (dieselbe Liste wie D102).
  - **Anwenden** (`retime_subtitle`): Muxos Kopie wird als UTF-8 über eine Teildatei geschrieben, dann `external_synced`: die Spur gilt als geändert, „Restore original“ (D103) macht es rückgängig. Abgelehnt während eines Remux und solange auf der Spur ein Sync oder „Process“ wartet oder läuft (gemeinsam mit D103: `ensure_no_subtitle_job`); nur für hinzugefügte SRT-Untertitel (`process_blocked`).
  - **Vorschau in mpv:** die verschobene Fassung geht in eine eigene Datei je Spur (`temp/subtitle-preview/<Schlüssel>.srt`, beim Start geleert); Muxos Kopie bleibt bis „Apply shift“ unberührt. `mpv_show_at` startet das gesteuerte mpv (dasselbe wie die Cue-Liste, D75) mit dieser Datei, spielend oder pausiert, bildgenau gesprungen; `mpv_preview` schreibt sie neu und lässt mpv sie neu lesen (`sub-reload`, mit echtem mpv getestet). Zeigt mpv etwas anderes oder ist es zu, sagt das Panel es und „Show in mpv“ öffnet die Vorschau wieder.
  - **Für Plan 17 schon da:** `mpv_position` (wo mpv steht) und `mpv_step` (ein Bild vor/zurück, um eine Zeit), mit echtem mpv getestet.
  - **Nichts blockiert die Oberfläche:** alle mpv- und Datei-Arbeit der neuen Commands läuft in `spawn_blocking`, die Commands sind async. Vorgabe für Stufe 2: das Ausschneiden der Audiospur für die Wellenform wird ein Hintergrund-Auftrag mit Fortschritt, wie beim Sync (D101).
  - **Oberfläche:** dritter Chip „Manual sync“ (`SubtitleToolsTab::Manual`, mit dem Panel-Zustand gespeichert); der Sync-Chip hat eine feste Breite. Panel „Shift“ für die aktuelle Zeile mit Schritten ±0,1 s/±1 s, Feld in Sekunden, Vorher/Nachher, „Show in mpv“ (spielt kurz vor einer Zeile in der Mitte), Live-Vorschau 300 ms nach der letzten Änderung, „Apply shift“. Rechtsklick „Adjust timing…“ öffnet es für die Zeile.
- **Nicht gewählt:** Player im Fenster per Umwandlung (Wartezeit bei jedem Sprung); libmpv eingebettet (`unsafe`, Wayland, Fenster über der Oberfläche; D109 bettet stattdessen das normale mpv per `--wid` in ein Kind-Fenster ein, unter Windows); `sub-delay` für die Live-Vorschau (ginge nur für Shift; die Vorschau-Datei deckt Shift und zwei Punkte gleich ab).
- **Bekannt:** Unter Wayland legt das System das mpv-Fenster hin. Ein Bild zurück kann bei 4K-HEVC dauern (mpv dekodiert ab dem letzten Schlüsselbild).
- **Folgen:** Tests: `retime` (Verschieben, Kappen bei 0, zwei Punkte, Bildrate, ungültige Punkte), `a_shift_by_hand_changes_the_copy_and_restore_undoes_it` (`core/tests/external.rs`), `the_controlled_mpv_stands_still_steps_and_reloads_its_subtitle` (`core/tests/mpv_ipc.rs`, beendet sein mpv auch bei einem Fehlschlag), Einstellungstest für „Manual sync“, `src/lib/manual-sync.test.ts`. Gegenproben ohne das Schreiben der Kopie und ohne `sub-reload` schlagen fehl.

## D105 – Visual sync (Wunsch des Nutzers, Plan 17)

*2026-12-01*

- **Anlass:** Visual sync wie in Subtitle Edit (Mockup „Muxo Visual Sync“, Stufe 1): zwei Zeilen dorthin stellen, wo sie gesprochen werden; der Rest folgt der Geraden durch die zwei Punkte (Versatz und, bei anderer Bildrate, Streckung). Baut auf D104 auf (Muxo als Fernbedienung, Video in mpv).
- **Entscheidung:**
  - **Modus:** Umschalter „Shift | Visual sync“ im Panel „Manual sync“, gespeichert mit dem Panel-Zustand (`SubtitleTools.manual_mode`, ohne Feld: Shift).
  - **Szenen A und B:** vorbelegt mit der ersten und letzten Zeile; Zeilenwahl mit Suche (Text, #Nummer, Zeit; höchstens 200 Treffer). Je Szene: Position in mpv und Abstand zur Zeile, „Go to line“ (mpv pausiert an der Zeile), „Play 2 s and back“, ±1 s/±0,1 s/±1 Bild (`mpv_step`), „Set A/B here“ (nimmt `mpv_position`; nur für die in mpv gezeigte Szene). Eine Szene, die nicht gezeigt ist, wird vor einem Schritt erst gezeigt. Eine andere Zeile verwirft, was gesetzt war.
  - **Zustand:** die Szenen gehören dem Untertitel-Tab (`src/lib/visual-sync.ts`), je Zeile; eine andere Zeile beginnt neu. So wählt auch die **Cue-Liste** A und B (Knöpfe „A“/„B“ je Zeile, gewählte markiert); mpv springt pausiert an die gewählte Zeile.
  - **Ergebnis:** sind beide gesetzt, prüft das Backend die Gerade (`retime_check`, liest nichts): Faktor und erkannte Bildrate (D102) oder der Grund, warum nicht (B vor A, Faktor außerhalb 0,5–2). Die Leiste zeigt Versatz am Anfang und Ende, Faktor und Bildrate.
  - **Vorschau:** „Preview in mpv“ zeigt den umgerechneten Untertitel (Vorschau-Datei aus D104) und folgt jeder Änderung; zeigt mpv den Untertitel wie er ist, wechselt es an der aktuellen Stelle zur Vorschau; ist mpv zu, sagt das Panel es. Aus: mpv zeigt wieder den Untertitel wie er ist, an der Stelle.
  - **Apply:** `retime_subtitle` mit den zwei Punkten; die Szenen beginnen neu; „Restore original“ (D103) macht es rückgängig.
  - Nichts blockiert: mpv-Aufrufe laufen über die async Commands aus D104; die Knöpfe sind gesperrt, solange einer läuft, damit Klicks sich nicht stapeln.
- **Bekannt:** Der Play-Knopf der Cue-Liste startet mpv mit der Kopie; zeigte es die Vorschau, startet es dafür neu (anderer Untertitel). Ein Bild zurück kann bei 4K-HEVC dauern.
- **Folgen:** Tests: `retime::check` (`the_check_names_the_stretch_or_why_there_is_none`), Einstellungstest mit `ManualSyncMode::Visual`, `src/lib/visual-sync.test.ts` (Vorbelegung, Zeile wählen, zwei Punkte, Suche). Die Abläufe mit mpv prüft der Test in der App (`docs/e2e-pending.md`). Als Nächstes: Tasten in mpv (Plan 18).
- **Nachtrag (Wunsch des Nutzers, Plan 17a):** Die Szenen starten nicht mehr auf der ersten und letzten Zeile, sondern auf der **5. und der 5.-letzten**: die ersten und letzten Zeilen sind oft Hinweise wie „Subtitles by …“, die niemand spricht. Einstellbar unter Settings › Subtitle files › **Visual sync** („Scene A starts at line“, „Scene B starts at line, from the end“, je 1–99, „Reset“ auf 5); gespeichert mit den Sync-Einstellungen (`SyncSettings.visual_lines`, ohne Feld 5 und 5, `checked` hält 1–99). Hat ein Untertitel zu wenige Zeilen oder lägen A und B dadurch in falscher Reihenfolge, starten sie auf der ersten und letzten (`defaultLine`). Eine schon gewählte Zeile bleibt; die Einstellung gilt für Szenen ohne gewählte Zeile. Nur auf der Settings-Seite, nicht im Sync-Panel des Untertitel-Tabs. Tests: `visual_sync_starts_on_the_fifth_lines_unless_set_and_within_its_range` (`sync.rs`), `visual-sync.test.ts`.

## D106 – mpv-Fenster bleibt, öffnet neben Muxo; Spieldauer von „Play … and back“ (Wunsch des Nutzers, Plan 17b)

*2026-12-01*

- **Anlass:** Der Nutzer will, dass mpv dort erscheint, wo er es hingeschoben hat, und dass „Play 2 s and back“ einstellbar lange spielt (Slider direkt unter dem Knopf, sein Bild).
- **Befund:** mpv 0.42 meldet keine aktuelle Fensterposition (geprüft: `property-list` hat `geometry` nur als Startwert, `window-id`, aber keine Position). Die echte Position ginge nur über das Windows-API mit `window-id` (nativer Code, `unsafe`), unter Wayland gar nicht: nicht gewählt.
- **Entscheidung:**
  - **mpv bleibt offen:** Zeigt das gesteuerte mpv dieselbe Datei und Spur, wechselt Muxo Untertitel-Datei und Audiospur im laufenden Fenster (`preview::select_subtitle`: Spur der Datei per `sid`, eine geladene Datei per `sid` und `sub-reload`, sonst `sub-add`; Audiospur per `aid`). Vorher startete jeder Wechsel (z. B. „Preview in mpv“ an/aus) mpv neu, und das Fenster sprang an seinen Startplatz. Jetzt bleibt es, wo der Nutzer es hingeschoben hat, bis es geschlossen wird oder eine andere Datei kommt.
  - **Startplatz neben Muxo:** Einstellung „Where mpv opens“ unter Settings › Tools › mpv: rechts neben Muxo (Standard), links, oder wo das System es hinlegt (`MpvPlacement`). `preview::mpv_position` rechnet aus Muxos gespeicherter Fensterposition und den Bildschirmen `--geometry=960x540+X+Y`, 8 px Abstand; ohne Platz auf der gewünschten Seite die andere, sonst das System; ebenso bei maximiertem Muxo oder ohne gespeicherte Position. Nur Plätze mit Koordinaten ab 0 (mpv nimmt „+X+Y“; ein Bildschirm links oder über dem Hauptbildschirm bleibt dem System). Gilt für jedes mpv, das Muxo startet (Play in der Spurtabelle, Cue-Liste, Manual sync). Die Bildschirme werden vor dem Sperren der Einstellungen erfragt (der Aufruf wartet auf den Haupt-Thread).
  - **Spieldauer:** `SyncSettings.visual_play_ms`, Standard 2 s, 0,5–10 s in halben Sekunden (`checked` rundet und begrenzt). Ein Slider direkt unter „Play … and back“ in beiden Szenen-Karten; der Knopftext folgt beim Ziehen, gespeichert wird beim Loslassen (Maus, Taste, Fokus weg).
- **Bekannt:** Unter Wayland legt das System das Fenster hin. Ob mpv unter Windows bei Skalierung dieselben physischen Pixel nimmt wie Muxo, prüft der Test in der App.
- **Folgen:** Tests: `the_controlled_mpv_switches_subtitle_and_audio_in_its_window` (echtes mpv, ein nicht vorhandenes mpv-Programm beweist, dass keins neu startet; schlägt mit dem alten Neustart fehl), `preview::placement_tests` (rechts, links, kein Platz, maximiert, zweiter Bildschirm, Geometrie), Einstellungstests für Platzierung und Spieldauer, `playLabel` im Frontend.
- **Nachtrag (Wunsch des Nutzers, Plan 17c):** Die Spieldauer gilt je Szene: `SyncSettings.visual_play_a_ms` und `visual_play_b_ms`, je 2 s, 0,5–10 s in halben Sekunden; jede Szenen-Karte hat ihren eigenen Slider und Knopftext. Die eine Länge aus D106 (`visualPlayMs`) übernimmt Szene A (`serde(alias)`), B startet mit 2 s. Test: `play_and_back_plays_two_seconds_per_scene_unless_set_in_half_seconds_within_its_range`.
- **Nachtrag (Wunsch des Nutzers, 2026-12-02):** Der Slider hält seinen Wert, bis das Speichern fertig ist (`onPlayMs` gibt das Promise zurück); vorher sprang er beim Loslassen kurz auf den alten Wert, weil der gespeicherte Wert erst mit der Antwort des Backends kommt. Während „Play … and back“ spielt, wird der Knopf zu „Pause“ und bleibt als einziger bedienbar: Pause bricht das Warten ab, mpv bleibt an der Stelle stehen (`mpvPosition`, dann `mpvShowAt` pausiert, kein eigener Befehl nötig), die Szene übernimmt sie wie ein Schritt-Knopf (`moveTo`); danach ist alles frei. Kein automatischer Test (kein Komponenten-Test-Setup, Zeitablauf nur in der App): Prüfschritt in `docs/e2e-pending.md`.

## D107 – mpv bleibt im Vordergrund; Zeilenwahl öffnet bei der gewählten Zeile (Wunsch des Nutzers, Plan 17d + 17e)

*2026-12-01*

- **Anlass:** Der Nutzer will, dass das mpv-Fenster beim Sync vorn bleibt, auch wenn er in Muxo klickt. Außerdem öffnete die Zeilenwahl einer Szene immer oben; bei Szene B (5.-letzte Zeile) stand die gewählte Zeile gar nicht in der Liste.
- **Befund:** mpv 0.42 kennt `--ontop` (Standard aus) und die Property `ontop` (geprüft mit `tools/mpv/mpv.exe --list-options`). Die Zeilenwahl zeigte ohne Suchtext nur die ersten 200 Zeilen (`findCues`).
- **Entscheidung:**
  - **„Keep mpv on top“** unter Settings › Tools › mpv, Standard an (`Settings::mpv_on_top`, Schlüssel `mpv_on_top`). `preview::MpvWindow { at, on_top }` ersetzt den Startplatz allein; `placed` setzt `--ontop` vor das `--`, das die Optionen beendet. Gilt für jedes mpv, das Muxo startet. Umlegen bei offenem gesteuertem mpv schaltet dessen Fenster sofort um (`preview::set_on_top`, `set_property ontop`), ohne Neustart; ein mpv aus „Play“ ohne Steuerung behält seinen Startwert. Ein weiter benutztes Fenster bekommt `ontop` nicht erneut gesetzt: Der Nutzer kann es in mpv mit T umgeschaltet haben.
  - **Zeilenwahl:** Ohne Suchtext listet sie alle Zeilen, eine Suche höchstens 200 Treffer. Beim Öffnen steht die gewählte Zeile in der Mitte der Liste (nur die Liste scrollt, der Fokus bleibt im Suchfeld); die gewählte Zeile trägt `aria-current`.
- **Bekannt:** Unter Wayland darf eine App sich nicht selbst über andere legen; dort entscheidet das System (nicht unter WSL geprüft). Mit „on top“ verdeckt ein über Muxo geschobenes mpv dessen Bedienung. Ob die Liste bei sehr langen Untertiteln (2 000+ Zeilen) flüssig bleibt, prüft der Test in der App.
- **Folgen:** Tests: `the_controlled_mpv_starts_on_top_and_switches_in_its_window` (echtes mpv: startet mit `--ontop` oben, schaltet im Fenster um, ohne mpv `false`; Gegenprobe: ohne das Senden schlägt er fehl), `on_top_goes_before_the_end_of_the_options`, `mpv_stays_on_top_until_switched_off_and_stays_so_after_a_restart`, `findCues` listet ohne Suche alle Zeilen. Das Scrollen der Liste prüft nur der Test in der App (`docs/e2e-pending.md`).

## D108 – Untertitel-Tab: Liste und Editor eines Untertitels (Wunsch des Nutzers, Plan 18a)

*2026-12-01*

- **Anlass:** Der Tab ist gewachsen: erst die Tabelle, dann die Cue-Liste (D75), die Sync-Engines (D68, D93), zuletzt Manual sync (D104, D105). Das Werkzeug für einen Untertitel („Manual sync“) teilte sich mit den Einstellungen für Process (HI-Regeln, Engine) ein immer 45 % hohes Panel und denselben Chip-Stil; eine Zeile wurde an zwei Stellen gewählt; woran gearbeitet wurde, zeigte nur der Rahmen der „aktuellen Zeile“; für die mpv-Leiste und die Wellenform war kein Platz. Mockups auf dem Canvas „Muxo Visual Sync“, Seite „Subtitles tab“; der Nutzer wählte „Liste + Editor“ vor „Liste + Inspector“ (zu schmal für Cue-Liste und Szenen zugleich).
- **Entscheidung:** zwei Ebenen im Tab.
  - **Liste** für Process auf vielen, unverändert: Häkchen HI/Sync, Shift+Klick, Audiospur, Process, Stop, Zeilenmenü; die Chips „Remove HI“ und „Sync“ mit ihrem Panel (D93).
  - **Editor eines Untertitels** (`subtitle-editor.tsx`) für das, was man nur mit Hinschauen tut. Er ersetzt den Tab, solange er offen ist; geöffnet mit „Edit“ in der Zeile, Doppelklick auf die Zeile oder „Adjust timing…“. Kopf: „All subtitles“ (auch Esc, außer in Feldern, Menüs, Popovers), Datei und Video, Audiospur (derselbe Wert wie die Spalte „Audio“), Status, Blättern „‹ n of m ›“ ohne Umweg über die Liste, „Restore original“, Zeilenmenü. Reiter **Timing** (Shift / Visual sync, vorher das Panel „Manual sync“) und **Remove HI** (Zahl der Änderungen, öffnet die HI-Vorschau). Links immer die Cue-Liste.
- **Zustand:** Welcher Untertitel offen ist und welcher Reiter, ist Zustand des Fensters wie vorher die aktuelle Zeile (bleibt beim Tab-Wechsel, nicht über einen Neustart). Die Szenen von Visual sync gelten jetzt je Untertitel und bleiben beim Blättern erhalten (vorher nur für die zuletzt gewählte Zeile). Verlässt der Untertitel die Liste (sein Video wird neu analysiert, etwa nach einem Remux, oder er wird entfernt), geht der Editor mit einer Meldung zur Liste zurück; Process und Apply tun das nicht (die Datei bleibt „ready“).
- **Entfällt:** Chip und Panel-Reiter „Manual sync“ (`SubtitleToolsTab::Manual`; ein gespeichertes „manual“ liest `SubtitleTools::from_stored` als geschlossenes Panel auf HI und behält den Modus), die Cue-Liste in der Liste samt `cue_panel_open`/`set_cue_panel_open` (ein gespeicherter Wert bleibt ungelesen) und die „aktuelle Zeile“.
- **Weiter (eigene Pläne):** 18b Zeilenwahl nur in der Cue-Liste (das Dropdown der Szenen-Karten entfällt), 18c Reiter „Remove HI“ mit allen Änderungen statt des Dialogs, 18d Einstellungen der Liste als Seitenleiste statt Panel; später die mpv-Leiste, „Sync to audio“ und die Wellenform im Editor.
- **Folgen:** Tests `a_panel_saved_open_on_manual_sync_starts_closed_and_keeps_its_mode` (Gegenprobe ohne `from_stored`: der Modus geht verloren, der Test schlägt fehl) und `neighbour` (Blättern) im Frontend. Öffnen, Blättern, Esc und die Abläufe im Editor prüft der Nutzer in der App (`docs/e2e-pending.md`).
- **Nachtrag 2026-12-01 (Pläne 21 und 22, Wunsch des Nutzers):**
  - **Maus-Zurück im Editor:** Die Zurück-Taste der Maus führt im Editor zur Liste wie „‹ All subtitles“ und Esc; der Editor hat dafür einen eigenen Verlauf wie die Ordner-Seitenleiste (`data-own-mouse-history`, D37/D80), die Vor-Taste tut dort nichts. Nicht, während ein Dialog oder Menü offen ist (dieselbe Regel wie für den Link-Verlauf), und nicht über mpvs Bild: dort bekommt mpv die Maus (D109-Nachtrag).
  - **Tab bleibt geladen:** Beim Tab-Wechsel wurde der Untertitel-Tab weggeworfen und neu gebaut; alles, was er liest, kam jedes Mal nach: der Zustand des Panels (bis dahin der Modus „Shift“, dann der gespeicherte), die mpv-Fläche (schob die Szenen nach unten), die Cues, die HI-Zählung. Jetzt steht er von Muxos Start an, versteckt außerhalb seines Tabs, wie „Online subtitles“ (D71). Beim Zurückkommen liest er still neu, was Settings ändern kann (HI-Regeln, Sync-Einstellungen, Engines, „Show mpv in the editor“), und zählt die HI-Änderungen neu wie bisher beim Neubau; das Gezeigte bleibt bis zur Antwort. Beim Wechsel bleiben jetzt auch die Szenen von Visual sync, der Versatz von Shift und der Filter der Cue-Liste. Verlässt der offene Untertitel die Liste, während ein anderer Tab zu sehen ist, kommt die Meldung wie bisher erst beim Zurückkommen.
  - **mpv-Fläche:** Bis die Einstellung gelesen ist, steht ihr Platz schon da (an ist der Standard); versteckt misst sie nichts.
  - **Tests:** keine automatischen: Flackern und Lage sieht man nur in der App, und das Projekt hat keine Testumgebung für Komponenten; `docs/e2e-pending.md`.
- **Nachtrag 2026-12-01 (Plan 23, Wunsch des Nutzers): Cues vorgeladen.** Cue-Liste und Reiter „Timing“ lasen die Cues je für sich und bei jedem Öffnen (`subtitle_cues` bzw. `read_track_cues`, für hinzugefügte Untertitel dieselbe Datei, dieselben Sperren). Jetzt teilen sie einen Speicher im Fenster (`lib/cue-cache.ts`, `hooks/use-cues.ts`, über `subtitle_cues`): je Untertitel einmal je Version der Kopie (`versionOf`: Cue-Zahl, neuester Job, Wiederherstellen), die gezeigten Cues bleiben bis zur neuen Antwort, eine ältere Antwort nach einer neueren zählt nicht, ein Fehler lässt die letzten Cues stehen. Der Untertitel-Tab liest nach dem Start die Cues aller SRT-Untertitel der Liste nacheinander im Hintergrund und vergisst die, die die Liste verlassen; das Öffnen und Blättern im Editor zeigt sie sofort.
  - **Apply:** Hand-Verschieben behält die Cue-Zahl, die Version zeigt es nicht. Vorher las nur der Reiter „Timing“ neu (eigener Zähler); die Cue-Liste zeigte nach einem zweiten Apply die alten Zeiten [aus dem Code geschlossen, nicht in der App beobachtet]. Jetzt liest Apply den gemeinsamen Speicher neu, beide zeigen die neuen.
  - **Tests:** `lib/cue-cache.test.ts` (einmal je Version, Neulesen nach Apply, Reihenfolge der Antworten, Fehler, Vorladen und Abbruch, Vergessen, `noCues`); das Zusammenspiel in der App: `docs/e2e-pending.md`.

## D109 – mpv im Editor als Kind-Fenster (Wunsch des Nutzers, Plan 19)

*2026-12-01*

- **Anlass:** Beim Sync von Hand schob der Nutzer das mpv-Fenster selbst an eine Stelle im Editor (D108) und wollte es dort „angepinnt“. Ein Bild in Muxos Oberfläche selbst geht mit Tauri nicht (D105).
- **Prototypen (nicht committet):** Zuerst hielt Muxo ein eigenes, rahmenloses mpv-Fenster per IPC auf der Fläche (`geometry`, `border`, `window-dragging`; mit echtem mpv geprüft). Das ging, lief aber beim Ziehen hinterher, brauchte Fokus-Abfragen, „on top“ und Minimieren (mit Animation von Windows). Danach das **Kind-Fenster**: nach dem Test des Nutzers die Wahl.
- **Entscheidung:** Unter Windows legt Muxo ein natives Kind-Fenster in sein Hauptfenster (`platform::child_window`, Fensterklasse `STATIC`, schwarz) und setzt es auf die Fläche (`platform::place_child_window`); das gesteuerte mpv (D75) startet mit `--wid=<Fenster>` und zeichnet hinein. Windows bewegt, versteckt und ordnet das Kind-Fenster mit Muxo; Muxo zieht nichts nach.
  - **Platz:** oben im Reiter „Timing“, über den Szenen (ihre Zeilenwahl klappt nach unten, weg vom Bild), 16:9, höchstens `max-w-4xl`. Die Seite misst die Fläche in jedem Bild (`lib/mpv-area.ts`, `placeOf`) und meldet nur Änderungen, in physischen Pixeln (`devicePixelRatio` mit Zoom).
  - **Überdeckung:** Das Kind-Fenster liegt über der ganzen Oberfläche (WebView2), auch über ihren Dropdowns. Liegt ein Dropdown, Menü, eine Meldung über der Fläche oder ist ein Dialog offen, tritt das Bild beiseite, mpv spielt weiter.
  - **Versteckt** (anderer Tab, Liste, Reiter „Remove HI“, weggescrollt): Kind-Fenster aus, mpv pausiert.
  - **Einstellung** „Show mpv in the editor“ (Settings › Tools › mpv, Standard an; dasselbe Häkchen „Show mpv here“ über der Fläche). Aus: das eingebettete mpv schließt, das nächste öffnet als eigenes Fenster. Weil `--wid` nur beim Start gilt, startet mpv neu, wenn sich das Einbetten ändert (`Shown.embed`).
  - **Beenden:** Ein eingebettetes mpv schließt mit Muxo.
  - **Vollbild:** Ein Doppelklick im eingebetteten mpv schaltet nur die Eigenschaft `fullscreen`, das Bild bleibt im Kind-Fenster (mit echtem mpv in einem Testfenster geprüft); nichts abzufangen.
  - **Linux:** mpv bleibt ein eigenes Fenster (D106/D107); Wayland kennt keine solchen Fenster, X11 könnte `--wid`, nicht gebaut. Die Fläche erscheint dort nicht, der Schalter ist gesperrt mit Grund.
- **Regel:** `unsafe_code` steht auf `deny` statt `forbid`; erlaubt nur an den Funktionen in `core/src/platform.rs` (zwei, seit dem Nachtrag drei), je mit `#[expect(unsafe_code, reason = …)]` und Begründung am Aufruf. Neue Stellen brauchen einen eigenen Plan (AGENTS.md, D20). Abhängigkeit `windows-sys` (D21-Nachtrag).
- **Bekannt:** Ausschneiden statt Ausblenden bei Überdeckung (Fensterregion) ist nicht gebaut. (Der frühere Satz hier, ein Klick ins Bild gebe mpv die Tastatur, war nicht geprüft und stimmte nicht; siehe Nachtrag.)
- **Folgen:** Tests `an_mpv_in_muxos_window_gets_its_handle_instead_of_a_place` (`placed`), der Teil „Into Muxo's window“ in `the_controlled_mpv_switches_subtitle_and_audio_in_its_window` (echtes mpv; Gegenprobe ohne Vergleich von `embed`: mpv wird wiederverwendet, der Test schlägt fehl), `mpv_shows_in_the_editor_until_switched_off_and_stays_so_after_a_restart`, `lib/mpv-area.test.ts`. Das Kind-Fenster selbst (Lage, Mitgehen, Überdeckung) lässt sich nur in der laufenden App prüfen: `docs/e2e-pending.md`.
- **Nachtrag 2026-12-01 (Plan 20): mpvs eigene Steuerleiste.** Im eingebetteten mpv fehlte die Steuerleiste (OSC). Ursache, mit echtem mpv in einem Testfenster wie Muxos (Formular, STATIC-Kind-Fenster, mpv mit `--wid`) geprüft: mpv legt sein Fenster dort als deaktiviertes an (Stil `WS_CHILD | WS_VISIBLE | WS_DISABLED`), Windows gibt die Maus deshalb am mpv-Fenster vorbei an das Fenster dahinter; mpv sah keine Bewegung (`mouse-pos` 0/0, `hover: false`), die OSC war geladen (`osc: true`), erschien aber nie. Nach `EnableWindow` auf mpvs Fenster: `mouse-pos` folgt der Maus, `hover: true`, ein Doppelklick schaltet `fullscreen`; der Tastaturfokus bleibt beim Elternfenster (`focused: false`).
  - **Entscheidung:** Nach jedem Start oder Zeigen im Editor gibt Muxo mpvs Fenster frei (`platform::enable_child_input`, dritte `unsafe`-Stelle): ein Hilfs-Thread aktiviert höchstens 5 s lang jedes deaktivierte Fenster im Kind-Fenster, bis mpv seines angelegt hat; ein wiederverwendetes mpv ist schon frei. Abhängigkeit: Feature `Win32_UI_Input_KeyboardAndMouse` von `windows-sys` (keine neue Crate).
  - **Folgen für die Bedienung:** Über dem Bild blendet mpv seine Leiste ein (Suchleiste, Play/Pause, Zeit, Lautstärke, Spuren); ein Rechtsklick öffnet mpvs Menü, ein Doppelklick schaltet nur die Eigenschaft `fullscreen` (siehe oben). Das Mausrad über dem Bild geht an mpv, nicht an Muxos Seite.
  - **Später:** eine eigene Steuerleiste in Muxo (Mockup „MpvBar“), auf Wunsch des Nutzers. Sie braucht eine dauerhafte IPC-Verbindung, die Zeit, Pause und Länge beobachtet; dann schaltet Muxo mpvs Leiste ab (`--osc=no`) oder lässt das Fenster deaktiviert.
  - **Gestrichen 2026-12-08 (Entscheidung des Nutzers):** Die eigene Steuerleiste kommt nicht; mpvs eigene Leiste bleibt.
  - **Test:** kein automatischer Test: er bräuchte ein echtes Fenster von Muxo als Elternfenster für mpv. Geprüft mit dem Testfenster oben; der Schritt in der App steht in `docs/e2e-pending.md`.
- **Nachtrag 2026-12-05 (D146): auch in Audio sync.** Der Platz für mpv (`MpvEditorArea`, jetzt mit eigenem Platzhaltertext je Tab) steht auch oben rechts im Tab „Audio sync“. Es gibt weiter nur ein Kind-Fenster und ein sichtbares mpv: Edit Subtitles und Audio sync teilen es, wer es zuletzt startet, hat es (`Shown.audio_sync`). Der Schalter heißt deshalb „Show mpv inside Muxo“ (bisher „Show mpv in the editor“), Einstellung und Commands (`mpv_in_editor`) bleiben, gespeicherte Werte gelten weiter. Nur ein Tab ist sichtbar, also misst immer nur ein Platz.
  - Die dauerhafte IPC-Verbindung, die die eigene Steuerleiste braucht (siehe „Später“), gibt es jetzt: `core/src/mpv_link.rs` (D146).

## D110 – Seite „About“ mit TMDB-Logo (Veröffentlichung)

*2026-12-02*

- **Anlass:** Das Repo ist seit 2026-12-02 öffentlich. Die TMDB-Nutzungsbedingungen (themoviedb.org/api-terms-of-use, Stand 2023-10-20, Absatz 3) verlangen den Satz „This [application] uses TMDB and the TMDB APIs but is not endorsed, certified, or otherwise approved by TMDB“ und das TMDB-Logo; die FAQ (developer.themoviedb.org/docs/faq) verlangt die Nennung in einem Bereich „About“ oder „Credits“. Muxo hatte keinen solchen Bereich.
- **Entscheidung:** Neue Seite Settings › App › About (`about-settings.tsx`): Name, Version (`APP_VERSION`), Lizenz, Adresse des Repos; Abschnitt „Data sources“ mit TMDB-Logo, Pflichtsatz und SubDL; Abschnitt „Tools“ mit den Programmen, die Muxo aufruft, und ihren Adressen. Der Satz bleibt zusätzlich unter Settings › TMDB („Data source“), mit Verweis auf About.
  - **Logo:** die freigegebene Variante „Alt short“ (`blue_short-….svg` von themoviedb.org/about/logos-attribution), unverändert in `src/assets/tmdb-logo.svg` (2065 Bytes, ohne Script und externe Verweise). Sie besteht nur aus einem Verlauf von `#90cea1` nach `#00b3e5`, liest sich also im hellen und dunklen Schema; die Bedingungen verbieten andere Farben, ein anderes Seitenverhältnis, Spiegeln und Drehen. Höhe 12 px, kleiner als der Name Muxo, wie die Bedingungen es verlangen.
  - **Adressen zum Kopieren statt Links:** Muxo öffnet keine Webseiten (kein Opener-Plugin). Ein Link bräuchte `tauri-plugin-opener`, eine Berechtigung auf die Adressen und eine Rust-Änderung; für eine Seite, die man selten öffnet, nicht gerechtfertigt. `CopyButton` bekam dafür einen Namen je Knopf (`label`).
  - **Lizenzen der Tools** stehen nicht einzeln da, nur „separate projects under their own licenses“: sie sind nicht alle geprüft, und Muxo liefert keines der Programme mit.
- **Folgen:** Kein automatischer Test (die Tests laufen ohne DOM); Prüfschritt in `docs/e2e-pending.md`. Kommt ein eigenes Logo für Muxo, muss es auffälliger sein als das von TMDB.

## D111 – Sync-Engine als Auswahlliste, nur installierte Engines

*2026-12-02*

- **Anlass:** Beobachtung 18. Die Engine wurde in Settings › Subtitle files und im Sync-Panel des Untertitel-Tabs über einen Segment-Umschalter mit allen Engines gewählt, auch mit nicht installierten („ffsubsync (not installed)“). Jede weitere Engine machte ihn breiter, im Panel (zwei Abschnitte nebeneinander, D93-Nachtrag) zuerst. Der Sync-Dialog listete ebenfalls alle. Mockup mit drei Varianten (heute, Auswahlliste, Karten); der Nutzer wählte die Auswahlliste.
- **Entscheidung:** Settings, Panel und Sync-Dialog wählen die Engine aus einer nativen Auswahlliste, wie die übrigen Listen der App. Gelistet werden nur installierte Engines und die gewählte, solange sie fehlt (mit „(not installed)“ und dem Warnhinweis), damit die Liste nie leer ist und die Wahl sichtbar bleibt, bis eine andere getroffen ist. Fehlen Engines, steht darunter „N more engines in Tools…“; der Link öffnet die Karte des Pakets der ersten fehlenden in der Tools-Ansicht. Installiert wird nur dort. Die Regel steht einmal in `engineChoices` (`src/lib/subtitle-sync.ts`), den Link baut `MoreEnginesLink` (`sync-settings.tsx`).
  - **Abweichung vom Mockup:** Eine native Liste kann keinen Link enthalten; der Link steht deshalb unter der Liste statt im aufgeklappten Menü.
  - **Kein Schalter „Engine an/aus“:** Er wäre ein zusätzlicher Zustand und ein zweiter Grund für eine fehlende Engine; „installiert“ kommt weiter allein aus dem Backend (`EngineInfo.missing`).
  - **Im Frontend, nicht im Backend:** Die Auswahl filtert nur nach `missing`, das das Backend liefert; welche Engine gilt, entscheidet weiter das Backend (gespeicherte Einstellung, D68).
- **Folgen:** Test `lib/subtitle-sync.test.ts` („engine choice (D111)“). Aussehen und Link in der laufenden App: `docs/e2e-pending.md`.

## D112 – Ausgabeordner auf einem Server, der aus ist: nie warten lassen

*2026-12-02*

- **Anlass:** Meldung des Nutzers: Bei ausgeschaltetem Server hing die App beim Ändern des Ausgabeordners (`\192.168.178.3\20tb1`), bis „The folder … does not exist.“ kam. Ursache: `set_output_dir` und `open_output_dir` waren synchrone Commands; Tauri führt sie auf dem Hauptthread aus. Dort fragten sie mit `is_dir()` das System, und Windows wartet bei einem Server, der aus ist, 20 bis 60 Sekunden. Zusätzlich startete der Ordnerdialog im alten Ordner; das Dialog-Plugin (`exists()`) und Windows versuchen, ihn vor dem Anzeigen zu öffnen, der Dialog erschien also erst spät.
- **Entscheidung:**
  - **„Change…“ fragt die Platte nicht.** `Settings::set_output_dir` prüft nur, ob der Pfad vollständig ist. Er kommt aus dem Ordnerdialog; ob er später noch existiert, prüft der Remux-Job beim Start im Hintergrund („does not exist. Choose another one.“).
  - **Erst den Rechner fragen, dann den Ordner** (`core/src/reach.rs`): Liegt der Pfad auf einem Server, den die Online-Prüfung (D50) als „offline“ meldet, kommt sofort „The server X is off …“ (`ServerMonitor::offline_server_for`, Vergleich der Adresse wie eingegeben, ohne Groß-/Kleinschreibung). Sonst eine TCP-Verbindung zum Port der Dateifreigabe (SMB, 445) mit 1 s Grenze, mit Namensauflösung höchstens 2 s. Erst wenn der Rechner antwortet, wird der Ordner gefragt, in einem eigenen Thread mit 5 s Grenze wie in der Seitenleiste (D37). Der Server steht nur unter Windows im Pfad (`platform::network_host`, `\server\…` und `\?\UNC\…`); unter Linux ist eine Freigabe ein Mount-Punkt, dort gilt nur die Zeitgrenze. WebDAV (`\server@SSL\…`) nutzt kein SMB und wird nur mit Zeitgrenze geprüft.
  - **„Open“** (`open_output_dir`) läuft im Hintergrund (`run_blocking`) mit dieser Prüfung.
  - **Dialog-Start:** Der neue Command `output_dir_reachable` sagt, ob der Rechner des gespeicherten Ausgabeordners antwortet, ohne den Ordner selbst zu fragen. Er nimmt keinen Pfad aus der Oberfläche, damit sie das Backend nicht an beliebigen Rechnern anklopfen lassen kann. Antwortet er nicht, startet der Dialog neben der Datei bzw. ohne Startordner.
- **Begründung:** Nie auf dem Hauptthread auf ein Laufwerk zugreifen, das im Netz liegen kann; Windows kennt für solche Abfragen keine eigene Zeitgrenze, deshalb der eigene Thread, der nach der Grenze aufgegeben wird und von selbst endet, wenn das System antwortet. Der Port sagt schneller als der Ordner, ob der Rechner da ist, und braucht keinen eingetragenen Server; die Meldung des Server-Punkts kostet gar keine Zeit.
- **Folgen:** Ein verbundenes Laufwerk wie `Z:` nennt seinen Server nicht im Pfad; aufgelöst mit `WNetGetConnection` in D113. Bis zu 2 s ohne Anzeige zwischen „Change…“ und dem Dialog, wenn ein nicht eingetragener Server nicht antwortet. Andere synchrone Commands mit Plattenzugriff (z. B. „Show in folder“) sind nicht geprüft. Tests: `core/tests/reach.rs` (Zeitgrenze, sofortige Absage, offener und geschlossener Port, echte Ordner), `core/tests/servers.rs` (`a_path_on_a_server_found_off_names_that_server`), `the_output_folder_is_checked_and_saved` (Pfad auf `\192.0.2.1` wird ohne Warten gespeichert), UNC-Erkennung in `platform.rs`. Das Fenster selbst: `docs/e2e-pending.md`.

## D113 – Verbundenes Laufwerk: Freigabe per `WNetGetConnection` (unsafe)

*2026-12-02*

- **Anlass:** D112 erkennt den Server nur in UNC-Pfaden (`\server\…`). Ein Ausgabeordner auf einem verbundenen Laufwerk wie `Z:\filme` nennt seinen Server nicht; bei ausgeschaltetem Server griff dort nur die Zeitgrenze von 5 s. Wunsch des Nutzers, auch das abzudecken.
- **Entscheidung:** `platform::mapped_share(letter)` fragt Windows mit `WNetGetConnectionW` (`mpr.dll`, Feature `Win32_NetworkManagement_WNet` von `windows-sys`, keine neue Bibliothek), welche Freigabe hinter einem Laufwerksbuchstaben steht. `platform::network_host` nutzt sie für Pfade mit Laufwerksbuchstaben, danach greifen Server-Punkt und Port-Prüfung aus D112 wie bei UNC-Pfaden. Auch `ERROR_CONNECTION_UNAVAIL` (gespeicherte Verbindung, gerade getrennt) zählt, wenn Windows die Freigabe nennt. Unter Linux gibt die Funktion `None` zurück.
- **Begründung:** Die Funktion liest nur Windows' eigene Liste der Verbindungen, nicht den Server, und antwortet sofort. Der Weg ohne `unsafe` über PowerShell (`Win32_LogicalDisk.ProviderName`, wie `is_network_path`) braucht 0,5–1 s und kann gerade bei einem getrennten Laufwerk selbst hängen. Dies ist die vierte `unsafe`-Stelle (AGENTS.md, Abschnitt Panics), mit eigenem Plan freigegeben: ein Aufruf, eine NUL-terminierte Zeichenkette und ein Puffer mit seiner Länge.
- **Folgen:** Test `a_mapped_drive_names_its_share_as_windows_lists_it` vergleicht jedes Laufwerk, das PowerShell (`Get-PSDrive`) mit Netzwerk-Wurzel listet, mit `mapped_share`; auf dem Entwicklungsrechner geprüft mit drei verbundenen Laufwerken. Nicht automatisch geprüft: dass Windows die Freigabe auch bei ausgeschaltetem Server nennt (die Doku beschreibt `ERROR_CONNECTION_UNAVAIL` für gespeicherte, getrennte Verbindungen); Prüfschritt in `docs/e2e-pending.md`.

## D114 – Keine Laufwerksabfrage mehr auf dem Hauptthread

*2026-12-02*

- **Anlass:** Folge aus D112. Eine Durchsicht der synchronen Commands (Tauri führt sie auf dem Hauptthread aus) fand weitere, die das Fenster bei ausgeschaltetem Server einfrieren: „Show in folder“ (`reveal_file`, `reveal_remuxed`, `reveal_saved_subtitle`, `reveal_downloaded_subtitle`, über `exists()` in `reveal_in_file_manager`), Abspielen in mpv (`play_with_subtitle`, `play_subtitle_at`, `is_file()` des Videos), „Re-analyse“ (`reanalyze_files`, `exists()` je Datei, dabei die Sperre der Dateiliste gehalten), der mkvmerge-Befehl (`remux_command`, Ausgabeordner und freier Name) und der Export eines Untertitels (`extract_subtitle`, Ordner des Ziels). Die Sperre hielt bei „Re-analyse“ auch alles auf, was die Liste braucht, ebenso nach einer Tool-Installation (`retry_after_tool_install`).
- **Entscheidung:**
  - Diese Commands sind asynchron und fragen die Platte im Hintergrund (`run_blocking`), den Server zuerst wie in D112: `reach::check_path` (Datei oder Ordner, 5 s), `reach::check_folder`, beim Export `reach::check_host` für den Ordner des Ziels.
  - **Abspielen:** Das Video wird vorher geprüft; das Starten von mpv läuft danach auf dem Thread des Commands statt auf dem Hauptthread. Das Kind-Fenster für mpv (D109) entsteht weiter in `mpv_pin_area` (synchron, Hauptthread); die Mausfreigabe hat schon einen eigenen Thread.
  - **„Re-analyse“ in drei Schritten** (`library::reset_unlocked`): Kandidaten unter der Sperre einsammeln (`reanalyze_candidates`, `tool_retry_candidates`), ohne Sperre prüfen, ob sie existieren (`reach::exist_all`: jeden Server einmal, die Pfade eines Servers, der nicht antwortet, gelten ohne Frage als fehlend), dann unter der Sperre eintragen (`apply_reset`). Ergebnis wie bisher: vorhanden → „pending“, fehlend → „Missing“, nur nach höchstens etwa 2 s je Server statt nach Minuten. Eine Datei, die inzwischen entfernt oder schon „pending“ ist, bleibt unberührt. Weil die Commands nicht mehr nacheinander auf dem Hauptthread laufen, fragt `allowed` nach der Plattenprüfung noch einmal, ob ein Remux begonnen hat, ohne die Liste zu halten (keine zwei Sperren zugleich). `reanalyze` und `retry_after_tool_install` bleiben als Kurzform für eine Liste, die niemand teilt (Tests).
  - **Export:** Das Ziel wird zuerst geprüft, dann erst, ob die Datei im Remux ist.
- **Nicht geändert:** Log- und Arbeitsordner liegen in Muxos lokalem Datenordner. Die Export-Dialoge starten weiter neben dem Video; bei ausgeschaltetem Server erscheinen sie spät, das Fenster bleibt aber bedienbar. Der App-Start liest Größe und Datum jeder gelisteten Datei (`Library::load`, `FileStamp::of`) im Setup; ob das bei ausgeschaltetem Server den Start verzögert, ist nicht geprüft (eigener Plan, falls ja).
- **Folgen:** Tests: `core/tests/reach.rs` (`check_path`, `exist_all` in Reihenfolge, ein Server, der aus ist, einmal und ohne Warten gefragt), `reanalysing_a_shared_list_asks_the_disk_without_holding_it` (Ergebnis wie `reanalyze`, Liste frei während `allowed`, abgelehnte Datei unverändert, gespeichert). Das Fenster selbst und mpv im Editor nach der Umstellung: `docs/e2e-pending.md`.
- **Nachtrag 2026-12-06 (Re-Audit, ta01 B2):** Zwei synchrone Commands waren übrig und fragten die Platte ohne Zeitgrenze auf dem Hauptthread: `subtitle_export_path` (freier Name neben dem Video, vor dem Export-Dialog) und `start_audio_merge` („Add tracks“, Referenz, Zweitdatei und Zielordner). Beide sind jetzt asynchron. `subtitle_export_path` holt die Spur unter der Sperre, gibt sie frei und prüft dann in `run_blocking` den Ordner des Videos mit `reach::check_folder` (`extract::reachable_export_path`). `start_audio_merge` prüft vor `enqueue` Referenz und Zweitdatei mit `reach::check_path` und einen gewählten Ordner für eine neue Datei mit `reach::check_folder` (`audio_merge::check_reachable`). Damit stimmt „das Fenster bleibt bedienbar“ jetzt auch für den Export. Tests (nur Windows, `\\192.0.2.1\…`, unter 4 s): `the_export_place_of_a_video_on_a_server_that_does_not_answer_is_refused_at_once` (`core/tests/extract.rs`), `a_merge_with_a_place_on_a_server_that_does_not_answer_is_refused_at_once` (`core/src/audio_merge.rs`).
- **Nachtrag 2026-12-08 (ta06 B5):** Auch „Ordner hinzufügen“ fragt vorher den Server: `add_paths` prüft jeden gewählten Pfad mit `reach::check_host` (Server, den die Online-Prüfung als aus kennt, sofort; sonst SMB-Port mit Zeitgrenze) über `scan::collect_reachable_video_files`. Ein nicht erreichbarer Pfad steht mit Grund unter „could not be read“ in der Warnung und wird nicht durchsucht, die übrigen schon. Vorher wartete die Suche ohne Anzeige auf die SMB-Zeitgrenzen von Windows, etwa bei „Add this folder“ in einer stehengebliebenen Ansicht der Seitenleiste. Test: `scan_skips_a_path_the_reach_check_refuses` (`core/tests/fixtures.rs`); das echte SMB-Verhalten steht in `docs/e2e-pending.md`.

## D115 – mpv per Knopf unter Windows, aus mpvs eigenen Releases (Teil von #15)

*2026-12-02*

- **Anlass:** Der Nutzer sah unter Settings › Tools „mpv: Not installed“ ohne Knopf und wollte mpv wie MKVToolNix, ffmpeg, alass und Python per Knopf installieren und aktualisieren. D64 hatte das zu #15 geschoben, weil es die Windows-Builds damals nur als 7z gab.
- **Quelle:** `[VERIFIED]` (`gh api`, 2026-12-02) Das offizielle Repository `mpv-player/mpv` hängt seit v0.41.0 eigene Windows-Builds als **ZIP** an seine Releases, jeweils mit GitHubs SHA-256 (`digest`). Muxo nimmt den statischen 64-Bit-mingw-Build, `mpv-v<Version>-x86_64-w64-mingw32-full.zip` (seit 0.42.0, 65,7 MB), sonst `…-w64-mingw32.zip` (0.41.0). Release-Liste `https://api.github.com/repos/mpv-player/mpv/releases/latest`; „latest“ lässt den Vorab-Build `git-release` weg. Ohne `digest` installiert Muxo nicht. Hosts wie für alass und Python (D67), keine neuen.
- **Verworfen:** die täglichen 7z-Builds von shinchiro (`mpv-winbuild-cmake`): das Repository hat keine Lizenz (Regel aus D67), und 7z bräuchte ein Entpack-Crate (`sevenz-rust2`, Apache-2.0, wäre gegangen). Der MSVC-Build (28,7 MB) braucht neben `mpv.exe` eine `vulkan-1.dll`.
- **Inhalt geprüft** `[VERIFIED]` an v0.42.0: Prüfsummen beider ZIPs gleich dem `digest`; der mingw-Build liegt flach im ZIP (`mpv.exe` 160 MB, `mpv.com`, `LICENSE.GPL`, zwei `.bat`, zwei Blu-ray-`.jar`). `mpv.exe` allein in einem leeren Ordner meldet „mpv v0.42.0 Copyright …“ und spielte `test-de-movie.mkv` mit `--vo=null --ao=null` bis zum Ende. Muxo installiert deshalb nur `mpv.exe` nach `tools/mpv/` (wie bei MKVToolNix nur die Programme, die es startet).
- **mpv ist ein Paket** (`ToolPackage::Mpv`, „mpv“, optional, nicht unter Linux): Installieren und Aktualisieren sind derselbe Job mit Sicherung, Prüfsumme, Probe und Rückrollen (D15, D67); die Probe vergleicht `mpv --version` (`VersionStyle::Mpv`: „mpv v0.42.0 …“, „mpv v0.42.0-38-g…“, „mpv 0.40.0 …“ → Zahl) mit dem Tag. Updates gibt es also nur zu stabilen Releases. Ein Git-Build derselben Version (z. B. shinchiros 0.42.0-38) gilt als aktuell. `ToolFolders.mpv` (fehlt in alten Einstellungen, dann automatisch): mpv bekommt wie die anderen Pakete einen eigenen Ordner unter Settings › Tools, `ToolLocator::mpv` beachtet ihn. Unter Linux bleibt es beim Hinweis `sudo apt install mpv`.
- **Oberfläche:** `ToolsStatus.mpv` entfällt; mpv steht in `packages`. Tools-Panel: Paketkarte mit „Install mpv“ bzw. „Update to …“ (Anker `tool-card-mpv` wie bisher); Settings › Tools: Abschnitt mit Ordner und Status wie die anderen Pakete, darunter die mpv-Zeilen (Geschwindigkeit, Platz, im Vordergrund, im Editor). Abspielen ist gesperrt, solange das Paket nicht bereit ist (vorher: nicht gefunden).
- **Nicht in diesem Schritt:** 7-Zip installieren (unter Windows mit RAR nur als Installer-`.exe`, 7z-SFX mit BCJ2: bräuchte ein Entpack-Crate oder das Starten von `7zr.exe`; Muxo findet ein installiertes 7-Zip in Program Files), Versionswahl, Änderungsprotokolle (Rest von #15).
- **Folgen:** Tests: `parse_mpv_latest` (richtige Datei unter pdb/libmpv/aarch64/msvc, Name von 0.41.0, ohne `digest` Fehler, Tag ohne Version oder mit `..` abgelehnt), Dateiplan „nur `mpv.exe`“, Version aus drei Bannern, alte `ToolFolders` ohne `mpv`, und unter Windows `mpv_installs_from_its_release_list_and_only_its_program` (Release-Liste → Download → Prüfung → nur `mpv.exe` → Probe mit der echten `mpv.exe`; falsche Version stellt die alte Datei wieder her). Dieser Test braucht `mpv` in `tools/mpv/` oder `MUXO_MPV`. Installieren aus dem Netz und die Oberfläche: `docs/e2e-pending.md`.

## D116 – Untertitel ohne Video im Untertitel-Tab (Wunsch des Nutzers, Plan 24)

*2026-12-02*

- **Anlass:** Der Nutzer will Untertiteldateien in den Untertitel-Tab ziehen, ohne sie einem Video zuzuordnen, etwa einen Stapel, bei dem nur die HI-Angaben weg sollen. Bisher waren die Zeilen des Tabs nur hinzugefügte Spuren analysierter Videos (D74), und das Ergebnis verließ Muxo nur per Remux. Die alte App ließ Zeilen ohne Video zu und überschrieb bei „Remove HI“ die gezogene Datei selbst; nur der Sync verlangte ein Video.
- **Entscheidung (mit dem Nutzer, Empfehlungen E1–E3 freigegeben):**
  - **Kopie wie bei hinzugefügten Untertiteln** (D34, D103): Muxo kopiert die Datei nach `loose-subtitles/<Name>_<Hash>/` im Datenordner (eigener Ordner, weil das Aufräumen von `subtitles/` nur Ordner gelisteter Videos behält, D96), mit Sicherung `.muxo-original`. Die Datei des Nutzers wird nie geändert. Nur SRT (die HI-Entfernung liest nur SRT); eine Datei ist höchstens einmal in der Liste.
  - **Gespeichert** in der Tabelle `loose_subtitles` (eigene Schema-Version): Datei des Nutzers als Schlüssel, Reihenfolge, Kopie als JSON (`ExternalSubtitle`), wohin zuletzt gespeichert wurde. Eine Zeile, die nicht gelesen werden kann, steht in der Warnung der Liste; ihre Kopie geht beim Aufräumen. Im Snapshot als `looseSubtitles` (Spur, `SubtitleCheck`, `savedTo`).
  - **Ansprechen:** Ein loser Untertitel heißt in allen Commands (`path`, `trackId`) = (seine Datei, `LOOSE_ID` 1000). So bleiben die Signaturen, die gespeicherten Job-Parameter, `find_active_on_track` und die Zeilenschlüssel im Fenster gleich; die Auflösung (`Library::subtitle_copy`, `subtitle_of`, `external_synced`, `external_restored`, `ProcessKind::target`) nimmt zuerst ein gelistetes Video, sonst den losen Untertitel. Verwechseln geht nicht: Die Liste führt Videos, lose Einträge sind SRT.
  - **Werkzeuge ohne Video:** HI-Entfernung über „Process“, HI-Vorschau und -Zählung, Cue-Liste, „Restore original“, „Open working folder“. Ein Sync wird abgelehnt („A sync needs a video: add the subtitle to a video for that.“), im Command und im Job.
  - **Ergebnis (E1, E2):** Am Ende von „Process“ schreibt der Job die Kopie neben die Datei des Nutzers als `<Name>.no-hi.srt` (bei einer Datei in einem Archiv neben das Archiv), über die Teildatei `.<Name>.no-hi.srt.muxo-part`, die `recover` nach einem Absturz löscht. Nie über eine fremde Datei: Ist der Name belegt, `….no-hi.2.srt` (`extract::free_path`). Die Datei, die Muxo für diesen Untertitel zuletzt schrieb, ersetzt es bei der nächsten Verarbeitung. Hat die Kopie seit dem Hinzufügen nichts verloren, wird nichts geschrieben („Nothing to save: it is as it was added.“); dafür markiert der HI-Schritt eine lose Kopie nur bei einer echten Änderung als geändert (`Library::loose_synced`), nicht schon beim Neuschreiben als UTF-8. „Restore original“ setzt nur die Kopie zurück; die gespeicherte Datei bleibt.
  - **Commands:** `add_loose_subtitles(files)`, `remove_loose_subtitle(path)` (löscht nur die Kopie; nicht während einer Verarbeitung), `reveal_loose_saved(path)` (zeigt nur, was das Backend gespeichert hat).
- **Oberfläche (Plan 24b):**
  - **Zuordnen-Dialog:** je Untertitel die Wahl „— no video (remove HI only)“ (nur SRT, sonst gesperrt mit „SRT only“); voreingestellt für jeden SRT-Untertitel, zu dem kein Video sicher passt (bisher „— not added“). „All without video“ stellt alle SRT-Untertitel so. Ohne analysierte Videos zeigt der Dialog die Liste trotzdem, statt „Add the videos in Main first“. Zähler „N of M added, K without a video“. Eine gemeinsame Meldung für Videos und lose Untertitel.
  - **Liste:** lose Zeilen nach denen der Videos (`batchRows(files, loose)`); Spalte „Video“ kursiv und gedämpft „No video“ (Tooltip: Ergebnis als `name.no-hi.srt`, zuletzt gespeichert wo), „Audio“ „—“, Sync-Häkchen gesperrt mit Grund (`NO_VIDEO_SYNC`), „Sync all“ lässt sie aus.
  - **Zeilenmenü:** ohne „Play in mpv“ und „Show in Main“; „Show saved file“, sobald etwas gespeichert ist; „Adjust timing…“ gesperrt mit Grund; „Remove from the list…“ mit eigener Rückfrage (Kopie geht, Datei und gespeichertes Ergebnis bleiben).
  - **Editor:** Kopf „without a video“, Audio „—“, Reiter „Timing“ zeigt den Grund statt Shift/Visual sync und mpv; die Cue-Liste spielt nichts ab („No video to play it with.“) und bietet keine Zeilenwahl für Visual sync; Reiter „Remove HI“ sagt, wohin Process speichert.
- **Nicht gewählt:** Original überschreiben wie in der alten App (Datenverlust bei falschen Regeln); Ordner je Export wählen (ein Dialog je Stapel bremst den häufigen Fall); eigene Commands je Werkzeug für lose Untertitel (doppelte Wege); ein loser Untertitel als Pseudo-Datei der Dateiliste (er käme in Main, Remux und Regeln).
- **Folgen:**
  - Tests `core/tests/loose.rs`: Tabelle angelegt; Kopie, Neustart, nicht doppelt, Entfernen ohne die Datei des Nutzers; Speichern neben der Datei ohne fremde zu überschreiben, eigene ersetzen, Restore; saubere Datei speichert auch beim zweiten Lauf nichts (Gegenprobe mit dem alten „immer geändert“: schlägt fehl); Sync abgelehnt; Aufräumen behält gelistete Kopien.
  - Frontend-Tests `src/lib/subtitle-batch.test.ts` (Zeilen ohne Video, Sync-Sperre, Aufteilen der Wahl im Dialog, nur SRT). Dialog, Menüs und Editor prüft der Nutzer in der App (`docs/e2e-pending.md`).
  - Später: einen losen Untertitel nachträglich einem Video zuordnen (Verarbeitetes mitnehmen), „Shift“ ohne mpv, andere Formate als SRT.
- **Nachtrag 2026-12-07 (ta06 B3):** Die Auswahl beim Hinzufügen (nur SRT, schon gelistete und doppelt übergebene Dateien mit Grund ausgelassen) steht jetzt als `external::import_loose` in `core` und ist dort getestet (`only_new_srt_files_are_taken_without_a_video`); der Command behält nur den Hintergrund-Thread und das Eintragen in die Liste. Verhalten unverändert.

## D117 – Rechtsklick auf mehrere ausgewählte Untertitel (Wunsch des Nutzers)

*2026-12-02*

- **Anlass:** Im Untertitel-Tab galt das Rechtsklickmenü immer nur der angeklickten Zeile, auch wenn mehrere Untertitel ausgewählt waren. Der Nutzer will, dass die angebotenen Einträge dann für alle ausgewählten gelten, soweit sie passen.
- **Entscheidung:**
  - **Ziel des Menüs** wie in der Dateiliste (D52): Gehört die angeklickte Zeile zu einer Auswahl aus zwei oder mehr Zeilen, gilt das Menü der Auswahl (in Zeilenreihenfolge), sonst nur der Zeile (`menuTargets`). Anders als in der Dateiliste bleibt die Auswahl beim Rechtsklick auf eine andere Zeile unverändert: Die Häkchen bestimmen auch, was „Process … selected“ verarbeitet.
  - **Einträge für mehrere:** „Restore original“, „Retry“ (nur wenn mindestens ein Job wiederholbar ist) und „Remove…“, jeweils für die Zeilen, bei denen es geht, mit Anzahl („(3)“, `countSuffix`); geht es bei keiner, ist der Eintrag mit Grund gesperrt (`multiMenu`). Die Prüfungen sind dieselben wie im Menü einer Zeile (`restoreBlocked`, `retryableJob`, `removable` in `subtitle-batch.ts`).
  - **Nur für einen Untertitel** und deshalb im Mehrfachmenü nicht angeboten: „Play in mpv“, „Show saved file“, „Preview HI removal…“, „Adjust timing…“, „Show in Main“, „Open working folder“; sie öffnen einen Player, Dialog, Editor oder Ordner für genau einen.
  - **Remove:** eine Rückfrage für alle (`removeQuestion`) mit bis zu 8 Namen und „and N more“; der Text unterscheidet mit Video, ohne Video (D116) und gemischt.
  - **Ausführung:** nacheinander, nicht gleichzeitig (`inTurn` in `backend.ts`), damit sich Aufrufe nicht überholen und kein Fehler einen anderen überdeckt; alle Fehler in einer Meldung („Removing failed for 2 of 3 subtitles: …“), bei einem Untertitel die Meldung wie bisher. „Restore original“ meldet die Zahl der wiederhergestellten.
  - „⋯“ einer Zeile und das Menü im Editor gelten weiter nur dieser Zeile.
- **Nicht gewählt:** neue Backend-Commands für Listen (die Einzel-Commands reichen, die Reihenfolge regelt das Fenster); Mehrfachmenü auch auf „⋯“ (der Knopf gehört sichtbar zu einer Zeile).
- **Folgen:** Tests in `src/lib/subtitle-batch.test.ts` (Ziele, welche Zeilen je Eintrag, Rückfragetext), `src/lib/backend.test.ts` (`inTurn`: nacheinander, alle Fehler) und `src/hooks/use-library.test.ts` (Fehler- und Erfolgstexte). Das Menü selbst prüft der Nutzer in der App (`docs/e2e-pending.md`).

## D118 – Schalter „Ask before removing“ (Wunsch des Nutzers)

*2026-12-02*

- **Anlass:** Der Nutzer will selbst entscheiden, ob Muxo vor dem Entfernen fragt. Bestandsaufnahme: Es fragten der Untertitel-Tab (Dialog), die Entf-Taste der Dateiliste (zweimal drücken) und Settings › Servers (Frage in der Zeile). Ohne Rückfrage entfernten der Papierkorb an einem hinzugefügten Untertitel in Main (dieselbe Aktion wie im Untertitel-Tab) und „Remove from list“ im Rechtsklickmenü der Dateiliste (dieselbe Aktion wie die Entf-Taste).
- **Entscheidung (mit dem Nutzer, Plan mit Schritt 4 freigegeben):**
  - **Einstellung** `confirm_removal` in `Appearance` (`core/src/settings.rs`), an als Standard; ein gespeicherter Wert ohne das Feld gilt als an (`serde(default)`, keine Migration). Settings › Appearance › Abschnitt „Questions“ › „Ask before removing“ mit Reset.
  - **Wirkt auf:** Untertitel-Tab „Remove…“ (eine Zeile und mehrere, D117), Papierkorb am hinzugefügten Untertitel in Main (fragt jetzt mit demselben Dialog, `RemoveSubtitlesDialog`), „Remove from list…“ im Menü der Dateiliste (fragt jetzt, `RemoveFilesDialog`, mit Namensliste), Entf-Taste (aus: entfernt beim ersten Druck), Settings › Servers (aus: Papierkorb entfernt sofort). Einträge, die fragen, enden auf „…“; ohne Rückfrage nicht.
  - **Fragt immer:** „Edit in place“ (schreibt unumkehrbar in die Originaldatei, D28) und „Suspend anyway“ bei laufenden Jobs; das sind keine Entfernen-Aktionen.
  - **Ohne Rückfrage wie bisher:** Favoriten, API-Schlüssel, Einträge in Regel-Listen; sie sind schnell wieder angelegt.
- **Nicht gewählt:** je Stelle ein eigener Schalter (viele Schalter für dieselbe Frage); Rückgängig statt Rückfrage (das Entfernen löscht Muxos Kopien und den Listeneintrag samt Änderungen, ein Rückgängig müsste beides aufheben).
- **Nachtrag (Folgeplan, freigegeben):** Auch der Knopf „Remove from list“ in den Datei-Details und „Remove N files from list“ in der Mehrfachauswahl fragen jetzt mit `RemoveFilesDialog`, solange der Schalter an ist (beim Umsetzen gefunden). Alle Wege, Dateien aus der Liste zu nehmen, laufen über `askRemoveFiles` in `App.tsx`, außer der Entf-Taste (zweites Drücken) und „Clear done“ (nimmt nur Dateien, die als „Done“ markiert sind; unverändert ohne Rückfrage).
- **Folgen:** `core/tests/settings.rs` (Standard an, alter Wert ohne Feld an, aus bleibt nach Neustart aus); `src/lib/file-menu.test.ts` (Text der Rückfrage für Dateien). Das Verhalten in der App prüft der Nutzer (`docs/e2e-pending.md`).
- **Nachtrag 2026-12-06 (Re-Audit, ta01 B5, Entscheidung des Nutzers): „Restore original“ für mehrere fragt.** Im Subtitles-Tab stellte „Restore original (N)“ aus dem Menü mehrerer Zeilen alle Kopien ohne Rückfrage zurück; HI-Entfernung, Syncs und Verschiebungen waren damit weg. Ab zwei Untertiteln und solange „Ask before removing“ an ist, heißt der Eintrag jetzt „Restore original (N)…“ und fragt mit demselben Dialog wie „Remove“ (`RemoveSubtitlesDialog` mit `restore`, Knopf „Restore N“ nicht rot). Text aus `restoreQuestion` (`src/lib/subtitle-batch.ts`). Eine Zeile, der Knopf im Editor und Main stellen weiter sofort zurück: Ein einzelnes Zurückstellen ist gewollt und leicht zu sehen. Der Hinweis am Schalter nennt den Fall. Test: `asks before restoring several, naming what is undone` (`subtitle-batch.test.ts`); das Menü per E2E.

## D119 – Sync-Standardwerte aus einem Benchmark (Wunsch des Nutzers)

*2026-12-02*

- **Anlass:** Der Nutzer wollte die besten Standardwerte für die Sync-Engines aus Messungen statt aus Annahmen. Dafür lief ein lokaler, reproduzierbarer Benchmark (nicht im Repo): ein Film mit eingebettetem englischem Untertitel als Bezug (1321 Cues, 2:06 h), 27 daraus erzeugte Kopien mit bekannten Fehlern (fester Versatz −60 bis +90 s, Bildrate 25/24/23,976 in beide Richtungen mit zwei Ankern, eine krumme Drift 1,0016, Versatz plus Drift, Zittern einzelner Cues, vier Werbezeilen), Tonvarianten Mix, Center, Front, Center mit 10/30 % stummen Dialogstellen und deutscher Mix. alass (8 Konfigurationen) und ffsubsync (16) mit Muxos Argumenten, 1782 Läufe; gezählt der Anteil der Cues ≤ 0,5 s neben dem Bezug, dazu nachgerechnet, was die Prüfung aus D68/D102 übernommen hätte.
- **Ergebnisse, die die Entscheidung tragen:**
  - **Ton:** Für alass ist der Mix am besten (99 %), Center 90 %, Front 0 % (dort kaum Dialog), stumme Dialogstellen lassen das Raten der Bildrate kippen. Deutscher Ton zu englischen Untertiteln: 98,7 %. Muxos Ausschnitt (`-ac 1`, D68) ist also richtig.
  - **alass:** Standardwerte bleiben. Split-Strafe 0 setzte selbst die unveränderte Kopie ~400 s daneben, 1 erzeugte Totalausfälle; deshalb seit Commit e887cdb Mindestwert 3. Split 3 war auf dem Mix knapp besser als 7, auf dem Center hätte die Prüfung 26 von 27 Ergebnissen verworfen (ein kleiner Block 50 s daneben).
  - **ffsubsync:** Largest shift 60 verfehlt die Kopie mit +90 s (0 %), 120 und 300 treffen sie (100 %), sonst überall gleich. Die Feinsuche (`--gss`) löst die krumme Drift (100 % statt 27 %), sonst überall gleich; zusammen mit 300 s fand sie sie nicht mehr (lokale Suche). silero und die fused-Varianten waren nicht besser als WebRTC, aber etwa zehnmal langsamer; auditok scheiterte auf dem Mix überall. ffsubsync ist mit diesen Werten so gut wie alass und etwa fünfmal schneller.
  - **Prüfung „Reject implausible sync“:** Auf dem Mix verwarf sie bei beiden Engines 4 von 27 guten Ergebnissen (Werbezeilen am Dateianfang, die beim Verschieben an 0:00 anstoßen; die krumme Drift, die keiner der drei Bildraten entspricht) und fing kein schlechtes ab. Auf Center mit Lücken und Front fing sie jedes Ergebnis ab, das Minuten danebenlag.
- **Entscheidung (mit dem Nutzer, Plan freigegeben):**
  - `SyncSettings::default().reject_implausible` ist **aus**; ein gespeicherter Wert ohne das Feld gilt als aus (`serde(default)`). Der Reset-Knopf in Settings › Sync setzt auf aus.
  - ffsubsync: **Largest shift 120** (`FFSUBSYNC_MAX_OFFSET`, auch Ersatzwert im Aufruf), **Fine frame rate search an** (fehlt der Wert, gilt an). Spracherkennung WebRTC, Guess frame rate an, Split penalty 0 bleiben.
  - Gespeicherte Einstellungen bleiben, wie sie sind: Muxo kann einen bewusst gewählten Wert nicht vom alten Standard unterscheiden. Weichen sie vom neuen Standard ab, zeigt die Zeile „Reset“.
- **Nicht gewählt:** Largest shift 300 (kein Fehltreffer gesehen, aber die Feinsuche verliert dann die krumme Drift); silero als Standard (kein Gewinn, viel langsamer); Prüfung an lassen (der Nutzer arbeitet mit Arbeitskopien und schaut nach dem Sync selbst hinein).
- **Grenzen:** ein Film; synthetische Fehler; stumme Dialogstellen sind ein harter Extremfall. ffsubsync auf schlechtem Ton und autosubsync sind nicht gemessen.
- **Folgearbeit (eigene Pläne):** die Prüfung soll Werbezeilen am Dateianfang und gleichmäßige Streckungen mit beliebigem Faktor erkennen und einen gleichmäßig um den falschen Betrag verschobenen Sync nicht als Erfolg melden; die Tonspur für den Sync nach der Sprache des Untertitels vorwählen.
- **Folgen:** Tests `defaults_follow_the_sync_bench` und `the_python_engines_run_their_entry_point_with_the_options` (`core/src/sync.rs`).

## D120 – Tonspur für den Sync nach der Sprache des Untertitels (Wunsch des Nutzers)

*2026-12-02*

- **Anlass:** Ohne eigene Wahl nahm ein Sync immer die erste behaltene Audiospur (D85), auch wenn Untertitel und Tonspuren Sprachen haben und eine passende da ist. Der Nutzer: das sei unsinnig. Der Benchmark aus D119 zeigt zwar, dass alass auch mit fremdsprachigem Ton gut trifft (deutscher Mix zu englischen Untertiteln 98,7 % gegen 99,1 %), aber der Ton in der Sprache des Untertitels ist der natürliche Bezug und nie schlechter.
- **Entscheidung:** `sync::default_audio(tracks, proposal, subtitle_id)` wählt je Untertitel:
  1. die erste behaltene eigene Audiospur in der Sprache des Untertitels,
  2. sonst die erste entfernte in dieser Sprache,
  3. sonst die erste behaltene,
  4. sonst die erste entfernte,
  jeweils in der vorgeschlagenen Reihenfolge. Verglichen wird die Grundsprache (`LanguageTag::primary`, `de-CH` passt zu `de`) der Sprache im Vorschlag, also auch einer von Hand geänderten. Ein Untertitel ohne Sprache überspringt 1 und 2. Eine entfernte Spur in der richtigen Sprache geht vor einer behaltenen in einer anderen, weil der Sync nur den Ton liest und der Remux davon nicht berührt wird.
  - `FileFacts.sync_audio` ist weg; jede `SubtitleCheck` trägt ihr eigenes `sync_audio` (Untertitel ohne Video: `None`). Die Spalte „Audio“ im Untertitel-Tab, Process/Sync, Editor, Play und der Dialog „Sync to audio…“ nehmen den Wert des jeweiligen Untertitels. Eine eigene Wahl des Nutzers bleibt vorrangig.
- **Folgen:** Tests `a_sync_takes_audio_in_the_subtitles_language_else_the_first_kept_else_the_first_removed` (`core/src/library/facts.rs`), `each_subtitle_preselects_audio_in_its_language` (`core/tests/external.rs`), `rowAudio` in `src/lib/subtitle-batch.test.ts`.

## D121 – LAPSE als Sync-Engine (Wunsch des Nutzers)

*2026-12-03*

- **Anlass:** Im Benchmark aus D119, erweitert um autosubsync, LAPSE und stable-ts, traf LAPSE 2.5.1 auf allen sechs Tonvarianten rund 99,5 % der Cues ohne einen einzigen Totalausfall, kalt in 3–4 s je Lauf. alass und ffsubsync fallen auf Front und Center mit Lücken ab, autosubsync liegt mit Standardwerten bei 86,9 %, stable-ts (nur Text, Zeiten verworfen) ist ungeeignet. Der Nutzer hat den Plan „LAPSE als Sync-Engine und neuer Standard“ freigegeben; umgesetzt in zwei Commits (Tool-Paket, dann Engine).
- **Quelle:** `[VERIFIED]` (`gh api`, 2026-12-02) `Schwponaco-org/lapse`, GPL-3.0. Jedes Release hängt Archive mit GitHubs SHA-256 (`digest`) an: `lapse-windows-x64.zip` und `lapse-linux-amd64.tar.gz`, je mit einem obersten Ordner `lapse-<Name>/`, darin das Programm, `onnxruntime.dll` bzw. `libonnxruntime.so`, das Sprachmodell `silero_vad.onnx`, `LICENSE` und `README.md`. `lapse --version` gibt nur die Zahl aus („2.5.1“). Ohne onnxruntime fällt LAPSE auf libfvad zurück (unter Windows braucht das die VC++-Laufzeit); deshalb installiert Muxo die mitgelieferte onnxruntime mit.
- **Tool-Paket** (`ToolPackage::Lapse`, „LAPSE“, optional, unter Windows und Linux, Commit 1): Release-Abfrage `https://api.github.com/repos/Schwponaco-org/lapse/releases/latest`, Archiv je System als Wert mit `cfg!` (`LAPSE_ASSET`); ohne `digest` installiert Muxo nicht; Hosts wie für alass (D67), keine neuen. Installiert werden nur das Programm und die beiden Dateien, die es braucht (`PackageInfo.extra_files`), nach `tools/lapse/`; Sicherung, Probe (`VersionStyle::Lapse`) und Rückrollen gelten für alle drei zusammen. Nur das Programm wird unter Linux ausführbar gemacht. `ToolFolders.lapse` fehlt in alten Einstellungen (`serde(default)`).
  - `extract` liest jetzt auch `.tar.gz`/`.tgz` (Linux-Archiv von LAPSE), mit denselben Regeln wie beim ZIP: Datei allein oder unter genau einem obersten Ordner, `./` vorn erlaubt, nur geplante Dateien, doppelte oder fehlende abgelehnt, nur normale Dateien, Pfade über `safe_join`. `tar` und `flate2` waren schon Abhängigkeiten (`python_env.rs`, D69).
- **Folgen (Commit 1):** Tests `lapse_takes_its_archive_with_github_s_checksum`, `planned_files_of_lapse_are_its_program_and_the_files_it_needs`, `a_tar_gz_gives_the_planned_files_from_below_its_top_folder` (`core/src/tool_install.rs`), `lapse_gives_its_version_and_comes_with_its_speech_model` (`core/src/tools.rs`) und `lapse_installs_with_the_files_it_needs_and_rolls_them_back_together` (`core/tests/tool_install.rs`, Release-Abfrage → Download → Prüfung → drei Dateien → Probe mit dem echten LAPSE; falsche Version stellt alle drei wieder her). Dieser Test braucht LAPSE mit seinen Dateien in `tools/lapse/` oder `MUXO_LAPSE`. Installieren aus dem Netz und die Oberfläche: `docs/e2e-pending.md`.
- **Engine** (Commit 2): LAPSE ist der erste Eintrag in `ENGINES` und damit Standard (`SyncSettings::default`, Ersatz für eine unbekannte Engine, „(default)“ in der Auswahl). Eine gespeicherte Wahl bleibt, wie sie ist (z. B. alass); die Auswahl in Settings › Sync zeigt dann LAPSE als „(default)“ (die Zeile hat bewusst kein „Reset“).
  - Aufruf: `lapse <WAV> <SRT> --output <Ausgabe> --no-backup --no-cache [--confidence N]` mit `LAPSE_PROGRESS=1`. `--no-backup`: die Eingabe ist Muxos Arbeitskopie.
  - **Kein Cache** (Abweichung vom Plan, der ihn im Datenordner vorsah): `[VERIFIED]` (2026-12-03, LAPSE 2.5.1) ein Eintrag gehört zur Datei samt Änderungszeit; schon ein `touch` auf dieselbe WAV legt einen neuen an. Muxo setzt die Zeit bei jeder Wiederverwendung der ausgeschnittenen Tonspur (D101), der Cache träfe also nie und füllte sich nur. Ohne `LAPSE_CACHE` schriebe LAPSE nach `%LOCALAPPDATA%\lapse\cache` bzw. `~/.cache/lapse`, also außerhalb des portablen Datenordners. Kosten: kalt 2,9 s statt 1,4 s für eine Tonspur von 2 h.
  - **Kein `--json`** (Abweichung vom Plan): mit `--json` schweigt LAPSEs Log auf stderr („Done … [unsure]“, „Only 5 cues …“, „No speech found …“), das Muxo für Fehlermeldungen braucht; Versatz und Plausibilität rechnet Muxo ohnehin selbst aus den Cues (`drift`).
  - **Urteile:** Exit 0 („solid“) übernimmt Muxo. Exit 3 („unsure“, „nothing“) schreibt LAPSE nicht in die Ausgabe, sondern daneben als `output.lapse-unsure.srt`; Muxo liest diese Datei und behandelt das Ergebnis wie autosubsyncs Zweifel (neues Feld `Engine.doubt_extension`): bei „Reject implausible sync“ an verworfen, sonst übernommen. Im Benchmark hatten alle 8 Läufe mit Exit 3 diese Datei. Exit 2 (weniger als 10 Zeilen) und 1 (Lesen/Schreiben, keine Sprache gefunden) sind Fehler mit LAPSEs Meldung. Ein schon passender Untertitel wird mit `--output` trotzdem geschrieben (Exit 0, geprüft).
  - **Option:** nur „Confidence“ (1–50, Standard 8 = LAPSEs eigener, nur abweichend übergeben). Nicht angeboten: `--snap` (braucht das Bild, Muxo gibt nur Ton), `--force` (dasselbe wie „Reject“ aus), `--whisper` (braucht whisper.cpp), `--min-shift` (wirkt mit `--output` nicht), `--audio-track`/`--threads` (Muxo schneidet die Spur selbst aus; LAPSE nimmt höchstens 8 Threads).
  - **Fortschritt:** LAPSE meldet Schritte als „Listening to the audio 40%“, spätere Schritte beginnen wieder bei 0 % und kommen teils doppelt. Zuhören dauerte kalt 0,4–1,6 s von 2,9 s, deshalb füllt es den Balken bis 60 %; spätere Schritte halten ihn dort.
  - **Fehlermeldungen aller Engines:** ohne die Zeilen, die die Engine als Fortschritt meldet, und bei mehr als 500 Zeichen das Ende statt des Anfangs (dort steht der Fehler; vorher hätten LAPSEs Fortschrittszeilen die Meldung gefüllt). Betrifft auch alass, ffsubsync und autosubsync.
- **Folgen (Commit 2):** Tests `lapse_is_the_default_and_a_saved_engine_stays`, `lapse_runs_on_the_work_copy_with_its_options`, `lapse_progress_fills_the_bar_while_listening_and_then_holds`, `an_error_message_leaves_out_progress_and_keeps_the_end` (`core/src/sync.rs`); mit dem echten LAPSE in `core/tests/sync.rs`: `lapse_takes_a_sure_fit_and_a_doubted_one_only_with_the_check_off` (Muxos Aufruf mit einem Untertitel als Bezug statt der WAV, weil der Testfilm nur brummt: sicher bei Confidence 8, Zweifel samt `….lapse-unsure.srt` bei 50, verworfen mit und übernommen ohne Prüfung, jeweils −2,000 s) und `lapse_without_speech_fails_with_its_reason` (Brummen: „No speech found“, Meldung ohne Fortschrittszeilen, Kopie unverändert). Settings › About nennt LAPSE. Nur unter Windows ausgeführt.

## D122 – Ausgeschnittenen Ton behalten, bis die Datei fertig ist (Wunsch des Nutzers)

*2026-12-03*

- **Anlass:** Schlägt ein Sync fehl, lädt der Nutzer oft einen anderen Untertitel herunter und versucht es noch einmal. Seit D101 nimmt Muxo dafür die schon ausgeschnittene Tonspur, aber nur die 3 zuletzt benutzten und nur bis zum nächsten Start; danach schnitt ffmpeg sie neu aus. Der Nutzer wollte den Ton behalten, bis der Film verarbeitet ist, mit einer Einstellung.
- **Entscheidung:** Settings › Subtitle files › „Cut-out audio“ (`SyncSettings.keep_audio`, `AudioKeeping`; fehlt in alten Einstellungen, dann der Standard):
  - **„Until the file is done“ (Standard):** die WAV bleibt auch über einen Neustart, bis die Datei erfolgreich geremuxt oder in place bearbeitet wurde (`RemuxKind`/`QuickEditKind::with_audio_cache`) oder aus der Liste entfernt wird (`remove_files`); dann gehen alle ihre Tonspuren (`sync::forget_audio`). „Largest size (GB)“, Standard 5 (etwa 20 Filme von 2 h), 1–500: wird es mehr, gehen die am längsten nicht benutzten zuerst, nie die gerade benutzte (`prune_audio`).
  - **„Until Muxo closes“:** wie bisher (D101), die letzten 3, beim Start geleert.
  - Der Wert reist wie „Reject implausible sync“ im Auftrag mit (`SyncParams`/`ProcessSync.keep_audio`, `serde(default)` für schon wartende Aufträge).
- **Namen:** `<Video>-<Spur>.wav`; der erste Teil hängt nur vom Pfad des Videos ab (`file_cache::video_key`), so findet Muxo alle WAVs eines Videos, auch wenn sich das Video seitdem geändert hat. Der zweite ist der Schlüssel aus D101 (Pfad, Spur, Größe, Änderungszeit): ein geändertes Video wird weiter neu ausgeschnitten.
- **Start:** „Until Muxo closes“ leert den Ordner. „Until the file is done“ behält nur die WAVs gelisteter, nicht fertiger Dateien und entfernt den Rest, auch halbe nach einem Absturz und Dateien mit Namen von vor D122 (`sync::keep_audio_of`). Konnte die Liste nicht gelesen werden, bleibt alles liegen (wie die Kopien, D96).
- **Nicht gewählt:** eine Grenze nach Tagen (der Fall „bis fertig oder entfernt“ deckt den Wunsch ab, die Größengrenze den Rest); LAPSEs eigener Cache (D121) bleibt aus: Muxo setzt beim Wiederverwenden weiter die Änderungszeit der WAV, nach der LAPSE seinen Cache sucht.
- **Folgen:** Tests in `core/src/sync.rs` (Standard und Grenzen der Einstellung, Größengrenze ältestes zuerst, `forget_audio` nur für das eigene Video und nur ganze Dateien, Start behält nur offene Dateien), `core/tests/sync.rs` (`until_done_the_audio_stays_named_by_its_video_until_the_file_is_done`; der Test der letzten 3 wählt jetzt ausdrücklich „Until Muxo closes“), `core/tests/remux_job.rs` und `core/tests/quick_edit.rs` (nach dem Auftrag ist die WAV der Datei weg, die einer anderen bleibt), `src-tauri/src/lib.rs` (`the_start_tidies_cut_out_audio_by_its_setting`).

## D123 – Fortschritt beim Ausschneiden der Tonspur (Wunsch des Nutzers)

*2026-12-03*

- **Anlass:** Beim Sync stand „Cutting out the audio…“ die ganze Zeit auf 0 %. `[VERIFIED]` `cut_out_audio` meldete einmal 0 und ließ ffmpeg dann ohne Ausgabe laufen (`run_cancellable`, `-v error`); die nächste Meldung kam erst mit „Syncing with …“ bei 10 %. Das Ausschneiden liest die ganze Datei und ist auf einem Netzlaufwerk oft der langsamste Teil.
- **Entscheidung:** Prozent nach der Zeit, nicht nach der Größe der Tonspur (die kennt Muxo nicht verlässlich, die Laufzeit speichert es nicht):
  - Vorher liest ffprobe die Länge aus dem Kopf der Datei (`format=duration`, höchstens 60 s). Fehlt ffprobe oder gibt es keine Länge, wird ohne Prozent ausgeschnitten wie bisher, mit Eintrag im Log; nur ein Abbruch beendet den Sync.
  - ffmpeg läuft mit `-nostats -progress pipe:1` über `run_streaming_with`; `out_time_us` ÷ Länge ergibt „Cutting out the audio… 37 %“. Fehlermeldungen nehmen nur stderr, ohne die Fortschrittszeilen.
  - Balken: Ausschneiden 0–30 %, Engine 30–95 % (vorher 0–10 % und 10–95 %). Gilt für alle Engines, weil alle dieselbe WAV bekommen; autosubsync meldet selbst nichts und steht danach bei 30 %. Wird die Tonspur wiederverwendet (D101, D122), springt der Balken gleich auf 30 %. Im Ablauf „Process“ skaliert `subtitle_process` das wie bisher mit.
  - **Kein Zeitlimit** mehr für das Ausschneiden (vorher 2 h): `run_streaming_with` kennt keins, ein Abbruch beendet ffmpeg, und der Prozentwert zeigt, dass es weitergeht. Vom Nutzer so gewählt.
- **Folgen:** Tests `cutting_out_reads_the_length_and_ffmpeg_s_progress` (`core/src/sync.rs`) und `cutting_out_the_audio_shows_a_percentage` (`core/tests/sync.rs`, mit echtem ffmpeg/ffprobe und alass: Prozent über 0 bis höchstens 30 % vor „Syncing with“ bei genau 30 %). Die Tests in `core/tests/sync.rs` brauchen jetzt auch ffprobe. LAPSEs Zuhören (D121) füllt den Balken nun bis etwa 70 % statt 60 %; der Eintrag in `docs/e2e-pending.md` ist angepasst.

## D124 – Fortschritt von autosubsync in Stufen (Wunsch des Nutzers)

*2026-12-03*

- **Anlass:** Mit autosubsync stand der Balken nach dem Ausschneiden (D123) bei 30 %, bis es fertig war. autosubsync rechnet selbst keine Prozente aus; es nennt nur seine Schritte auf stdout (`autosubsync/main.py`, `synchronize`, Version 1.0.2): „Extracting audio …“, „computing features …“, „… performing speech detection“, „computing best fit …“, „Fit complete …“, „success!“. Muxo las sie nicht (`progress: |_| None`).
- **Ursache, dass sie auch gelesen nichts gebracht hätten:** `[VERIFIED]` Python puffert stdout in eine Pipe; ohne `PYTHONUNBUFFERED` kamen alle Zeilen erst, nachdem autosubsync seine Ausgabe geschrieben hatte (der neue Test schlägt ohne die Variable genau so fehl). ffsubsync betrifft das nicht, sein Balken läuft über stderr.
- **Entscheidung:** autosubsync startet mit `PYTHONUNBUFFERED=1` (nur diese Engine), `autosubsync_progress` setzt jeden Schritt auf die Stelle, an der er beginnt, `reports_progress: true`. Gemessen (`[VERIFIED]`, 2026-12-03, „The Intern“, 2 h 1 min, Muxos Standardwerte, 3 Prozesse): Merkmale ab 2,2 s, Spracherkennung ab 6,7 s, bester Versatz ab 7,4 s, fertig nach 28,7 s; also 8 / 23 / 26 / 100 % des Engine-Anteils. Mit „Guess frame rate“ aus (eine statt sieben Bildraten) war es 16 / 49 / 54 % von 13,4 s; die Werte folgen dem Standard, ohne Bildratensuche kommt die letzte Stufe nur früher.
  - Die Suche nach dem besten Versatz ist der längste Schritt (74 %) und meldet nichts, bis sie fertig ist; der Balken steht dort bei etwa 47 % (30 % + 65 % × 0,26).
  - **Nicht gewählt:** eine Schätzung nach der Länge des Films; die Dauer hängt von Rechner, „Parallel processes“, „Largest shift“ und der Bildratensuche ab, der Balken hinge oder spränge.
  - Fehlermeldungen lassen die Schrittzeilen weg (`engine_messages`, D121).
  - Ändert eine neue autosubsync-Version (pip, ohne feste Version) den Wortlaut, fehlt nur der Fortschritt; der Test mit dem echten autosubsync fällt dann auf.
- **Folgen:** Tests `autosubsync_progress_reads_its_steps` und die Prüfung von `PYTHONUNBUFFERED` in `the_python_engines_run_their_entry_point_with_the_options` (`core/src/sync.rs`), `autosubsync_names_its_steps_while_it_runs` (`core/tests/sync.rs`: alle Stufen kommen an, die Stufe des besten Versatzes, bevor autosubsync `output.srt` schreibt). Der Satz im Prüfeintrag zu D123, autosubsync bleibe bei 30 % stehen, ist ersetzt.

## D125 – Fußleiste mit zwei Zeilen „Job“ und „Batch“ (Wunsch des Nutzers)

*2026-12-03*

- **Anlass:** Der Kasten „Remuxing … Cancel“ oben in den Dateidetails (`FileRemuxNotice`) war je nach Zustand unterschiedlich hoch („Remuxing“, „Done: remuxed to …“, Fehler mit ganzem Text) und schob die Spurtabelle bei jedem Wechsel nach unten. Unten stand nur „Remuxing 2 of 5 files“ mit dem Gesamtbalken, kein Fortschritt der einzelnen Datei. Die alte App zeigte unten „Fortschritt gesamt und je Datei“ (Inventar 6.3). Mockup in der Design-Canvas „Muxo – Remux-Leiste unten“, vom Nutzer so gewünscht: zwei Leisten, in der vorhandenen Höhe, gleicher Anfang und gleiches Ende der Balken, kein Spinner.
- **Entscheidung:**
  - **Links in der Leiste zwei Zeilen** in einem Raster `Label | Balken | % | Text | Aktionen`: beide Balken in derselben Spalte, Prozent und Aktionen in fester Breite, damit nichts springt. „Job“ = die Datei, die gerade geschrieben wird, „Batch“ = alle. Kein Spinner; die Spinner der Aktivitäten aus D38 entfallen. Farben über Tokens: läuft `primary`, fertig `success`, Fehler `destructive`. Aktionen sind kleine Symbole (18 px hoch) mit Tooltip: Cancel bzw. Cancel all, nach Erfolg „Show in folder“, nach Fehler Kopieren und Retry.
  - **Höhe unverändert:** 49 px wie bisher (1 px Rand, 2 × 6 px Innenabstand, zwei Zeilen à 18 px), jetzt fest gesetzt (`h-[49px]`).
  - **Was die Zeilen zeigen** (`footerView`, `lib/activity.ts`): erst der Remux-Batch, dann Quick-Edits, dann die übrige Arbeit in der Reihenfolge des Backends (Analyse, TMDB, Untertitel, Sync, silero). Was daneben noch läuft, steht hinter „+N“ in einem Popover mit Balken und Cancel. Für die übrige Arbeit kennt das Backend keinen Gesamtwert: der Batch-Balken bleibt leer, die Zeile nennt nur „N jobs left“. Ein laufendes Quick-Edit hat kein Cancel (D28).
  - **Ergebnis bleibt stehen:** Nach dem Ende hält die Leiste das Ergebnis des letzten Remux-Batches bzw. der letzten Quick-Edits fest: „Done · Datei → Ziel“ mit „Show in folder“, bei Fehlern der neueste fehlgeschlagene Job „Failed · Datei: Meldung“ mit Kopieren und Retry, darunter „3 of 5 files done · 1 failed · 1 cancelled“. Das Backend nennt den Batch nach dem Ende nicht mehr; die Oberfläche merkt sich nur die Job-IDs (`useLastWrite`, `trackLastWrite`) und liest deren Zustand weiter aus der Job-Liste des Backends. Läuft andere Arbeit, belegt sie die Zeilen und gibt sie danach wieder frei; ein neuer Remux oder Quick-Edit ersetzt das Ergebnis. Nach einem Neustart ist es weg („Nothing running“). Der Toast am Ende des Batches (ta_01) bleibt, weil er alle fehlgeschlagenen Dateien mit Grund nennt.
  - **Kasten in den Details entfällt:** Die Statuszeile neben dem Titel bekommt die Aktionen als Symbole (`FileWorkActions`): Cancel solange die Datei wartet oder läuft, Kopieren und Retry nach einem Fehler, „Show in folder“ wenn sie fertig ist. Was der Kasten als Text zeigte, steht im Tooltip der Statuszeile: warum die Spuren gesperrt sind, Ziel, Zeit, Warnungen und dass eine Änderung „Done“ zurücknimmt. „Remux interrupted“ heißt jetzt so statt „Remux failed“.
- **Abweichung vom Mockup:** Während ein Batch läuft, zeigt „Job“ immer die laufende Datei. Ein Fehler mitten im Batch erscheint dort nur als „· 1 failed“ in der Batch-Zeile; die Fehlerzeile mit Kopieren und Retry kommt, wenn der Batch endet, oder in den Details der Datei.
- **Begründung:** Fortschritt hat einen festen Platz (D38), der Kasten war die letzte Stelle, an der sich der Inhalt beim Remux verschob. Der Fortschritt je Datei war schon im Backend (`FileWork.running.progress`), der Gesamtwert auch (`RemuxBatch.progress`); es braucht keine Änderung in Rust.
- **Folgen:** Kleine Klickflächen in der Leiste (18 px hoch, sichtbarer Fokus und Tooltip). Fehlertext und Warnungen sind in den Details nur noch im Tooltip, über Kopieren und im Toast zu lesen. `activities()` liefert nur noch die übrige Arbeit; den Remux bildet `footerView`. Tests in `src/lib/activity.test.ts` (`footerView`, `trackLastWrite`).
- **Nachtrag 2026-12-03 (Batch zählt fertige Dateien mit):** Der Nutzer remuxte 24 Folgen; die Batch-Zeile zeigte „1 of 24“, dann „1 of 23“, „1 of 22“ …, und der Prozentwert fing nach jeder Datei wieder bei 0 an. Ursache: `remux_batch` nahm die Jobs ab dem ältesten wartenden oder laufenden; die Jobs eines Klicks werden aber einzeln mit eigener Millisekunde angelegt, sodass jeder fertige Job vor dem nächsten aktiven lag und aus dem Batch fiel. Der Test dazu legte die Zeiten so, dass er es nicht sah. Jetzt reicht der Batch vom ältesten aktiven Job zurück über jeden Remux, der erst nach dem Beginn des Batches endete (`updated_at`, das sich bei einem beendeten Job nicht mehr ändert), so oft, bis keiner mehr hinzukommt; ein Batch, der vorher schon zu Ende war, zählt nicht mit. Vorne steht weiter die Nummer der laufenden Datei („3 of 24“). Tests: `work.rs` (Batch mit verschiedenen Zeiten, Kette nebeneinander laufender Jobs gegen einen alten Batch), beide schlagen ohne den Fix fehl.
- **Nachtrag 2026-12-06 (Leiste auf allen Arbeitsreitern, UI-Audit P1, D1 und C1):** Die Leiste stand nur auf Main. Auf Subtitles, Online subtitles und Audio sync sah man nicht, was sonst lief (etwa einen Remux), und konnte „After jobs“ nicht setzen. Die Verarbeitung im Subtitles-Tab (`subtitle-process`) fehlte auch auf Main; 40 laufende Untertitel zeigte die Leiste nicht. Jetzt:
  - Die Leiste steht auf jedem Reiter außer Settings, gleich hoch. Ausgabeordner und Remux-Knopf hat nur Main (`RemuxBar` mit `remux: RemuxPart | null`), weil der Knopf die Auswahl in Main nimmt. Audio sync hat seine eigene Wahl des Ordners. Job, Batch, „+N“ und das Menü „Then: …“ (D134, D162) stehen überall.
  - In Audio sync steht sie unter dem Wellen-Dock. Die eigenen Anzeigen der Reiter bleiben, also die Zählzeile im Subtitles-Tab und die Job-Zeilen in Audio sync: Sie zeigen Einzelheiten des Reiters.
  - Zwei neue Arten in den Aktivitäten (`ActivityKind`): `SubtitleProcess` („Processing N subtitles“, alle als eine Zeile mit Fortschritt) und `AudioSound` („Preparing audio to hear“, D155). `subtitle-cues` (Cues lesen für „View cues…“/„Compare cues…“) bleibt draußen: kurz und an seinen Dialog gebunden.
  - Tests: `activities_list_what_runs_in_the_bars_order` (`work.rs`), `activity.test.ts`. Das Aussehen auf den Reitern steht in `docs/e2e-pending.md`.
- **Nachtrag 2026-12-10 (Batch nach Dateigröße gewichtet):** Der Nutzer fügte einem Batch von etwa 15 GB einen Film mit 160 MB hinzu; die Batch-Zeile fiel von 15 % auf 10 %. Ursache: `remux_batch` rechnete nach Anzahl der Dateien, (fertige Jobs + Anteil des laufenden) / Anzahl. Jetzt zählt jeder Job mit der Größe seiner Datei (`LibraryFile.size`, die Bytes bei der letzten Analyse, also vor dem Remux mit allen Spuren; mkvmerge liest auch die wegfallenden Spuren, weil sie verschachtelt liegen). Hat eine Datei keine bekannte Größe (aus der Liste genommen), zählt sie mit dem Mittel der bekannten Größen im Batch; ist keine bekannt, wie bisher jede gleich. Text („3 of 24“) und Taskleiste bleiben, die Taskleiste nutzt den neuen Wert. Rest: Dateien, bei denen viel wegfällt, schreiben weniger und laufen etwas schneller, als ihr Anteil sagt. Test: `the_batch_progress_weighs_each_file_by_its_size` (`work.rs`), schlägt ohne den Fix fehl.

## D126 – Staffel- und Serienansicht rechts (Wunsch des Nutzers)

*2026-12-03*

- **Anlass:** Beim Bearbeiten einer Serie musste jede Folge links einzeln angeklickt werden; ein Klick auf die Staffel- oder Serienzeile klappte sie nur auf und zu. Mockup in der Design-Canvas „Muxo – Staffel-Ansicht“, der Nutzer wählte Variante B (alle Folgen untereinander), den Serienkopf ebenfalls wählbar, keine Tastenkürzel zum Blättern und den Remux-Knopf unten nur für die gewählte Gruppe.
- **Entscheidung:**
  - **Dateiliste:** Serien- und Staffelzeilen bestehen aus zwei Knöpfen: das Chevron klappt auf und zu („Collapse …“/„Expand …“), der Rest der Zeile wählt die Gruppe und markiert sie wie die offene Datei. „Movies“ bleibt ein einziger Knopf. Kontextmenü (D52) und das Ablegen von Untertiteln auf der Staffel (D60) hängen an der ganzen Zeile.
  - **Rechts** (`GroupView`): Kopf mit Serie, Staffel und „N episodes · N need review · N done“, „Edit N in place“ für die Folgen, die das können, bei einer Staffel „Add subtitles…“ (Dialog aus D60), die Originalsprache als Chip mit dem vorhandenen Dialog der ersten Folge (Wahl „für die Serie“ dort, D22), „Expand all“ und „Collapse all“. Darunter jede Folge als Karte: SxxEyy, Name, Status mit den Symbolen aus D125 und „Remux“; aufgeklappt die Details wie bei einer offenen Datei ohne Titelzeile (`FileDetails` mit `embedded`), also alle Bearbeitungen, Dialoge und das Ablegen von Untertiteln auf die Folge. Anfangs offen sind die Folgen mit „Review“ (D41), die nicht fertig sind. Eine Serie zeigt ihre Staffeln nacheinander; ein Klick auf die Überschrift zeigt die Staffel allein.
  - **Welche Folgen:** alle gelisteten Folgen der Gruppe (`findGroup` über alle Dateien), auch wenn Suche, Schnellfilter oder „Hide done“ sie links ausblenden. Ist keine Datei der Gruppe mehr gelistet, ist sie abgewählt.
  - **Remux unten:** Mit gewählter Gruppe nimmt der Knopf nur deren bereite Dateien („Remux 8 in season“ / „Remux 20 in series“, `readyIn`, `remuxButtonText`); eine Mehrfachauswahl geht weiter vor.
  - **Auswahl:** Ein Klick auf eine Datei, Pfeiltasten auf eine Zeile oder eine Mehrfachauswahl lösen die Gruppe ab; Esc oder ein Klick ins Leere der Liste lassen sie stehen. Nach dem Hinzufügen springt Muxo nicht weg, solange eine Gruppe gezeigt wird (wie bei einer offenen Datei, ta_01). Rückgängig und Wiederholen (D63) bleiben in der Gruppe, wenn die geänderte Datei zu ihr gehört.
  - **Navigation (D80):** `Place` kennt `group`. Ein Link aus einer Karte (Einstellungen, Tools, Dialoge) führt mit „Back to …“ zur Gruppe zurück, benannt als „Serie · Season 09“; „Show in Main“ öffnet weiter die einzelne Datei.
- **Nicht gewählt:** Variante A (Leiste E01 … E12 mit einer Folge darunter); Tastenkürzel zum Blättern.
- **Folgen:** Die Spurtabelle wird nur für offene Karten gebaut; bei sehr großen Serien kann „Expand all“ träge werden. Nach einer Rückgängig-Aktion in einer zugeklappten Karte ist die Änderung erst nach dem Aufklappen zu sehen. Der Rückweg zeigt die Gruppe, rahmt aber die Spur nicht wie bei einer einzelnen Datei. Tests: `src/lib/group-view.test.ts`, `remuxButtonText` in `remux-jobs.test.ts`, `Place.group` in `navigation.test.ts`; die Oberfläche selbst prüft der Eintrag in `docs/e2e-pending.md`.
- **Nachtrag 2026-12-03 (Staffeln einklappbar):** Auf Wunsch des Nutzers war die Serienansicht mit allen Staffeln untereinander zu lang. Jede Staffel-Überschrift hat jetzt wie in der Dateiliste ein Chevron zum Auf- und Zuklappen; der Name zeigt die Staffel weiter allein. Anfangs offen sind nur Staffeln mit einer Folge, die geprüft werden muss (`initiallyOpenSeasons`); „Expand all“ und „Collapse all“ wirken auf Staffeln und Folgen. Die Folgenkarten einer Staffel sind leicht eingerückt (`pl-5`), damit sie unter dem Staffelnamen beginnen.

## D127 – Dateinamen beim Remux nach Vorlage (Wunsch des Nutzers)

*2026-12-03*

- **Anlass:** Beim Vergleich mit Spurwerk fehlte Muxo das Umbenennen der Ausgabe: ein Remux schrieb immer den Namen der Quelle (`Das.Boot.1981.German.DL.1080p.BluRay.x264-GRP.mkv`). Der Nutzer erinnerte sich, dass die alte App das konnte; `[UNKNOWN]`, ob und wie: der Ordner `../_dev_trackworker` war bei der Suche nicht vorhanden, auch nicht in Gitea. Mockup in der Design-Canvas „Muxo – Dateinamen“ (Graphite-Stil der App), vom Nutzer freigegeben; die Option für die führende Null kam während der Umsetzung dazu.
- **Entscheidung:**
  - **Einstellungen** unter Settings › Files › „File names“ (`FileNaming` in `core/src/output_name.rs`, Schlüssel `file_naming` in `settings`, keine Migration): Umbenennen an (Standard) oder „Keep source name“; Vorlagen für Filme `{title} ({year})` und Folgen `{series} - S{season}E{episode}`; „Season and episode“ mit führender Null (S01E03, Standard) oder ohne (S1E3), ab 10 unverändert; Titel von TMDB (Standard) oder aus dem Dateinamen; Titelsprache Deutsch (de-DE, Standard), Englisch, Französisch, Spanisch, Italienisch oder Originaltitel; ohne brauchbaren TMDB-Treffer Titel und Jahr aus dem Dateinamen (Standard) oder der Quellname. Die Seite arbeitet mit Entwurf, „Save“ und „Discard“, Reset je Zeile, und zeigt eine Vorschau an drei Beispielen, die das Backend wie beim Remux erzeugt (`preview_file_names`).
  - **Platzhalter:** Filme `{title}`, `{year}`, `{original_title}`, `{source_name}`; Folgen `{series}`, `{series_year}`, `{season}`, `{episode}`, `{source_name}`. Eine Doppelfolge bekommt `E01-E02`. Das Backend prüft beim Speichern (und beim Laden; ein unbrauchbarer gespeicherter Wert gilt als nicht gesetzt): nur bekannte Platzhalter, ein Platzhalter der anderen Vorlage wird mit Namen abgelehnt, mindestens einer je Vorlage, keine offene Klammer, höchstens 200 Zeichen, bekannte Sprache.
  - **Immer:** Zeichen, die Windows in Namen nicht erlaubt, fallen weg, „:“ wird „ - “; leere Klammern und Leerzeichen an den Enden gehen; höchstens 180 Zeichen; ein leerer oder unter Windows reservierter Name (CON, NUL …) behält den Quellnamen. Ist der Name im Ausgabeordner belegt, kommt wie bisher „ (2)“, „ (3)“ … dazu (`target_path`): Muxo überschreibt nie. Die Zwischendatei heißt weiter nach der Quelle.
  - **Titel von TMDB:** Der Treffer (`TmdbMatch`) trägt jetzt `original_title` und `local_title` (Sprache und Titel; `serde(default)`, alte Einträge bleiben lesbar). Nach der Suche fragt der TMDB-Job je Film bzw. Serie einmal `/movie/{id}` bzw. `/tv/{id}` mit `language=…` (`Library::title_targets`, `Tmdb::titles`), gespeichert in der neuen Tabelle `tmdb_titles` (Art, ID, Sprache) mit derselben Haltedauer wie der Cache. Ein unsicherer Treffer wird nicht nach Titeln gefragt und zählt als „ohne Treffer“; ebenso ein Titel, der in der gewählten Sprache noch fehlt. Nach dem Speichern der Einstellungen und nach einer Wahl von Hand im TMDB-Dialog startet der Abgleich, damit fehlende Titel kommen. Settings › TMDB nennt unter „What Muxo sends“ die neue Anfrage.
  - **Remux, Dry Run, Details:** `remux::planned_name` liefert Name und Begründung aus der Bibliothek (die App gibt ihr die Einstellung beim Start und nach jedem Speichern); Remux-Job und „Show mkvmerge command“ schreiben bzw. zeigen diesen Namen. Die Datei-Details zeigen unter dem Pfad „Remux saves as …“ mit „Why“ (Vorlage, Titelquelle, „ist belegt“ mit dem nächsten freien Namen; ohne Ausgabeordner der Hinweis, dass „ (2)“ erst beim Remux geprüft wird).
- **Nicht gewählt:** Unterordner je Film oder Serie (nicht verlangt); eine freie Liste aller TMDB-Sprachen (fünf plus Original reichen dem Nutzer); Titel ohne TMDB-Key über eine andere Quelle.
- **Folgen:** Wer nur den Quellnamen will, schaltet auf „Keep source name“. Die Vorschau zeigt für Französisch, Spanisch und Italienisch die englischen Beispieltitel, weil die Beispiele keine anderen kennen. „Remux saves as“ fragt neu, wenn sich Datei, Serie, TMDB-Treffer oder Remux ändern und wenn die Details neu gezeigt werden; ein in der Fußleiste geänderter Ausgabeordner erscheint dort erst danach. Tests: `output_name` (Einheitstests), `remux_job` (Release-Name → „Das Boot (1981) (2).mkv“, Quelle unberührt, „Keep source name“), `tmdb_library` (Titelanfrage mit `language=de-DE`, gespeicherter Titel, Cache), `settings` (Standard, Prüfung, Neustart, kaputter Wert); die Oberfläche prüft der Eintrag in `docs/e2e-pending.md`.
- **Nachtrag 2026-12-07 (Re-Audit, DS B8): Der Name wird reserviert, nie ersetzt.** `target_path` hielt einen Namen für frei, wenn `exists()` `false` sagte; das tut es auch bei jedem Fehler der Abfrage, und das folgende `fs::rename` ersetzt ein vorhandenes Ziel. Ein kurzer Aussetzer der Freigabe hätte so eine Datei mit demselben Namen (bei Ausgabeordner gleich Quellordner die Quelle) ersetzen können. Jetzt: `target_path` nutzt `try_exists`, ein Fehler ist eine Meldung statt eines Namens (auch in der Vorschau des Befehls). Remux und Audio-Merge „New file“ nehmen ihren Namen mit `remux::move_into_free_name`: erst per `create_new` reservieren (wie SubDL, `write_new`), dann die Teildatei über den eigenen leeren Platzhalter umbenennen; scheitert das, gehen Platzhalter und Teildatei. Rest: Stürzt Muxo genau zwischen Reservieren und Umbenennen ab, bleibt eine leere Datei unter dem Namen liegen; `recover` kennt den Namen nicht. Tests: `a_name_that_cannot_be_checked_is_not_taken_as_free`, `the_new_file_takes_a_free_name_and_never_replaces_one` (`core/tests/remux.rs`).
- **Nachtrag 2026-12-07 (DS B8, Rest): Auch die übrigen freien Namen werden reserviert.** Dasselbe Muster (`exists()`, dann ein ersetzendes Schreiben) steckte noch in `extract::free_path` und `external::free_name`. Betroffen war vor allem das erste Speichern eines Untertitels ohne Video (D116): `<name>.no-hi.srt` per `fs::rename` hätte bei einer kurz scheiternden Abfrage auf dem NAS die gleichnamige Datei des Nutzers ersetzt. Jetzt: `free_path` prüft mit `try_exists` und meldet eine nicht prüfbare Abfrage als Fehler (nur noch der Vorschlag im Speichern-Dialog, D96); `extract::reserve_free_path` nimmt den Namen mit `create_new` und wird vom ersten Speichern ohne Video (`loose_target` → `LooseTarget { path, reserved }`; scheitert das Speichern, geht der Platzhalter wieder) und von SubDL (`write_new`, statt der Schleife mit fünf Versuchen) benutzt; Muxos Kopien hinzugefügter Untertitel (`external::reserve_name`, Schema „name (2).ext“) ebenso. Nach 9999 belegten Namen meldet Muxo einen Fehler statt weiterzuzählen. Wie beim Remux bleibt bei einem Absturz genau zwischen Reservieren und Schreiben eine leere Datei unter dem Namen. Nicht geändert: `audio_merge::recover_files` legt das Original mit `!reference.exists()` zurück (Wiederherstellung, kein freier Name).

## D128 – Bulk-Editor für Staffel und Serie (Wunsch des Nutzers)

*2026-12-03*

- **Anlass:** Bei einer Serie wollte der Nutzer eine Spur, die in jeder Folge steckt (etwa „English SDH (en-GB)“), auf einmal entfernen, von Hand statt per Regel, mindestens je Staffel, besser für die ganze Serie. Mockups in der Design-Canvas „Muxo – Bulk-Editor für Serien“: A (Tabelle gemeinsamer Spuren), B (Matrix Spuren × Folgen), C (Angebot nach einer Änderung in einer Folge), D (B mit Flags und Staffel-Drilldown). Der Nutzer wählte D, ohne Flags: Default, Forced, SDH und Commentary setzen die Profile; dazu die kompakte Ansicht aus A als Umschalter.
- **Entscheidung:**
  - **Wo:** Knopf „Bulk edit“ im Kopf der Staffel- und Serienansicht (D126). Er ersetzt die Folgenkarten durch den Editor und bleibt an, wenn eine andere Staffel geöffnet wird. Die Originalsprache bleibt im Kopf (Chip und Dialog mit „für die Serie“, D22).
  - **Gleiche Spur:** gleiche Art, Sprache wie in der Datei (mit Region, en-GB ist nicht en-US), bei Untertiteln dieselbe Sorte laut Vorschlag (Full, Forced, SDH, Commentary), bei Ton ob Kommentar. Codec und Name zählen nicht, sie stehen nur als Beschreibung in der Zeile. Zwei passende Spuren in einer Folge stehen in einem Feld („2“).
  - **Matrix:** eine Zeile je Spur (Video und Other nur zur Ansicht), ein Feld je Folge, in der Serienansicht je Staffel mit „vorhanden/Folgen“. Farbe: behalten, entfernt, teils; gestrichelt, wo die Spur fehlt; „?“ für nicht analysierte Folgen; ein Punkt, wo der Nutzer selbst entschieden hat. Der Spaltenkopf einer Staffel öffnet sie Folge für Folge. „Compact“ zeigt statt der Felder „N of M episodes · N removed“; die Wahl merkt sich der Browser-Speicher wie die Ordnerleiste.
  - **Klick:** Der Knopf am Zeilenanfang entfernt die Spur in allen Folgen, in denen sie noch behalten wird, sonst behält er sie überall; ein Feld tut dasselbe nur für die Folge bzw. die Staffel. Gesendet werden nur Spuren, deren Behalten sich ändert, als `Keep` wie in der Spurtabelle (D23): Ein Wert, den die Regeln ohnehin geben, fällt weg. Jeder Klick wirkt sofort und ist ein Schritt im Verlauf (D63), etwa „Remove 22 tracks · 22 files“; es gibt keinen Entwurf mit „Apply“ wie im Mockup.
  - **Backend:** `Library::edit_tracks` nimmt viele `TrackEdit { path, track_id, change }`, wendet jede wie `edit_track` an (gemeinsamer Kern `change_track`), legt einen Schritt nur für die analysierten Dateien an und speichert alles in einer Transaktion. Nicht analysierte Dateien und solche ohne die Spur werden mit Grund übersprungen; der Befehl `edit_tracks` lässt Folgen im Remux aus (`split_locked`). Übersprungenes meldet eine Warnung.
- **Nicht gewählt:** „Apply to other files“ (D62) als Grundlage, weil es alle Änderungen einer Datei kopiert und dieselbe Spurfolge verlangt. Flags im Editor (Profile setzen sie; vielleicht später, falls Regeln bei Serien oft danebenliegen). Ein Umschalter in den Settings statt im Editor. Eine Profil-Option „SDH nur, wenn kein Full in derselben Sprache“: eigenes Vorhaben.
- **Folgen:** Bei Staffeln mit sehr vielen Folgen wird die Matrix breit und scrollt seitlich; dafür gibt es „Compact“. Tests: `bulk-tracks.test.ts` (Zuordnung, Felder, Änderungen je Zeile und Feld, gemerkte Ansicht), `core/tests/library.rs` (ein Schritt, gespeichert, nicht analysierte Datei übersprungen, Wert der Regeln fällt weg); die Oberfläche prüft der Eintrag in `docs/e2e-pending.md`.
- **Nachtrag 2026-12-03 (Flags Default und Original):** Der Nutzer brauchte für eine englischsprachige Serie ausnahmsweise deutschen Ton als Default in allen Folgen; das ging nur Folge für Folge in der Spurtabelle. Jede Ton- und Untertitelzeile hat jetzt ein Chevron; aufgeklappt stehen darunter die Zeilen „Default“ und „Original“ mit Knopf (alle Folgen) und Feldern wie bei Behalten, in eigener Farbe (an wie ein Flag in der Spurtabelle, aus neutral, teils gelb). Ein Klick schaltet das Flag im Bereich ein, solange es irgendwo aus ist, sonst überall aus; gesendet wird `Default`/`Original` wie in der Spurtabelle über `edit_tracks`, das schon jede Änderung nahm (keine Änderung am Backend). Default zählt je Folge und geht nur auf die erste passende Spur einer Folge, weil ein Player ein Default je Art nimmt und `FileEdits::change` beim zweiten das erste löscht (sonst springt es bei jedem Klick); Original zählt je Spur. Default auf einer Spur nimmt es den anderen derselben Art in der Folge (vorhandene Regel), auf einer entfernten Spur behält es sie (D97-Nachtrag). Forced, SDH und Commentary bleiben draußen: Sie bestimmen, in welcher Zeile eine Spur steht. Die Reihenfolge ändert sich nicht. Welche Zeilen offen sind, merkt sich der Editor nur bis zum Neustart. Tests in `bulk-tracks.test.ts`.
- **Nachtrag 2026-12-05 (D157):** Eine Zeile fasst Spuren nach der **vorgeschlagenen** Sprache zusammen (`proposal.language.value`), nicht mehr nach der Sprache in der Datei. Ohne Handänderung ist das dieselbe; eine von Hand gesetzte (oder per Sprachkorrektur gefundene) Sprache stellt die Spur in die Zeile dieser Sprache. Die aufgeklappte Zeile zeigt außerdem „Language“ und „Enabled“ (D157).

**Nachtrag 2026-12-06 (Wunsch des Nutzers): Bulk edit als Standard, sichtbar umgeschaltet.** Ein Klick auf eine Serie oder Staffel zeigt jetzt gleich den Bulk-Editor (`bulkEdit` in `App.tsx` startet an). Die Wahl gilt weiter für alle Gruppen, solange Muxo läuft; nach einem Neustart ist wieder Bulk edit aktiv. Statt des einzelnen Knopfs „Bulk edit“ steht im Kopf der Segment-Umschalter des Style-Guides („Ansichten im Detailbereich“): „Episodes | Bulk edit“, das aktive Segment abgehoben, bei Bulk edit das Ebenen-Symbol in `text-primary`. So ist immer sichtbar, welche Ansicht läuft. Nicht gewählt: die Wahl über Neustarts speichern; der Nutzer will Bulk edit als Standard.

## D129 – SDH nur, wenn kein Full da ist (Wunsch des Nutzers)

*2026-12-03*

- **Anlass:** Beim Bulk-Editor (D128) sagte der Nutzer: Gibt es keinen vollen englischen Untertitel, will er den englischen SDH eher behalten; gibt es einen, braucht er den SDH nicht. Bisher behält ein SDH-Slot seine Spuren immer.
- **Entscheidung:**
  - **Option am Slot:** Ein Untertitel-Slot der Art SDH hat „Only without Full“ (`SubtitleSlot.only_without_full`). Ist sie an, schlagen die Regeln eine SDH-Spur auf diesem Slot zum Entfernen vor, wenn dieselbe Datei einen Full-Untertitel in einer Sprache behält, die der Slot abdeckt (Slot `en` deckt `en-GB` und `en-US`). Sonst bleibt sie, und der Grund sagt „no Full en is kept“.
  - **Was als Full zählt:** ein behaltener Full-Untertitel, von den Regeln oder von Hand behalten, oder eine hinzugefügte Untertiteldatei (D34, die ohnehin bleibt). Forced und Commentary zählen nicht. Entfernt der Nutzer die Full-Spur von Hand, bleibt der SDH.
  - **Reihenfolge:** nach den Slots, dem Dub-Filter und den Format-Dubletten (D25), also in `decide_keep` als letzter Schritt für Untertitel. Eine von Hand behaltene SDH-Spur bleibt; der Grund verlinkt das Profil (D54).
  - **Nur SDH:** `RuleSet::checked` löscht die Option bei anderen Arten; im Editor erscheint die Checkbox nur bei SDH, ein Wechsel der Art auf SDH schaltet sie ein, jeder andere aus.
  - **Standard:** In den mitgelieferten Profilen ist sie an jedem SDH-Slot an. Gespeicherte Regeln ohne das Feld laden mit „aus“ (`#[serde(default)]`, keine Migration), verhalten sich also wie bisher, bis der Nutzer den Haken setzt oder das Profil auf den Standard zurücksetzt.
- **Nicht gewählt:** eine globale Einstellung statt je Slot (die Profile entscheiden schon, welche SDH bleiben); die Option für andere Arten (kein Bedarf). Der SDH-Doppelfilter der alten App entfiel in D25.
- **Folgen:** Tests in `proposal.rs` (entfernt neben Full, bleibt ohne Full oder bei Full von Hand entfernt, SDH von Hand behalten, Forced zählt nicht, hinzugefügte Datei zählt, Option aus, kein Default für den entfernten SDH), `rules.rs` (alte Regeln, nur SDH, Standardprofile), `rule-draft.test.ts`; der Test `keywords_cues_and_corrections_name_their_settings` läuft mit ausgeschalteter Option, weil sein englischer SDH sonst neben dem Full-Track entfernt würde; in `real_world_titles_get_their_kinds` (`core/tests/proposal.rs`) wird „English (SDH)“ jetzt neben dem englischen Full entfernt, „Deutsch“ (SDH, kein deutscher Full) bleibt.
- **Nachtrag 2026-12-03 (D137):** „Only without Full“ ist jetzt die Slot-Bedingung „no Full in Same language“. `only_without_full` entfällt; gespeicherte Regeln werden beim Laden umgewandelt, Verhalten und Gründe bleiben gleich.

## D130 – Untertitelformat im Spurnamen (Wunsch des Nutzers)

*2026-12-03*

- **Anlass:** Angeregt durch mkvpropr (AverageHoarder), das das Format in Untertitelnamen schreibt. Mockups in der Design-Canvas „Muxo – Untertitelformat im Spurnamen“: A (Platzhalter `{format}` in den Vorlagen), B (Muxo hängt das Format selbst an, wenn Namen sich wiederholen). Der Nutzer wählte A.
- **Entscheidung:**
  - **Platzhalter:** Die Untertitel-Vorlagen (Forced, Full, SDH, Commentary) erlauben `{format}` neben `{language}` (`rules::SUBTITLE_PLACEHOLDERS`). Er wird zum Format aus Duplicates and dubs › Subtitle formats (D45), also SRT, ASS, PGS, VobSub oder der Name des Nutzers; ein dort fehlender Codec behält mkvmerges Namen wie in der Tabelle (`SubtitleDuplicates::format_name`).
  - **Doppelte Formate (D25) bleiben gleich:** Für die Gruppierung zählt der Regelname mit `{format}` als Text (`Info::name_without_format`). „Full German (SRT)“ und „Full German (PGS)“ gelten also weiter als derselbe Name; mit Profil bleibt nur das beste Format. Beide bleiben, wenn der Nutzer eins von Hand behält oder kein Profil greift, und sind dann am Namen zu unterscheiden.
  - **Standard:** Die Standardvorlagen bleiben ohne `{format}`, damit sich bestehende Namen nicht ändern. Gespeicherte Regeln brauchen keine Migration.
  - **Editor:** Die Untertitel-Vorlagen haben Platzhalter-Knöpfe `{language}` und `{format}`, die an der Schreibmarke einsetzen (`TemplateField`, aus Settings › File names in `settings-form.tsx` verschoben). Die Vorschau hat einen deutschen Full-Untertitel in PGS mehr und zeigt bei jedem Untertitel das Format; sie nimmt die gespeicherte Formatliste, weil diese auf einer anderen Seite steht.
- **Nicht gewählt:** B (Format automatisch, wenn Namen sich wiederholen): weniger Kontrolle, und eine eigene Einstellung mehr. `{format}` als Grund, beide Formate zu behalten (Variante „b“ im Plan): Eine Namensvorlage hätte dann still die Format-Bereinigung abgeschaltet.
- **Folgen:** Tests in `proposal.rs` (Name mit Format, nicht gelisteter Codec, Bereinigung mit Profil wie bisher, ohne Profil beide; Vorschau mit Format und eigenen Formatnamen), `rules.rs` (`{format}` erlaubt, `{codec}` weiter abgelehnt); die Oberfläche prüft der Eintrag in `docs/e2e-pending.md`.

## D131 – Ergebnis nach dem Remux prüfen (Wunsch des Nutzers)

*2026-12-03*

- **Anlass:** Angeregt durch trimarr, das die fertige Datei nachprüft. Bisher galt ein Remux als erfolgreich, sobald mkvmerge mit 0 oder 1 endete und die Datei geschrieben war; was in ihr steht, prüfte niemand. Eine Datei, die nicht dem Plan entspricht, wurde als „Done“ gemeldet.
- **Entscheidung:**
  - **Prüfung:** `remux_file` liest die neue Datei nach dem Umbenennen mit `mkvmerge -J` und vergleicht sie mit dem Vorschlag, nach dem sie geschrieben wurde (`remux::differences`): Anzahl der Spuren, dann je behaltener Spur in der geplanten Reihenfolge Art und Codec, Sprache, Name und die Flags ihrer Art (wie `track_options` sie schreibt). Sprachen werden als Tags verglichen (`ger` ist `de`, `und` ist keine), ein leerer Name ist kein Name. Bei anderer Anzahl gibt es nur diese eine Meldung, weil sich sonst jede folgende Spur verschiebt. Die Logik stammt aus der Test-Hilfsfunktion `assert_matches`, die das seit MVP 4 für die Testdateien prüfte. Codecs, die mkvmerge beim Schreiben selbst umwandelt, gelten als gleich (`CONVERTED_CODECS`, 2026-12-09): MP4-Untertitel „Timed Text“ stehen in der neuen Datei als „SubRip/SRT“; vorher meldete jede MP4 mit Untertiteln „differs from the plan“, und Sprache, Name und Flags dieser Spuren blieben ungeprüft.
  - **Warnung statt Fehler (Wahl des Nutzers):** Die Datei bleibt und gilt als erledigt; die Unterschiede stehen in `Remuxed.differences` (`#[serde(default)]`, alte Einträge laden ohne Migration). Die Zeile der Datei zeigt „Done · differs from the plan“, ihr Tooltip die Liste; die Fußleiste zeigt die Datei in Warnfarbe („Differs from the plan · Name: …“, Kopieren, Ordner) und zählt sie in der Batch-Zeile; der Hinweis am Ende des Batches nennt sie und bleibt stehen.
  - **Unlesbare neue Datei:** Ist `mkvmerge -J` auf die neue Datei nicht möglich, ist das selbst ein Unterschied („The new file could not be read to check it: …“), kein stiller Erfolg.
- **Nicht gewählt:** Ein Fehler, nach dem die Datei nicht als erledigt gilt (die Datei ist geschrieben und oft brauchbar). Kapitel, Anhänge, Tags und Laufzeit zu vergleichen: Der Vorschlag beschreibt sie nicht. Eine eigene Fortschrittsmeldung „Checking the new file…“: Die Prüfung liegt in `remux_file`, dessen Rückmeldung nur Anteile kennt, und dauert nur einen Bruchteil des Remux. Die Prüfung nach Quick-Edit (D28): eigenes Vorhaben, Quick-Edit analysiert ohnehin neu.
- **Folgen:** Jeder Remux liest die neue Datei einmal mehr (nur den Kopf). Tests: `remux.rs` (Einheitstests: wie geplant, anders geschriebene Sprache und leerer Name ohne Meldung, Sprache, Name, Flag, Anzahl, Reihenfolge), `core/tests/remux.rs` (alle echten Remuxe ohne Unterschiede, darunter MP4, Datei ohne Sprache, Handänderungen; ein abweichender Plan gegen eine echte Datei), `external.rs` (hinzugefügte Untertitel), `remux_job.rs`, `library.rs` (alter Eintrag lädt), `activity.test.ts`, `remux-jobs.test.ts`; die Oberfläche prüft der Eintrag in `docs/e2e-pending.md`.
- **Nachtrag (2026-12-29, D226):** Die Laufzeit wird jetzt doch verglichen. Sie steht nicht im Vorschlag, aber in der Quelle, und ein deutlich kürzerer Film ist der schlimmste Unterschied.

## D132 – Zwei Spuren im Job-System (Wunsch des Nutzers)

*2026-12-03*

- **Anlass:** Der Nutzer remuxte eine Staffel und wollte währenddessen eine andere analysieren; die Analyse wartete hinter allen Remuxen der Staffel. Ursache war D16: ein Worker, alle Jobs nacheinander nach ihrer Nummer („parallele Jobs kommen, wenn sie gebraucht werden“; als Folge in D19 und beim Remux festgehalten). Fachlich hängen die meisten Jobs nicht zusammen; was gerade remuxt wird oder darauf wartet, schützen ohnehin die Befehle (`ensure_not_remuxing`, rund 15 Stellen).
- **Entscheidung:**
  - **Spuren:** `JobKind::lane()` sagt, welcher Worker einen Job ausführt (`Lane`, Vorgabe `Other`). `Write`: Remux und Quick-Edit, die die Dateien des Nutzers schreiben. `Other`: Analyse, TMDB, Untertitel extrahieren, synchronisieren, bearbeiten, Untertitelzeilen lesen. `Exclusive`: Tool- und Silero-Installation, die Programme bzw. die Python-Umgebung ersetzen, die andere Jobs gerade ausführen könnten. Eine unbekannte Art (aus einer neueren App) läuft in `Other` und scheitert dort mit Grund.
  - **Zwei Worker:** je einer für `Write` und `Other`, jeder nimmt seine Jobs nacheinander nach Nummer. `claim_next` wählt unter der Sperre des Worker-Zustands, sodass beide nie gleichzeitig wählen.
  - **Gleiche Datei:** Ein Job wartet, solange ein älterer Job mit demselben `subject` in der anderen Spur wartet oder läuft. Die Reihenfolge je Datei bleibt also wie mit einem Worker (etwa: Untertitel aus X extrahieren, dann Quick-Edit auf X). Erneutes Analysieren setzt die Datei sofort auf „pending“, ein Remux braucht eine fertige Analyse; Quick-Edit analysiert in seinem eigenen Job neu.
  - **Exklusiv:** Ein exklusiver Job startet nur, wenn nichts läuft und nichts Älteres wartet; was nach ihm angelegt wurde, wartet auf ihn, und solange er läuft, startet nichts.
  - **Abbrechen, Beenden, Wecken:** Abbrechen sucht den Job in beiden Plätzen, „Cancel kind“ bricht jeden laufenden Job der Art ab. Das Beenden wartet auf beide Worker. Nach jedem Job-Ende werden beide geweckt, weil der andere jetzt weitermachen darf.
- **Nicht gewählt:** Mehr als zwei Worker oder parallele Remuxe (eine Platte, ein Netz; D16-Begründung gilt weiter). Eine Priorität „Analyse vor Remux“ in einem Worker: Die Analyse hätte trotzdem auf die laufende Datei gewartet.
- **Folgen:** Extrahieren oder Synchronisieren auf derselben Platte macht einen laufenden Remux langsamer, nicht falsch. Laufen zwei Jobs, wartet das Beenden der App auf beide. In der Fußleiste steht die Analyse neben einem Remux als „+1“ (D125). Tests: `core/tests/jobs.rs` (andere Spur läuft neben einem Remux, Remuxe nacheinander, gleiche Datei in Reihenfolge, exklusiver Job wartet auf beide Spuren und hält Neueres auf, Abbrechen in beiden Spuren, Beenden mit zwei Jobs); der Kerntest schlägt mit einem Worker fehl.
- **Nachtrag (2026-12-29, D230):** Ein Job wartet auch auf einen jüngeren derselben Datei, der in der anderen Spur schon läuft (nach „Retry“).

## D133 – PC wach halten, solange Jobs laufen (Wunsch des Nutzers)

*2026-12-03*

- **Anlass:** Der Nutzer fragte, ob der PC während eines Remux in den Ruhezustand gehen kann. Ja: Muxo verhinderte das bisher nirgends; eine Staffel über Nacht konnte mittendrin stehen bleiben.
- **Entscheidung:**
  - **Einstellung:** Settings › App › Power › „Keep the PC awake“, Vorgabe an (`keep_awake` in den Settings). Sie gilt, solange in einer der beiden Spuren (D132) ein Job wartet oder läuft, nicht nur beim Remux: auch eine Analyse über das Netz dauert lange. Verhindert wird nur der Ruhezustand des Systems, der Bildschirm darf ausgehen.
  - **`core/src/power.rs`:** `Power` bekommt jeden Job-Snapshot (`jobs_changed`, aus dem `notify` des Job-Systems in `app`), hält beim Wechsel zu „Jobs aktiv“ einen Wächter und lässt ihn beim Wechsel zu „keine Jobs“ los; Fortschritt allein ändert nichts. Wie jede Laufzeit-Einstellung startet es aus und bekommt den gespeicherten Wert über `apply_keep_awake`. Den Stand (`keep_awake`, `held`, `error`) meldet das Event `PowerChanged`.
  - **Plattform (`platform::keep_awake`):** Windows: `SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED)`. Der Aufruf gilt nur für den Thread, der ihn macht, deshalb hat der Wächter einen eigenen Thread, der bis zum Drop wartet und dann `ES_CONTINUOUS` allein setzt. Das ist eine neue `unsafe`-Stelle (fünfte, AGENTS.md); die Funktion bekommt nur Flags. Linux: `systemd-inhibit --what=sleep --mode=block … cat`, `cat` liest Muxos Pipe; endet Muxo unerwartet, endet `cat` und mit ihm die Sperre. Beendet sich `systemd-inhibit` in den ersten 300 ms, ist das ein Fehler mit dem Grund aus stderr.
  - **Fehler:** Klappt das Wachhalten nicht, steht der Grund im Log und unter der Einstellung; beim nächsten Wechsel zu „Jobs aktiv“ versucht Muxo es neu. Nie eine Meldung „wach“, wenn es nicht stimmt.
- **Nicht gewählt:** Die Crate `keepawake` (verlegt `unsafe` nur in eine Dependency und bringt unter Linux D-Bus-Abhängigkeiten mit). D-Bus-Inhibit der Desktops (`org.freedesktop.ScreenSaver`): hält nur den Bildschirmschoner auf und braucht eine D-Bus-Dependency. `sleep infinity` statt `cat`: bliebe nach einem Absturz von Muxo als Sperre stehen.
- **Folgen:** Unter WSL lehnt polkit die Sperre ab („requires interactive authentication“), weil die WSL-Sitzung keine aktive lokale Sitzung ist; Muxo zeigt dann den Grund. Auf einem Linux-Desktop bekommt die aktive Sitzung die Sperre nach den polkit-Vorgaben von logind ohne Rückfrage (aus den Vorgaben geschlossen, nicht auf einem echten Desktop geprüft). Tests: `power::tests` (hält, solange Jobs warten oder laufen, ein Wächter je Lauf; Schalter wirkt sofort; Fehler wird gemeldet; Fortschritt allein meldet nichts), `platform::tests` (Windows: Anfrage genommen und losgelassen; Linux: Sperre in `systemd-inhibit --list` oder Fehler mit Grund), `core/tests/settings.rs` (Vorgabe an, übersteht Neustart). Ob Windows wirklich wach bleibt, zeigt nur `powercfg /requests` mit Adminrechten: e2e-pending.

## D134 – Aktion nach den Jobs: Herunterfahren, Ruhezustand, Energiesparen (Wunsch des Nutzers)

*2026-12-03*

- **Anlass:** Der Nutzer wollte nach einem langen Remux den PC herunterfahren, in den Ruhezustand oder in den Energiesparmodus schicken lassen, als Einstellung.
- **Entscheidung:**
  - **Einstellung:** Settings › App › Power › „When all jobs are done“: Nothing (Vorgabe), Shut down, Hibernate, Sleep (`after_jobs`, `power::AfterJobs`). Sie bleibt, bis der Nutzer sie ändert; damit sie nicht vergessen wird, steht sie in der Fußleiste neben dem Remux-Knopf („Then: Shut down“).
  - **Wann:** Nur nach einem Remux oder Quick-Edit (`WRITE_KINDS` in `power.rs`), und erst wenn in beiden Spuren (D132) kein Job mehr wartet oder läuft; eine Analyse daneben wird abgewartet, eine Analyse allein löst nichts aus. Auch wenn Jobs fehlgeschlagen sind: Sie stehen nach dem Neustart in der Job-Liste.
  - **Countdown:** 60 s im Backend (`COUNTDOWN`, eigener Thread mit Generationszähler). Die Oberfläche zeigt einen Dialog mit Restzeit, „Cancel“ (Fokus, auch Esc und Schließen) und „… now“. Ein neuer Job, „Cancel“ oder „Nothing“ stoppt ihn; eine andere Aktion während des Countdowns gilt sofort. Nach „Cancel“ startet der nächste Remux einen neuen Countdown.
  - **Wach bleiben:** Während des Countdowns und der Aktion hält Muxo den PC wach, auch wenn „Keep the PC awake“ aus ist (D133): Sonst könnte er direkt nach dem letzten Job einschlafen, weil die Leerlaufzeit längst um ist, und die Aktion käme nie.
  - **Plattform (`platform::power_off`):** Windows: Herunterfahren mit `shutdown.exe /s /t 0` aus System32 (ohne `/f`, offene Programme dürfen nachfragen); Ruhezustand und Energiesparen mit `SetSuspendState(hibernate, false, false)`, eine neue `unsafe`-Stelle (sechste, AGENTS.md), die nur drei Booleans bekommt. Der Aufruf kehrt erst nach dem Aufwachen zurück. Linux: `systemctl poweroff|hibernate|suspend`, polkit entscheidet.
  - **Fehler:** Schlägt die Aktion fehl (etwa Ruhezustand abgeschaltet, polkit lehnt ab), bleibt der Grund im Zustand (`after_error`), steht als Hinweis (Toast, bleibt bis zum Schließen) und unter der Einstellung, bis der nächste Countdown startet. Muxo weicht nicht still auf eine andere Aktion aus.
- **Nicht gewählt:** Eine Wahl nur für den nächsten Lauf (setzt sich nach der Aktion zurück): Der Nutzer wollte eine Einstellung; Fußleiste und Countdown machen sie sichtbar. `rundll32 powrprof.dll,SetSuspendState`: übergibt die Argumente falsch und schickt den PC bei eingeschaltetem Ruhezustand in den Ruhezustand statt ins Energiesparen. `shutdown /h` für den Ruhezustand: kehrt erst nach dem Aufwachen zurück und könnte dann als Zeitüberschreitung gelten; `SetSuspendState` deckt beides ab.
- **Folgen:** Unbekannt: ob `SetSuspendState` ohne eigens aktiviertes `SeShutdownPrivilege` überall funktioniert (die Dokumentation verlangt das Privileg; .NETs `Application.SetSuspendState` ruft die Funktion ebenso ohne Anpassung auf); schlägt es fehl, nennt der Hinweis den Grund. Auf Geräten mit Modern Standby (S0) kann „Sleep“ fehlschlagen oder anders wirken. Nicht automatisch prüfbar, weil ein Test den PC herunterfahren würde: e2e-pending. Tests: `power::tests` (Aktion einmal nach dem letzten Remux und PC dabei wach, Analyse allein ohne Aktion, Analyse daneben wird abgewartet, neuer Job/Cancel/Nothing stoppen, „now“ überspringt den Rest und ein Fehler bleibt, geänderte Aktion gilt im Countdown), `core/tests/settings.rs` (Vorgabe Nothing, übersteht Neustart), `src/lib/power.test.ts`.
- **Nachtrag (2026-12-03, Wunsch des Nutzers):** Die Aktion schaltet man oft an und ab, deshalb lässt sie sich auch in der Fußleiste der Main-Ansicht wählen. Aus dem Hinweis „Then: …“ wird ein immer sichtbarer Menüknopf links vom Remux-Knopf: gedämpft „Then: nothing“, sonst mit Rahmen und Fläche in `primary`. Das Menü geht nach oben auf, mit Radio-Einträgen Nothing / Shut down / Hibernate / Sleep (neu in `ui/dropdown-menu.tsx`: `DropdownMenuRadioGroup`, `DropdownMenuRadioItem`, wie shadcn/ui) und „Power settings…“, das Settings › Power öffnet. Die Wahl geht über `set_after_jobs`; Einstellungsseite und Fußleiste folgen beide `PowerChanged`, ein laufender Countdown übernimmt sie sofort. Ein Fehler beim Speichern steht als Hinweis (`PowerCountdown`). Nur Oberfläche, Backend unverändert.
- **Nachtrag 2 (2026-12-03, Frage des Nutzers):** Ob eine Aktion überhaupt geht, merkte Muxo erst nach dem Countdown. Jetzt fragt es das System vorher (`platform::power_offers`, `Offer`: available, askFirst, unavailable mit Grund, unknown). Windows: `IsPwrShutdownAllowed`, `IsPwrHibernateAllowed`, `IsPwrSuspendAllowed` (S1 bis S3), eine neue `unsafe`-Stelle (siebte, AGENTS.md; die Aufrufe nehmen nichts und geben ein Bool zurück). Nicht `powercfg /a`: dessen Text ist auf einem deutschen Windows übersetzt. Linux: `busctl call … CanPowerOff/CanHibernate/CanSuspend` (yes, challenge, no, na; `offer_from_logind`). Die Oberfläche fragt bei jedem Öffnen des Fußleisten-Menüs und der Seite Settings › Power neu (Ruhezustand lässt sich zur Laufzeit abschalten). Nicht angebotene Aktionen sind ausgegraut, mit Grund im Menü und unter der Einstellung; „askFirst“ und „unknown“ bleiben wählbar, mit Warnung. Eine gespeicherte Wahl, die nicht mehr angeboten wird, bleibt stehen; der Knopf in der Fußleiste zeigt dann ein Warnsymbol mit Grund. Beim Ende der Jobs fragt das Backend noch einmal: Wird die Aktion nicht angeboten, startet kein Countdown, und der Grund kommt sofort als Hinweis (`after_error`). Beobachtet [VERIFIED]: Auf dem Windows-PC des Nutzers alle drei verfügbar (passend zu `powercfg /a`: S3 und Hibernate); unter WSL Herunterfahren und Energiesparen „challenge“, Ruhezustand „na“. Grenze: Die Abfrage sagt, was das System grundsätzlich anbietet; ob der Aufruf durchgeht (Recht, Richtlinie), zeigt erst die Ausführung. Ob `IsPwrSuspendAllowed` auf Geräten mit Modern Standby false liefert, ist nicht geprüft. Tests: `platform::tests` (logind-Antworten; Windows und Linux antworten), `power::tests` (nicht angeboten: kein Countdown, Grund sofort; mit Rückfrage: Countdown läuft), `src/lib/power.test.ts`.
- **Nachtrag 2026-12-06 (Re-Audit, ta01 B3, Entscheidung des Nutzers): nach einem Audio-Merge ja, nach einem Export nicht.** Dass die Aktion auch nach einem Audio-Merge kommt, steht in D167 (`WRITE_KINDS` mit `audio-merge`, Test `an_added_audio_track_brings_the_action_too`); der Nutzer hat es im Re-Audit ebenso entschieden. Der Export eines Untertitels schreibt nur ein SRT und löst keine Aktion aus. Test: `an_export_alone_brings_no_action` (`core/src/power.rs`).

## D135 – Muxo im Vordergrund halten (Wunsch des Nutzers)

*2026-12-03*

- **Anlass:** Der Nutzer wollte einen Pin-Knopf, der Muxos Fenster über allen anderen hält, und dass Muxo sich das über einen Neustart merkt.
- **Entscheidung:**
  - **Knopf:** In der Kopfzeile links vom Hell/Dunkel-Schalter ein Pin (`on-top-toggle.tsx`), `aria-pressed`, angepinnt gefüllt und mit Fläche `bg-accent`. Der Name bleibt „Keep Muxo on top“, der Tooltip nennt den Zustand.
  - **Backend:** `on_top` und `set_on_top` (`OnTop { on, blocked }`) setzen Tauris `set_always_on_top` und antworten mit `is_always_on_top`, also mit dem, was das Fenster wirklich tut. Ein Fehler kommt als Hinweis (Toast).
  - **Merken:** Im gespeicherten Fensterzustand (D32) steht `on_top` (`#[serde(default)]`, ältere Einträge lesen sich als „nicht angepinnt“). `save_window` nimmt ihn mit, `set_on_top` speichert sofort. `restore_window` pinnt vor dem Anzeigen wieder an, auch wenn der gemerkte Platz auf keinen Bildschirm mehr passt.
  - **Linux:** tao ruft GTKs „keep above“ auf [VERIFIED, `tao` 0.38]; unter Wayland darf sich ein Programm nicht selbst nach vorne legen. `platform::on_top_blocked` meldet deshalb unter Wayland (`WAYLAND_DISPLAY` gesetzt und `GDK_BACKEND` nennt nicht zuerst ein anderes Backend) einen Grund; der Pin ist dann gesperrt, der Grund steht im Tooltip. Unter X11 und XWayland (`GDK_BACKEND=x11`) geht er.
- **Nicht gewählt:** Nur für die laufende Sitzung: Der Nutzer wollte den Pin gemerkt. Eine eigene Titelleiste mit dem Knopf darin: Muxo nutzt die des Systems, dafür lohnt kein Umbau.
- **Folgen:** Ein separates mpv-Fenster läge unter einem angepinnten Muxo; mit „Keep mpv on top“ (Vorgabe an) bleibt es vorne. Das eingebettete mpv (D109) ist ein Kind-Fenster und folgt Muxo. Dass GTK unter Wayland „keep above“ übergeht, ist [INFERRED] (Wayland hat dafür kein Protokoll), in WSLg nicht beobachtet: e2e-pending. Tests: `platform::tests` (Wayland sperrt, X11/XWayland nicht), `window_state::tests` (alter Eintrag ohne `on_top`), `core/tests/settings.rs` (`on_top` übersteht Neustart).

## D136 – Bulk-Editor: überall entfernte Spuren nach unten (Wunsch des Nutzers)

*2026-12-03*

- **Anlass:** Der Nutzer wollte im Bulk-Editor (D128) die Spuren, die über alle Inhalte hinweg entfernt werden, unten haben. Bei einer Serie mit vielen Untertitelsprachen standen die roten Zeilen zwischen den behaltenen.
- **Entscheidung:**
  - **Was nach unten geht:** Zeilen, deren Spuren in jeder Folge, in der sie vorkommen, entfernt sind (`kept === 0`, Kästchen rot ✕). In der Serienansicht zählt das über alle Staffeln. Teils entfernte (gelb) und behaltene Zeilen bleiben oben. Innerhalb beider Teile gilt die bisherige Reihenfolge (Art, erstes Vorkommen). Video und Other folgen ebenfalls ihrem Zustand.
  - **Nur Anzeige:** `bulkSections` in `lib/bulk-tracks.ts` teilt die Zeilen von `bulkView` auf. Die Reihenfolge der Spuren in den Dateien kommt weiter aus dem Vorschlag im Backend (D89); der Remux bleibt unberührt. Keine Änderung am Backend.
  - **Trenner wie in der Spurtabelle (D32):** Über den entfernten Zeilen steht „Removed N“ als Knopf (`aria-expanded`), der sie auf- und zuklappt, zugeklappt mit „· hidden“. Er startet nach der Einstellung „Removed tracks“; ein Klick gilt bis zum Neustart bzw. bis eine andere Staffel oder Serie gezeigt wird.
  - **Nichts springt beim Klicken (D38):** Solange Maus oder Tastaturfokus in der Tabelle sind, hält der Editor die gezeigte Aufteilung fest (`BulkHold`). Eine gerade entfernte Zeile bleibt rot an ihrem Platz, ein zweiter Klick trifft also dieselbe Zeile (z. B. zum Zurücknehmen). Verlassen Maus und Fokus die Tabelle, gleiten die Zeilen an ihren neuen Platz (`RowMotion`, D99, Einstellung „Animate changes“). Zeilen, die währenddessen neu dazukommen (etwa nach einer Analyse), stehen nach ihrem Zustand am Ende ihres Teils.
  - **Matrix und Compact** zeigen dieselben Zeilen und verhalten sich gleich.
- **Nicht gewählt:** Sofort verschieben wie in der Spurtabelle: Im Bulk-Editor klickt man oft mehrmals in derselben Zeile (Knopf, dann einzelne Felder), und nach dem Sprung läge eine andere Zeile unter dem Zeiger. Sortieren nur beim Öffnen des Editors: Der Nutzer sähe die Wirkung erst beim nächsten Mal.
- **Folgen:** Die Zeile wandert, sobald die Maus die Tabelle verlässt, auch wenn der Blick schon woanders ist; das Gleiten macht den Wechsel sichtbar. Ob `transform` auf Tabellenzeilen in WebView2 und WebKitGTK gleitet, ist [HYPOTHESIS]; ohne Gleiten springen die Zeilen nur. Tests: `bulk-tracks.test.ts` (Aufteilung, Halten, neue und verschwundene Zeilen beim Halten); das Halten mit Maus und Tastatur prüft der Eintrag in `docs/e2e-pending.md`.

**Nachtrag 2026-12-06 (Beobachtung des Nutzers):** Nach einem Klick auf Behalten/Entfernen blieb eine Zeile lange in „Removed“ stehen und flog erst hoch, als etwas anderes angeklickt wurde: Der Klick ließ den Fokus auf dem Knopf, und Fokus in der Tabelle hielt die Reihenfolge auch, nachdem die Maus sie verlassen hatte. Jetzt hält nur Fokus, der per Tastatur kam (`:focus-visible`); nach einem Mausklick gibt das Verlassen mit der Maus die Reihenfolge frei. Kein automatischer Test: jsdom unterscheidet Tastatur- und Mausfokus nicht; e2e-Eintrag.

## D137 – Bedingungen an Profil-Slots (Wunsch des Nutzers)

*2026-12-03*

- **Anlass:** Der Nutzer wollte eine Ausweichsprache: im Profil „Other original“ den Slot „Language code en“ nur, wenn die Datei kein Deutsch behält. Mockups in der Design-Canvas „Muxo – Ausweichsprache an Profil-Slots“: A (Checkbox „Only if no“ mit Code-Feld), B (Bezug auf einen anderen Slot), C (Bedingungen als Unterzeilen), C2 (C kompakt: Chips in der Zeile, darunter aufklappbar, dazu Enabled). Der Nutzer wählte C2; Enabled am Slot kommt in einem eigenen Plan.
- **Entscheidung:**
  - **Bedingungen am Slot:** Audio- und Untertitel-Slots haben eine Liste `conditions`. Ein Slot behält seine Spuren nur, solange die Datei keine der Spuren behält, die eine Bedingung nennt; sonst schlagen die Regeln sie zum Entfernen vor, mit Grund und Link zum Profil (D54). Bei Untertiteln nennt eine Bedingung Sprache und Sorte (Full or SDH, Full, SDH, Forced, Commentary), bei Audio nur die Sprache; Kommentarton zählt dort nicht.
  - **Sprache:** „Same language“ (die des Slots, folgt einer Änderung des Slots), „Original language“ (übersprungen, solange sie unbekannt ist) oder ein Code. Der Code deckt Regionen ab wie bei den Slots (`de` deckt `de-CH`).
  - **Was zählt:** wie in D129 eine behaltene Spur, von den Regeln oder von Hand behalten, oder eine hinzugefügte Untertiteldatei (D34). Nie die Spur selbst oder eine auf demselben Slot. Eine von Hand entfernte Spur zählt nicht; eine von Hand behaltene Spur auf einem Slot mit Bedingungen bleibt.
  - **Gleichzeitig statt Slot für Slot:** Alle Bedingungen sehen den Stand nach Slots, Dub-Filter und Format-Dubletten (D25), bevor eine von ihnen greift (`apply_slot_conditions`). Die Reihenfolge der Slots spielt keine Rolle; im Standardprofil „English original“ steht en SDH über en Full. Mit „en nur ohne de“ und „en SDH nur ohne en Full“ fallen bei deutschem Untertitel beide englischen weg. Sagen sich zwei Slots gegenseitig „nur ohne den anderen“ und sind beide da, fallen beide weg; der Grund nennt es.
  - **D129 ist jetzt eine Bedingung:** „Only without Full“ ist „no Full in Same language“. Gespeicherte Regeln mit `onlyWithoutFull` werden beim Laden umgewandelt (`rules::migrate_stored`), das Feld fällt weg; die Standardprofile haben die Bedingung an jedem SDH-Slot. Die Gründe bleiben wortgleich („Removed: Full en (track 3) is kept; slot 4 of … takes SDH en only without it“, „Kept: … no Full de is kept“). Ein Wechsel der Art auf SDH fügt die Bedingung hinzu, wenn sie fehlt; ein Wechsel weg lässt die Bedingungen stehen.
  - **Prüfung:** `RuleSet::checked` bringt Codes in kanonische Form, lehnt leere und ungültige ab („Profile …: subtitle slot 2, condition 1 has no language code …“) und entfernt doppelte Bedingungen.
  - **Untertitel-Suche (SubDL):** Ein Slot, dessen Bedingung die behaltenen Untertitel erfüllen, gilt nicht als gewünscht; er fehlt weder in den Suchsprachen noch in „missing“ (`library::subdl::condition_met`).
  - **Editor:** Die Slot-Zeile zeigt Bedingungen als Chips („no en Full“, „no de Full/SDH“); Chevron oder Chip klappen darunter die Liste auf: Sprache, bei Untertiteln die Sorte, Entfernen, „Add condition“. Welche Slots offen sind, merkt sich der Editor bis zum Neustart; eine neue Bedingung öffnet ihren Slot.
- **Nicht gewählt:** A (nur eine Sprache, kein Platz für D129), B (Bezug auf eine Slot-Nummer, die beim Verschieben nachgezogen werden müsste; zählt nur genau diesen Slot), C ohne Chips (braucht viel Höhe). Auswertung Slot für Slot: hinge an der Reihenfolge, und eine entfernte englische Full-Spur brächte über „no en Full“ den englischen SDH zurück.
- **Folgen:** Enabled am Slot und „sonst: behalten, aber aus“ (Mockup C2) folgen in einem eigenen Plan, nachdem geprüft ist, ob Player das Flag beachten. Hat der Default-Slot in einer Datei nichts, gibt es weiter keinen Default dieser Art; ein Ausweich-Slot übernimmt ihn nicht. Tests: `rules.rs` (alte Regeln, Standardprofile, Migration, Prüfung, JSON-Form), `proposal.rs` (Ausweichsprache bei Audio und Untertiteln, Full or SDH gegen Full, von Hand entfernt und behalten, Kommentarton, hinzugefügte Datei, Originalsprache, Gleichzeitigkeit; die D129-Tests unverändert), `library::subdl` (`condition_met`), `rule-draft.test.ts`; den Editor prüft der Eintrag in `docs/e2e-pending.md`.

## D138 – Spuren ohne Slot: behalten, abschalten oder entfernen (Wunsch des Nutzers)

*2026-12-03*

> **Abgelöst durch D183 (2026-12-10):** Disable ist ausgebaut; gespeichertes `disable` wird `remove`. Die Migration von `removeUnlisted` und Keep/Remove gelten weiter.

- **Anlass:** Der Nutzer wollte statt des Schalters „Remove tracks no slot takes“ eine Wahl: Spuren ohne Slot entfernen oder in der Datei lassen, aber abschalten. Mockup im Chat (Keep · Disable · Remove mit Vorschau der Spurtabelle). Das ist das „sonst: behalten, aber aus“, das D137 auf einen eigenen Plan verschob.
- **Entscheidung:**
  - **Regel:** `RuleSet.unlisted` (`Keep`, `Disable`, `Remove`) ersetzt `removeUnlisted`. Standard bleibt `Remove`. Gespeicherte Regeln werden beim Laden umgewandelt (`rules::migrate_stored`): an → `remove`, aus → `keep`; ein schon gespeichertes `unlisted` hat Vorrang. Geschrieben wird nur noch `unlisted`.
  - **Disable:** Eine Audio- oder Untertitelspur, die kein Slot nimmt, bleibt behalten, am Ende ihrer Art wie bei Keep (Reihenfolge unverändert), mit Enabled aus und dem Grund „Disabled: no slot of … takes …“ (Link zum Profil, D54). Default bekommt sie nach Regel ohnehin nie (`choose_defaults` nimmt nur Default-Slots); hatte sie es in der Datei, fällt es wie bisher weg.
  - **Enabled nach Regel nur bei Disable:** Dann sind alle anderen behaltenen Audio- und Untertitelspuren an; eine Spur auf einem Slot, die die Datei abgeschaltet hatte, wird eingeschaltet („Switched on: only tracks no slot takes are switched off“). Bei Keep und Remove bleibt Enabled wie in der Datei, wie vorher. Video und andere Spuren behalten immer den Wert der Datei. Der Wert des Nutzers gewinnt immer.
  - **Schutz:** Nie alle Tonspuren abschalten: Spielt sonst keine, bleibt die beste abgeschaltete an („… but otherwise no audio track would play“), wie der Schutz beim Entfernen.
  - **Von Hand:** Default oder Enabled von Hand auf einer Spur ohne Slot schaltet sie nicht ab („Kept: … but you made it the default“ bzw. „… you switched it on“). Enabled aus von Hand bleibt aus, auch auf einem Slot.
  - **Was eine abgeschaltete Spur nicht tut:** Sie zählt nicht für Slot-Bedingungen (D137), verdrängt keine Format-Dublette (D25) und löst keine Warnung „no language“ aus. Im Bulk-Editor zählt sie als behalten.
  - **Editor:** „Tracks no slot takes“ unter All profiles mit Keep · Disable · Remove (`SegmentedControl`); der Hinweis darunter folgt der Wahl.
- **Geprüft (2026-12-10):** Player blenden abgeschaltete Spuren nicht aus. An „The Odyssey“ mit zwei abgeschalteten Untertiteln (`mkvmerge -J`: `enabled_track: false`): ffprobe hat kein Merkmal dafür (19 Dispositions, keine für „disabled“), die Spuren sehen aus wie eingeschaltete; mpv (eigener MKV-Leser) listet sie ohne Hinweis; Kodi zeigt sie (Test des Nutzers, mit Jellyfin als Backend). Jellyfin liest Dateien mit ffprobe und kann das Flag daher nicht kennen; Kodi liest MKV über FFmpeg (nicht im Kodi-Code nachgesehen). Für diese Player wirkt Disable damit wie Keep; die Spur wird nur nicht von selbst gewählt, weil sie kein Default hat. Nicht geprüft: ob ein Player eine abgeschaltete Spur mit Default wählen würde. Eine Testdatei mit abgeschaltetem französischem Ton und spanischen Untertiteln liegt in `F:\Muxo-Demo\Disabled-Test\` (außerhalb des Repos).
- **Nicht gewählt:** Abgeschaltete Spuren ans Ende der Datei statt ans Ende ihrer Art: mkvmerge und Player gruppieren nach Art, und die Spurtabelle hält Arten zusammen. Abgeschaltete Zeilen in der Spurtabelle abblenden: das durchgestrichene `E` und der Grund zeigen es; kann folgen.
- **Folgen:** Tests: `rules.rs` (Migration alt, neu, beide, keins; JSON-Form), `proposal.rs` (Abschalten und Reihenfolge, Default, Keep unverändert, Slot-Spur wieder an, Schutz für Ton, Default/Enabled von Hand, Bedingungen, Sprachwarnung), `core/tests/library.rs`, `rule-draft.test.ts`; den Editor prüft der Eintrag in `docs/e2e-pending.md`.

## D139 – Slots und erfüllte Bedingungen abschalten statt entfernen (Wunsch des Nutzers)

*2026-12-03*

> **Teils abgelöst durch D183 (2026-12-10):** `whenMet` ist ausgebaut, eine erfüllte Bedingung entfernt immer. Ein abgeschalteter Slot nimmt keine Spuren mehr, statt sie abgeschaltet zu behalten. Es bleiben: der Schalter je Slot (jetzt „Active“), kein Default-Slot, wenn aus, die blasse Anzeige und die Regel für SubDL.

- **Anlass:** Der Nutzer wollte im Profil-Editor einstellen, dass die Spuren eines Slots (Sprache und Art) nur abgeschaltet statt entfernt werden. Zwei Mockups im Chat, beide gewünscht: ein Schalter je Slot und eine Wahl je Bedingung.
- **Entscheidung:**
  - **Enabled je Slot:** `AudioSlot.enabled` und `SubtitleSlot.enabled` (Standard an, fehlt in gespeicherten Regeln → an). Aus: Der Slot nimmt seine Spuren weiter an seinem Platz in der Reihenfolge, aber mit Enabled aus und dem Grund „Disabled: slot N of … is switched off“. Ein abgeschalteter Slot ist nie der Default-Slot (`RuleSet::checked` löscht Default dort, der Editor sperrt die Checkbox und löscht Default beim Abschalten).
  - **Wenn eine Bedingung erfüllt ist:** `whenMet` je Slot, `Remove` (Standard, wie D137) oder `Disable`. Disable lässt die Spur an ihrem Platz, mit Enabled und Default aus („Disabled: … is kept; slot … takes … only without it“). Im Editor erscheint „If one is kept: Remove · Disable“ im Bedingungsfeld, sobald der Slot Bedingungen hat; der Satz darüber folgt der Wahl.
  - **Anzeige (Nachtrag):** Bei einem abgeschalteten Slot sind Nummer, Sprache, Art und Bedingungs-Chips blass (`opacity-60`), aber bedienbar; Enabled, Default und die Knöpfe rechts bleiben normal. Screenreader hören „(switched off)“ im Namen des Slots. Die eingeklappte Profilzeile zeigt „de (off)“ bei Audio und „(N off)“ hinter der Zahl der Untertitel-Slots.
  - **Bedingungen bei abgeschaltetem Slot (Nachtrag):** Enabled aus gilt immer; Bedingungen können Spuren nur abschalten oder entfernen, nie einschalten. Mit Disable ändern sie an einem abgeschalteten Slot also nichts, mit Remove entfernen sie seine Spuren. Der Satz im Bedingungsfeld sagt das (vorher stand dort „Keep the tracks switched on only if …“, was der Nutzer als „an, wenn keine Full“ las). „Aus, außer es fehlt X“ ist: Enabled an, Bedingung „no X“, Disable.
  - **Wie D138:** Abgeschaltete Spuren zählen nicht für Bedingungen (D137), werden nie Default, und nie spielt keine Tonspur: Der Schutz schaltet die beste wieder an. Default oder Enabled von Hand schaltet eine Spur wieder ein („… but you made it the default“ bzw. „… you switched it on“). Enabled nach Regel: Auf Slots, die an sind, wird eine von der Datei abgeschaltete Spur nur dann eingeschaltet, wenn das Profil Spuren nach Regel abschaltet (Disable bei Spuren ohne Slot).
  - **SubDL (Lücke aus D138):** Ein abgeschalteter Slot gilt nicht als Wunsch; abgeschaltete Untertitel zählen nicht als vorhanden. Vorher galten auch abgeschaltete Spuren als behalten, und nach abgeschalteten Slots wurde gesucht.
- **Nicht gewählt:** Ein dritter Wert „Keep“ für erfüllte Bedingungen: Dann wäre die Bedingung wirkungslos; eine Bedingung zu entfernen tut dasselbe. Abgeschaltete Slots im Editor sperren statt abblenden: Man soll sie weiter bearbeiten können, um sie später wieder einzuschalten.
- **Offen:** Wie Player abgeschaltete Spuren zeigen, ist weiter ungeprüft (siehe D138).
- **Folgen:** Tests: `rules.rs` (Standardwerte beim Laden, kein Default auf abgeschaltetem Slot), `proposal.rs` (Platz und Reihenfolge, kein Default, Disable bei Bedingung, Default von Hand, Schutz für Ton, Bedingungen ignorieren abgeschaltete Spuren, Grund bei Slot mit Bedingung), `library::subdl` (abgeschaltete Slots und Spuren zählen nicht), `rule-draft.test.ts` (`withSlotEnabled`, `profileSummary`); den Editor prüft der Eintrag in `docs/e2e-pending.md`.
- **Nachtrag 2026-12-05, Doppelte unter abgeschalteten Spuren:** Die Doppelten-Regel (D25) sah nur Spuren, die spielen; zwei abgeschaltete Untertitel mit gleichem Namen und gleicher Sprache blieben deshalb beide (gefunden an „Home for Christmas“ S03E01: zwei „Full English“ auf dem abgeschalteten Slot Full en). Jetzt vergleicht `remove_duplicate_formats` abgeschaltete Spuren untereinander, in einer eigenen Gruppe: eine bleibt (bestes Format, sonst die erste), die anderen gehen. Eine abgeschaltete Spur verdrängt weiter nie eine, die spielt (D138), und von Hand behaltene bleiben. Test: `of_switched_off_duplicates_one_stays` (schlägt ohne den Fix fehl).

## D140 – Schalter für „Forced by cue count“ (Wunsch des Nutzers)

*2026-12-04*

- **Anlass:** Der Nutzer wollte die Cue-Regel (D25, Nachtrag 3d-2) ein- und ausschalten können. Bisher schaltete nur „0 %“ sie ab; der eingestellte Anteil ging dabei verloren.
- **Entscheidung:**
  - **Regel:** `ForcedByCues.enabled` (Standard an, fehlt in gespeicherten Regeln → an). Aus: `forced_by_cues` liefert keine Hinweise; Flag und Schlüsselwörter machen einen Untertitel weiter Forced.
  - **Migration:** Gespeichertes `maxPercent: 0` wird beim Laden (`rules::migrate_stored`) zu `enabled: false` mit dem Standardanteil 20 %, damit Einschalten etwas bewirkt. Andere Werte bleiben, wie sie waren.
  - **Prüfung:** `RuleSet::checked` lässt nur noch 1–100 % zu; die Meldung zu 0 % verweist auf den Schalter. Geprüft wird auch bei ausgeschalteter Regel (die Felder sind dann gesperrt, der Wert bleibt gültig).
  - **Editor:** Erste Zeile im Abschnitt „Forced by cue count“: „Detect forced subtitles by cue count“ mit Schalter. Aus: beide Zahlenfelder gesperrt. „Reset“ des Abschnitts setzt den Schalter mit zurück.
- **Nicht gewählt:** 0 % weiter erlauben: wäre ein zweiter, wirkungsloser Weg zu „aus“.
- **Folgen:** Tests: `rules.rs` (Migration von 0 %, 0 % abgelehnt), `proposal.rs` (ausgeschaltete Regel schlägt nichts vor), `rule-draft.test.ts` (Fixtures).

## D141 – Audio Sync: zweite Tonspur ausrichten und einmuxen (Wunsch des Nutzers), Teil 1: Backend

*2026-12-04*

- **Anlass:** Der Nutzer will eine Tonspur aus einer anderen Fassung (zweite MKV oder reine Tonspur-Datei) unter eine Referenz-MKV legen: Versatz automatisch messen, von Hand korrigieren oder ganz von Hand setzen, dann einmuxen (neue Datei oder Quelldatei ersetzen). Andere Schnittfassungen sind ausdrücklich nicht gewünscht, ein Tempo-Unterschied (PAL) soll erkannt werden. Fahrplan: 1 Backend (dieser Eintrag), 2 Tab, 3 Ansichten (Spektrogramm/Wellenform, Verschieben mit der Maus, Versatz-Diagramm), 4 Anhören über mpv, 5 Stretching.
- **Entscheidung:**
  - **Messen** (`core/src/audio_align.rs`, Job `audio-align`): beide Spuren mit ffmpeg nach Mono, 8 kHz, `s16le` (`sync::decode_audio`, aus dem Untertitel-Sync herausgelöst). Daraus eine Einsatz-Kurve (Spectral Flux, 32-ms-Fenster alle 10 ms, minus gleitendem Mittel über 1 s): Knall, Schlag und Musikeinsatz teilt eine Synchronfassung mit dem Original, den Dialog nicht. 8–40 Ausschnitte der Referenz (je ein Zehntel, 5–30 s) werden per FFT-Kreuzkorrelation (normiert) in der zweiten Spur gesucht; Sicherheit = bester gegen zweitbesten Treffer (mindestens 0,5 s entfernt), gezählt ab 1,3.
  - **Tempo:** Die zweite Kurve wird vorher mit 1, 25/24 und 24/25 gestreckt; die Geschwindigkeit, bei der die meisten Ausschnitte sicher gefunden werden, gewinnt. Durch die Ausschnitte wird eine Gerade gelegt (das Paar mit den meisten Ausschnitten innerhalb 60 ms, dann kleinste Quadrate); ihre Steigung verfeinert das Verhältnis (25/23,976 gegen 25/24, 24/23,976). `subtitles::drift::frame_rates_for` nennt die Bildraten.
  - **Urteil:** `Constant` (Steigung unter 0,0002), `Tempo` (Verhältnis und Bildraten, Versatz nach dem Strecken), `Unsure` (weniger als 4 oder weniger als 60 % der sicheren Ausschnitte auf der Geraden: fremder Ton, andere Schnittfassung). Alle Ausschnitte gehen mit Zeit, Versatz, Sicherheit und „auf der Geraden“ ins Ergebnis (`JobOutcome::AudioAligned`), für das Diagramm aus Plan 3.
  - **Vorzeichen:** `offset_ms > 0` verzögert die zweite Spur, genau wie `mkvmerge --sync`. Eine Fassung, die 1,25 s später einsetzt, ergibt also −1250 ms (im Plan stand bei den Tests irrtümlich +1250).
  - **Zeitleiste:** Für das Ausrichten dekodiert ffmpeg mit `aresample=async=1:first_pts=0`: Sample 0 ist Zeit 0 der Datei, eine später beginnende Spur bekommt Stille davor. Ohne das maß die Nachprüfung einer geschriebenen Datei +30 ms (mkvmerge setzt eine um −1250 ms verschobene AC-3-Spur auf die Rahmengrenze bei 30 ms, ffmpeg begann beim ersten Sample). Der Untertitel-Sync dekodiert unverändert ohne diese Option (`on_timeline: false`).
  - **Zwischenspeicher:** `temp/align-audio/<video>-<spur>.pcm` (Schlüssel wie D101), Teil-Datei und Umbenennen, die letzten 6 bleiben (Plan 3 zeichnet daraus). Etwa 58 MB je Stunde und Spur (8.000 × 2 Byte je Sekunde, gerechnet), halb so viel wie beim Sync mit 16 kHz (D101).
  - **Schreiben** (`core/src/audio_merge.rs`, Job `audio-merge`, `Lane::Write`): `mkvmerge` übernimmt die Referenz unverändert und von der zweiten Datei nur die gewählte Tonspur mit `--sync <id>:<ms>`, Sprache, Name und auf Wunsch Standard (die anderen Tonspuren verlieren dann das Flag). Kein Neukodieren. Danach `identify`: Spuren der Referenz unverändert, die neue am Ende mit Sprache und Name, sonst wird die Teil-Datei verworfen und nichts geändert.
    - **Neue Datei:** in den Ausgabeordner der Einstellungen, ohne einen neben die Referenz, unter ihrem Namen, eindeutig über `remux::target_path`.
    - **Quelle ersetzen** (nur MKV): Teil-Datei neben der Quelle, prüfen, Quelle → `Name.muxo-<tag>.original.mkv`, Teil-Datei → Name der Quelle (scheitert das, wird zurückbenannt), dann das Original in den Papierkorb (`trash`, wie D58). Lehnt der Papierkorb ab, bleibt das Original liegen und die Meldung nennt es. `recover` nach einem Absturz benennt das Original zurück, wenn der Name der Quelle frei ist. Liegt die Datei in der Bibliothek, wird sie neu analysiert (wie Quick-Edit); ihr Ton fliegt aus beiden Zwischenspeichern.
    - **Sperre:** Remux, Quick-Edit und `audio-merge` derselben Datei schließen sich aus (`remux::busy_reason`, `ensure_not_remuxing`).
  - **App:** Commands `audio_tracks` (liest auch reine Tonspur-Dateien, die nicht in die Bibliothek kommen), `start_audio_align` (prüft vorher, dass beide Spuren Tonspuren sind), `start_audio_merge`. Untere Leiste: „Lining up audio“, „Adding audio“.
  - **Abhängigkeit:** `rustfft` 6.4 (MIT/Apache-2.0, reines Rust, schon in `deny.toml` erlaubt): ohne FFT wäre die Korrelation über einen ganzen Film zu langsam.
- **Nicht gewählt:** Wellenform oder Hüllkurve als Merkmal (Dialog einer anderen Sprache überdeckt sie); die ganze Spur auf einmal korrelieren (ein Tempo-Unterschied verschmiert den Treffer); Audio-Fingerprinting (mehr Aufwand, kein Vorteil bei festen Verhältnissen).
- **Folgen:**
  - Testdateien `tests/fixtures/align/` (Rauschstöße mit festem Seed, je Datei eigene „Dialog“-Schicht; der Zustand von `random(0)` wird je Datei mit dem Seed vorbelegt, sonst stoßen alle Schichten zur selben Zeit). 45 s, 1,9 MB, byte-gleich beim Neubau.
  - Tests: `audio_align.rs`/`audio_merge.rs` (Unit: Versatz ±, PAL in beide Richtungen, 1,001, fremder Ton, andere Schnittfassung, Abbruch, Argumente, Prüfung, Zurückbenennen), `core/tests/audio_align.rs` (echte Dateien: −1250/+480 ms, PAL, fremd; neue Datei und Nachmessung ±20 ms um 0, Ersetzen mit und ohne Papierkorb, Abbruch, Video-Spur abgelehnt, nur MKV ersetzbar), `activity.test.ts`.
  - Offen für Plan 5: `Tempo` lässt sich noch nicht schreiben; `audio-merge` verschiebt nur. Der Untertitel-Sync hatte bei Spuren mit Startversatz dasselbe Problem wie oben; behoben in D238.
- **Nachtrag 2026-12-06 (Re-Audit, ta01 B1 = Datensicherheit B6):** „Replace source“ an einer gelisteten Datei verwarf bisher alle Änderungen des Nutzers an ihr: Die neue Analyse hat eine Spur mehr, ab der neuen Spur rücken die IDs weiter, der Fingerabdruck passt nicht mehr, `set_result` löscht die Änderungen mit Hinweis. Jetzt wandern sie mit: `merge` meldet, wo die Spur eingefügt wurde (`MergeOutcome::added_at`, `new_track_place`), der Job ruft `Library::set_result_after_merge`, und `FileEdits::with_track_inserted` ordnet jede alte eigene Spur der Spur an derselben Stelle davor bzw. eine Stelle dahinter zu. Das gilt nur, wenn Art, Codec und Sprache aller alten Spuren gleich geblieben sind und an der Stelle eine Tonspur steht; sonst bleibt es beim Verwerfen mit Hinweis. Die neue Spur bekommt keine Änderungen, hinzugefügte Untertitel (IDs ab 1000, D34) behalten ihre. Gespeichert wird im selben `UPDATE` wie das Ergebnis. **Grenze:** Ältere Undo-Schritte dieser Datei stehen noch auf den alten IDs; ein Undo über den Merge hinweg wird weiter mit „Its tracks changed since“ übersprungen (ein Schritt ohne Änderungen passt weiter). Tests: `changes_follow_their_tracks_when_an_audio_track_is_added`, `changes_are_not_moved_onto_other_tracks` (`core/src/edits.rs`), `changes_to_a_replaced_source_stay_on_their_tracks` (`core/tests/audio_align.rs`: echte Datei mit Untertiteln hinter dem Ton, Änderungen an Ton und Untertiteln, nach dem Neuladen aus der Datenbank auf den verschobenen IDs; schlägt mit `set_result` fehl).
- **Nachtrag 2026-12-06 (Re-Audit, DS B3): Kein Papierkorb auf Netzlaufwerken.** „Replace source“ schob das Original ohne die Prüfung aus D58 in den Papierkorb. Auf einer Freigabe löscht Windows dabei womöglich endgültig. `audio_merge::recycle` prüft jetzt erst `platform::is_network_path` (im Zweifel Netz) und lässt das Original auf einem Netzlaufwerk liegen (`NotRecycled::NetworkDrive`); andere Fehler des Papierkorbs bleiben `NotRecycled::Failed`. `MergeOutcome::kept_original` trägt Pfad und Grund (`KeptOriginal`, nicht in den Bindings). Meldung bei Netz: „The original stays as X: on a network drive there is no Recycle Bin.“, sonst wie bisher. Der Bestätigungstext in Audio sync nennt beide Fälle. Tests: `on_a_network_drive_the_original_does_not_go_to_the_recycle_bin` und `the_message_says_where_the_new_file_is` (`core/src/audio_merge.rs`); SMB nur per E2E.
- **Nachtrag 2026-12-07 (DS B8, Wiederherstellung):** Nach einem Stopp legt `recover_files` das Original nur zurück, wenn die Abfrage sicher sagt, dass der Name des Films frei ist (`try_exists`, Stopp zwischen den zwei Renames). Bisher entschied `!exists()`, das bei jedem Fehler der Abfrage `false` liefert: Nach dem Tausch hätte ein kurzer Aussetzer des Netzlaufwerks beim Start die neue Datei mit der Tonspur durch das Original ersetzt. Scheitert die Abfrage, bleiben jetzt beide Dateien liegen wie bei einem Stopp nach dem Tausch (ta09 B6), mit einer Warnung im Log, die beide Pfade nennt. Test: `a_failed_query_after_the_swap_leaves_both_files`.

## D142 – Audio Sync, Teil 2: Tab „Audio sync“ (Wunsch des Nutzers)

*2026-12-04*

- **Anlass:** Plan 1 (D141) misst und schreibt, hat aber keine Oberfläche. Plan 2 macht das Feature von vorn bis hinten benutzbar; Ansichten (Plan 3), Anhören (Plan 4) und Stretching (Plan 5) folgen.
- **Entscheidung:**
  - **Eigener Haupt-Tab** „Audio sync“ zwischen „Online subtitles“ und „Settings“, eine Spalte (`max-w-[52rem]`) wie die Einstellungen, aus deren Bausteinen (`SettingsSection`, `SettingRow`, `Switch`, `SegmentedControl`, natives `<select>`). Verborgen eingehängt wie Online subtitles: Dateien, Messung und Felder bleiben beim Tab-Wechsel. Die Ordner-Seitenleiste ist dort ausgeblendet; „Back to …“ wie D80.
  - **Felder:** „Reference“ und „Track to add“ je mit Datei, „Choose…“ (Filter: Videos bzw. Videos und Tonspur-Dateien, `AUDIO_EXTENSIONS`) und Wahl der Tonspur (`audio_tracks`). Vorausgewählt ist die Tonspur mit Default-Flag, sonst die erste; die Wahl bleibt, solange die Datei die Spur hat (auch nach dem Neulesen nach „Replace source“).
  - **Drop:** Der Drop ist fensterweit und ohne Position. Auf diesem Tab füllt eine Datei das erste leere Feld, sind beide belegt, ersetzt sie die Spur zum Hinzufügen; zwei oder mehr füllen beide Felder in der gelieferten Reihenfolge. Das Feld, in das der nächste Drop geht, sagt es im Kopf. Während geschrieben wird, ändert ein Drop nichts.
  - **Messen:** „Measure offset“ startet `audio-align`; Kreisel, Nachricht, Prozent und „Cancel“ stehen neben dem Knopf, weil die untere Leiste nur auf Main steht (kein Banner, Style-Guide). Ein Ergebnis gilt nur für die Dateien und Spuren, für die es gemessen wurde; ändert sich eine, ist es ausgeblendet, und eine noch laufende Messung dafür wird beim nächsten Messen abgebrochen.
  - **Ergebnis:** `constant` grün mit Versatz in Sekunden und „N of M windows agree“; `tempo` als Warnung mit Bildraten (sonst Faktor); `unsure` als Warnung. Nur `constant` füllt das Versatz-Feld: bei `tempo` gilt der Versatz für die gestreckte Spur (Plan 5), bei `unsure` ist er keiner. Schreiben bleibt bei `tempo` erlaubt (von Hand gesetzter Versatz), mit dem Hinweis, dass die Spuren auseinanderlaufen.
  - **Versatz:** Textfeld in ganzen Millisekunden mit Vorzeichen (auch „−“), höchstens 10 Stunden; ±10/±100. Eine Messung füllt das Feld, solange es nicht von Hand geändert wurde; danach bietet „Use measured (…)“ den Messwert an. Ganz von Hand geht ohne Messung.
  - **Neue Spur:** Sprache (IETF vor ISO 639-2) und Name der gewählten Spur vorbelegt, leer behält die Spur ihren eigenen Wert; die Sprache prüft das Backend beim Start, seine Meldung steht unter „Add track“. („Default track“ entfiel mit dem zweiten Nachtrag.)
  - **Ziel:** „New file“ (Ausgabeordner der Einstellungen, sonst neben der Referenz; bei belegtem Namen „ (2)“) oder „Replace source“ (nur MKV, sonst gesperrt mit Grund). Ersetzen fragt in derselben Zeile wie Quick-Edit („Replace …? The original goes to the Recycle Bin.“, „Replace“ mit Fokus, Esc bricht ab). Nach dem Ersetzen werden die Spuren der Referenz neu gelesen.
  - **Jobs:** Der Tab merkt sich seinen beendeten Job selbst, weil das Backend nur die neuesten Jobs behält (D36) und ihn später aus der Liste nehmen kann; Ergebnis und Meldung fallen so nicht auf „Waiting…“ zurück.
- **Umsetzung:** Logik in `src/lib/audio-sync.ts` (getestet in `audio-sync.test.ts`), Oberfläche in `src/components/audio-sync/` (`audio-sync-tab.tsx`, `file-slot.tsx`), Verdrahtung in `App.tsx`, `app-tabs.tsx`, `navigation.ts`. Keine Änderung im Backend.
- **Tests:** `audio-sync.test.ts` (Drop-Regel, Dateifilter, Spurbezeichnung und -wahl, Vorbelegung, Versatz lesen und zeigen, Job-Zustände, Ergebnistexte und Übernahme, Ziel- und Sperrtexte), `navigation.test.ts`. Die Oberfläche selbst hat keine Komponententests (wie überall im Projekt); die Prüfschritte stehen in `docs/e2e-pending.md`.

- **Nachtrag 2026-12-04, Stelle der neuen Spur:** Der erste Test des Nutzers mit einer echten Folge (Video, zwei Tonspuren, sieben Untertitel) scheiterte mit „the tracks of the reference changed“. Nachgestellt mit denselben Argumenten: mkvmerge schreibt die Datei richtig, setzt die neue Tonspur aber von sich aus hinter die Tonspuren der Referenz, vor die Untertitel; `check_written` erwartete sie als letzte Spur und lehnte damit jede Referenz mit Untertiteln ab. Die Testdateien von D141 haben keine Untertitel, deshalb fiel es dort nicht auf. Jetzt legt `audio_merge::arguments` die Stelle mit `--track-order` selbst fest (`new_track_place`: hinter der letzten Tonspur, ohne Tonspur hinter dem Video, sonst vorn), und `check_written` sucht die neue Spur genau dort und vergleicht die übrigen in ihrer Reihenfolge. Nach „Replace source“ behält die gewählte Tonspur der Referenz ihre Nummer, weil die neue Spur hinter den Tonspuren kommt. Tests: Unit (`new_track_place`, `track_order`, Prüfung mit Untertiteln), Integration `the_new_track_goes_after_the_audio_tracks_of_a_reference_with_subtitles` mit `edge/anime-ja.mkv` (schlägt ohne den Fix mit genau dieser Meldung fehl). Dazu bricht die Prozentzahl neben einer langen Job-Meldung nicht mehr um.

- **Nachtrag 2026-12-04, kein Default im Audio-Sync:** Der Schalter „Default track“ machte die neue Spur zum Standard und nahm den Tonspuren der Referenz das Flag. Der Nutzer will das hier nicht: Welche Spur Standard ist, entscheiden die Regeln im Main-Tab (Originalsprache aus TMDB), sobald die Datei dort analysiert wird; bei „Replace source“ geschieht das gleich, wenn sie gelistet ist. `MergeRequest.make_default` entfällt (alte Job-Parameter mit `makeDefault` lesen sich weiter, serde überspringt das Feld). Die Referenz behält ihre Flags, die neue Spur bekommt immer `--default-track-flag <id>:0`: ohne das übernähme mkvmerge das Flag aus ihrer eigenen Datei, und eine dort als Standard markierte Spur ergäbe zwei Standard-Tonspuren. Geprüft: Ohne diese Option schlägt `a_track_moved_earlier_lines_up_in_the_new_file` (Quellspur in `dub-delayed.mkv` ist Default) fehl.

- **Nachtrag 2026-12-04, Ordner der neuen Datei:** Nach dem ersten erfolgreichen Schreiben sagte die Meldung nur „Saved as Name.mkv“, nicht wo; und der Ordner war fest (Ausgabeordner, ohne ihn neben der Referenz, dort wegen des gleichen Namens mit „ (2)“). Jetzt wählt der Nutzer bei „New file“ den Ordner (`MergeRequest.folder`, `NewFileFolder`): „Output folder“ (gesperrt mit Grund, solange keiner gesetzt ist; das Backend lehnt es dann ab, statt still woandershin zu schreiben), „Beside the reference“ als `Name.merged.mkv`, oder „Other folder…“ per Ordnerdialog; der gewählte Ordner gilt, solange Muxo läuft, und wird nicht gespeichert. `audio_merge::destination` wählt den Ordner (beim Ersetzen immer der der Referenz), `new_file_stem` den Namen; belegt, folgt „ (2)“ wie beim Remux. Gespeicherte Jobs ohne `folder` lesen sich als „Output folder“ und schreiben wie zuvor in den schon gewählten Ordner. Die Erfolgsmeldung nennt den Ordner (`finished_message`), und „Show in folder“ zeigt die Datei über `reveal_audio_merged(jobId)`: nur den Pfad, den ein erfolgreicher `audio-merge`-Job laut `JobOutcome::AudioMerged` schrieb, nie einen aus dem Fenster (wie `reveal_saved_subtitle`). Tests: Unit (`new_file_stem`, `destination`, alte Parameter, `finished_message`), Integration (neben der Referenz als `reference.merged.mkv`, gewählter Ordner), `audio-sync.test.ts` (`newFileFolder`, `targetText`, Sperrgrund). Der Command selbst ist wie die anderen `reveal_*` nur im e2e-Eintrag geprüft (er braucht das App-Fenster).

- **Nachtrag 2026-12-06, Ausgabeordner direkt wählen (UI-Audit `audit/ui-integration-2026-12.md`, A3):** Ohne gesetzten Ausgabeordner war „Output folder“ gesperrt, mit dem Tooltip „No output folder is set in Settings“. Settings hat diese Einstellung aber nicht; gewählt wird der Ordner in der Fußleiste von Main, die auf diesem Tab nicht zu sehen ist. Jetzt bleibt „Output folder“ wählbar und öffnet ohne Ordner denselben Dialog wie „Change…“ in Main (`useRemux.chooseOutputDir`, Start nahe der Referenz; Tooltip „Choose the output folder (also used by Remux)“). Gewählt, ist er gesetzt und gilt auch für den Remux; abgebrochen, bleibt die vorige Wahl. Fehler beim Prüfen oder Speichern zeigt der Banner des Remux, der dafür jetzt auch auf dem Tab Audio sync erscheint. Das Backend lehnt „Output folder“ ohne Ordner weiter ab. Kein automatischer Test (Ordnerdialog und Verdrahtung im Fenster, kein Renderer für Komponenten): Prüfschritt in `docs/e2e-pending.md`.

---

## D143 – Audio Sync, Teil 3: Wellenform, Verschieben mit der Maus, Versatz-Diagramm (Wunsch des Nutzers)

*2026-12-04*

- **Anlass:** Der Tab nennt den Versatz nur als Zahl („+6.011 s, 21 of 28 windows agree“); ob er stimmt, prüfte der Nutzer außerhalb von Muxo in mpv. Plan 3 macht das Ergebnis sichtbar und den Versatz mit der Maus einstellbar.
- **Entscheidung:**
  - **Versatz-Diagramm** (`offset-chart.tsx`, SVG) im Abschnitt „Result“: jedes Messfenster als Punkt (Zeit in der Referenz gegen gefundenen Versatz), gefüllt auf der Geraden, hohl daneben, blass unsicher (Sicherheit unter 1,3 wie D141). Die y-Achse umfasst die Punkte auf der Geraden (ohne sie die sicheren, sonst alle), mindestens 0,2 s; Ausreißer stehen als Dreieck am Rand. Linie des Ergebnisses: flach bei `constant`, bei `tempo` die Ausgleichsgerade durch die Punkte auf der Geraden (sie tragen den Versatz vor dem Strecken), keine bei `unsure`; gestrichelt der Wert im Feld. Ein Punkt ist ein Knopf (Tab, Enter, Leertaste) und zeigt seine Stelle in der Wellenform (10 s).
  - **Wellenform** (`waveform-view.tsx`, Canvas) im neuen Abschnitt „Tracks“: Referenz und zweite Spur auf der Zeit der Referenz, die zweite um den Versatz im Feld verschoben (Zeit `t` zeigt ihre Zeit `t − Versatz`); außerhalb einer Spur schattiert; unter der Referenz die Messfenster als Marken (grün auf der Geraden). Zoom: Whole, 1 min, 10 s, 2 s, −/+, Strg+Mausrad um die Maus (eigener Listener, `passive: false`, sonst zoomte die WebView die Seite); Schieben mit ◀ ▶, Ziehen der Referenz oder dem Schieberegler (nativ, per Tastatur bedienbar). Farben aus den Tokens, neu gezeichnet, wenn sich die Klassen an `<html>` ändern.
  - **Ziehen der zweiten Spur ändert den Versatz** wie eine Eingabe von Hand (ganze ms, das Feld gilt danach als geändert). Tastatur bleibt das Feld mit ±10/±100; keine neuen Tastenkürzel. Beim Schreiben gesperrt. *Ersetzt durch D145: Ziehen markiert, verschoben wird mit „Shift“.*
  - **Spektrogramm nicht umgesetzt:** Die Wellenform zeigt Knall, Musikeinsatz und Schnitt genug; ein Spektrogramm bräuchte FFTs je Ansicht. Kann später eine zweite Ansicht derselben Daten werden. Einzelne Einsätze (Onsets) werden nicht markiert, nur die Messfenster.
  - **Erst nach einer Messung:** Die Ansichten zeichnen die Spuren, die die Messung dekodiert hat (`temp/align-audio/`, D141), und dekodieren selbst nichts. `audio_align::cached_track` sucht sie mit demselben Schlüssel wie `decoded_track` (Pfad, Spur, Größe, Änderungszeit). Sind sie weg (nach „Replace source“, oder andere Spuren haben sie verdrängt; bis D153 blieben nur die letzten sechs, seitdem eine Größe in GB), sagt die Ansicht es mit „Measure again“.
  - **Spitzenwerte** (`audio_align::peaks`, Command `audio_peaks`): Minimum und Maximum je Scheibe eines Bereichs, nur dieser Bereich wird gelesen; jedes Sample fällt genau in eine Scheibe (ganzzahlig), eine Scheibe hat mindestens ein Sample (sonst `InvalidInput`), höchstens 4000 Scheiben; außerhalb der Spur `null`. Gemessen (synthetische Stunde, Debug-Build): ganze Stunde in 1600 Scheiben 0,66 s, 10 s in 2 ms. Deshalb liest die Ansicht die ganze Spur einmal je Messung in 2000 Scheiben (Übersicht, auch für „Whole“) und nur nähere Ansichten nach, 120 ms nachdem sie stillstehen; bis dahin zeichnet sie, was sie hat, an seiner richtigen Zeit. Eine Division je Sample durch einen Grenzvergleich zu ersetzen brachte im Debug-Build nichts und blieb weg.
- **Umsetzung:** `core/src/audio_align.rs` (`cached_track`, `peaks`, `Peaks`), Command `audio_peaks` mit `AlignCache` in `src-tauri/src/lib.rs`, Logik `src/lib/audio-view.ts`, Komponenten `offset-chart.tsx`, `waveform-view.tsx`, `use-width.ts`, Einbau in `audio-sync-tab.tsx`. Keine Änderung an `AlignResult` oder Job-Parametern.
- **Tests:** Unit (`peaks`: Werte je Scheibe, ungerade Scheiben, vor dem Anfang und nach dem Ende, ungültige Anfragen; `cached_track`: fehlt, da, nach geänderter Datei weg), Integration `the_view_draws_the_tracks_a_measurement_decoded` (echte Messung, dann Spitzen über die ganze Referenz), `audio-view.test.ts` (Ansicht begrenzen, zentrieren, zoomen, schieben, Bereich der zweiten Spur, Scheiben, Ziehen, Pixel und Zeit, Uhrzeiten, Punktnamen, Ausgleichsgerade, Diagrammbereich). Zeichnen und Ziehen selbst nur im e2e-Eintrag.
- **Nachtrag 2026-12-04, Arbeitsfläche nach dem Vorbild Subtitle Edit (Plan 3b):** Beim ersten Test mit einer echten Folge war die Wellenform ein Strich, Zoomen änderte daran nichts, und „Result“ und „Tracks“ tauchten erst nach dem Messen auf und schoben alles nach unten. Gemessen an den dekodierten Spuren dieser Folge: lautestes Sample 0,23 (−12,7 dB), die Hälfte unter 0,005, 90 % unter 0,02; gezeichnet wurde linear bis ±1. Der Nutzer nannte Subtitle Edit als Vorbild (Einstellungen links, Video rechts oben, Wellenform unten über die ganze Breite, Regler für Höhe, Zoom und Position) und wollte beide Spuren übereinander mit eigener Deckkraft; eine Skizze (`tmp/audio-sync-mockup.html`, nicht im Git) hat er bestätigt.
  - **Layout:** Der Tab füllt das Fenster: oben ein Bereich mit eigener Bildlaufleiste, links die Einstellungen (36rem, „Result“ zwischen „Measure“ und „New track“), rechts das Versatz-Diagramm groß (280 px); unten fest die Wellenform-Leiste (`waveform-dock.tsx`). Ist der Tab schmaler als 70rem (Container-Query, nicht das Fenster), steht das Diagramm unter den Einstellungen. „Result“, Diagramm und Leiste stehen von Anfang an da, vor der Messung mit Platzhaltern gleicher Höhe; der lose Hinweis entfällt. Mit Plan 4 nimmt das Video den Platz rechts oben, das Diagramm wandert klein nach „Result“.
  - **Eine Fläche, beide Spuren übereinander:** Referenz in `--category-audio` (Türkis), Track to add darüber in Orange mit eigenem Deckkraft-Regler je Spur. Für das Orange gibt es das neue Token `--waveform-added` (Hell und Dunkel): `--primary` ist in Muxo blau, `--chart-*` wechselt zwischen Hell und Dunkel den Farbton, und `--category-subtitle` steht für Untertitel.
  - **Höhe:** Jede Spur wird auf ihr eigenes lautestes Sample normiert (aus der Übersicht, die ohnehin einmal je Messung geladen wird), dazu ein Regler von 100 bis 1000 % (Start 300 %); was über den Rand geht, wird abgeschnitten. Eine dB-Skala wurde erwogen und zugunsten dieses Vorbilds verworfen.
  - **Einsätze statt Messfenster-Marken:** `audio_align::onsets` liefert die Einsatz-Kurve der Messung (`onset_curve`, D141: ein Wert je 10 ms) für einen Bereich bis 5 min, gelesen mit 0,6 s Rand für das gleitende Mittel; Command `audio_onsets`. Die Leiste zeichnet sie als Striche in der Farbe der Spur, die der Referenz oben, die des Track to add über der Zeitleiste, Höhe gleich Stärke gegen den stärksten Einsatz der Ansicht (höchstens einer je Pixelspalte, schwächer als 15 % entfällt). Liegen die Spuren richtig, stehen die Striche übereinander. Nur bis 2 min Ansicht, sonst ein Teppich; darüber nennt die Leiste das. Die Kurve wird roh geliefert statt in Scheiben, weil eine Ansicht von 2 min nur 12 000 Werte hat. Gemessen im Debug-Build: 1 min 0,34 s, 2 min 0,28 s, 5 min 0,70 s; deshalb erst 120 ms nach dem Stillstand der Ansicht. Die Messfenster zeigt nur noch das Diagramm; ein Klick auf einen Punkt springt in der Leiste dorthin.
  - **Bedienung:** Zeitleiste mit Schritten passend zur Breite; Regler „Zoom“ logarithmisch von der ganzen Spur bis 2 s, „Position“; Mausrad blättert um ein Fünftel der Ansicht, Strg+Mausrad zoomt um die Maus. Sie ersetzen Whole/1 min/10 s/2 s, −/+ und ◀ ▶. Ziehen in der Fläche verschiebt den Track to add (wie bisher die untere Spur; ersetzt durch D145), rechts in der Leiste der Versatz mit −100/−10/+10/+100 wie am Feld. Den Hinweis auf verschiedene Geschwindigkeiten nennen „Result“ und die Warnung unter „Add track“ schon; in der Leiste entfällt er.
  - **Umsetzung:** `onsets`/`OnsetCurve` in `core/src/audio_align.rs`, Command `audio_onsets`, Logik in `src/lib/audio-view.ts` (`spanFromSlider`/`sliderFromSpan`, `formatSpan`, `peakOf`, `scaledHeight`, `onsetMarks`, `rulerTicks`; `ZOOMS` entfällt, `panBy` dient dem Mausrad), `waveform-dock.tsx` ersetzt `waveform-view.tsx`, `offset-chart.tsx` mit Höhe als Eigenschaft, Layout in `audio-sync-tab.tsx`, Token in `src/index.css`.
  - **Tests:** Unit (`onsets`: stärkster Wert am Einsatz eines Rauschstoßes, gleicher Wert bei engem Ausschnitt, Bereich vor dem Anfang und nach dem Ende, ungültige Anfragen), Integration `the_view_draws_the_tracks_a_measurement_decoded` um Einsätze erweitert, `audio-view.test.ts` (Zoom-Regler hin und zurück, Spannen-Text, Normierung und Abschneiden, Einsatz-Striche samt Verschiebung und Spalten, Zeitleiste). Zeichnen, Regler und Ziehen nur im e2e-Eintrag.
- **Nachtrag 2026-12-04, Nachladen, Position und Höhe (Plan 3c):** Beim Test lud die Leiste nach jedem Blättern, Zoomen oder Ziehen neu, und bis zur Antwort blieb der neue Teil leer; „Height“ 1000 % schnitt bei der Folge fast alles ab; der Positionsregler war kurz.
  - **Gemessen** an der dekodierten Folge (29 min, temporärer Test, nicht im Git; `cargo test -p muxo-core --test … -- --ignored --nocapture`, einmal mit `--release`): Spitzen in 4000 Scheiben 10 s 2,1 ms / 2 min 23 ms / 6 min 69 ms im Debug-Build, 0,5 / 2,0 / 5,3 ms im Release-Build; Einsätze 10 s 27 ms / 2 min 285 ms / 5 min 728 ms im Debug-Build, 1,7 / 16 / 38 ms im Release-Build. Das Backend erklärt die Wartezeit bei 10 s Ansicht also nur zum kleinen Teil; der Rest waren die 120 ms Stillstand vor jeder Anfrage und die leeren Stellen bis zur Antwort.
  - **Laden mit Rand:** Spitzen und Einsätze werden für die Ansicht und je ihre Länge links und rechts geladen, die Spitzen mit gleich breiten Scheiben (`widen`, `peaksLoad`, `onsetsLoad`). Neu gefragt wird erst, wenn die Ansicht den geladenen Bereich verlässt oder die Scheiben dort mehr als doppelt so breit oder schmal wären wie nötig (`peaksServe`, `covers`); Blättern um ein Fünftel und Ziehen bis zu einer Ansichtsbreite fragen nicht. Dafür `MAX_BUCKETS` 12 000 (drei Breiten eines breiten Fensters) und `MAX_ONSET_SPAN_MS` 6 min (2 min Ansicht mit Rand). Den geladenen Bereich hält die Leiste im Zustand und setzt ihn beim Rendern neu, wenn er nicht mehr reicht (ein frischer reicht immer, also kein zweites Setzen).
  - **Keine leeren Stellen:** Wo die näheren Spitzen nicht hinreichen (nach Zoom heraus oder einem Sprung), zeichnet die Leiste bis zur Antwort die Übersicht.
  - **Dev-Build:** Ein optimiertes `rustfft` im Dev-Profil war vorgesehen, falls die Einsätze für 10 s im Debug-Build über 50 ms kosten; mit 27 ms entfällt es.
  - **Position und Höhe:** Der Positionsregler nimmt den freien Platz der Zeile (mindestens 12rem). „Height“ reicht bis 500 % statt 1000 %, Start 300 %.
  - **Tests:** `audio-view.test.ts` (Ladebereich, Rand, Bedienen beim Blättern, Ziehen und Zoomen, Obergrenzen). Zeichnen und Nachladen in der App nur im e2e-Eintrag.
- **Nachtrag 2026-12-04, Hüllkurve und Umriss (Plan 3d):** Bei 10 s Ansicht war die Welle ein Gewirr: Min/Max je Pixelspalte zeigt bei etwa 4 ms je Spalte fast jede Schwingung, und zwei solche Wellen übereinander verdecken sich. In der Skizze (`tmp/audio-sync-speech-mockup.html`, nicht im Git) verglichen und so gewählt:
  - **„Shape: Envelope | Peaks“**, Start „Envelope“: die Lautstärke (Wurzel des mittleren Quadrats) über mindestens 10 ms kräftig, die Spitzen blass dahinter (22 % der Deckkraft); „Peaks“ wie bisher. Weichzeichnen in der Zeit wurde verworfen, weil es die Kanten verschiebt, an denen ausgerichtet wird.
  - **„Track to add: Filled | Outline“**, Start „Outline“: die orange Spur nur als Kontur (oben und unten eine Linie), die Referenz bleibt sichtbar.
  - **Backend:** `Peaks.mean_square` je Scheibe, im selben Lesedurchgang wie Min/Max. Mittleres Quadrat statt fertiger Lautstärke, damit die Oberfläche gleich breite Nachbarscheiben richtig zusammenfassen kann.
  - **Oberfläche:** `envelope(meanSquare, sliceMs)` mittelt über so viele Nachbarscheiben, dass das Fenster 10 ms erreicht (Scheiben ab 10 ms bleiben für sich), einmal beim Eintreffen der Spitzen. Ein Fenster von 10 ms ist länger als die Schwingung tiefer Stimmen (4–10 ms), so zappelt die Hüllkurve nicht. Am Rand der Ansicht sind Nachbarn da, weil mit Rand geladen wird (Plan 3c). Die Höhe folgt demselben lautesten Sample wie die Spitzen, mal √2, so dass ein reiner Ton in beiden Formen gleich hoch ist.
  - Beide Umschalter sind `SegmentedControl` (Pfeiltasten), ihr Zustand bleibt wie Höhe und Deckkraft nur in der Leiste und wird nicht gespeichert.
  - **Tests:** Unit (`mean_squares_are_the_loudness_of_each_slice`: Rechteckwelle, ungleiche Scheiben, außerhalb der Spur), Integration prüft das Feld, `audio-view.test.ts` (`envelope`: Fensterbreite, Ränder, `null`). Zeichnen nur im e2e-Eintrag.

---

## D144 – Audio Sync: Sprechstellen aus Untertiteln zeigen, nicht weglassen (Wunsch des Nutzers)

**Kontext:** Original und Synchronfassung unterscheiden sich vor allem dort, wo gesprochen wird. Die Untertitel sagen, wann das ist. Die Idee war, diese Stellen beim Messen (D141) wegzulassen und sie in der Wellenform-Leiste (D143) zu zeigen.

**Entscheidung:** Muxo zeigt die Sprechstellen in der Leiste, misst aber wie bisher. Das Weglassen beim Messen wurde gebaut, an einer echten Folge gemessen und verworfen.

- **Quellen:** In beiden Dateifeldern steht „Speech from“: die Untertitelspuren der Datei zum Ankreuzen (Bilduntertitel gesperrt mit Grund) und „Add file…“ für `.srt`.
  - **Eine Regel:** Jede Quelle gilt auf der Zeit der Datei, für die sie gewählt ist. So gehen zwei Spuren der Referenz, je eine von beiden oder zwei des Track to add.
  - Die Auswahl gilt nur für die Datei, für die sie gemacht wurde, und nur, solange Muxo läuft.
- **Lesen:** Der Mess-Job liest die Quellen in einer eigenen Stufe („Reading subtitles…“) und liefert die Zeilen je Quelle mit dem Ergebnis (`AlignResult.speech`, `#[serde(default)]`).
  - Eine Untertitelspur kommt aus dem Cue-Cache (D97) oder wird per ffmpeg dorthin geschrieben. „View cues…“ hat sie danach sofort.
  - Zeilen ohne Text oder ohne lesbare Zeiten fallen weg; überlappende werden zusammengelegt.
  - Die Zeilen gehören wie die dekodierten Spuren zu einer Messung. Ändert sich die Auswahl, sagt ein Hinweis „measure again“.
- **Zeitbasis:** `[VERIFIED]` Eine per ffmpeg herausgenommene SRT liegt auf der Zeit der dekodierten Spur: Anfänge und Enden der „Dialog“-Abschnitte der Testdateien `speech-*` innerhalb ±50 ms (`subtitle_lines_lie_on_the_time_of_the_decoded_track`).
- **Leiste (Plan 3f):** Je Quelle eine Zeile mit den Untertitelzeilen als Balken, rechts ihr Name (Sprache oder Dateiname). Die Zeilen der Referenz stehen oben fest, die des Track to add unten und wandern mit dem Versatz.
  - Umschalter „Speech: Gray out | Mark | Off“, Start „Gray out“. Gray out dämpft jede Spur und ihre Einsatz-Striche dort grau, wo in ihrer eigenen Zeit gesprochen wird, mit allen Quellen der Seite zusammen. Mark zeigt nur die Zeilen.

**Verworfen: Weglassen beim Messen.** Gebaut als maskierte normalisierte Kreuzkorrelation (nach Padfield, sechs FFT-Korrelationen je Fenster), mit 200 ms Rand je Zeile und einem Fenster nur ab 25 % ohne Sprache.
- Im erfundenen Täuschungsfall fand sie den richtigen Versatz, wo die normale Messung der Sprache folgte.
- An der Folge „Home for Christmas S01E01“ (WEB-DL gegen TiG-Release, Release-Build, Untertitel der Referenz Deutsch + Norwegisch, der Fassung Deutsch) brachte sie nichts:

| Paar | ohne Weglassen | mit Weglassen |
|---|---|---|
| Deutsch ↔ Norwegisch | +6,011 s, 21 von 28 Fenstern auf der Linie, Sicherheit 2,09 | +6,010 s, 7 von 8, Sicherheit 2,71–2,88 |
| Englisch ↔ Norwegisch | +6,031 s, 13 von 28, 1,95 | +6,031 s, 7 von 8, 2,04–2,22 |
| Deutsch ↔ Deutsch | +6,010 s, 27 von 28, 5,41 | +6,010 s, 7 von 8, 3,37–3,39 |

- Der Versatz blieb gleich, und die normale Messung lag schon richtig. Mit Rand galten 75–77 % der Folge als Sprache, so fielen 20 von 29 Fenstern weg. Die Messzeit stieg von 0,21 auf 0,45 s.
- `[INFERRED]` Die Einsatzkurve (D141) folgt Geräuschen und Musik, die auch bei viel Dialog überwiegen; die Sprache stört sie weniger als angenommen. Ohne einen Fall, in dem die normale Messung scheitert und das Weglassen hilft, lohnt der Aufwand nicht.
- Der Code liegt nicht im Repository. Taucht ein solcher Fall auf, wäre er neu zu messen.

**Tests:** Unit (`speech`: Zeilen sortiert und zusammengelegt, fehlerhafte Zeilen, Quellen prüfen), Integration (Zeitbasis; Zeilen aus Spur und SRT-Datei je auf der eigenen Zeit im Ergebnis; Spur im Cue-Cache; Tonspur als Quelle abgelehnt), `audio-sync.test.ts` (Quellen, Name der Zeile, geänderte Auswahl), `audio-view.test.ts` (`joinLines`, `inLines`, `lineBars`). Zeichnen und Bedienen nur im e2e-Eintrag.

---

## D145 – Audio Sync: Ziehen markiert, „Shift“ verschiebt, Leiste zweizeilig, „Speech from“ klappt (Wunsch des Nutzers)

**Kontext:** Nach D144 wollte der Nutzer in der Wellenform-Leiste später einen Abschnitt markieren und abspielen, auch im Loop, statt mit der Maus die Spur zu verschieben. Die Leiste sollte zweizeilig werden, um Platz für weitere Regler zu haben, und „Speech from“ zuklappbar sein. Eine Skizze mit Video, Abspielen und „Hear“ (`tmp/audio-sync-video-mockup.html`, nicht im Git) hat er bestätigt.

**Entscheidung:** Der Plan ist geteilt. 4a (hier) bringt Markieren, „Shift“, die zweizeilige Leiste und „Speech from“ zum Zuklappen. 4b bringt das mpv-Video oben rechts wie in Edit Subtitles, ▶ Play, Loop und „Hear: Reference | Track to add | Both“. Bis dahin zeigen Markierung und Strich nur an.

- **Maus in der Welle:**
  - Ziehen ab 4 px markiert einen Abschnitt auf der Zeit der Referenz; die Länge steht oben an seinem Anfang.
  - Ein Klick auf eine Untertitelzeile markiert genau diese Zeile; bei „Track to add“ um den Versatz verschoben.
  - Ein Klick sonst setzt den Strich, an dem das Abspielen beginnen wird, und hebt die Markierung auf.
  - Mausrad und Strg+Mausrad bleiben wie in D143. Eine neue Messung beginnt ohne Markierung.
  - Markieren ändert den Versatz nicht und geht deshalb auch, während die Spur geschrieben wird.
- **„Shift“** übernimmt das Verschieben, das bisher das Ziehen tat. *Entfernt mit D146-Nachtrag 2: verschoben wird mit dem Feld und den ±-Knöpfen (jetzt auch ±1).*
  - Ein Schieber in Orange, Schritt 10 ms. Die Mitte ist der gemessene Versatz; er reicht nach beiden Seiten so weit, wie die Leiste gerade zeigt (`shiftRange`). Beim Zoomen springt deshalb der Griff, der Versatz bleibt.
  - Fein weiter mit −100/−10/+10/+100. Beim Schreiben gesperrt.
- **Leiste zweizeilig** ab 76rem Breite der Leiste (Container-Query), schmaler umbrechend wie bisher. Spalten: Height über Zoom, Position über Shift, die beiden Deckkräfte, Shape über Filled/Outline, Speech (darunter in 4b „Hear“), der Versatz (darunter in 4b Loop und Play). Die Namen sind je Spalte gleich breit.
- **„Speech from“** klappt auf und zu, zugeklappt mit dem, was gewählt ist („German, English · forced, a.de.srt“ oder „None“).
  - Gespeichert im Backend je Datei-Feld (`settings`, Schlüssel `audio_sync_speech_open`, `SpeechFromOpen { reference, other }`), wie die SSH-Anleitung (D51). Fehlt eine Seite im gespeicherten Wert, ist sie zu. Bis der Wert gelesen ist, ist beides zu.
  - Der Hinweis sagt jetzt, dass die Untertitel die Sprechstellen in der Leiste zeigen; „measuring can leave that out“ stimmte seit D144 nicht mehr.
- **Keine Tastatur zum Markieren:** Markieren und Strich gehen nur mit der Maus; per Tastatur bleiben „Shift“ und die ±-Knöpfe. Keine neuen Tastenkürzel. *Tasten seit D147.*

**Umsetzung:** `src/lib/audio-view.ts` (`shiftRange`, `markOf`, `lineAt`, `rowAt`; `dragOffset` entfällt), `src/lib/audio-sync.ts` (`speechSummary`), `waveform-dock.tsx`, `file-slot.tsx`, `audio-sync-tab.tsx`, `core/src/settings.rs`, Commands `speech_from_open`/`set_speech_from_open`.

**Tests:** `audio-view.test.ts` (Shift-Bereich, Markierung geordnet und begrenzt, Zeile unter einem Zeitpunkt, Zeile unter der Maus), `audio-sync.test.ts` (Zusammenfassung), `core/tests/settings.rs` (zu bis zum Aufklappen, nach Neustart erhalten, gespeicherter Wert ohne eine Seite). Zeichnen und Bedienen nur im e2e-Eintrag.

---

## D146 – Audio Sync: Anhören mit zwei mpv im Takt, Video im Tab (Wunsch des Nutzers, Plan 4b)

**Kontext:** Plan 4b aus D145: Video oben rechts wie in Edit Subtitles, ▶ Play ab dem Strich oder nur die Markierung, Loop, „Hear: Reference | Track to add | Both“, der Strich folgt der Wiedergabe. „Both“ soll zeigen, ob der Versatz stimmt: Bei gleicher Sprache klingen beide Spuren im Takt wie eine, schon wenige Millisekunden daneben hört man ein Echo.

**Entscheidung: zwei mpv statt einem, das mischt.**
- **Ein mpv mischt nicht lückenlos** `[gemessen]`: Lädt es die zweite Datei verschoben dazu (`--external-file`, `lavfi-complex` mit `amix`), fehlt die verzögerte Spur nach jedem Sprung und jedem Loop-Durchlauf so lange, wie der Versatz groß ist (bei „Home for Christmas“ 6 s). Umgehungen über Zeitstempel scheiterten; wer „Both“ verlässt, müsste die Datei neu laden.
- **A (sichtbar)** spielt die Referenz mit Bild und ihrer Tonspur, **B (unsichtbar, `--vid=no --force-window=no`)** nur die Tonspur von Track to add. „Hear“ schaltet nur `mute` an A oder B; alle drei Fälle laufen gleich.
- **Muxo hält sie im Takt** über je eine dauerhafte IPC-Verbindung (`core/src/mpv_link.rs`: ein Faden schreibt und liest, Antwort mit Request-ID und 3 s Zeitgrenze, Ereignisse abgeschaltet; synchrone Named Pipes unter Windows lassen Schreiben und Lesen nicht gleichzeitig zu). Jeder Sprung (`AudioPair::jump`): beide gemeinsam anhalten (zwei Fäden hinter einer `Barrier`) → A springt nach `at`, B nach `at − Versatz` → warten, bis beide `seeking == false` melden (höchstens 2 s) → gemeinsam starten. Liegt B vor seinem Anfang, wartet es bei 0 und startet, wenn seine Zeit kommt (Beobachter-Takt 5 ms).
- **Versatz wie `mkvmerge --sync`:** positiv verzögert Track to add, also B = A − Versatz.
- **Loop selbst gesteuert:** Am Ende der Markierung springt Muxo beide zurück (wie oben); ohne Loop halten beide dort an. mpvs eigenes `ab-loop` je Prozess driftet je Durchlauf auseinander.
- **mpvs genauer Sprung trifft nicht immer** `[gemessen, ao=pcm und Kreuzkorrelation]`: Ein Sprung mitten in einen AC-3-Rahmen kann ihn überspringen und bis zu 48 ms zu spät beginnen; mit Bild beginnt der Ton erst am nächsten Bild (30,016 → 30,04 bei 25 fps). Deshalb starten A und B mit `--hr-seek-demuxer-offset=0.2`, und hat A ein Bild, springt B danach an die Stelle, an der A wirklich steht (`time-pos` nach dem Sprung).
- **Zeichen „bereit“ ist nur `seeking == false`:** Angehalten nach einem Sprung melden `audio-pts` (und ohne Bild `time-pos`) das Ziel minus den Tonpuffer (≈ 0,19 s).
- **B lädt die mpv-Konfiguration des Nutzers wie A**, damit beide auf demselben Gerät mit denselben Einstellungen spielen; nur Bild, Untertitel, Fenster und Tasten sind abgeschaltet. Das Abspieltempo aus den Einstellungen gilt hier nicht.
- **Ein A für beide Tabs:** Muxo hat ein gesteuertes, sichtbares mpv (`CueMpv`). `Shown.audio_sync` sagt, wer es gestartet hat; übernimmt der Editor, startet A neu und B endet. Eingehängt wie in D109 (Nachtrag dort); der Schalter heißt jetzt „Show mpv inside Muxo“.
- **B endet**, wenn A weg ist (Fenster geschlossen, vom Editor übernommen, eingehängt und der Haken aus), beim Schließen von Muxo (`CloseRequested`) und vor dem Start eines neuen Paars. Ein Beobachterfaden („audio-sync-mpv“) ruft `tick()` alle 5 ms (angehalten 50 ms) und meldet `AudioPlayChanged { positionMs, playing, closed }` höchstens alle 100 ms und bei jedem Wechsel von Play/Pause. Pause oder Play in mpvs eigenem Fenster folgt B.
- **Oberfläche:** Video oben rechts, „Offset over time“ niedriger darunter (160 px). Zweite Zeile der Leiste: „Hear“ unter „Speech“, Loop und ▶ Play/❚❚ Pause unter dem Versatz. Vor einer Messung und bei ungültigem Versatz gesperrt, mit Grund. Play beginnt am Strich, mit Markierung an ihrem Anfang, wenn der Strich außerhalb liegt (`playFrom`). Ein Klick oder eine neue Markierung springt dorthin, während die beiden offen sind; Versatz (Feld, ±, Shift), Hear und Loop wirken sofort. Immer nur ein Wunsch unterwegs, von späteren gilt nur der neueste, ein angefragter Sprung bleibt dabei erhalten. Der Strich folgt dem Ereignis; läuft er aus der Ansicht, blättert sie mit (`followCursor`), eine weggeschobene Ansicht bleibt. Tab verlassen oder andere Dateien wählen hält beide an. Keine neuen Tastenkürzel (seit D147: Tasten wie im Test-Skript).
- **„Replace source“ bei offenem A** geht: mpv öffnet Dateien so, dass Umbenennen und Überschreiben unter Windows gelingen `[geprüft mit echtem mpv]`.

**Messwerte** (`cargo test -p muxo-core --test audio_play -- --nocapture --test-threads=1`, Debug-Build, ohne Ton): nach Sprüngen (auch mitten in einen Rahmen und zwischen zwei Bilder) und nach neuem Versatz 0,0–0,1 ms auseinander; B nach Wartezeit 3,3 ms; je Loop-Durchlauf 0,0 ms, Stillstand beim Zurückspringen 50–61 ms. Vorab mit Python-Skripten und WASAPI: „anhalten, springen, gemeinsam starten“ 0 ms, Springen ohne Anhalten 10–47 ms, Start von B 28–43 ms, B braucht ≈ 54 MB. Hörtest des Nutzers mit zwei deutschen Spuren und 6,011 s: „wirklich perfekt“.

**Bekannt / später:**
- Der Stillstand im Loop (≈ 50 ms je Durchlauf) ist noch nicht angehört; stört er, wird das ein eigenes Thema.
- Stürzt Muxo ab, bleibt B angehalten und stumm im Hintergrund, bis Muxo das nächste Mal startet (siehe Nachtrag); ganz verhindern ließe es sich nur mit `unsafe` (Job Object).
- Läuft Track to add mit anderem Tempo (`verdict: tempo`), verschiebt „Hear“ nur um den Versatz; Strecken kommt mit Plan 5.
- Linux nur als eigenes Fenster, der Takt dort nicht gemessen (e2e-Eintrag).

**Umsetzung:** `core/src/mpv_link.rs` (neu), `core/src/audio_play.rs` (neu: `AudioPair`, `AudioWish`, `Hear`, `Stretch`, `add_args`, `SEEK_MARGIN_ARG`), `core/src/preview.rs` (`Shown.audio_sync`, `audio_sync_args`, `close` öffentlich), `core/src/platform.rs` (`mpv_connect` crate-weit), `src-tauri/src/lib.rs` (`AudioMpv`, Command `audio_sync_play`, Beobachterfaden, Ereignis `AudioPlayChanged`, Ende beim Schließen), `src/lib/audio-sync.ts` (`playBlocker`, `playFrom`, `stretchOf`, `wishOf`, `sameSound`), `src/lib/audio-view.ts` (`Marking`, `followCursor`), `waveform-dock.tsx` (Markierung kommt vom Tab, Hear/Loop/Play), `audio-sync-tab.tsx`, `mpv-editor-area.tsx`, `tools-settings.tsx`.

**Tests:** `core/tests/audio_play.rs` (echtes mpv ohne Bild und Ton mit `speech-reference.mkv`/`speech-dub.mkv`: Sprünge mit positivem und negativem Versatz, neuer Versatz beim Spielen, Sprünge in einen Rahmen und zwischen Bilder als Regressionstest der Sprung-Korrektur, wartendes B, drei Loop-Durchläufe, einmal gespielte Markierung hält an, Pause/Play in mpvs Fenster), Unit-Tests in `mpv_link.rs` (Antwort hinter Ereignissen, Ablehnung gegen Verbindungsende) und `audio_play.rs` (Ziel und Wartezeit von B, Loop-Entscheidung, Taktprüfung, Argumente), `core/tests/mpv_ipc.rs` (der Editor übernimmt ein A von Audio sync nicht), `preview.rs` (Argumente von A), `audio-sync.test.ts`, `audio-view.test.ts`. Hören, Einhängen und Linux im e2e-Eintrag.

- **Nachtrag 2026-12-05: Reste nach einem Absturz.** Stürzt Muxo ab, während Audio sync offen ist, bleibt B ohne Fenster angehalten im Hintergrund (≈ 54 MB). Der Nutzer schlug einen Knopf „kill all mpv instances“ vor.
  - **Entscheidung:** kein Knopf, sondern automatisch beim Start von Muxo, und nur Muxos eigene B. „Alle mpv“ träfe auch fremde mpv-Fenster (ein Film nebenbei) und das B einer zweiten laufenden Muxo-Instanz; Muxo hat keine Einzel-Instanz-Sperre. Ein Knopf hülfe erst nach einem Neustart, und dann räumt Muxo ohnehin selbst auf.
  - **Ablauf** (`audio_play::quit_leftovers`, in `.setup` auf einem eigenen Faden „mpv-leftovers“): B-Kanäle `muxo-mpv-add-<pid>` auflisten (`platform::mpv_channels`: Windows `read_dir(r"\.\pipe\")`, sonst die Sockets im Temp-Ordner) → überspringen, wenn `<pid>` dieser Prozess ist oder noch läuft (`platform::process_running`: Windows `tasklist /FI "PID eq …" /FO CSV`, erkannt an der ID in Anführungszeichen, da der Text „keine gefunden“ übersetzt ist; sonst `/proc/<pid>`) → über den Kanal `quit` senden. Kann `tasklist` nicht antworten (auch „Invalid query“), gilt der Prozess als laufend: lieber ein Rest mehr als ein fremdes B beendet. Ein Socket ohne Zuhörer wird gelöscht. Funde stehen im Log.
  - **Bekannt:** Ist die alte Prozess-ID inzwischen neu vergeben, bleibt B bis zum nächsten Start. A (sichtbar) räumt Muxo nicht auf; ob ein eingehängtes A den Absturz überlebt, prüft der e2e-Eintrag.
  - **Tests:** `platform.rs` (`channel_pid`: nur `<prefix><Ziffern><suffix>`), `core/tests/audio_play.rs` (echtes mpv mit Kanal zu einer ID, die nicht läuft, endet; eins mit der ID eines laufenden Prozesses bleibt; das Auflisten der Pipes findet den Kanal).
- **Nachtrag 2 2026-12-05: Video sofort, immer eingehängt, ±1 ms, ohne „Shift“ (Wunsch des Nutzers).** Nach dem ersten Ausprobieren: Das Video soll oben rechts stehen, sobald die Referenz gewählt ist; beim ersten Play öffnete sich ein eigenes mpv-Fenster statt des eingehängten; ±1 ms; „Shift“ wird nicht gebraucht.
  - **Ursache des eigenen Fensters** `[aus dem Code geschlossen, nicht beobachtet]`: Eingehängt wurde nur, wenn der Platz des Videos beim Start sichtbar war (`mpv_window` über `MpvPin::shown_child`), und `embed` gehört zu `AudioFiles`, an dem Muxo ein laufendes Paar wiedererkennt. Lag der Platz außerhalb des Bildes (einspaltig unter allen Formularen oder weggescrollt), startete A als eigenes Fenster, und jeder Wechsel der Sichtbarkeit startete das Paar neu.
  - **Immer eingehängt:** Audio sync nimmt das Kind-Fenster, sobald es existiert, auch wenn der Platz gerade nicht zu sehen ist (`audio_sync_window`, `MpvPin::child`). Damit bleibt `embed` stabil; ein A, das unsichtbar startet, erscheint beim Zurückscrollen. Der Editor bleibt bei `mpv_window`. Ist „Show mpv here“ aus, startet A wie bisher als eigenes Fenster.
  - **A allein vor Play:** Command `audio_sync_show(referencePath, referenceTrackId)` startet A angehalten am Anfang. Zeigt A schon diese Referenz mit dieser Spur und antwortet, tut er nichts. Sonst endet ein laufendes B, und A startet neu. Nur eingehängt (Windows, Haken an); sonst öffnet erst Play ein Fenster, damit beim Ablegen einer Datei keins aufspringt. Die Seite ruft ihn, sobald der Tab zu sehen ist, der Platz steht (`MpvEditorArea` meldet `onPlace`, erst nachdem `mpv_pin_area` geantwortet hat, das Kind-Fenster also existiert) und Referenz und Spur gewählt sind (`showKey`); einmal je Datei und Spur, ein geschlossenes A öffnet sich also nicht von selbst wieder.
  - **Play übernimmt A:** `start_audio_pair` startet A nicht neu, wenn es schon die Referenz mit der Spur zeigt (`Shown` gleich) und antwortet (`preview::answers`); dann startet nur B, und beide springen an die Stelle. Ein frisches Paar ohne Ziel springt an den Anfang. Ein Wunsch, der nicht spielen will (Pause beim Verlassen oder Dateiwechsel), startet nie ein Paar.
  - **Layout:** Die rechte Spalte (Video, „Offset over time“) bleibt zweispaltig beim Scrollen oben stehen (`sticky`), einspaltig steht sie über den Formularen.
  - **Leiste:** −100 −10 −1 | Versatz | +1 +10 +100, am Feld unter „New track“ ebenso. „Shift“ und `shiftRange` entfallen. Zweite Zeile: Zoom | ▶ Play (breiter), Loop, Hear | Deckkraft Track to add | Filled/Outline; unter Speech und dem Versatz bleibt sie frei.
  - **Tests:** `audio-sync.test.ts` (`showKey`). Dass A eingehängt statt als eigenes Fenster startet, lässt sich nicht automatisch prüfen (braucht Muxos echtes Fenster, wie D109); dafür der e2e-Eintrag. Die Takt-Tests (`core/tests/audio_play.rs`) laufen unverändert.

- **Nachtrag 2026-12-05 (D155): ersetzt.** Audio sync spielt den Ton jetzt selbst (`core/src/sound.rs`), in einem Strom mit einer Uhr; die zwei mpv, A allein vor Play (`audio_sync_show`), das Einhängen von A und das Aufräumen eines übrig gebliebenen B beim Start (`quit_leftovers`) sind entfernt, ebenso das Video im Tab. `mpv_link` bleibt für die eigene mpv-Leiste.
---

## D147 – Audio Sync: Tasten wie im Test-Skript, mit Legende (Wunsch des Nutzers)

**Kontext:** Der Nutzer wollte in Audio sync dieselben Tasten wie in seinem Test-Skript mit zwei mpv (`mpv_dual.py`), vor allem 1/2/3 für „Hear“ und Komma/Punkt für die kleine Verschiebung, dazu eine Legende. Neue Tastenkürzel nur auf Wunsch (AGENTS.md Teil B, Abschnitt 11); hier ausdrücklich gewünscht.

**Entscheidung:**
- **Belegung** (`AUDIO_SYNC_SHORTCUTS` in `src/lib/shortcuts.ts`, eine Liste für Tasten, Legende und Settings › Keyboard):
  - Space Play/Pause.
  - ←/→ der Strich 5 s zurück/vor, ↑/↓ 30 s vor/zurück. Das wirkt wie ein Klick an der neuen Stelle: Die Markierung geht, und spielen sie, springen beide mit. Die Ansicht folgt (`followCursor`).
  - 1/2/3 Hear Reference/Track to add/Both.
  - L Loop an/aus, wie der Haken, nur mit Markierung. Anders als im Skript legt L keine eigene 3-s-Schleife an.
  - `;` `:` ∓1 ms, `,` `.` ∓10 ms, `[` `]` ∓100 ms, wie die ±-Knöpfe, erst nach einer Messung und nicht beim Schreiben.
  - Gedrückt halten wiederholt Strich und Versatz, nicht Play, Hear und Loop.
  - Entfallen: N (Sprungart, gibt es in Muxo nicht) und Q/Esc (Esc gehört Menüs und Dialogen).
- **Am Zeichen erkannt, nicht an der Taste** (`KeyCombo.typed`): Auf der deutschen Tastatur ist `:` Shift+. und `[` AltGr+8. Shift und AltGr (Ctrl+Alt) zählen deshalb nicht, Ctrl oder Alt allein schon (Ctrl+. bleibt frei). Unter US-Belegung liegen `;`/`:` damit auf einer Taste, wie im Skript.
- **Wann sie gelten** (`audioSyncKeyAction`, Hook `useAudioSyncKeys`):
  - Nur bei sichtbarem Tab, nicht bei offenem Dialog, Menü oder Popover, nicht in Textfeldern (das Versatz-Feld behält Ziffern, `.` und `-`) und nicht, wenn ein anderer die Taste schon nahm.
  - Space und Pfeile bleiben bei einem fokussierten Element, das sie selbst braucht: Knopf, Haken, Schieber, Umschalter, Tab. Die übrigen Tasten wirken auch dort.
- **Legende:** Knopf „Keys“ rechts in Zeile 2 der Leiste mit Popover (`KeyLines`, dieselbe Darstellung wie Settings › Keyboard, dort der neue Bereich „Audio sync“). Play, die ±-Knöpfe (Leiste und Feld), Loop und Hear nennen ihre Taste im Tooltip und in `aria-keyshortcuts`.
- **A ohne mpvs eigene Tasten** (`--input-default-bindings=no` in `preview::audio_sync_args`, wie B):
  - Hat das Bild den Fokus, ginge `.` an mpv: Einzelbild, A allein springt, B bleibt zurück `[geprüft mit echtem mpv: time-pos 0 → 0,04 s mit Standardtasten, 0 ohne]`.
  - Fenster schließen beendet mpv weiterhin `[geprüft: keypress CLOSE_WIN ohne Standardtasten]`.
  - Die OSC (Maus) und die eigene `input.conf` des Nutzers gelten weiter `[geschlossen, nicht geprüft: die OSC bindet ihre Maustasten selbst; e2e]`.
  - Space im Bild pausiert nicht mehr. Muxos Tasten wirken, sobald Muxo den Fokus hat.

**Nicht gewählt / später:** Tasten im mpv-Bild an Muxo weiterreichen, wie das Skript mit seiner `input.conf` und `script-message`. Dafür bräuchte Muxo Ereignisse von A über die IPC-Verbindung (heute abgeschaltet). mpv 0.42 kennt dafür `keybind` `[geprüft]`. Folgeplan, falls der Fokus oft im Bild landet oder A ein eigenes Fenster ist (Linux, Haken aus).

**Tests:** `shortcuts.test.ts` (Zeichen mit Shift/AltGr, Ctrl/Alt allein, jede Taste genau einmal in Legende und Übersicht), `audio-sync.test.ts` (Textfeld, Dialog, schon genommene Taste, Space/Pfeile auf Knopf, Haken, Schieber, Umschalter, Tab; Wiederholen), `preview.rs` (Argument für A). Das Bedienen in der App prüft der e2e-Eintrag.

---

## D148 – Audio Sync: Die Leiste merkt sich ihre Einstellungen (Wunsch des Nutzers)

**Kontext:** Der Nutzer will, dass Muxo Zoom, Height, die Deckkräfte und den Rest der Wellenform-Leiste behält. Bis dahin hielt die Leiste ihr Aussehen nur im Speicher (Grundwerte nach jedem Start), Hear und Loop galten nur bis zum Neustart, und jede neue Messung begann mit der ganzen Referenz.

**Entscheidung:**
- **Gemerkt** (`AudioSyncLook` in `core/src/settings.rs`, Tabelle `settings`, Schlüssel `audio_sync_look`, wie „Speech from“ in D145): Height (Grundwert 300 %), Deckkraft Reference (90) und Track to add (60), Shape (Envelope), Track to add Filled/Outline (Outline), Speech (Gray out), Hear (Both), Loop (an), Zoom als Breite der Ansicht (`zoomMs`; `null` ganze Spur).
- **Nicht gemerkt**, weil es zur Datei gehört: Position, Versatz, Markierung, Strich.
- **Zoom:** Eine neue Messung beginnt mit der gemerkten Breite ab dem Anfang der Referenz (`startView`); ist die Referenz kürzer, mit der ganzen. Gemerkt wird jede neue Breite (Schieber, Strg+Mausrad, Klick ins Diagramm), Blättern ändert sie nicht (`keptZoom`). Ganz herausgezoomt heißt wieder ganze Spur.
- **Dieselbe Prüfung beim Laden und Speichern** (`AudioSyncLook::checked`): Height auf 100–500 in 10er-Schritten, Deckkräfte bis 100, Zoom mindestens 2 s. Fehlende Felder bekommen ihren Grundwert (`serde(default)`); Unlesbares (unbekannte Form, negative Höhe, kein Objekt) ergibt die Grundwerte statt eines Startfehlers.
- **Shape, Fill, Speech** sind jetzt Rust-Enums (`WaveShape`, `WaveFill`, `SpeechMode`), die TS-Typen kommen aus den Bindings; `Hear` kann jetzt auch gespeichert werden (`Serialize`).
- **Oberfläche:** Der Tab hält den Wert (gelesen mit `useBackendValue`, bis dahin `DEFAULT_LOOK`), die Leiste meldet Änderungen per `onKeep`. Jede Änderung wirkt sofort; gespeichert wird 0,5 s nach der letzten, damit ein gezogener Schieber nicht bei jedem Schritt schreibt. Die Antwort des Backends wird nicht übernommen, sonst überschriebe sie eine Änderung, die während des Speicherns kam. Ein Fehler beim Lesen oder Speichern steht unter der Leiste.
- **Bekannt:** Wird Muxo binnen 0,5 s nach der letzten Änderung geschlossen, fehlt diese.

**Tests:** `core/tests/settings.rs` (Grundwerte, nach Neustart erhalten, Grenzen beim Speichern und Laden, fehlende Felder, Unlesbares), `audio-view.test.ts` (`startView`, `keptZoom`). Bedienen und Neustart in der App prüft der e2e-Eintrag.

---

## D149 – Audio Sync: „Add track“ in einer festen Leiste über den Wellen (Wunsch des Nutzers, Plan 1 von 2)

**Kontext:** „Add track“ stand am Ende der linken Spalte und scrollte mit den Formularen weg, während Video und Diagramm stehen blieben (D146-Nachtrag 2). Der Nutzer will speichern, ohne zu scrollen. Plan 2 bringt eine Liste der Folgen einer Serie mit Einzelansicht je Folge; deren „Checked“ und „Add this one now“ kommen in diese Leiste.

**Entscheidung:**
- Der Block um „Add track“ steht in einer eigenen Zeile zwischen dem scrollenden Bereich und der Wellen-Leiste, mit Trennlinie und dem Hintergrund der Wellen-Leiste. Er enthält, unverändert, die Rückfrage vor „Replace source“, die Job-Zeile mit Abbrechen und „Show in folder“, den Sperrgrund, die Warnung und Fehler.
- Links steht in einer Zeile, was geschrieben wird (`newTrackSummary`), z. B. „+6.011 s · de · Deutsch DD 5.1 · new file in the output folder“. Leere Felder heißen „own language“/„own name“. Davor steht das Urteil der Messung: „Fits“ (grün) oder „Check“ (gelb), mit dem Titel aus „Result“ als Tooltip.
- Die Felder unter „New track“ bleiben links zum Ändern.

**Tests:** `audio-sync.test.ts` (`newTrackSummary`: Versatz, leere Felder, die drei Ordner, Replace source, ungültiger Versatz). Lage und Umbruch der Leiste prüft der e2e-Eintrag.

---

## D150 – Audio Sync: Liste der Folgen und Einzelansicht (Wunsch des Nutzers, Plan 2a von 2)

**Kontext:** Bei Serien will der Nutzer nicht jede Folge einzeln wählen und messen. In den Mockups vereinbart: eine Liste der Folgen mit Konfidenz; ein Klick auf eine Folge öffnet die bekannte Einzelansicht; kein Umschalter „One file / Batch“. Plan 2a bringt Liste, „Measure all“ und Einzelansicht. Geschrieben wird je Folge in der Einzelansicht über die Leiste aus D149. Plan 2b folgt mit Häkchen, gemeinsamer Sprache und gemeinsamem Namen sowie „Add tracks to N files“.

**Entscheidung:**
- **Paare:**
  - `series::pair_files` (core) mit dem Command `pair_audio_files` paart Referenzen und Dateien zum Hinzufügen.
  - Gleiche Staffel und Folge paaren zuerst, auch Doppelfolgen.
  - Was dann ohne Code bleibt, paart nach Namen („Ep 2“ vor „Ep 10“).
  - Was auf einer Seite übrig ist, nimmt die Dateien mit Code ohne Partner in Folgenreihenfolge. So paart eine Staffel „S01E01…“ mit einer „Folge 1…“. Zwei verschiedene Codes paaren nie.
  - Je eine Datei auf jeder Seite paart immer (wie D142).
  - Was übrig bleibt, zeigt „Missing“.
  - Eine Staffel nur aus dem Ordnernamen zählt als ohne Folge.
- **Zeilen mit fester ID:**
  - Der Zustand, den die Einzelansicht für ihr eines Paar hatte (Spurwahl, Messung, Schreiben, Versatz, Sprache und Name, Ansicht, Markierung, „Speech from“, Fehler), gilt jetzt je Zeile (`PairState`, `lib/audio-batch.ts`).
  - Neue Dateien paaren nur mit den Zeilen, denen ein Partner fehlt. Vollständige Zeilen bleiben, wie sie sind.
  - „Choose…“ in der Einzelansicht setzt die Datei der offenen Zeile, ohne neu zu paaren.
  - Eine Zeile behält ID und Zustand der offenen Zeile, die ihre Referenz hatte, sonst der mit ihrer anderen Datei.
  - Gemeinsam für alle bleiben „Save as“, der Ordner, das Aussehen der Leiste und die beiden mpv.
- **Ablegen und Wählen:**
  - Abgelegte Dateien kommen in die Gruppe mit weniger Dateien, bei Gleichstand zu den Referenzen. Erst eine Staffel ablegen, dann die andere, ergibt die Paare.
  - Zwei Dateien in einen leeren Tab bleiben ein Paar (D142).
  - **Änderung zu D142:** Eine einzelne Datei auf ein volles Paar ersetzt nicht mehr die Spur zum Hinzufügen, sondern kommt in eine Gruppe. Ersetzen geht über „Choose…“.
  - In der Liste gibt es „Add references…“ und „Add tracks to add…“ (Mehrfachauswahl). „Clear references“ und „Clear tracks to add“ brechen die Messungen der betroffenen Zeilen ab und sind gesperrt, solange eine Spur geschrieben wird.
  - Ordner ablegen geht nicht (eigener Folgeplan).
- **Liste:**
  - Sie erscheint ab zwei Zeilen; bei einer Zeile steht die Einzelansicht wie bisher.
  - Spalten: Episode (`S01E01`, sonst `#n`), Reference, Track to add („Missing“), Offset, Confidence, Status, „Open“.
  - Öffnen mit Doppelklick oder „Open“. Enter wirkt auf „Open“; die Zeilen selbst sind keine Tab-Stopps (wie im Untertitel-Tab).
  - „Measure all“ startet die Messung jeder Zeile ohne gültige Messung, in der Reihenfolge der Liste. Die Jobs laufen nacheinander in der Lane „Other“ (D132) und bremsen kein Schreiben. Während die Jobs angelegt werden, ist der Knopf gesperrt.
  - „Stop“ bricht die wartenden und laufenden Messungen der Liste ab.
  - Die Spuren der Dateien liest der Tab zu dritt gleichzeitig, nicht alle auf einmal.
- **Konfidenz (`confidenceOf`):**
  - Ein Balken zeigt den Anteil der Fenster auf der Linie, mit Prozent. Der Tooltip nennt „29 of 30 windows agree, within ±3 ms“; die Streuung ist die größte Abweichung der benutzten Fenster vom Versatz.
  - Grün nur bei konstantem Versatz, mindestens 80 % und höchstens ±5 ms. Sonst gelb, bei anderem Tempo „Other speed“, ohne sichere Messung „No reliable offset“.
  - Die Schwelle stammt aus dem Mockup und ist an echten Staffeln noch nicht geprüft [HYPOTHESIS; e2e]. Die Fenster werden unter einen Frame (10 ms) genau bestimmt (`audio_align.rs`, `position: best + fraction`), eine Streuung im Millisekundenbereich ist also messbar.
  - **Änderung zu D149:** „Fits“/„Check“ in der Leiste folgt derselben Konfidenz. Ein konstanter Versatz mit unter 80 % Zustimmung zeigt jetzt „Check“.
- **Einzelansicht einer Folge:**
  - Ab zwei Zeilen hat sie eine Kopfzeile: „‹ All episodes“, Folge und Dateinamen, „‹ n of m ›“.
  - Esc (nicht in Feldern, Menüs, Popovers; nicht während der Rückfrage „Replace“) und die Zurück-Taste der Maus führen zur Liste, wie D108.
  - Beim Öffnen und Blättern bekommt die Ansicht selbst den Fokus, nicht der Zurück-Knopf: Space spielt dort (D147).
  - Die Liste ersetzt die Einzelansicht; mpv wird dabei versteckt (`MpvEditorArea`), die Tasten aus D147 wirken in der Liste nicht.
- **Entfällt:** `dropInto` und `nextDropSlot` (ersetzt durch `dropGroup` und `pairingInput`). Der Hinweis „The next dropped file goes here“ steht nur noch an einem leeren Feld.
- **Nicht über einen Neustart:** Die Liste geht wie bisher das eine Paar bei einem Neustart verloren. Laufende Jobs laufen weiter, ihre Ergebnisse sind danach keiner Zeile mehr zugeordnet.

**Tests:**
- `series.rs`: Reihenfolge, fehlende Folge, Doppelfolge, Namen ohne Code, Code mit Namen, gemischt, eins zu eins, Staffelordner.
- `audio-batch.test.ts`: Gruppe, Eingabe der Paarung, IDs und Zustand nach der Paarung, Clear, Choose, Blättern, Konfidenz, Fakten, Status.
- Ablauf in der App: e2e-Eintrag.

**Nachtrag 2026-12-29 (Tiefenanalyse):** Mit „Choose…“ behielt die Zeile auch Versatz, „Written“, Häkchen und Tempo-Schalter der alten Datei, sodass ein falscher Versatz geschrieben werden konnte. Wird eine Datei der Zeile ersetzt oder herausgenommen, setzt `stateFor` (`lib/audio-batch.ts`) diese Werte jetzt zurück. Eine leere Seite zu füllen oder dieselbe Datei zu wählen, behält sie. Ein Schreibjob trägt sich nur in die Zeile ein, wenn sie noch dieselben Dateien hat; er läuft weiter und steht in der Aktivitätsliste. Tests: `audio-batch.test.ts`, `audio-sync-tab.test.tsx`.

---

## D151 – Audio Sync: Häkchen und „Add tracks to N files“ (Wunsch des Nutzers, Plan 2b von 2)

**Kontext:** Mit D150 gibt es die Liste der Folgen, geschrieben wurde aber nur je Folge in der Einzelansicht. Der Nutzer will die geprüften Folgen einer Staffel auf einmal schreiben.

**Entscheidung:**
- **Häkchen je Zeile:**
  - `PairState.checked`; `null` heißt automatisch (`isChecked`). Automatisch angehakt ist eine Zeile, wenn sie vollständig ist, ihre Konfidenz grün ist (D150) und ihre Spur noch nicht geschrieben wurde. Ein Klick setzt den Wert fest.
  - Im Spaltenkopf ein Häkchen für alle bzw. keine, halb gesetzt bei einem Teil. Dafür liegen `TriBox` und `CHECKBOX` jetzt in `components/tri-box.tsx` (vorher nur im Untertitel-Tab, unverändert).
  - In der Einzelansicht steht ab zwei Zeilen „Checked“ vor „Add track“, für dieselbe Zeile.
- **Gemeinsame Felder:**
  - In der Liste gibt es eine Leiste „New tracks“ mit Language, Name (Platzhalter „each track's own“) und „Save as“ samt Ordner. Ziel und Ordner sind schon seit D150 für alle Zeilen dieselben; ihre Wahl ist jetzt ein Helfer (`saveAs`), den Einzelansicht und Liste teilen.
  - Sprache und Name einer Zeile: was in ihrer Einzelansicht getippt wurde, sonst der Wert der Liste (wenn nicht leer), sonst der der Spur (`factsOf`, Argument `shared`).
- **„Add tracks to N files“:**
  - N zählt die angehakten Zeilen, die geschrieben werden können (`batchOf`); daneben steht „12 ticked · 10 ready“.
  - Der Knopf reiht je Zeile einen Merge-Job ein, in der Reihenfolge der Liste. Die Jobs laufen nacheinander in der Lane „Write“ (D132). Der Knopf ist gesperrt, solange er sie anlegt.
  - Bei „Replace source“ fragt er erst in der Leiste: „Replace N references? The originals go to the Recycle Bin.“, mit „Replace“/„Cancel“; Esc bricht ab.
- **Strenger als die Einzelansicht (`batchBlocker`):** Eine angehakte Zeile wird ausgelassen, wenn
  - ihre Spur schon geschrieben wurde („Already written; add it again in the episode“),
  - `writeBlocker` sie sperrt (Datei, Spur, Versatz, Ordner, läuft gerade),
  - ihr Versatz weder gemessen und übernommen noch von Hand getippt ist („Measure first or type the offset“). Sonst würde das „0“ einer neuen Zeile geschrieben.
  - bei „Replace source“ ihre Referenz kein MKV ist. Die Einzelansicht wechselt dann still auf „New file“; im Stapel wäre das zu unauffällig.
  - Den Grund zeigt die Statusspalte gelb, solange nichts für die Zeile läuft oder lief (`shownStatus`).
- **„Stop“** bricht jetzt auch die wartenden und laufenden Schreibjobs der Liste ab. Ein abgebrochener Merge löscht seine Teildatei, die Referenz bleibt (`audio_merge.rs`).
- **Status:** Ein Job, der gar nicht starten konnte, zeigt seine Meldung in der Statusspalte (vorher nur in der Einzelansicht).
- **Offset-Spalte:** „—“ statt „0“, solange der Versatz weder gemessen noch getippt ist.
- **Bleibt:** „Add track“ in der Einzelansicht schreibt diese eine Folge wie bisher (im Plan „Add this one now“; der Name bleibt).

**Tests:** `audio-batch.test.ts`
- Häkchen automatisch und fest
- Vorrang von Sprache und Name
- alle Gründe von `batchBlocker`
- `shownStatus`, `batchOf`
- Fehler beim Start

Der Ablauf in der App: e2e-Eintrag.

---

## D152 – Audio Sync: Spurwahl für alle Folgen und je Folge (Wunsch des Nutzers)

**Kontext:** In der Liste (D150/D151) misst jede Zeile mit der Default-Spur der Referenz und der Datei zum Hinzufügen. Eine andere Spur ließ sich nur in der Einzelansicht wählen, Folge für Folge. Der Nutzer will die Spur für alle Folgen auf einmal wählen und trotzdem eine einzelne Folge abweichen lassen können.

**Entscheidung:**
- **Art einer Spur** (`trackKind`): Sprache (IETF, sonst ISO 639-2), Codec, Kanäle, Kommentar, Audiodeskription. Der Name zählt nicht, er weicht zwischen Releases oft ab. Die ID zählt nicht, weil sie je Datei verschieden sein kann. Der Codec zählt anders als im Bulk-Editor (D128), weil die Spur zum Hinzufügen auch geschrieben wird.
- **Leiste „Measure with“** über „New tracks“: zwei Auswahlboxen „Reference track“ und „Track to add“ mit „Default track of each file“ und den gefundenen Arten („German · AC-3 · 5.1 — 12 of 12 files“, häufigste oben, `kindsOf`). Die Wahl gilt, solange Muxo läuft (`Shared.referenceKind`/`otherKind`).
- **Vorrang je Zeile** (`trackUse` in `factsOf`): in der Folge gewählte Spur > erste Spur der gewählten Art in dieser Datei > Default-Spur (`preferredTrack`). `chosenTrack` entfällt.
- **Abweichung je Folge:** Unter dem Dateinamen jeder Zeile steht eine kleine Auswahlbox mit der Spur, die gilt. Eine Spur wählen gilt nur für diese Folge (dieselbe Wahl wie in der Einzelansicht) und bleibt, wenn sich die Wahl für alle ändert; die Box ist dann blau umrandet. „As for all“ nimmt die Abweichung zurück. Die Einzelansicht hat ab zwei Zeilen dieselbe Option „As for all episodes“.
- **Fehlende Art:** Die Zeile misst mit der Default-Spur und zeigt gelb „No such track here; default used“. Fehlt sie bei der Spur zum Hinzufügen, lässt „Add tracks to N files“ die Zeile aus (`batchBlocker`), damit keine falsche Spur geschrieben wird.
- **Wechsel der Wahl:** Messungen, die für die alten Spuren warten oder laufen, werden abgebrochen (`cancelStale`), auch beim Wechsel in der Einzelansicht. Fertige Messungen gelten wieder, wenn die Wahl zurückgestellt wird.

**Tests:** `audio-batch.test.ts`: `trackKind`, `kindsOf`, Vorrang Folge > Art > Default, Zurücknehmen, fehlende Art, `batchBlocker`. Der Ablauf in der App: e2e-Eintrag.

---

## D153 – Audio Sync: Größe der behaltenen dekodierten Spuren als Einstellung (Wunsch des Nutzers)

**Kontext:** Nach „Measure all“ über eine Staffel mit 6 Folgen zeigte die Wellenform von S01E01 „The decoded tracks are gone“. Die Ansichten zeichnen nur Spuren, die eine Messung dekodiert hat (D143), und `audio_align::prune` behielt nur die 6 zuletzt benutzten, also 3 Folgen. Eine feste Grenze von 4 GB reichte dem Nutzer nicht; er will sie selbst festlegen.

**Entscheidung:**
- **Grenze nach Größe:** `prune(dir, current, limit)` behält die zuletzt benutzten dekodierten Spuren, solange ihre Summe mit der gerade benutzten in die Grenze passt; ältere gehen zuerst. Die gerade benutzte bleibt immer, halbe `.muxo-part`-Dateien zählen nicht. Das ist die Regel von D122, für `.pcm` statt `.wav`.
- **Einstellung:** Settings › Audio sync › „Decoded audio“ › „Largest size (GB)“. Werte 1–500, Standard 20 GB. Bei rund 60 MB je Stunde Spur (8 kHz, mono, 16 bit) sind das etwa 330 h, z. B. 7 Staffeln mit 24 Folgen à 45 min. Gespeichert unter `audio_sync_decoded_gb`. Ein Wert außerhalb der Grenzen wird beim Laden und Speichern begrenzt, ein unlesbarer gilt als nicht gesetzt.
- **Weg zum Job:** `AlignKind` hält die Grenze als `Arc<AtomicU32>`, die der Start aus den Einstellungen setzt und `set_decoded_audio_limit` ändert. Eine wartende Messung nimmt den Wert, der beim Start gilt. `AlignParams` bleibt unverändert, anders als bei D122, wo der Wert im Auftrag mitreist: Hier gibt es kein Verhalten, das zu einem Auftrag gehört.
- **Wirkung:** Eine kleinere Grenze räumt erst bei der nächsten Dekodierung auf. Der Ordner wird beim Start weiter nicht geleert.
- **Meldung:** Die Wellenform sagt jetzt „Measure again to see them, or keep more under Settings › Audio sync.“
- **Nicht gewählt:** eine Spur beim Ansehen als benutzt markieren. Die Ansicht fragt bei jedem Zoomen; die Grenze in GB deckt den Fall ab.

**Tests:**
- `audio_align`: mehr als 6 Spuren bleiben, die ältesten gehen zuerst, die aktuelle bleibt, halbe zählen nicht, GB in Bytes
- `core/tests/settings.rs`: Standard, Grenzen, Neustart, gespeicherte Werte außerhalb der Grenzen oder unlesbar

Die Seite in der App: e2e-Eintrag.
- **Nachtrag 2026-12-07 (Re-Audit, ta06 B2): Grenzen und Standardwerte kommen aus Rust.** Settings › Audio sync (Grenze des dekodierten Tons, D153) und Settings › Sync (Grenze und Standard des ausgeschnittenen Tons, D122; Startzeilen von Visual sync, D105) hatten Grenzen und Standardwerte von Hand aus Rust kopiert. Jetzt gibt `lib.rs` sie per `.constant(...)` aus (`DECODED_LIMIT_DEFAULT_GB`/`_MIN_GB`/`_MAX_GB`, `AUDIO_LIMIT_MIN_GB`/`_MAX_GB`, `KEEP_AUDIO_DEFAULT`, `VISUAL_LINE_MAX`, `VISUAL_LINES_DEFAULT`), wie schon `ZOOM_LIMITS`, und die Felder nutzen nur diese. Ändert ein Plan eine Grenze in Rust, folgt die Oberfläche mit den neu erzeugten Bindings. Prüfung durch den Build: Fehlt eine Konstante, scheitert der Typecheck.

---

## D154 – Audio Sync: eigene Ton-Engine in core (Teil 1 von 2)

*2026-12-05*

**Kontext:** Beim Anhören spielen zwei mpv (D146), eins die Referenz, eins die verschobene Spur. Muxo hält sie bei jedem Sprung im Takt, mit 20–50 ms Stillstand und Umwegen um mpvs ungenaue Sprünge. Ein einzelnes mpv scheitert, weil es nach jedem Sprung die verschobene Spur für die Dauer des Versatzes auslässt. Der Nutzer will beide Spuren in einem Strom hören und dazu die Spuren auf die Ohren verteilen können (50/50, 70/30, je eine auf ein Ohr).

**Entscheidung:** Muxo spielt beide Tonspuren selbst, in einem Strom mit einer Uhr, aufs Sample genau verschoben (`core/src/sound.rs`). Teil 1 baut die Engine mit Tests und einem Testprogramm; Teil 2 baut sie in den Tab ein.
- **Vorbereiten:** `sound::prepare_track` dekodiert eine Spur wie beim Messen über `sync::decode_audio` (mono, 16 bit, auf der Zeitachse der Datei), nur mit der Rate der Soundkarte statt 8 kHz. So liegt der Ton auf genau der Zeitachse, auf der der Versatz gemessen wurde. Die Datei liegt als `<Schlüssel>-<Rate>.pcm` neben den Messdateien in `temp/align-audio/` (`audio_align::decoded_at`, `TrackAt`). Damit gelten die Größengrenze aus D153, `forget` und das Aufräumen halber Dateien (`remove_parts`) ohne eigenen Code. Platz: etwa 345 MB je Stunde und Spur bei 48 kHz.
- **Job:** Art `audio-sound` (`SoundKind`, Lane Other) bereitet Referenz und Track to add vor, mit Fortschritt („Preparing the sound of the reference… N %“), Abbruch und `recover`. Noch nicht in der App registriert (Teil 2).
- **Mischer** (`Mixer`, ohne Soundkarte testbar): bei Referenz-Sample n spielt er Track to add[n − Versatz], Vorzeichen wie `mkvmerge --sync`; außerhalb einer Spur Stille.
  - **Ohren** p (0–100 %, Anteil der Referenz links): links = p · Referenz + (1 − p) · Track to add, rechts gespiegelt. Je Ohr ergeben die Anteile 100 %, also kein Übersteuern.
  - **Hear** Reference oder Track to add: nur diese Spur, auf beiden Ohren voll.
  - **Überblendung** von 5 ms bei Start, Pause, Sprung, Änderung von Versatz/Hear/Ohren und an der Schleifennaht, gegen Knackser.
  - **Bereich:** einmal spielen und am Ende anhalten, oder als Schleife; an der Naht springt er sofort zurück.
- **Ausgabe** (`SoundPlayer`): cpal (WASAPI, ALSA) in Stereo; weitere Kanäle der Soundkarte bleiben still. Ein Faden mischt 40 ms voraus in einen lock-freien Puffer (`rtrb`); der Callback der Soundkarte kopiert nur und blockiert nie. Der Strom lebt in einem eigenen Faden.
  - **Uhr:** Marken ordnen Stellen im Strom einer Position auf der Zeitachse zu; die gemeldete Position zieht die Verzögerung der Soundkarte ab, wie cpal sie meldet. Ihr folgen in Teil 2 der Strich und gegebenenfalls das Bild.
  - **Fehler** (keine Soundkarte, Rate geändert, Gerät weg) werden zum Zustand mit verständlicher Meldung, kein Panic. `platform.rs` bleibt unberührt: cpal kapselt die Systeme.
- **Testprogramm:** `cargo run -p muxo-core --example hear_pair -- <Referenz> <Spur> <Track to add> <Spur> <Versatz ms> [ab s] [Dauer s] [both|reference|other] [Ohren %] [loop]`.

**Geprüft:** Unter Windows spielt `hear_pair` mit den Fixtures bei 48 kHz, die Position läuft im Takt und hält genau am Ende; die Schleife springt dreimal zurück. Unter WSL nicht gebaut: dort fehlen die ALSA-Header (`libasound2-dev`).

**Offen für Teil 2:**
- Einbau in den Tab: Commands und Events, `SoundKind` registrieren, wann vorbereitet wird; die zwei mpv (D146) herausnehmen; ob mpv stumm das Bild zeigt, entscheidet der Nutzer (Tendenz: kein Bild).
- Wo „Ohren“ steht und ob der Wert gespeichert wird.
- Lane Other: das Vorbereiten kann hinter einem laufenden „Measure all“ warten.
- Direkt nach einer Schleifennaht meldet die Uhr für die Dauer der Verzögerung der Soundkarte den Anfang des Bereichs statt der Stelle kurz vor dem Ende.
- Wechselt die Soundkarte die Rate, wird neu vorbereitet (die Rate steckt im Namen).
- **Nachtrag 2026-12-05 (D155):** Teil 2 ist umgesetzt. Erledigt: Einbau, `SoundKind` registriert, mpv herausgenommen (kein Bild), „Ears“ als Regler im Dock und gespeichert. Das Warten hinter „Measure all“ entfällt meist, weil die Messung den Ton gleich mit dekodiert. Offen bleibt die Uhr direkt nach einer Schleifennaht (in der App noch nicht beobachtet).

**Tests:**
- `sound` (Unit): Versatz aufs Sample (0, positiv, negativ), Stille und Ende, Ohren 50/70/100/0 ohne Übersteuern, eine Spur auf beiden Ohren, Schleifennaht exakt mit Marken, einmaliger Bereich hält an, Sprung und Versatzänderung blenden über, Sprung in der Pause, Dateispur, Rundung ms/Samples
- `core/tests/sound.rs`: vorbereitet mono 48 kHz und behalten, gemeinsame Grenze mit den Messdateien, offline gemischt liegt die Kreuzkorrelation mit dem gemessenen Versatz bei 0 ± 1 Sample, der Job bereitet beide Spuren vor
- `audio_align`: Hör-Datei neben der Messdatei, mit ihr vergessen

Anhören unter Windows und WSLg: e2e-Eintrag.

---

## D155 – Audio Sync: Anhören mit der eigenen Ton-Engine (Teil 2 von 2, Wunsch des Nutzers)

*2026-12-05*

**Kontext:** D154 hat die Ton-Engine in `core` gebaut; im Tab spielten noch die zwei mpv aus D146. Der Nutzer will kein Video mehr in Audio sync („wahrscheinlich ganz aus“, später nachrüstbar) und den Ton zum Anhören nicht erst beim Öffnen, sondern **zusammen mit der Messung**, weil die Messung die Spuren ohnehin dekodiert.

**Entscheidung:**
- **Ton beim Messen:** `sync::decode_audio` schreibt mit `AudioDecode::also` eine zweite Ausgabe im selben ffmpeg-Lauf (Optionen je Ausgabe wiederholt, die Eingabe wird einmal dekodiert), beide mit `aresample=async=1:first_pts=0` auf derselben Zeitachse. `audio_align::decoded_and_heard` dekodiert nur, was fehlt: beide Raten, nur die Hör-Datei (Folgen, die vor D155 gemessen wurden) oder nur die Messdatei. `AlignKind` fragt dafür `sound::output_rate()`; ohne Soundkarte misst es wie bisher (Log-Zeile). Platz: etwa 0,6 GB je Folge à 45 min mit beiden Spuren, unter der Grenze aus D153; `prune` schützt jetzt eine Liste aktueller Dateien, also Mess- und Hör-Datei.
- **Nachholen:** Command `audio_sync_sound(reference, referenceTrack, other, otherTrack)` → `ready`, `preparing { job }` oder `noOutput { message }`. Fehlt eine Hör-Datei (alte Messung, andere Rate der Soundkarte, über die Grenze gelöscht), legt er einen Job `audio-sound` an (`SoundKind`, jetzt registriert, Lane Other) oder nennt den, der für diese Referenz schon läuft. Der Tab fragt beim Öffnen einer gemessenen Folge, nach dem Job und nach einem Fehler beim Abspielen erneut.
- **Abspielen:** `audio_sync_play(AudioWish)` öffnet je Paar einen `SoundPlayer` (Rate der Soundkarte) und setzt Versatz, Hear, Ohren, Bereich, dann Spielen, Sprung oder Pause. Ein Watcher meldet `AudioPlayChanged { positionMs, playing, error }` wie bisher alle 100 ms; `error` (Soundkarte weg) ersetzt `closed`, Play öffnet dann neu. Beim Schließen des Fensters endet der Ton.
- **Ohren:** `AudioWish.ears` und `AudioSyncLook.ears` (0–100, Standard 50, beim Laden und Speichern begrenzt). Im Dock ein Regler „Ears“ hinter „Hear“ in Zehnerschritten mit Anzeige `70/30`, nur bei „Both“ aktiv. Keine neue Taste.
- **Play während des Vorbereitens:** Der Knopf wartet mit Spinner und „Preparing 40 %“; der Sperrgrund (`playBlocker`) nennt „Preparing the sound of both tracks… 40 %“, ohne Soundkarte deren Meldung.
- **Entfernt:** das mpv-Paar (`AudioPair`, B, `audio_sync_show`, `audio_sync_window`, `quit_leftovers`), `preview::audio_sync_args` und `Shown.audio_sync`, das Video im Tab (`MpvEditorArea`, `showKey`), `core/tests/audio_play.rs`. `audio_play.rs` behält nur `Hear`, `Stretch` und `AudioWish`. `mpv_link` bleibt für die eigene mpv-Leiste (TODO, Plan 4b).
- **Nicht gewählt:** ein dritter Job-Worker nur fürs Vorbereiten. Die Messung schreibt den Ton mit; nachgeholt wird selten, und dann darf es hinter einer Messung warten.

**Tests:**
- `core/tests/audio_align.rs`: ein Lauf schreibt beide Raten auf derselben Zeitachse (Korrelation 0 ± 1 Sample bei 48 kHz, Länge auf 1 ms), eine früher gemessene Spur bekommt nur ihren Ton (die Messdatei wird nicht neu geschrieben), Hören mit der Messrate ergibt eine Datei, ein Abbruch lässt keine zurück
- `audio_align` (Unit): Mess- und Hör-Datei bleiben beim Aufräumen
- `core/tests/settings.rs`: `ears` über einen Neustart und begrenzt
- `core/tests/mpv_ipc.rs`: der Neustart des mpv der Cue-Liste wird jetzt mit einem anderen Fenster ausgelöst statt mit einem mpv von Audio sync
- `audio-sync.test.ts`: `playBlocker` mit Tonzustand, `soundStatus`, `earsLabel`, `ears` im Wunsch

Anhören in der App: e2e-Eintrag.
- **Nachtrag 2026-12-07 (ta06 B3):** Die Verwaltung des offenen Tons liegt jetzt in `core`: `sound::SoundFiles` und `sound::SoundSessions<P>` mit `player_for`, `start`, `end` und `forget`, generisch über den Player, damit Unit-Tests ohne Soundkarte laufen (gleiches Paar, Stopp gesetzt, ein alter Watcher vergisst keine neuere Sitzung). Die App nutzt `SoundSessions<SoundPlayer>`; Verhalten unverändert.

---

## D156 – Audio Sync: mit einer Spur messen, eine andere einmuxen (Wunsch des Nutzers)

*2026-12-05*

**Kontext:** Der Nutzer will die deutsche Spur der Referenz gegen die deutsche Spur der anderen Datei messen (gleiche Sprache korreliert viel sicherer, die Dialoge liegen übereinander), dann aber die norwegische Spur derselben Datei einmuxen. Bisher maß und schrieb Audio sync immer dieselbe Spur.

**Entscheidung:**
- **Warum es stimmt:** Gemessen wird auf der Zeitachse der Datei (`on_timeline`, D141); der Versatz, auch ein Tempo-Ergebnis, gilt also für jede Spur der Datei, die dort synchron zum Bild liegt. Liegt die Spur zum Einmuxen schon in ihrer eigenen Datei falsch, hilft der gemessene Versatz ihr nicht; dafür lässt sie sich anhören (unten).
- **Wahl je Folge:** `PairState.addChoice` (`{ path, id }` mit einer Spur oder `"measured"`; `null` folgt der Wahl für alle), nur für ihre Datei. Einzelansicht › „New track“ › „Track“: „As measured (…)“, die Audiospuren der Datei und, wenn für alle gewählt, „As for all episodes (…)“.
- **Wahl für alle:** `Shared.addKind` (eine Art wie in D152, `null` = wie gemessen), Leiste „New tracks“ › „Track“ mit „As measured“ und den Arten der Dateien.
- **`addUse`:** Wahl der Folge > erste Spur der Art für alle > gemessene Spur. Fehlt die Art, nimmt es die gemessene mit `kindMissing`; „Add tracks to N files“ lässt die Zeile dann aus („No track of the kind chosen to add; choose one in the episode“), die Einzelansicht warnt.
- **Schreiben** nimmt `addTrack`; Sprache und Name kommen von dieser Spur (z. B. Norwegisch), getippte gelten für sie (`otherKey`). **Messen** bleibt bei der gemessenen Spur (`alignKey` unverändert).
- **Liste:** Weicht die Spur ab, steht in der Zeile „Adds: …“, fehlt die Art „No track of the kind to add here“.
- **Anhören:** Im Dock „Other track: Measured | To add“, nur wenn beide verschieden sind, Standard „Measured“, für die Messung der offenen Folge. „To add“ spielt die Referenz mit der Spur zum Einmuxen; ihr Ton wird beim ersten Mal vorbereitet (D155). Die Wellen zeigen weiter das gemessene Paar. Ein Wechsel pausiert, Play spielt dann das andere Paar.
- **Backend unverändert:** `MergeRequest.other_track`, `audio_sync_sound` und `audio_sync_play` nehmen jede Spur.

**Tests:** `audio-batch.test.ts`: `addUse` (Wahl der Folge, „wie gemessen“, Art für alle, fremde Datei, fehlende Spur), fehlende Art sperrt die Zeile, `factsOf` misst mit der gemessenen Spur und schreibt die andere mit deren Sprache und Name. Die Oberfläche: e2e-Eintrag.

**Nachtrag (2026-12-05, Wunsch des Nutzers):** In der Liste standen die Spuren auf zwei Leisten, und „Track to add“ hieß dort die gemessene Spur. Jetzt zeigt eine Leiste „Tracks“ alle drei nebeneinander: „Reference track“, „Sync against“ (die gemessene Spur der anderen Datei, `Shared.otherKind`) und „Track to add“ (die eingemuxte, `Shared.addKind`, Standard „Same as Sync against“). „New tracks“ behält Sprache, Name, Ziel und „Add tracks to N files“. Die Datei-Rolle „Track to add“ (Spalte, Knöpfe, Einzelansicht, Dock) bleibt.

**Zweiter Nachtrag (2026-12-05, Wunsch des Nutzers):** Damit „Track to add“ nicht zweierlei heißt, heißt die zweite Datei jetzt überall „Other release“: Spalte und Knöpfe der Liste („Add other releases…“, „Clear other releases“), Feld der Einzelansicht, Dialoge, Dock (Hear, Deckkraft, Filled/Outline), Kürzel-Beschreibungen, Meldungen („Choose the other release first“) und der Fortschritt des Ton-Jobs. Die Begriffe: **Other release** = die Datei, **Sync against** = ihre gemessene Spur („Choose the audio track to sync against“), **Track to add** = die eingemuxte Spur. Bezeichner im Code (`other`, `trackToAdd`, `hearTrackToAdd`) und Kommentare bleiben. Die vier untereinander stehenden Namen im Dock sind dafür von `w-18` auf `w-20` gewachsen.

---

## D157 – Bulk-Editor: Enabled, Sprache aller Folgen, ruhiges Aufklappen (Wunsch des Nutzers)

*2026-12-05*

**Kontext:** Bei „Home for Christmas“ S03 war die norwegische Tonspur in Folge 01 als `no`, in 02–08 als `nb` markiert. `no` (TMDB) deckt `nb` nicht ab (`LanguageTag::covers`), also galt sie dort nicht als Original und sollte entfernt werden. Umstellen ging nur Folge für Folge oder über „Apply to other files“ (D62, nur bei gleichem Spuraufbau). Außerdem wollte der Nutzer in der Matrix sehen, ob eine Spur enabled ist, und beim Auf- und Zuklappen war der Inhalt schneller da als der Platz, die Zellenlinien sprangen.

**Entscheidung:**
- **Enabled** ist die dritte Flag-Zeile unter einer aufgeklappten Zeile (`BulkFlag`), gezählt je Spur wie Original; ein Klick setzt es überall, wo es fehlt, sonst nimmt er es überall weg. Das Backend kannte das Flag schon.
- **Language** ist die erste Unterzeile: ein Codefeld für alle Spuren der Zeile in allen Folgen (`languageEdits`, Änderung `flag: "language"`). Enter oder „Set“ setzt, Esc stellt den Code der Zeile wieder her, leer führt jede Spur zur Sprache ihrer Datei zurück. Das Backend prüft den Code. Weil Zeilen jetzt nach der vorgeschlagenen Sprache gehen (D128-Nachtrag), wandert die Spur in die Zeile ihrer neuen Sprache; die Regeln nehmen die Handsprache (`own_language_of`), eine auf `no` gestellte Spur ist also Original.
- **Linien:** Die Tabelle nutzt `border-separate border-spacing-0`, die Linien stehen an den Zellen (`*:border-b`, `last:*:border-b-0`). Mit `border-collapse` malt die Tabelle die Linien selbst, sie blieben beim Gleiten einer Zeile stehen.
- **Aufklappen:** neue Zeilen als Block (D99-Nachtrag).

**Nicht gewählt:** Eine eingebaute oder einstellbare Zuordnung `nb`/`nn` → `no`: eigener Plan. Die ganze ISO-639-3-Tabelle der Makrosprachen passt nicht, sie fasst echte Einzelsprachen zusammen (`zh` mit Kantonesisch, das Muxo absichtlich trennt; `ms` mit Indonesisch).

**Tests:** `bulk-tracks.test.ts` (Enabled je Spur und Klick, Zeile nach vorgeschlagener Sprache, `languageEdits` mit Code, leer und Video), `row-motion.test.ts` (Block). Aussehen und Bewegung: e2e-Eintrag.

**Nachtrag 2026-12-05 (Wunsch des Nutzers):** Videospuren standen in zwei Zeilen „Video“, ohne dass man den Grund sah: Die Zeilen gehen nach Art, Sprache und Sorte, der Titel zeigte bei Video aber keine Sprache (gefunden an „Home for Christmas“: S02 `de`, S01 und S03 `und`). Jetzt zeigt `rowTitle` die Sprache auch bei Video („Video · DE“, „Video · UND“), und eine Videozeile lässt sich aufklappen, mit nur der Unterzeile Language (`BulkRow.opens`, `languageEdits`). Behalten und die Flags bleiben bei Video gesperrt (`fixed`), „Other“ bleibt ganz gesperrt. Haben danach alle Videospuren dieselbe Sprache, stehen sie in einer Zeile. Nicht gewählt: Video ohne Sprache in eine Zeile legen; zwei Videospuren einer Datei mit verschiedenen Sprachen bekämen dann mit einem Eintrag dieselbe. Tests: `bulk-tracks.test.ts` (Video nach Sprache getrennt, Sprache für Video, kein Behalten und keine Flags, „Other“ ohne Sprache).
- **Nachtrag 2026-12-07 (Toast nach jeder Änderung):** Seit D128 zeigte `editTracks` (`src/hooks/use-library.ts`) nur dann einen Toast, wenn das Backend Folgen ausließ; die Texte aus `bulk-tracks.ts` (`keepEditsText`, `flagEditsText`, `languageEditsText`) waren aber als Toast nach dem Klick gedacht, und die E2E-Einträge zu D128 und D157 erwarteten ihn. Entscheidung des Nutzers: Jede Änderung im Bulk-Editor (Behalten/Entfernen, Flags, Sprache) zeigt danach einen Info-Toast mit diesem Text; mit ausgelassenen Folgen bleibt es die Warnung mit „Left out: …“. Ein Fehler des Backends bleibt die Fehlermeldung, nie ein Toast. Test: `use-library-bulk.test.tsx`. Werden die vielen Toasts beim schnellen Klicken lästig, wäre die nächste Stufe, sie zusammenzufassen.

---

## D158 – Sprachzuordnung: Codes, die als andere Sprache gelten (Wunsch des Nutzers)

*2026-12-05*

**Kontext:** Norwegische Spuren tragen oft `nb` (Bokmål) oder `nn` (Nynorsk), TMDB nennt die Originalsprache `no`. `no` deckt `nb` nicht ab (`LanguageTag::covers`, nur Präfix), also galten solche Spuren nicht als Original und wurden entfernt (gefunden an „Home for Christmas“ S03, D157). Die alte App hatte dafür eine Zuordnungstabelle; Muxo hatte nur die feste Namensliste aus `isolang` (Inventar 5.7).

**Entscheidung:**
- **Tabelle in den Regeln:** `RuleSet.language_mappings` (`LanguageMapping { from, to }`, `core/src/language.rs`; seit dem Nachtrag `{ language, codes }`), Settings › Language correction › **Same language** (`language-mapping-editor.tsx`); speichern, verwerfen, Reset wie die übrigen Regeln. Standard: `nb`→`no`, `nn`→`no` und die zurückgezogenen Codes `iw`→`he`, `in`→`id`, `ji`→`yi`. Regeln, die vor D158 gespeichert wurden, bekommen sie beim Laden (`serde(default)`).
- **Wirkung:** `LanguageTag::mapped` nimmt die erste Zeile, deren `from` die Sprache abdeckt, und hängt den Rest des Tags an (`nb-NO` → `no-NO`). Angewendet in `own_language_of` (Hand > Datei, zugeordnet > Sprachkorrektur bei `und`) und auf die Originalsprache in `propose_with` (TMDB, Hand oder Datei-Flag; der Grund bekommt „(nb counts as no)“). Damit sehen Regeln, Original-Flag, Spurnamen, Matrix, SubDL und Remux die zugeordnete Sprache; der Remux schreibt sie in die Datei, die Spurtabelle zeigt „was NB“ mit dem Grund „nb counts as no“ (`ReasonSource::LanguageMapping`, Link auf den Abschnitt).
- **Prüfung beim Speichern (`RuleSet::checked`):** gültige Codes, `from` ≠ `to`, kein `from` doppelt, keine Ketten (`to` darf nicht selbst zugeordnet werden), und kein Profil nennt einen zugeordneten Code (Originalsprachen, Slots, Bedingungen), weil keine Spur ihn mehr hätte.
- **Nicht gewählt:** die ganze ISO-639-3-Tabelle der Makrosprachen. Sie fasst echte Einzelsprachen zusammen (`zh` mit Kantonesisch, das Muxo trennt; `ms` mit Indonesisch). Nur vergleichen, ohne die Sprache zu ändern: hätte jeden Vergleich einzeln anfassen müssen und widerspräche dem Wunsch „nb soll immer no sein“.

**Tests:** `language.rs` (`mapped` mit Rest des Tags, kein Treffer bei bloßem Präfix), `rules.rs` (Standard kanonisch; abgelehnt: Code, sich selbst, doppelt, Kette, Profil mit zugeordnetem Code), `proposal.rs` (nb-Spur bei Original `no` behalten und Original, mit Grund und Quelle; `nb-NO`; ohne Tabelle wie vorher; Hand gewinnt; Originalsprache `nb` passt zu `no`; Sprachkorrektur unverändert), `rule-draft.test.ts`, `reason-source.test.ts`. Oberfläche und Remux: e2e-Eintrag.

**Nachtrag 2026-12-05 (Wunsch des Nutzers):** Eine Zeile je Sprache statt je Code, wie die Sprachkorrektur darüber: links die Sprache (`no`), rechts die Codes, die als sie gelten (`nb`, `nn`), als Chips. `LanguageMapping { language, codes }`; `LanguageTag::mapped` nimmt die erste Zeile mit einem Code, der die Sprache abdeckt, und gibt neben dem Tag den getroffenen Code für den Grund („nb counts as no“). Standard: `no` ← `nb`, `nn`; `he` ← `iw`; `id` ← `in`; `yi` ← `ji`. Prüfung: Sprache und Codes gültig, doppelte Codes einer Zeile zusammengelegt, keine Zeile ohne Code, kein Code gleich der eigenen Sprache, kein Code in zwei Zeilen, keine Kette (die Sprache einer Zeile ist kein Code), Profilprüfung wie oben. Gespeicherte Zeilen der ersten Form (`{from, to}`) fasst `rules::migrate_language_mappings` beim Laden nach Zielsprache zusammen, in der Reihenfolge ihres ersten Auftretens. Verhalten sonst unverändert. Tests: `language.rs` (mehrere Codes je Zeile), `rules.rs` (Prüfung neu, Zusammenlegen, Migration der ersten Form).

---

## D159 – Cues zweier Untertitelspuren vergleichen (Wunsch des Nutzers)

*2026-12-05*

**Kontext:** Eine Datei hatte zwei „Full English“ (554 und 406 Cues); welche die bessere ist, ließ sich nicht sehen. „View cues…“ (D97) zeigt nur eine Spur, und zwei Listen nebeneinander laufen auseinander, sobald eine Spur Cues hat, die der anderen fehlen.

**Entscheidung:**
- **Aufruf:** „Compare cues…“ im Menü einer Untertitelspur (Rechtsklick und ⋯), unter „View cues…“. A ist diese Spur, B wählt der Dialog; vorbelegt ist eine andere Spur gleicher vorgeschlagener Sprache und Sorte, sonst gleicher Sprache, sonst die erste andere (`defaultPartner`). Gesperrt mit dem Grund von „View cues…“ oder wenn keine andere Spur der Datei lesbar ist (`compareBlocked`). Ein Eintrag mit Auswahl im Dialog statt eines Untermenüs: Das Menü kennt keine Untermenüs, und B lässt sich so wechseln.
- **Laden:** wie „View cues…“, je Spur (`useTrackCues`, aus `CuesDialog` herausgelöst; `CuesLoading` zeigt Lesen, Abbrechen und Fehler). Eine Spur der Datei liest ein Job aus der ganzen Datei, danach der Cache. `CueRow` hat dafür jetzt `endMs`.
- **Timing zuerst** (`cueTimingModel`): Für je 40 Cues von A stimmt jeder Abstand zu einem Cue von B im Fenster ±10 min für sein 100-ms-Fach und die Nachbarn; das Fach, auf das sich mindestens ein Drittel einigt, gibt den Versatz dieses Abschnitts. Eine robuste Gerade (Theil–Sen) durch die Abschnitte gibt festen Versatz und Zunahme; unter 300 ms über die Datei gilt er als fest.
- **Zuordnung wie ein Text-Diff** (`compareCues`): dynamische Programmierung über A × B, Reihenfolge bleibt. Zwei Cues dürfen ein Paar sein, wenn sie sich nach Abzug des Timings überlappen oder höchstens 1,5 s auseinander beginnen; ähnlicher Text (Dice über Buchstabenpaare) gibt den Ausschlag. Ohne Partner bekommt ein Cue eine eigene Zeile mit Lücke daneben; solche Zeilen stehen nach Zeit. Status: gleich (Text gleich ohne Tags, Groß-/Kleinschreibung und doppelte Leerzeichen), anderer Text, andere Zeit (über 200 ms nach Abzug des Timings, mit „+0.7 s“), nur A, nur B.
- **Dialog** (`compare-cues-dialog.tsx`): oben A und B mit Cue-Zahl, die Zählung („380 same · 12 different text · 162 only in A“) und das Timing („B is 0.5 s later“, „B drifts from … to … over 48 min“, „Same timing“); Textfilter und „Only differences“. Tabelle: Status als Wort (nicht nur Farbe), Nummer und Zeit A, Text A, Nummer und Zeit B, Text B; Farben über die Tokens `warning` und `primary`.
- **Nicht gewählt:** Mehrfachauswahl von Zeilen in der Spurtabelle (gibt es nicht; neue Bedienlogik und Tasten). Das Rechnen im Backend: es ist eine Ansicht auf zwei Cue-Listen, die das Frontend schon hat, ohne Zustand (wie `visual-sync.ts`). Große Bildratenunterschiede (25 zu 23,976): Spuren einer Datei laufen zum selben Bild, das kommt kaum vor; ein Abschnitt mit stark wachsendem Versatz findet dann keinen gemeinsamen Versatz und zählt nicht.
- **Kein Inventar-Eintrag:** Das Inventar führt Funktionen der alten App; dies ist neu (wie „View cues…“, D97).
- **Später, eigener Plan:** „Keep A, remove B“ aus dem Dialog; Vergleich über zwei Dateien.

**Tests:** `cue-compare.test.ts` (gleiche Spuren, eingeschobene Cues mit Lücke an der richtigen Stelle, fester Versatz, wachsender Versatz, anderer Text und andere Zeit, Tags und Groß-/Kleinschreibung, leere Spuren, Texte der Zusammenfassung, Filter, `defaultPartner`, `compareTracks`, `compareBlocked`), `cues.rs` (`end_ms`). Laufzeit gemessen: 3000 × 3000 Cues in 125 ms (Vitest, einmaliger Lauf). Dialog und Menü: e2e-Eintrag.

---

## D160 – Klappzustand der Dateiliste bleibt über Neustarts (Wunsch des Nutzers)

*2026-12-06*

**Kontext:** Serien und Staffeln der Dateiliste (und „Movies“) ließen sich auf- und zuklappen, der Zustand war aber nur React-State in `FileList`. Nach jedem Neustart war wieder alles aufgeklappt.

**Entscheidung:**
- **Gespeichert wie die gefalteten Profile (D79):** im Backend unter `settings`-Schlüssel `collapsed_groups`, als Liste der Abschnitts-IDs (`movies`, `series:<key>`, `season:<key>:<n>`; `key` ist der kleingeschriebene Serienname, `series::key_of`). Commands `collapsed_groups`/`set_collapsed_groups`; beim Laden und Speichern getrimmt, ohne leere und doppelte IDs. Hook `use-collapsed-groups.ts`: ein Klick zeigt sich sofort, die Listen werden nacheinander gespeichert. Gilt für Klick auf die Überschrift und für „Expand all“/„Collapse all“ im Menü einer Serie.
- **Verschwundene Gruppen:** Gespeichert werden nur IDs, die es unter **allen** Dateien der Liste gibt, dazu immer `movies` (`keptCollapsed` in `file-groups.ts`). Damit bleibt die Liste auf die vorhandenen Abschnitte begrenzt; IDs entfernter Serien fallen beim nächsten Umklappen heraus. Abschnitte, die nur Suche, Filter oder „Hide done“ ausblenden, behalten ihren Zustand. Folge: Wird eine Serie aus der Liste genommen und danach etwas umgeklappt, ist sie beim erneuten Hinzufügen wieder offen.
- **Kein Aufspringen beim Start:** Bis der gespeicherte Zustand gelesen ist, zeigt die Liste keine Abschnitte (das Backend antwortet aus dem Speicher). Kann er nicht gelesen oder gespeichert werden, kommt eine Warnung als Toast; die Liste klappt für diesen Lauf trotzdem.
- **Nicht gewählt:** `localStorage` (wie `cachedBulkLayout`): Daten gehören nach SQLite, und `localStorage` dient hier sonst nur dem ersten Anstrich (D32, D37). Eine feste Obergrenze: das Aufräumen auf vorhandene Abschnitte begrenzt die Liste schon.

**Tests:** `core/tests/settings.rs` (`collapsed_groups_are_tidied_and_survive_a_restart`), `file-groups.test.ts` (`keptCollapsed`: behält vorhandene und `movies`, entfernt verschwundene, behält per Suche oder Filter ausgeblendete). Neustart in der App: e2e-Eintrag.

---
- **Nachtrag 2026-12-06 (Online subtitles gruppiert, UI-Audit P5 und P6, B1 und B5):** Die Liste im Online-Reiter war flach; bei zwei Serien mit je drei Staffeln standen 60 Zeilen ohne Ordnung untereinander. Jetzt:
  - **Gemeinsamer Kopf:** `SectionHeader` steht in `src/components/group-section-header.tsx`; Main und Online nutzen ihn. In Main unverändert.
  - **Klappzustand je Liste:** `GroupList` (`files`, `onlineSubtitles`) in `core/src/settings.rs`; `collapsed_groups(list)` und `set_collapsed_groups(list, ids)`. Main behält den Schlüssel `collapsed_groups` und damit seinen gespeicherten Zustand; Online hat `collapsed_groups_online`. Getrennt, weil eine Serie in Main zugeklappt sein kann, während man im Online-Reiter für sie sucht (offene Frage 1 im Audit, Empfehlung übernommen). `useCollapsedGroups(list)`.
  - **Online-Liste:** „Movies“, Serien und Staffeln wie in Main (`groupFiles` über die Dateien aus Main, die das Backend als SubDL-Dateien liefert), dieselben Zeilen wie vorher. Ein Klick auf einen Kopf klappt; Serie oder Staffel lassen sich hier noch nicht wählen (kommt mit P7a). Die Abschnitte erscheinen erst nach dem Lesen des gespeicherten Zustands. „Search subtitles online“ aus Main klappt den Abschnitt der Datei auf (`revealed`, `file-groups.ts`).
  - **Ladezustand:** Bis die Liste gelesen ist, steht „Loading files…“ statt „No files in the list“.
  - Keine neuen Tasten (AGENTS §11).
  - Tests: `each_grouped_list_keeps_its_own_collapsed_sections` (`core/tests/settings.rs`, auch dass Main den alten Schlüssel weiter liest), `revealed` in `file-groups.test.ts`. Das Aussehen steht in `docs/e2e-pending.md`.

- **Nachtrag (2026-12-06, UI-Audit P9, C10): Subtitles-Tab gruppiert wie Main.**
  - **Reihenfolge und Abschnitte:** Die Tabelle zeigt Movies, dann Serie › Staffel › Folge (`groupFiles`, dieselben Abschnitts-IDs), zuletzt „Without a video“ (D116, ID `no-video`). Die Untertitel eines Videos bleiben in Spurreihenfolge zusammen (`groupRows`, `rowsInOrder` in `subtitle-batch.ts`). Die Köpfe sind `SectionHeader` in einer eigenen Tabellenzeile über alle Spalten; die Zahl ist die Anzahl der Untertitel.
  - **Eigener Klappzustand:** `GroupList::Subtitles`, gespeichert unter `collapsed_groups_subtitles`; Main und Online behalten ihre Schlüssel. `keptCollapsed` nimmt zusätzliche Abschnitte der Liste (hier `no-video`); behalten werden die Abschnitte aller Dateien, nicht nur derer mit Untertiteln.
  - **Was Einklappen ändert (Entscheidung des Nutzers, Variante A):** Shift-Bereiche und die Kopfkästchen „Select all“, „Remove HI for all“ und „Sync all“ wirken nur auf die gezeigten Zeilen, wie Shift und Strg+A in Main. Schon gesetzte Haken in eingeklappten Abschnitten bleiben, „Process N“, die Fußleiste und die Zählungen nehmen weiter alle Zeilen; „‹ n of m ›“ im Editor geht über alle Zeilen in der neuen Reihenfolge.
  - **Aufklappen beim Hinspringen:** „Open N added subtitle(s) in Subtitles tab“ (P8) klappt die Abschnitte dieser Zeilen auf (`reveal` im Batch-Zustand, `revealedRows`), ebenso „Back“ aus dem Editor den Abschnitt der zuletzt bearbeiteten Zeile.
  - Tests: `subtitle-batch.test.ts` (Reihenfolge trotz anderer Reihenfolge beim Hinzufügen, eingeklappte Abschnitte, Aufklappen), `file-groups.test.ts` (zusätzliche Abschnitte), `core/tests/settings.rs` (dritte Liste über einen Neustart). Aussehen der Köpfe in der Tabelle: `docs/e2e-pending.md`.

- **Nachtrag (2026-12-16, Wunsch des Nutzers): „Expand all“ / „Collapse all“ im Online-Reiter.** Ein Rechtsklick auf den Kopf einer Serie oder einer ihrer Staffeln öffnet dasselbe Menü wie in Main: „Expand all“ öffnet die Serie mit allen Staffeln, „Collapse all“ schließt alle Staffeln und lässt die Serie offen; ein Eintrag, der nichts ändern würde, ist aus. Auf „Movies“ und auf einer Datei öffnet sich kein Menü. Die Logik steht einmal in `seriesTreeOf` und `seriesTreeEntries` (`file-list-menu.tsx`); Main nutzt sie unverändert. Gespeichert wird wie beim Klick auf einen Kopf (`onlineSubtitles`). Keine neuen Tasten (AGENTS §11). Tests: `online-subtitles-tree-menu.test.tsx`.

## D161 – Remux in einen Ausgabeordner auf einem Server, der aus ist: gar nicht starten, sofort abbrechen

*2026-12-06*

**Kontext:** Meldung des Nutzers: Ein Remux von 20 Folgen nach `\192.168.178.3\20tb1` bei ausgeschaltetem Server tat nichts („Job 0 %“). Nach „Cancel all“ zeigte das Banner „20 of 20 files“ und 95 %, der Knopf „Remux 19“, und der Abbruch wirkte erst spät. Ursachen:
- `remux_files` legte die Jobs an, ohne den Ordner zu prüfen. D112 hatte die Prüfung dem Job überlassen.
- Der Job fragte in `remux_file` `is_dir()` und löschte eine alte Teildatei ohne Zeitgrenze. Gemessen: `Directory.Exists(\192.0.2.1\films)` gibt nach 42 s auf, also bei 20 Dateien über 10 Minuten.
- Ein Abbruch setzt beim laufenden Job nur das Flag (`JobManager::cancel`). Der Job blieb „running“, bis der Systemaufruf zurückkam.
- Die Zahlen folgten daraus: Die 19 wartenden Jobs waren sofort abgebrochen und zählten als beendet (19/20 = 95 %, laufende Nummer `ended + 1` = 20). Die erste Datei hatte noch einen aktiven Job und zählte deshalb nicht als bereit (19).
- `RemuxKind::recover` löschte beim App-Start die Teildatei eines unterbrochenen Remux ebenfalls ohne Zeitgrenze.

**Entscheidung:**
- **Prüfung vor dem Start:** `remux_files` ist asynchron und prüft den Ausgabeordner im Hintergrund mit `reach::check_folder`, wie `remux_command` (D114). Ein Server, den die Online-Prüfung als aus kennt, wird sofort abgelehnt. Sonst wird zuerst der Rechner gefragt (höchstens 2 s), dann der Ordner (höchstens 5 s). Antwortet er nicht, wird kein Job angelegt, und die Meldung erscheint wie andere Startfehler („… does not answer, so … cannot be reached. Is the server on?“). Damit gilt der Satz aus D112, der Job prüfe den Ordner, nicht mehr allein.
- **Der Job fragt die Platte mit Zeitgrenze und abbrechbar:** `reach::unless_cancelled` lässt Arbeit in einem eigenen Thread laufen und schaut alle 100 ms auf das Abbruch-Flag. Bei einem Abbruch kommt sofort `Cancelled`, der späte Thread läuft weiter, bis das System antwortet, und sein Ergebnis wird verworfen. Erst wird auf das Ergebnis gewartet, dann auf das Flag geschaut, damit schnelle Arbeit (ein lokaler Ordner) immer zu Ende läuft und eine alte Teildatei auch bei einem frühen Abbruch weg ist. `remux_file` prüft darüber den Ausgabeordner (`check_folder`, ohne Online-Prüfung, die liegt in der App-Schicht), den Rechner der Quelldatei (`check_host`) und die Quelldatei, und es löscht die alte Teildatei. Fällt der Server mitten in einem Batch aus, scheitert jeder weitere Job nach etwa 2 s statt nach 42 s.
- **Neustart:** `recover` löscht die Teildatei in einem eigenen Thread, ohne darauf zu warten.
- **Meldung:** Ein fehlender Ausgabeordner heißt im Job jetzt „The folder … does not exist.“ statt „The output folder … does not exist. Choose another one.“.

**Nicht geändert:**
- Die laufende Nummer „N of M“ zählt abgebrochene wartende Jobs weiter als erledigt. Nach dem Fix endet der laufende Job beim Abbruch nach höchstens 100 ms, der Zustand ist also kaum noch zu sehen.
- Fällt der Server erst während mkvmerge aus, ist mkvmerge abbrechbar (`run_streaming`). Umbenennen und Nachlesen danach haben keine Zeitgrenze.
- Zwischen Klick und Start können bis zu 2 s (bzw. 7 s) ohne Anzeige vergehen, aber nur, wenn der Server nicht antwortet.

**Tests:**
- `core/tests/reach.rs`: `a_cancel_does_not_wait_for_the_work`.
- `core/tests/remux_job.rs`, nur Windows, mit `\192.0.2.1\films`: `a_remux_to_a_server_that_does_not_answer_fails_at_once` (< 4 s, „does not answer“), `cancelling_a_remux_that_waits_for_a_server_ends_it_at_once` (Abbruch nach 100 ms, < 1 s), `cleaning_up_on_a_server_that_is_off_does_not_wait` (< 1 s).
- Ohne den Fix warten alle drei auf Windows (gemessen: Ordnerabfrage 42 s, Löschen einer Datei 33 s).
- `an_interrupted_remux_leaves_no_partial_file` wartet jetzt bis 5 s auf das Löschen.
- Die Prüfung in `remux_files` selbst (App-Schicht) und das Banner: e2e-Eintrag.
- **Nachtrag 2026-12-06 (Re-Audit, DS B7): Auch die anderen Jobs räumen im Hintergrund auf.** Nur der Remux räumte nach einem Absturz in einem eigenen Thread auf. Audio-Merge (Teildatei, Zurücklegen des Originals bei „Replace source“), Export eines Untertitels (Teildatei am Ziel) und Untertitel-Verarbeitung (Teildatei neben einem Untertitel ohne Video) griffen beim Start direkt auf die Platte zu; lag die Datei auf einem Server, der aus ist, wartete Muxos Start etwa 40 s je Job. Der gemeinsame Helfer `jobs::clean_up_in_background` startet die Arbeit jetzt in einem benannten Thread; der Remux nutzt ihn auch. Muxos eigene Arbeitsordner (`subtitle-extract`, die Arbeitsordner der Verarbeitung) werden weiter sofort geleert: Ein wartender Job kann sie gleich nach dem Start nutzen, und sie liegen im lokalen Datenordner. Folge: Das Original eines abgebrochenen „Replace source“ liegt erst kurz nach dem Start wieder unter seinem Namen; ein sofort von Hand wiederholter Merge derselben Datei findet die Referenz dann womöglich nicht und meldet das. Tests (nur Windows, `\\192.0.2.1`): `cleaning_up_after_a_merge_on_a_server_that_is_off_does_not_wait` (`audio_align.rs`), `cleaning_up_after_an_export_on_a_server_that_is_off_does_not_wait` (`extract.rs`), `cleaning_up_beside_a_loose_subtitle_on_a_server_that_is_off_does_not_wait` (`loose.rs`). Gegenprobe: Windows merkt sich einen nicht erreichbaren Server kurz; ohne den Fix schlagen die Tests darum nur fehl, wenn kurz vorher kein anderer Test dieselbe Adresse gefragt hat (einzeln je 42 s).

---

## D162 – Server nach den Jobs schlafen legen (Wunsch des Nutzers)

*2026-12-06*

**Kontext:** Nach einem Remux kann Muxo den PC herunterfahren, in den Ruhezustand oder Energiesparmodus schicken (D134). Der Nutzer wollte dasselbe für den Server, auf den er remuxt. Schwierig: Muxo weiß nicht, ob der Server gerade aus einem anderen Grund an ist (Backup, andere Nutzer). Erst die einfache Fassung mit Hinweis; eine Absicherung kommt später.

**Entscheidung:**
- **Einstellung:** `after_jobs_server` (`Option<u32>`, Vorgabe keiner), gespeichert wie die Aktion für den PC; sie bleibt, bis der Nutzer sie ändert. Ein Server, der in Settings › Servers gelöscht wird, wird auch hier zurückgesetzt (`remove_server`).
- **Ablauf in `power.rs`:** Der Countdown (60 s) startet, wenn eine PC-Aktion **oder** ein Server gewählt ist. Am Ende zuerst der Server über das bestehende SSH-Suspend (D51, `server_suspender` in der App, danach prüft die Online-Kontrolle öfter), dann die PC-Aktion. Der PC bleibt dabei wach. „Cancel“, „… now“ und ein neuer Job wirken auf beides. „Keep on“ bzw. „Nothing“ stoppt den Countdown nur, wenn danach nichts mehr gewählt ist.
- **Fehler:** Geht der Server nicht schlafen (aus, Erlaubnis fehlt, nicht mehr eingerichtet), steht der Grund als Hinweis da („The server did not go to sleep: …“) und im Log; die gewählte PC-Aktion kommt trotzdem, denn die war gewünscht. Bietet das System die PC-Aktion nicht an (D134 Nachtrag 2), geht der Server trotzdem schlafen, und der Grund steht da.
- **Oberfläche:** Im Menü „Then: …“ unter den PC-Aktionen die Gruppe „Server, before that“ mit „Keep on“ und „Sleep <Name>“ je eingerichtetem Server; darunter „Only if nobody else is using it and no backup is running on it.“ Ohne eingerichteten Server ein Verweis auf Settings › Servers; ohne Server keine Gruppe. Der Knopf zeigt beides („Then: sleep NAS · Shut down“), mit Warnsymbol, wenn der gewählte Server fehlt oder nicht eingerichtet ist. Der Countdown nennt den Server („NAS goes to sleep in 42 s, then the PC shuts down“), warnt mit Namen („Make sure nobody else is using NAS and no backup is running on it.“) und bietet „Sleep NAS now“ bzw. „Do both now“. Settings › Power hat dieselbe Wahl als Zeile „Server, before that“.
- **Nicht gewählt (vorerst):** Eine Rückfrage bei jeder Wahl: Hinweis im Menü und im Countdown, und der Countdown lässt sich abbrechen. Ob jemand den Server nutzt, prüft Muxo nicht; dafür kommen später, als eigener Plan, eine oder beide Absicherungen: der Server lehnt ab, solange ein Programm das Schlafen sperrt (`systemd-inhibit --what=sleep`, nur beim polkit-Weg; Muxo müsste die Ablehnung dann von „Erlaubnis fehlt“ unterscheiden), oder Zeitfenster je Server in Muxo, in denen er nicht schlafen gelegt wird. Ergänzend denkbar: nur schlafen legen, wenn Muxo ihn selbst geweckt hat.
- **Nachtrag 2026-12-06:** Die Zeitfenster sind gebaut, als Ruhezeiten je Server (D165). Die Sperre auf dem Server (`systemd-inhibit`) steht weiter aus.

**Tests:** `power::tests` (Server genau einmal nach dem letzten Remux, vor der PC-Aktion und mit wachem PC; Server allein startet den Countdown; Fehler beim Suspend bleibt als Hinweis und die PC-Aktion kommt trotzdem; „Keep on“ stoppt nur, wenn sonst nichts gewählt ist; nicht angebotene PC-Aktion lässt den Server trotzdem schlafen), `core/tests/settings.rs` (Vorgabe keiner, übersteht Neustart), `power.test.ts` (Titel, Knopf, Zusammenfassung, Hinweise zum Server). Echter Server: e2e-Eintrag.

---

## D163 – Bildrate der Videospur in der Spurtabelle (Wunsch des Nutzers)

*2026-12-06*

**Kontext:** Unter „Video“ zeigt die Spurtabelle nur den Codec („H.265“). Der Nutzer wollte die Bildrate dahinter sehen („H.265 · 23.976 fps“).

**Entscheidung:**
- **Quelle:** mkvmerges `default_duration` (ns je Bild) aus `mkvmerge -J`, das bei der Analyse ohnehin läuft. Neues Feld `Track::frame_duration_ns` (`Option<u32>`, `#[serde(default)]`; `u32`, damit specta keinen `bigint` erzeugt, reicht bis 4,29 s je Bild). Nur Videospuren bekommen einen Wert; 0, fehlend oder zu groß ergibt `None`. ffprobe (`r_frame_rate`/`avg_frame_rate`) nicht: es läuft nur, wenn Untertitelzahlen fehlen, und liest dann die ganze Datei.
- **Anzeige:** `formatFrameRate` (`src/lib/frame-rate.ts`): `1e9 / ns`, auf 3 Stellen gerundet, Nullen am Ende weg. Gemessen an Clips von ffmpeg: 41708333 → 23.976, 41666666 → 24, 40000000 → 25, 33366666 → 29.97, 20000000 → 50, 16683333 → 59.94, 8341666 → 119.88. In der Codec-Zeile `H.265 · 23.976 fps`, im Tooltip ebenso; unbekannt → nichts.
- **Alte Analysen:** Migration v8 von `library_files` vergisst bei analysierten Dateien Größe und Änderungszeit, so dass sie beim nächsten Start einmal neu gelesen werden (Variante B, vom Nutzer gewählt). Änderungen von Hand bleiben (der Fingerabdruck in `edits.rs` vergleicht nur ID, Art, Codec und Sprache), TMDB-Antworten ebenso. Der Remux-Stand bleibt nicht (siehe Nachtrag unten). Preis: Dateien, deren Untertitel keine Statistik-Tags haben, liest ffprobe dabei noch einmal ganz.
- **Grenzen:** Ältere MKVs aus Interlaced-Aufnahmen können die Dauer eines Halbbilds enthalten und zeigen dann die doppelte Rate (z. B. 50 statt 25), so wie der Container sie angibt (nicht geprüft, keine solche Datei zur Hand). VFR-Dateien ohne `default_duration` zeigen nichts. Bulk-Editor und Dateikopf zeigen den Codec mit eigenem Code und bleiben ohne Bildrate.

**Tests:** `mkvmerge::tests` (Wert für 23.976, fehlend, 0, zu groß, Audiospur; gespeicherte Spur ohne Feld lädt), `core/tests/library.rs` `a_list_analysed_before_frame_rates_is_read_once_more_and_keeps_the_changes` (echte Fixture mit 25 fps: 40000000; Datenbank auf v7 zurückgesetzt → wird neu analysiert, Änderung von Hand bleibt), `frame-rate.test.ts` (Formatierung). Anzeige in der laufenden App: e2e-Eintrag.

**Nachtrag (Bulk-Editor, Wunsch des Nutzers):** Die Unterzeile einer Videozeile im Bulk-Editor zeigt die Bildrate nach dem Codec („H.265 · 23.976 fps“), in Matrix und Compact. Haben die Folgen verschiedene Raten, stehen alle da, zuerst gesehene zuerst („23.976 fps, 25 fps“); Folgen ohne Rate zählen nicht mit. Die Rate wird in `bulkTracks` formatiert (`BulkTrack.frameRate`, `BulkRow.frameRates`). Tests: `bulk-tracks.test.ts`.
- **Nachtrag 2026-12-06 (Re-Audit, Datensicherheit B1, Entscheidung des Nutzers: nur Doku): Die Neuanalyse nimmt den Remux-Stand weg.** Anders als oben und im Kommentar an v8 stand, setzt die erzwungene Neuanalyse über `set_result` auch `remuxed` zurück (D27: Eine neue Analyse ist das letzte Wort). Nach dem Update auf v8 zeigten remuxte Dateien deshalb wieder „nicht remuxt“. Der Code bleibt; Kommentar und Text oben sind korrigiert. **Regel für künftige Migrationen:** Wer eine Neuanalyse erzwingt, muss den Remux-Stand ausdrücklich behalten (etwa über einen eigenen Weg statt `set_result`) oder den Verlust hier begründen.

---

## D164 – Menü an Untertitelzeilen im Bulk-Editor: „Add as track without HI“ für alle Folgen (Wunsch des Nutzers)

*2026-12-06*

**Kontext:** In der Spurtabelle einer Datei gibt es „Add as track without HI“ (D66) im Menü einer Untertitelspur. Der Nutzer wollte das auch im Bulk-Editor, für die Spur einer Zeile in allen Folgen auf einmal.

**Entscheidung:**
- **Menü:** Eine Untertitelzeile hat ein Menü per Rechtsklick und über „⋯“ neben dem Titel (dieselben Einträge, D94; „⋯“ ist der Weg für die Tastatur), in Matrix und Compact. Video-, Audio- und andere Zeilen haben (noch) keins.
- **Eintrag:** „Add as track without HI in N episodes“ legt für jede Spur der Zeile über den bestehenden Befehl `extract_subtitle` (`addNoHi`) einen Job an, wie an einer einzelnen Spur. Zwei Spuren der Art in einer Folge bekommen beide eine Kopie. Was Muxo auslässt, entscheidet der Grund des Backends (`facts.subtitles.saveBlocked`, D85: Bilduntertitel, hinzugefügte Untertitel); er steht als Notiz unter dem Eintrag („3 left out: … (2×) … (1×)“). Nimmt er keine Spur, ist er mit dem Grund gesperrt. Darunter „Rules for “without HI”…“ (D80), ohne Rücksprung, weil der für eine Datei gedacht ist.
- **Rückmeldung:** Die Jobs werden nacheinander angelegt; danach ein Toast „Adding … without HI in N episodes“, mit „N left out: …“ als Warnung, wenn etwas ausgelassen oder vom Backend abgelehnt wurde (z. B. eine Folge im Remux). Die Jobs selbst melden sich wie bisher.
- **Logik:** rein in `bulk-tracks.ts` (`noHiPlan`, `noHiLabel`, `noHiNote`, `noHiBlocked`, `noHiText`), Aufruf über `addWithoutHi` in `use-library.ts`. Kein neuer Befehl im Backend.
- **Nicht gewählt (vorerst):** „Nur in dieser Staffel/Folge“ per Rechtsklick auf eine Zelle; „Export as SRT“ für viele Dateien (bräuchte einen Zielordner); Menüs für andere Zeilen.

**Tests:** `bulk-tracks.test.ts` (alle Spuren ohne Grund, Auslassen mit Zählung je Grund, gesperrt ohne Spur, Toast-Text mit Ablehnungen des Backends). Menü und Jobs in der laufenden App: e2e-Eintrag.

---

## D165 – Ruhezeiten je Server: nach den Jobs nicht schlafen legen (Wunsch des Nutzers)

*2026-12-06*

**Kontext:** Seit D162 legt Muxo nach den Jobs einen gewählten Server schlafen, nur mit Hinweis. Der Server des Nutzers muss aber zu bestimmten Zeiten an bleiben (montags läuft ein Backup), und andere Nutzer kennen eigene solche Zeiten. Von zwei möglichen Absicherungen kam diese zuerst: Sie löst den Fall direkt, ganz in Muxo und voll testbar. Die Sperre auf dem Server (`systemd-inhibit`) bräuchte eine andere Zeile in `authorized_keys`, beim sudo-Weg eine andere sudoers-Regel und damit eine neue Einrichtung jedes Servers; ob ihre Ablehnung sich beim polkit-Weg von „Erlaubnis fehlt“ unterscheiden lässt, ist ungeprüft.

**Entscheidung:**
- **Datenmodell:** `KeepOnTime { days, from, to }` (`core/src/servers/mod.rs`): Wochentage 1 = Montag bis 7 = Sonntag, Uhrzeit als Minuten nach Mitternacht; „bis“ zählt nicht mehr dazu, „bis“ vor „von“ läuft über Mitternacht in den Folgetag (auch Sonntag → Montag). `ServerInput` und `Server` haben `keep_on`; gespeichert als JSON in der Spalte `keep_on` (Schritt 4 der Tabelle `servers`, Vorgabe `[]`). Prüfung beim Speichern und Laden (`ServerInput::check`): mindestens ein Tag, Tage 1–7 (sortiert, doppelte zusammengelegt), Uhrzeiten unter 24:00, „von“ ≠ „bis“, höchstens 20 Zeiten. Unlesbares JSON in der Tabelle zählt als keine Ruhezeit. Ruhezeiten zu ändern macht die SSH-Einrichtung nicht hinfällig.
- **Regel:** `ssh::sleep_after_jobs(servers, keys, id, weekday, minute)` prüft die Ruhezeiten vor jeder Verbindung; liegt der Zeitpunkt in einer, bleibt der Server an, und der Fehler sagt „NAS stays on: Mon 02:00–06:00 is a keep-on time.“ Er erscheint wie jeder Suspend-Fehler nach den Jobs als Hinweis „The server did not go to sleep: …“, die PC-Aktion kommt trotzdem (D162). Sonst das bestehende Suspend. Der Knopf „Suspend“ am Server prüft keine Ruhezeiten: ein Klick ist gewollt.
- **Uhrzeit:** die Ortszeit dieses PCs, geprüft am Ende des Countdowns. `core` bekommt Wochentag und Minute übergeben und bleibt ohne Uhr testbar; die App nimmt sie aus `jiff::ZonedDateTime::now()` (`local_weekday_minute`; `jiff` 1.0.1, Unlicense OR MIT, schon über `trash` im Baum, mit `tz-system` und unter Windows den mitgelieferten Zonendaten `tzdb-bundle-platform`; in `src-tauri`, nicht in `core` wie zuerst geplant). Zuerst geplant war `chrono`; `cargo deny` lehnt es als nicht mehr gepflegt ab (RUSTSEC-2026-0543). Geprüft [VERIFIED]: auf dem Windows-PC des Nutzers Zone `Europe/Berlin`, Wochentag und Uhrzeit wie `Get-Date`.
- **Oberfläche:** Im Formular eines Servers (Settings › Servers) der Abschnitt „Keep on after the jobs“: je Zeit die Tage als Umschaltknöpfe (Mon–Sun, `aria-pressed`), „From“ und „to“ als Zeitfelder, Entfernen; „Add a time“ beginnt mit Mon 02:00–06:00. Im Menü „Then: …“ steht unter „Sleep NAS“ „Keeps on Mon 02:00–06:00“.
- **Nicht gewählt:** Der Countdown sagt nicht vorher, dass der Server in einer Ruhezeit liegt; das entscheidet nur das Backend am Ende, sonst stünde dieselbe Regel ein zweites Mal im Frontend. Zeitzonen je Server: Server und PC stehen meist im selben Haus.

**Tests:** `core/tests/servers.rs` (Tag und Ränder, über Mitternacht auch Sonntag → Montag, Text; Prüfung, Sortieren, Speichern und Neustart, SSH-Einrichtung bleibt, unlesbares JSON), `core/tests/ssh.rs` (in der Ruhezeit kein Befehl am Server und die Meldung, danach Suspend), `servers.test.ts` (Uhrzeit hin und zurück, Tage umschalten, Text, neuer Server ohne Ruhezeiten). Formular und echter Server: e2e-Eintrag.

---

## D166 – Ein Muxo je Datenordner (Audit 2026-12-06, Datensicherheit B2)

*2026-12-06*

**Kontext:** Muxo hatte keine Sperre gegen eine zweite Instanz. Ein zweiter Start auf denselben Datenordner erklärte beim Start alle laufenden Jobs der ersten Instanz für unterbrochen (`JobManager::recover_interrupted`). Dabei räumte er ihre Reste weg, beim Remux die `.partial.mkv`, und begann die wartenden Jobs parallel zur ersten Instanz (entgegen D132). Beide Instanzen schrieben außerdem dieselben Zeilen der Liste mit ihrem jeweiligen Stand.

**Entscheidung:**
- **Sperre pro Datenordner, nicht pro App:** `core/src/instance_lock.rs` (`InstanceLock::acquire`) sperrt `muxo.lock` im Datenordner mit der Dateisperre des Systems (`File::try_lock`, std). Die Sperre gilt, solange der Prozess die Datei offen hält, und endet mit ihm, auch nach einem Absturz. So bleibt keine veraltete Sperre zurück. Builds mit verschiedenen Datenordnern, etwa zwei Checkouts oder ein Testlauf neben der benutzten App, laufen weiter nebeneinander. Da std das Verhalten auf Windows und Linux gleich abbildet, steht das nicht im Plattform-Modul.
- **Zeitpunkt:** `run()` holt die Sperre direkt nach dem Datenordner und vor Datenbank, Liste und Jobs. Nur das Log ist dann schon offen.
- **Zweiter Start:** `tell_already_running` startet statt der App einen Tauri-Builder nur mit dem Dialog-Plugin. Er zeigt „Muxo is already running with this data folder: … Switch to the open window.“ und endet nach dem Schließen. Das Hauptfenster aus der Konfiguration bleibt unsichtbar, weil nur `restore_window` in `setup` der App es zeigt. Die Meldung läuft in einem eigenen Thread, weil `blocking_show` auf die Ereignisschleife des Hauptthreads wartet. `generate_context!` steht nur einmal in `run()`, sonst wären die Dateien der Oberfläche doppelt in der exe.
- **Lässt sich die Sperrdatei nicht anlegen** (z. B. keine Schreibrechte), startet Muxo mit einer Warnung im Log ohne Sperre. Die Datenbank im selben Ordner scheitert dann ohnehin mit eigener Meldung.
- **Nicht gewählt:** `tauri-plugin-single-instance`, das das offene Fenster nach vorn holt. Es wäre eine neue Dependency und sperrt nach App-ID, also auch Dev-Builds in verschiedenen Ordnern.

**Tests:** `a_second_muxo_on_the_same_data_folder_is_refused_until_the_first_ends` (`instance_lock.rs`: zweite Sperre abgelehnt, anderer Ordner frei, nach dem Ende der ersten wieder frei). `[VERIFIED]` von Hand unter Windows mit der Debug-exe: Der zweite Start zeigt nur den Dialog (Fensterklasse `#32770`, Text mit Pfad), ohne Hauptfenster. Nach dem Schließen endet er, die erste Instanz läuft weiter. Linux und der Fall mit laufendem Remux stehen in `docs/e2e-pending.md`.

---

## D167 – Einmuxen sperrt die Datei sichtbar, ein Sync je Spur, „After jobs“ auch danach (UI-Audit 2026-12-06, P2)

*2026-12-06*

**Kontext:** Das UI-Audit (`audit/ui-integration-2026-12.md`, A5, A6, C7) fand drei Lücken um Audio sync und Sync. (1) Während „Add track“ eine Tonspur in eine gelistete Referenz einmuxt, lehnte das Backend Remux und Änderungen an ihr schon ab (`remux::busy_reason`). Main zeigte die Datei aber als frei: Spuren änderbar, in „Remux N ready“ gezählt, kein Hinweis. Man merkte die Sperre erst beim Versuch. (2) „After jobs“ (D134) wartete nur auf Remux und Quick-Edit; nach einem Einmuxen blieb der PC an. (3) „Sync to audio…“ in Main prüfte nicht, ob auf der Spur schon ein Sync oder eine Verarbeitung wartet oder läuft; nur der Subtitles-Tab tat das.

**Entscheidung:**
- **`WriteKind::AudioMerge`** (`core/src/work.rs`): Ein Audio-Merge-Job auf eine Datei sperrt sie in der Arbeitsansicht wie ein Remux, solange er wartet oder läuft. Damit gelten die Sperre der Spuren, `FileActions` (busy), das Auslassen in `ready` und die Zahl `writing` (Rückfrage vor dem Ruhezustand eines Servers, D51) ohne eigenen Code in der Oberfläche.
- **Kein „Done“ oder „Failed“ durch das Einmuxen:** `WriteKind::tells_the_end` ist für Audio-Merge falsch. Ein beendeter Audio-Merge wird übersprungen, die Datei steht danach dort, wo ihr letzter Remux oder Quick-Edit sie ließ. Grund: Das Einmuxen ist kein Remux der Datei; sein Ergebnis und seine Fehler zeigt Audio sync. Ein Fehlschlag würde sonst in Main als roter Remux-Fehler mit „Retry“ stehen.
- **Texte je Art** in `remux-status.tsx`: „Waiting to add an audio track“, „Adding an audio track“, Abbrechen „Cancel adding the audio track“, Sperrgrund „Audio sync adds a track to this file …“. Die Sperrtexte in Main nennen jetzt „a remux, Quick-Edit or audio merge“.
- **Eine Prüfung für beide Wege zum Sync:** `subtitle_process::ensure_track_free` lehnt ab, wenn auf der Spur schon ein `subtitle-sync`- oder `subtitle-process`-Job wartet oder läuft. `process_subtitles` und `sync_subtitle` rufen sie beide auf, mit derselben Meldung. Eine andere Spur derselben Datei bleibt frei.
- **„After jobs“ nach Audio-Merge** (Wunsch des Nutzers bei der Freigabe): `audio_merge::JOB_KIND` steht in `power::WRITE_KINDS`, weil er die Dateien des Nutzers schreibt. Messen, Anhören und Untertitel-Jobs lösen die Aktion weiterhin nicht aus.

**Nicht gewählt:** Ein eigener Zustand für Audio-Merge in `FileWork` mit Abschluss in Main. Er gehört zu P4 (Audio sync an Main anbinden: Ergebnis zurück, „Show in Main“).

**Tests:** `an_audio_merge_locks_the_file_only_while_it_waits_or_runs` (`work.rs`), `a_subtitle_track_takes_no_second_sync_or_processing` (`core/tests/jobs.rs`), `an_added_audio_track_brings_the_action_too` (`power.rs`). Die Anzeige in Main steht in `docs/e2e-pending.md`.

---

## D168 – Rückmeldungen und Startstand im Fenster (Audit 2026-12-06, ta01 B4 und B6)

*2026-12-06*

**Kontext:** Eine Ablehnung von Cancel oder Retry eines Jobs (etwa „The job has finished already.“) landete in einem gemeinsamen `actionError` von `useJobs`. Main zeigte ihn nicht; der Untertitel-Tab und das Tools-Panel zeigten ihn später ohne Bezug, auch eine abgelehnte Tool-Installation im Untertitel-Tab und umgekehrt.

**Entscheidung (Rückmeldungen):**
- **Cancel und Retry eines Jobs:** Die Ablehnung erscheint als Toast mit Ton `warning` (bleibt bis zum Schließen, lässt sich kopieren). Das ist eine Ausnahme zu D33 („Fehler bleiben, wo sie entstehen“): Die Knöpfe stehen in der Jobleiste, in den Details, in der Gruppenansicht und im Tools-Panel, und keiner dieser Orte hat eine Fehlerzeile. Abgelehnte Server-Aktionen zeigen sich schon so. Einen Ton `error` gibt es nicht.
- **Getrennte Zustände dort, wo sie gelesen werden:** `toolError` (Installation und Update, Tools-Panel) und `retryError` (Retry mehrerer Jobs, Untertitel-Tab, D117) statt eines gemeinsamen `actionError`.
- Die Meldung baut `refusalOf` (`src/lib/backend.ts`) wie `unwrap`: die des Backends, oder „The request could not be sent: …“, wenn der Aufruf es nicht erreicht.

**Entscheidung (Startstand):**
- `useLibrary` und `useJobs` übernahmen die erste Antwort (`librarySnapshot`, `jobsSnapshot`) immer, auch wenn vorher schon ein Event mit neuerem Stand kam (ta01 B6 = ta06 B1). Dann zeigte das Fenster den älteren Stand bis zum nächsten Event. `useWork`, `usePower` und `useServers` verwarfen die Antwort in diesem Fall schon (`heard`).
- `followState` (`src/lib/follow-state.ts`) macht das für beide Hooks gleich: anmelden, Snapshot abfragen, eine Antwort nach einem Event verwerfen; die Rückgabe meldet ab. `useWork`, `usePower` und `useServers` bleiben, wie sie sind: Sie funktionieren, ein Umbau brächte nichts.
- `[HYPOTHESIS]` Ob Tauri ein Event wirklich vor der Antwort zustellt, ist nicht beobachtet; der Schutz kostet nichts.

**Tests:** `refusalOf` in `backend.test.ts`. Wo die Meldung erscheint, ist reine Oberfläche ohne Komponenten-Tests (ta09 B4) und steht in `docs/e2e-pending.md`. `follow-state.test.ts`: ein Event vor der Antwort bleibt (schlägt ohne `heard` fehl), ohne Event gilt die Antwort, Fehler werden gemeldet, nach dem Abmelden kommt nichts mehr an.

## D169 – Eine Staffel online suchen (UI-Audit 2026-12-06, P7a)

*2026-12-06*

**Kontext:** Online subtitles suchte nur für eine Datei oder einen Titel (D71). Für eine Staffel hieß das eine Suche je Folge, jede mit einer Anfrage aus dem Tageskontingent. `[VERIFIED]` am 2026-12-06 durch eine Suche des Nutzers („Gangs of London“, Series, Season 01, Episode leer): SubDL gibt dann Einzelfolgen (S01E01–E09) und Staffelpakete („Season 1“) zusammen zurück.

**Entscheidung:**
- **Eine Suche je Staffel:** `subdl_search_season(query, paths, refresh)`. Die Pfade müssen gelistete Folgen genau einer Staffel einer Serie sein (`subdl_season_reference`); Folgen ohne Folgennummer zählen nicht. Die Suche ist die der ersten Folge ohne Folgennummer, mit den Sprachen der Regeln aller Folgen (`seasonSearch`). Findet die TMDB-ID nichts, sucht sie wie bei einer Datei nach dem Namen, ebenfalls ohne Folge (`search_with`, gemeinsam mit `search_for`).
- **Abdeckung und Passung je Treffer vom Backend:** `covers` nennt die gelisteten Folgen, die ein Treffer abdeckt: eine Einzelfolge (auch eine Datei mit zwei Folgen, E03–E04), einen Bereich (`episode_from`–`episode_end`) oder ein Paket (`full_season`, oder Staffel ohne Folge); eine andere Staffel oder ein Treffer ohne Staffel deckt nichts ab. `fits_paths` sind die davon, deren Dateiname der Release-Name ist; `fits` ist gesetzt, wenn eine passt. Bei einer Suche für eine Datei bleiben beide leer.
- **Oberfläche:** In Main „Search subtitles online for this season“ im Menü des Staffelkopfs und „Search online“ in der Staffelansicht. Im Online-Reiter wählt ein Klick auf die Staffelzeile die Staffel und sucht (der Pfeil klappt weiter nur). Die Spalte „Episode“ zeigt zusätzlich „N listed“ bzw. „not listed“, der Filter heißt „Fits an episode“, „Same release“ in den Details nennt die passende Folge.
- **Übernehmen nur für eine Folge:** „Add to file“ und „Export…“ gehen an die eine gelistete Folge, die ein Treffer abdeckt. Deckt er keine oder mehrere ab, sind die Knöpfe gesperrt, der Grund steht im Tooltip und in den Details („It covers N listed episodes: choose one episode on the left to add it“). Ein Paket auf alle Folgen zu verteilen, folgt mit P7b.

**Tests:** `core/tests/subdl.rs`: `a_season_search_says_which_listed_episodes_each_result_covers_and_fits` (Einzelfolge, Bereich, Paket, „Season 1“ ohne Folge, Datei mit zwei Folgen, andere Staffel, ohne Staffel; Passung je Folge; Suche nach Namen ohne Folge, kein Dateiname in der Anfrage) und `a_season_reference_takes_listed_episodes_of_one_season` (Film, gemischte Auswahl, nicht gelistet). `subdl.test.ts`: Startsuche der Staffel, Ziel-Datei und Sperrgrund je Treffer, Spalten. Wie es in der laufenden App aussieht, steht in `docs/e2e-pending.md`.

**Nachtrag 2026-12-06 – Ein Paket auf die Staffel verteilen (UI-Audit P7b-1):**
- Ein Treffer, der in einer Staffelsuche mehrere gelistete Folgen abdeckt, hat statt „Add to file“ den Knopf „Add to N episodes…“ (Zeile und Details). Er lädt das Archiv einmal (`subdl_download` ohne Folge; es bleibt eine Stunde im Cache, D72) und öffnet den Dialog aus D60 mit den Untertiteln darin, jeder vorbelegt mit der Folge, die sein Name nennt (`match_episodes`), änderbar, Folgen, die gerade geschrieben werden, gesperrt. „Export…“ bleibt bei einem Paket gesperrt: Es nimmt eine Folge, dafür gibt es die Suche für diese Folge.
- **Übernehmen** nacheinander über `subdl_take` (`addToFile`) je Untertitel und Folge, mit Sprache von SubDL und Forced/HI aus den Schaltern des Treffers; der Name im Paket gewinnt wie bisher (D72). Eine Folge, die scheitert (etwa im Remux), wird ausgelassen, der Rest geht weiter. Fortschritt „Adding 3 of 8…“ in den Details und „3/8“ in der Zeile; „Cancel“ hält vor dem nächsten Untertitel an.
- **Commands statt Job**, wie D72: Die Zuordnung braucht den Dialog mitten im Ablauf, und es ist ein Download und N kurze Übernahmen. Folge: kein Eintrag in der Jobleiste; schließt man Muxo mittendrin, fehlt der Rest, halb geschrieben bleibt nichts (jede Übernahme ist für sich fertig).
- **Eine Meldung** statt einer je Folge (`packSummary`): „Added 8 subtitles to 8 episodes of Show · Season 1.“, mit „Left out: S01E03 (…)“ und „Stopped after …“ als Warnung, „Show in Main“ öffnet die Staffel in Main.
- **Tests:** `subdl.test.ts`: Sperrgründe für Add und Export eines Pakets, Übernahmen aus der Zuordnung, Text und Ton der Meldung. Das Backend ist unverändert (Laden aus dem Cache und Übernehmen sind in `core/tests/subdl.rs` getestet). Ablauf und Aussehen stehen in `docs/e2e-pending.md`.

**Nachtrag 2026-12-06 – Bester Einzeltreffer je Folge (UI-Audit P7b-2):**
- In einer Staffelsuche hat jede Sprachgruppe der Tabelle „Add to episodes…“. Der Dialog (`SeasonBestDialog`, aufgebaut wie D60) zeigt je gelisteter Folge ihre Einzeltreffer dieser Sprache (`covers` nur diese Folge), immer aus allen Treffern, auch wenn ein Filter aktiv ist.
- **Rangfolge** (`bestCandidates`): „Same release“ für diese Folge, dann ein voller Untertitel vor einem Forced, dann HI wie die Regeln es wollen, dann SubDLs Reihenfolge. Für HI bekommt `MissingLanguage` das Feld `sdh`: wahr, wenn nur ein SDH-Slot die Sprache will und kein Full-Slot; dann zuerst HI, sonst zuerst ohne HI (vom Nutzer gewählt, Variante B).
- **Vorauswahl** (`episodeChoices`): nur Folgen, denen die Sprache laut Regeln fehlt und die nicht gerade geschrieben werden; Folgen mit der Sprache stehen auf „— not added“ mit „Has … already“, lassen sich aber wählen.
- **Kontingent:** Jeder gewählte Treffer ist ein Download. Unten steht „N downloads · X left today“; mehr als übrig sperrt „Add“ mit Grund (`quotaBlocked`). Ohne Kontingent von SubDL steht nur die Zahl. Der Wert stammt vom letzten Lesen (Öffnen des Tabs, nach jedem Download) und kann veraltet sein; läuft das Limit doch aus, scheitern die übrigen Folgen mit SubDLs Meldung, und die Meldung fasst sie zusammen.
- **Übernehmen** (`addEach`): nacheinander wie ein Klick auf „Add to file“ der Zeile, aber ohne Toast je Folge; jede Zeile zeigt ihren Stand. Hat ein Archiv mehrere Untertitel und keiner trägt die Folge, wartet die Zeile auf „Pick file“ wie bisher, die Meldung nennt die Folge. Fortschritt über der Tabelle („Adding English subtitles: 3 of 8…“) mit „Cancel“ vor der nächsten Folge; währenddessen sind die Knöpfe der anderen Sprachen gesperrt. Commands wie D72.
- **Meldung** wie beim Paket, jetzt mit Folgen gleicher Ursache zusammengefasst und „Choose the subtitle in the details for …“.
- **Tests:** `library/subdl.rs` `a_missing_language_says_whether_only_sdh_is_wanted`; `subdl.test.ts`: Rangfolge mit und ohne SDH, Vorauswahl (fehlt, vorhanden, gesperrt), Kontingent, Zusammenfassen in der Meldung. Dialog und Ablauf stehen in `docs/e2e-pending.md`.

## D170 – CI auf Linux (ta09 B5)

*2026-12-07*

**Kontext:** Ohne CI wurden die Linux-Zweige (`cfg(unix)`, `cfg(not(windows))`, vor allem in `core/src/platform.rs`) nur bei gelegentlichen WSL-Läufen gebaut. `[VERIFIED]` `6e90d69` behob „clippy failed on Linux“ rund 29 Stunden nach dem Commit, der es auslöste; weitere Commits nennen ungebaute Linux-Zweige (Audit `audit/2026-12-06_ta09_testing.md`, B5).

**Entscheidung:** `.github/workflows/ci.yml`, bei jedem Push auf `main` und von Hand (`workflow_dispatch`), keine Pull Requests (AGENTS §4).
- Job `checks` auf `ubuntu-24.04`: Systembibliotheken (WebKitGTK für Tauri, ALSA für `cpal`, D-Bus für `keyring`, dazu `libxdo`, `libssl`, `librsvg2`), Node 24 mit `npm ci`, `npm run lint`, `npm test`, `npm run build` (mit Typecheck; erzeugt `dist/`, das Tauri beim Kompilieren verlangt), dann Rust `stable` mit `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --lib` und zuletzt `git diff --exit-code -- src/bindings.ts` (die Unit-Tests schreiben die Bindings; ein Unterschied heißt, sie wurden nicht neu erzeugt).
- Job `deny`: `cargo deny check` mit `deny.toml` (D21). Eigener Job, weil eine neue Sicherheitsmeldung ihn ohne eigene Änderung rot machen kann.
- Nicht in der CI: die Integrationstests in `core/tests/` (brauchen MKVToolNix, ffmpeg, alass, Muxos Python, LAPSE, mpv; seit dem Nachtrag unten laufen die mit MKVToolNix und ffmpeg), Windows (lokal geprüft, AGENTS §9) und `tauri build` mit Installer.
- Rust `stable` statt der lokalen Version: Ein neuer clippy-Lint zeigt sich in der CI zuerst; dann lokal `rustup update`.
- Nach dem Push wird der Lauf einmal geprüft (AGENTS §11).
- **Nachtrag 2026-12-08 (Integrationstests):** Neuer Job `integration` auf `ubuntu-24.04`, parallel zu `checks`: alle Dateien in `core/tests/` mit `cargo test -p muxo-core --test …`, außer einer Liste im Workflow mit Grund je Datei: `mpv_ipc` (mpv), `subtitle_process` (alass), `sync` (alass, Muxos Python, LAPSE), `tool_install` (lädt aus dem Internet, mpv, LAPSE). Ausschlussliste statt Positivliste: Eine neue Testdatei läuft automatisch mit und scheitert mit dem vorhandenen Hinweis, wenn ihr ein Tool fehlt. Die Tests finden die Programme über den PATH (`platform::find_tool`). Netz brauchen die übrigen nur auf 127.0.0.1 (eigene TCP- und SSH-Server im Test). MKVToolNix kommt aus dem eigenen Repository von `mkvtoolnix.download` (`noble`, signiert mit dem Schlüssel von dort), nicht aus Ubuntu: Ubuntus 82.0 liegt unter der Grenze 102.0, unter der Muxo selbst zum Update rät (`MKVTOOLNIX_SECURE_FROM`). Das Paket bringt `mkvextract` mit, damit läuft auch das Rücklesen des Zeichensatzes in `external.rs`. ffmpeg kommt aus Ubuntu (das, was ein Nutzer auf 24.04 hat); scheitert ein Test an dessen Version, ist das ein Befund zu Muxo unter Linux, kein Grund, den Test in der CI abzuschalten. Der Job gibt beide Versionen aus. Kein WebKit nötig: `muxo-core` hängt nicht von Tauri ab.

## D171 – Komponententests mit jsdom (ta09 B4)

*2026-12-07*

**Kontext:** Alle Frontend-Tests waren `*.test.ts` und liefen ohne DOM; Verhalten von Komponenten (Rückfragen, Dialoge, Tastatur) war nur von Hand oder per E2E prüfbar. `[VERIFIED]` Vier Fix-Commits begründen einen fehlenden Test genau damit (`a30f1a3`, `7c31db5`, `b9b46c0`, `44a710e`). Szenario aus dem Audit (`audit/2026-12-06_ta09_testing.md`, B4): Ein Refactoring nimmt die Rückfrage vor „Edit in place“ heraus, Typecheck, Lint und Tests bleiben grün, und ein Klick schreibt ohne Nachfrage in die Originaldatei.

**Entscheidung:**
- Vitest mit zwei Projekten in `vite.config.ts`: `logic` (`src/**/*.test.ts`, Node, wie bisher) und `dom` (`src/**/*.test.tsx`, jsdom, Setup `src/test/setup-dom.ts`). `npm test` startet beide; die vorhandenen Tests bleiben ohne DOM.
- jsdom statt happy-dom: Radix und Testing Library werden vor allem damit getestet; die ersten Tests brauchten keine Ergänzungen (kein `ResizeObserver`, kein `hasPointerCapture`). Kein `jest-dom`, die Tests prüfen mit normalem `expect`.
- Neue `devDependencies`, alle MIT und nicht in der ausgelieferten App: `@testing-library/react` 16.3, `@testing-library/dom` 10.4, `@testing-library/user-event` 14.6, `jsdom` 31.0.
- Bindings werden nur gemockt, wenn ein Test einen Command auslöst; Laden lassen sie sich in jsdom ohne Tauri.
- Erste Tests: `QuickEditButton` (`src/components/remux-status.test.tsx`) und `RemoveSubtitlesDialog` (`src/components/subtitles/remove-subtitles-dialog.test.tsx`). Gegenprobe: Ruft „Edit in place“ `onConfirm` direkt auf, schlagen vier der fünf QuickEdit-Tests fehl.
- Grenze: jsdom ist nicht WebView2. Layout, Fokus durch Zeiger (`a30f1a3`), Timing und Abläufe nur in der laufenden App (mpv, Fenster) bleiben Einträge in `docs/e2e-pending.md`.
- **Nachtrag 2026-12-07 (ta09 B3, Stapel 1):** `docs/e2e-pending.md` wird schrittweise ausgedünnt: Für jeden Eintrag werden die Schritte, die ein Komponententest prüfen kann, als Test geschrieben und dann aus dem Eintrag gestrichen; übrig bleibt nur, was jsdom nicht kann (echtes mpv, Ordnerdialog, Neustart, Layout, Fokus durch Zeiger). Stapel 1: `profiles-editor.test.tsx` (Text über den Bedingungen, `7c31db5`), `folder-sidebar.test.tsx` (letzten Favoriten entfernen, `44a710e`), `visual-sync-mode.test.tsx` (Regler behält den Wert beim Speichern, Pause, `b9b46c0`), `remux-status.test.tsx` (Grund „Nothing to change“, „Done · edited in place“, kein Cancel beim Schreiben) und `file-list-menu-dialogs.test.tsx` (`QuickEditDialog`, `RemoveFilesDialog`). Jeder neue Test schlug fehl, als der alte Fehler kurz wieder eingebaut war. Die Menüeinträge mit und ohne „…“ prüfte `file-list-menu.test.ts` schon. Der Eintrag zu D139 entfällt ganz, fünf weitere sind gekürzt; `setup-dom.ts` brauchte weiter keine Ergänzungen.
- **Nachtrag 2026-12-07 (ta09 B3, Stapel 2):** `profiles-editor.test.tsx` prüft jetzt auch die Verdrahtung des Profil-Editors, deren Logik `rule-draft.test.ts` schon prüfte: Klappen mit Zusammenfassung, bleibt zu nach Seitenwechsel und Umbenennen (der Mock für die geklappten Profile hält, was gespeichert wurde), „Collapse all“, Link auf ein zugeklapptes Profil, Tastatur am Pfeil (D79); ein Default je Liste, Default gesperrt bei abgeschaltetem Slot, „(off)“ in der Zusammenfassung (D139); Bedingungen öffnen, hinzufügen, Chip-Texte, Audio ohne Art, SDH bringt „no … Full“, offen nach Seitenwechsel (D137); Hinweis, Reset und Pfeiltasten bei „Tracks no slot takes“ (D138). Gegenproben: ohne `foldedRenamed`, mit ungesperrtem Default, mit Untertitel-Bedingung ohne Art und ohne Reset schlug je ein Test fehl. Die Einträge zu D79, D137, D138, D139 und dem D139-Nachtrag sind gekürzt.
- **Nachtrag 2026-12-07 (ta09 B3, Stapel 3):** Komponententests für kleine Dialoge und Ansichten: Countdown und Menü „nach den Jobs“ mit dem echten `usePower` gegen ein nachgebautes Backend (`power-countdown`, `remux-bar-after-jobs`, `settings/power-settings`), Suspend-Rückfrage (`server-menu`), `language-mapping-editor`, `about-settings`, Expand/Collapse all am echten `FileList` (`file-list-tree-menu`), `remux-command-dialog`, `apply-edits-dialog`. Geschrieben von sechs parallelen Agenten im Worktree; jede Gruppe mit Gegenproben (Fehler kurz eingebaut, Test schlug fehl), vier davon von Hand wiederholt. Keine Polyfills nötig: Radix-Menüs und -Dialoge laufen in jsdom. Zehn Einträge in `docs/e2e-pending.md` gekürzt; von der Suspend-Rückfrage bleibt nur als kurzer Rauchtest für die Verdrahtung in `App.tsx`.
- **Nachtrag 2026-12-07 (ta09 B3, Stapel 4):** Komponententests für die größeren Ansichten: `audio-sync/audio-sync-tab` (D150–D152; ganzer Tab mit gemockten Commands, Wellen und Diagramm durch Stubs ersetzt, weil jsdom kein Canvas und keinen `ResizeObserver` hat), `season-subtitles-dialog` (D60), `subtitles/assign-subtitles-dialog` und `subtitles/subtitles-view` (D116, mit dem echten `useSubtitleBatch`), `compare-cues-dialog` und `track-table-compare-cues` (D159, mit echtem `useJobs`), `bulk-editor` und `hooks/use-library-bulk` (D157, D163-Nachtrag, D164). Vorgehen wie Stapel 3. Der Eintrag „Bildrate im Bulk-Editor“ entfällt (Wert aus der Datei: `mkvmerge::tests`), neun weitere sind gekürzt. Offen: Der D157-Eintrag erwartet nach dem Setzen der Sprache einen Toast, `editTracks` zeigt ihn seit D128 nur bei ausgelassenen Folgen. Am selben Tag entschieden und eingebaut (D157-Nachtrag „Toast nach jeder Änderung“).

## D172 – Plattform-Modul als Ordner (ta06 B10)

*2026-12-08*

**Kontext:** `core/src/platform.rs` war von 696 Zeilen (22.11.) auf 2148 gewachsen: Programme starten, mpv-Kanal, Netzlaufwerke, Kind-Fenster, Energiezustände und die sieben `unsafe`-Stellen in einer Datei (Audit `audit/2026-12-06_ta06_code-architektur.md`, B10). Wer die Energiefunktionen ändert, las sich durch Fenster- und Pfadcode.

**Entscheidung:** `core/src/platform/` mit Unterdateien nach Thema; die Regel aus AGENTS §10 gilt für den Ordner.
- `mod.rs`: Tools finden, Daten- und Tool-Ordner, Quoting und Befehlszeile, Pfadvergleich, Nullgerät, Links, Dateimanager, Installationsweg.
- `process.rs`: Programme mit Zeitgrenze, abbrechbar, gekappt, zeilenweise, losgelöst (`spawn_detached`); Konsolenfenster.
- `mpv.rs`: mpvs Kanal (Pipe oder Socket), Befehle und Antworten, laufende Prozesse.
- `network.rs`: Netzlaufwerke (D58, D113), eine `unsafe`-Stelle.
- `window.rs`: Kind-Fenster für mpv (D109) und „on top“ (D135), drei `unsafe`-Stellen.
- `power.rs`: wach halten (D133), ausschalten und Angebote (D134), drei `unsafe`-Stellen.
- Die öffentliche API bleibt gleich (`pub use` je Unterdatei), kein Aufrufer ändert sich; die Unterdateien holen mit `use super::*` die Importe von `mod.rs`. Der Code ist nur verschoben, die `#[expect(unsafe_code, reason)]` sind wortgleich. Die Tests stehen bei ihrem Code (24, davon je System 21).
- Ältere Einträge hier nennen weiter `core/src/platform.rs`; gemeint ist jetzt der Ordner.

## D173 – Content Security Policy (ta08 B4)

*2026-12-08*

**Kontext:** `app.security.csp` war `null`. Heute rendert die Oberfläche nichts Fremdes als HTML, aber jeder der Commands (Papierkorb, Exporte, Ausschalten) ist aus der WebView aufrufbar. Eine künftige XSS-Lücke hätte ohne CSP freie Hand (Audit `audit/2026-12-06_ta08_security.md`, B4).

**Entscheidung:** CSP in `src-tauri/tauri.conf.json`, je Direktive:
- `default-src 'self'`, `script-src 'self'`, `font-src 'self'`.
- `style-src 'self' 'unsafe-inline'`: Radix (`react-remove-scroll-bar` über `react-style-singleton`) legt beim Öffnen von Menüs und Dialogen `<style>`-Tags an; dazu kommen `style`-Attribute aus React.
- `img-src 'self' data: https://image.tmdb.org`: TMDB-Poster und ein `data:image/svg+xml` im gebauten JS.
- `connect-src ipc: http://ipc.localhost`: Tauris IPC (Linux bzw. Windows).
- `object-src 'none'`, `base-uri 'none'`, `form-action 'none'`, `frame-ancestors 'none'`.
- `dangerousDisableAssetCspModification: ["style-src"]`: Tauri fügt sonst Nonces und Hashes in `style-src` ein, sobald `index.html` ein `<style>` enthält. Mit einer Nonce ignoriert der Browser `'unsafe-inline'`, und die Style-Tags von Radix würden still blockiert (Scroll-Sperre und Ausrichtung der Menüs fehlen). Heute hat `index.html` kein `<style>`, die Einstellung ist eine Sicherung für später. Schwächer wird die CSP dadurch nicht, weil `'unsafe-inline'` ohnehin gilt. `script-src` behält Tauris Hashes und Nonces.
- Kein `devCsp`: Im Desktop-Dev-Modus lädt die WebView `devUrl` direkt von Vite, Tauri setzt dort keinen Header (`tauri` 2.13, `protocol/tauri.rs`, Proxy nur mobil) `[INFERRED]`. Die CSP wirkt also nur im gebauten Programm; Probleme zeigen sich nicht in `npm run tauri dev`.

**Prüfung (2026-12-08, Windows, Debug-Build mit `tauri build --debug`, eigener Datenordner, CDP über `--remote-debugging-port`):**
- Header wie oben; Tauri hängt an `script-src` einen Hash an, `style-src` bleibt unverändert.
- Oberfläche startet, IPC über `http://ipc.localhost` (kein Rückfall auf `postMessage`), Radix-Menü öffnet mit seinem `<style>`-Tag, TMDB-Bild und `data:`-SVG laden.
- Blockiert: Bild von einem anderen Host, Inline-`<script>`, `setTimeout` mit String (`eval`).
- Nicht geprüft: Linux (WebKitGTK), ein offener Dialog (nur das Menü, beide nutzen dieselbe Scroll-Sperre), jeder Bildschirm einzeln. Dafür der Rundgang in `docs/e2e-pending.md`.

**Folgen:**
- Neue Quellen von außen (z. B. ein weiterer Bild-Host, Web-Fonts, ein Worker) brauchen einen Eintrag hier und in `tauri.conf.json`; sonst fehlen sie im gebauten Programm, im Dev-Modus aber nicht.
- `eval`, `new Function` und Inline-Skripte sind im gebauten Programm verboten.

## D174 – Audio Sync: Spuren mit anderem Tempo strecken (Wunsch des Nutzers, Plan 5)

*2026-12-08*

**Kontext:** Audio sync erkennt eine Spur mit anderem Tempo (`AlignVerdict::Tempo`, z. B. PAL 25 fps gegen 23,976 fps, D141), konnte sie aber nur verschieben: Sie lief dann auseinander. Plan 5 aus D141 streckt sie beim Schreiben. Plan 5a (dieser Eintrag) ist das Backend; 5b (Oberfläche) und 5c (gestreckt anhören und sehen) folgen als Nachträge.

**Entscheidungen des Nutzers:** Tonhöhe wählbar, Standard Resample; Format FLAC als Standard, AC-3 und Opus zur Wahl; Anhören und Wellen gestreckt gehören dazu.

**Entscheidung:**
- **Request:** `MergeRequest.speed: Option<SpeedChange>` mit `ratio` (wie `AlignResult.ratio`: so viel länger wird die Spur), `pitch` (`Resample` | `KeepPitch`) und `format` (`Flac` | `Ac3` | `Opus`). Ohne `speed` wird verschoben wie bisher; gespeicherte Jobs ohne das Feld lesen sich so. Erlaubt ist ein Faktor von 0,8 bis 1,25, nicht 1 (`check_speed`, auch schon beim Einreihen).
- **Exakter Faktor:** Liegt der Faktor bei zwei bekannten Bildraten (`drift::frame_rates_for`), nimmt das Backend deren exaktes Verhältnis (23,976 = 24000/1001, `exact_ratio`). Der gemessene Faktor ist nur nah dran; 0,00001 daneben sind am Ende eines Films von zwei Stunden 70 ms.
- **Ablauf** (`audio_merge::merge`): Erst schreibt ffmpeg die gewählte Spur gestreckt nach `<Ausgabeordner>/<Name>.muxo-<tag>.stretched.mka` (neben der Teil-Datei), dann nimmt mkvmerge diese Datei (Spur 0) mit dem gemessenen `--sync` statt der Originalspur. Die Zwischendatei geht in jedem Fall weg (Erfolg, Fehler, Abbruch; nach einem Absturz `recover_files`). Fortschritt: Strecken 0–80 % (`-progress`, Länge über ffprobe mal Faktor), mkvmerge 80–100 %. Meldung des Jobs „Stretching and adding the audio track to …“, Erfolgsmeldung mit „The track was stretched 25 → 23.976 fps (Resample, FLAC).“
- **Filter** (`stretch_filter`): zuerst `aresample=async=1:first_pts=0`, also dieselbe Zeitachse wie beim Messen (D141), dann:
  - Resample: `rubberband=tempo=1/r:pitch=1/r`.
  - Keep pitch: `rubberband=tempo=1/r:channels=together`.
  - Ohne `rubberband` im ffmpeg des Nutzers (`ffmpeg -filters`, `Stretcher::find`): Resample über `aresample=48000,asetrate=<gerundet>,aresample=48000`, Keep pitch über `atempo`; die Meldung nennt das.
- **Kodieren:** FLAC 24 Bit; AC-3 640 kbit/s (256 bei Mono und Stereo), höchstens 6 Kanäle (sonst Ablehnung mit „Choose FLAC or Opus“); Opus 96 kbit/s je Kanal, 5.1 und 7.1 über `channelmap` nur umbenannt (libopus nimmt die „side“-Formen nicht). Kanallayout, Samplerate, Sprache und Name der Spur bleiben.
- **Messung der Ketten** (2026-12-08, Klicks jede Minute in 20 min, Faktor 25025/24000, hochgerechnet auf 3 h; Ton mit Sinus, Störanteil THD+N):
  - `asetrate` gerundet: −8 ms (48 kHz) bzw. −75 ms (44,1 kHz) auf 3 h, weil `asetrate` nur ganze Raten nimmt. Ausgleich mit `atempo` dazu: −21 ms Versatz, 2,5 ms Streuung.
  - `rubberband` mit Tempo = Tonhöhe: 0,0 ms Drift bei beiden Raten, Versatz 0,04 ms; Klang wie Resampling (−76 bis −78 dB, 200 Hz bis 6 kHz).
  - `rubberband` nur Tempo: Klicks 0,07 ± 0,9 ms; der Störanteil bei Mischtönen (−17 bis −21 dB) ist der des Zeitstreckens überhaupt, `atempo` liegt gleichauf.
- **Keine neue Dependency:** Muxos ffmpeg (gyan.dev essentials) und das von Ubuntu haben `rubberband`, `atempo`, `flac`, `ac3`, `libopus`.

**Nicht gewählt:** `mkvmerge --sync` mit Faktor (`o/p`): verschiebt nur die Zeitstempel, die Samples bleiben gleich lang; `asetrate` als Standard (Drift über Spielfilmlänge); Ausgleich mit `atempo` (fester Versatz).

**Folgen:**
- Tests: Unit in `audio_merge.rs` (exakter Faktor, Bereich, AC-3-Kanäle, Filter je Tonhöhe und mit/ohne Rubber Band, Opus-Layout, Encoder-Argumente, Filterliste, Aufräumen nach Stopp, alte Requests, Meldung). Integration in `core/tests/audio_align.rs` mit `dub-pal.mkv`: gemessen, gestreckt geschrieben (Resample und Keep pitch mit FLAC, Resample mit AC-3 und Opus), dann die neue Spur gegen die der Referenz nachgemessen: `Constant`, ±20 ms um 0. Gegenprobe: nur verschoben bleibt es `Tempo`; ohne Strecken im Filter schlägt der Test fehl. Abbruch während ffmpeg und Strecken ohne ffmpeg lassen nichts liegen.
- Die Oberfläche schickt `speed` erst mit Plan 5b; bis dahin ändert sich für den Nutzer nichts.
- Die Testdatei ist 45 s Stereo; lange Dateien und 5.1 prüft der Handtest.

**Nachtrag 1 (2026-12-08, Plan 5b – Oberfläche):**
- **Messergebnis:** Bei anderem Tempo nimmt das Feld „Offset“ den gemessenen Versatz, solange gestreckt wird (`resultSummary(result, stretching)`); der Titel sagt z. B. „Runs at another speed (25 → 23.976 fps): stretched, +0.834 s“. Ein Faktor außerhalb von 0,8–1,25 wird nicht gestreckt; die Detailzeile sagt das.
- **Einzelansicht:** Unter „New track“ erscheint nach einer solchen Messung die Zeile „Speed“: Haken „Stretch 25 → 23.976 fps“ (Faktor, wenn die Bildraten fehlen), standardmäßig an; darunter „Resample | Keep pitch“ (Tooltip, wann was passt) und „Format“ (FLAC, AC-3, Opus). Haken aus: nur verschoben wie vorher, mit der Warnung „drift apart“, und das Feld nimmt den Versatz nicht. Die Zeile über den Wellen nennt das Strecken („stretched 25 → 23.976 fps, Resample, FLAC“).
- **Zustand:** Der Haken gilt je Folge (`PairState.stretchOff`), Tonhöhe und Format gelten für den ganzen Tab (`Shared.pitch`, `Shared.format`), in der Liste in der Leiste „New tracks“ unter „Stretch“, sobald eine Folge ein anderes Tempo hat. Nichts davon wird gespeichert.
- **Folgenliste:** `confidenceOf` bewertet ein anderes Tempo mit bekannten Bildraten wie einen festen Versatz, nur gegen die angepasste Gerade (`fitLine`): grün z. B. „97 % · 25 → 23.976“, dann von selbst angehakt. Ohne Bildraten bleibt es gelb „Other speed“. „Add tracks to N files“ schickt je Folge ihren eigenen gemessenen Faktor.
- **Abweichungen vom Plan:** Die Zeile „Speed“ steht im Abschnitt „New track“ bei „Save as“, nicht in der Leiste „Add track“ (dort ist kein Platz für drei Bedienelemente; die Leiste nennt das Strecken in ihrer Zusammenfassung). Tonhöhe und Format gelten für den Tab, nicht je Folge, wie in der Liste. Eine Folge mit anderem Faktor als die Mehrheit wird nicht eigens gelb markiert: Jede Folge wird mit ihrem eigenen Faktor gestreckt, und eine Folge ohne Bildraten bleibt ohnehin gelb.
- **Tests:** Logik in `audio-sync.test.ts` und `audio-batch.test.ts` (Übernahme, `speedOf`, Bereich, Grün/Gelb in der Liste, Haken aus); Komponente in `audio-sync-tab.test.tsx` (Zeile erscheint, „Add track“ schickt Resample/FLAC bzw. Keep pitch/Opus, ohne Haken kein `speed`, fester Versatz ohne Zeile, „Add tracks to 3 files“ je Folge). Gegenprobe: ohne `speed` im Request schlagen drei Komponententests fehl.

**Nachtrag 2 (2026-12-08, Plan 5c – gestreckt anhören und sehen):**
- **Anhören:** `AudioWish.ratio` (optional, fehlt bei alten Aufrufen) geht als `Mix.ratio` an den Mixer. `Mixer::render` liest die Spur zum Einmuxen dann an der Stelle `(Position − Versatz) / Faktor`, zwischen zwei Samples linear (`Mixer::stretched`); jede Stelle wird aus ganzen Frames neu berechnet, damit sich über einen Film nichts aufsummiert. Das klingt wie Resample; bei „Keep pitch“ stimmt das Timing, die Tonhöhe beim Anhören ist die von Resample. Ein Faktor außerhalb von `RATIO_RANGE` spielt die Spur, wie sie ist. Der Tab schickt den Faktor, solange gestreckt wird (`facts.speed`).
- **Wellen:** Die Spur zum Einmuxen liegt nicht mehr um `shiftMs` verschoben, sondern nach einer Lage `{shiftMs, ratio}` (`Placement` in `audio-view.ts`: eigene Zeit × Faktor + Versatz). Das gilt für Spitzen, Übersicht, Einsätze, Graufärbung und Untertitelzeilen; `otherRange` fragt die Spitzen für den gestreckten Bereich ab. Das Diagramm „Offset over time“ bleibt, wie es ist: Es zeigt die Messung.
- **Tests:** Unit in `sound.rs`: zwei Klicks im Abstand von 40 000 Frames bei 26/25 liegen gestreckt aufs Sample auf denen der Referenz, auch über die Grenzen von Stücken zu 333 Frames hinweg; Gegenprobe nur verschoben 1540 Frames daneben; ein Faktor außerhalb spielt ungestreckt. Integration in `core/tests/sound.rs` mit `dub-pal.mkv`: gestreckt abgespielt liegt die Spur am Anfang und am Ende 19 Samples (0,4 ms) neben der Referenz, ohne Drift; nur verschoben am Ende 912 Samples daneben. Frontend: `otherRange`, `placedAt`, `ownAt`, `wishOf` mit Faktor.

## D175 – Audio Sync: Messung links, Einstellungen rechts, Größen ziehbar (Wunsch des Nutzers)

**Kontext:** Die Einstellungen standen links in einer Spalte von 36 rem und mussten auch bei einem großen Fenster gescrollt werden; rechts stand nur das Versatz-Diagramm, darunter war die Fläche leer (D146-Nachtrag 2, D149). Der Nutzer hat aus mehreren Mockups (Leinwand „Audio sync – Layout-Varianten“) die Variante „B + Mittelweg“ gewählt. Ganz frei andockbare Bereiche (abdocken, verschieben) wurden verworfen: eine neue Bibliothek, jeder Bereich müsste in jeder Größe funktionieren, unter Wayland lassen sich eigene Fenster nicht platzieren; der Nutzen gegenüber ziehbaren Trennlinien ist klein.

**Entscheidung:**
- **Aufbau der Episode und der Einzelansicht:** Links stehen die Zeile mit dem Ergebnis der Messung, „Offset over time“ (klappt das Diagramm ein und aus), „Measure offset/again“, darunter das Diagramm und die Wellen-Leiste. Die Wellen nehmen die restliche Höhe (`WaveformDock fillHeight`; die Wellen sind mindestens 120 px hoch, die Untertitelzeilen kommen dazu). Titel und Erklärsatz stehen nur, solange es keine Messung gibt. Die Liste der Episoden bleibt, wie sie ist.
- **Rechts ein Einstellungsbereich:** „Files“ (Referenz und andere Fassung, klappbar; eingeklappt eine Zeile je Datei mit ihrer Spur), „Reset layout“, „New track“ und an seinem Fuß die Leiste um „Add track“ aus D149. Nur dieser Bereich scrollt, falls er nicht passt; der Fuß bleibt stehen. „Files“ bleibt offen, solange eine Datei fehlt oder nicht gelesen werden kann.
- **Ziehbare Trennlinien:** zwischen Diagramm und Wellen (Höhe des Diagramms 100–600 px, Standard 250) und zwischen links und den Einstellungen (Breite 320–640 px, Standard 400). Doppelklick setzt den Standard, „Reset layout“ alle vier Werte. Die Linien nehmen keinen Fokus: die Pfeiltasten gehören den Wellen (D147), und eine volle Bedienung per Tastatur wird nicht verlangt. Der Griff ist allgemein geworden (`src/components/ui/resize-handle.tsx`); die Ordner-Seitenleiste nutzt ihn mit Pfeiltasten wie bisher.
- **Gespeichert** werden Breite, Höhe und die beiden Klapp-Zustände in `AudioSyncLook` (D148: `settingsWidth`, `chartHeight`, `chartOpen`, `filesOpen`). Es ist JSON mit Standardwerten, deshalb ist keine Migration nötig; ein vorher gespeicherter Wert bekommt den Standard-Aufbau. `checked()` hält die Größen beim Laden und Speichern in den Grenzen.
- **Weggefallen:** die Knöpfe ±1/10/100 ms neben dem Versatz-Feld (die Wellen-Leiste hat dieselben, samt Tasten). Sprache und Name stehen in einer Zeile.
- **Schmales Fenster:** Ist der Tab schmaler als 64 rem, stehen die Einstellungen unter den Wellen, alles scrollt zusammen, die Trennlinien sind aus.

**Tests:** `core/tests/settings.rs` (Speichern und Laden der neuen Werte, Grenzen, ein alter Wert ohne sie bekommt die Standardwerte). Komponententests in `audio-sync-tab.test.tsx`: Files und Diagramm einklappen, speichern, „Reset layout“; Files bleibt offen ohne zweite Datei; die gespeicherten Größen gelten, Ziehen und Doppelklick speichern, die Linien nehmen keinen Fokus. Gegenprobe: Ohne die Regel „offen, solange eine Datei fehlt“ schlägt der Test fehl. Zeichnen der Wellen in wechselnder Höhe, Lage und Wayland prüft der e2e-Eintrag.

## D176 – Audio Sync: Aussehen der Wellen hinter „View“ (Wunsch des Nutzers)

**Kontext:** Die Wellen-Leiste hatte 15 Bedienelemente in drei Zeilen (D143, D145, D146, D148). Was die Wellen aussehen lässt (Höhe, Form, Sprache, die zwei Deckkräfte, gefüllt/Umriss), stand zwischen dem, was man beim Abgleichen ständig braucht. Der Nutzer wollte das Aussehen hinter einem Knopf, dessen Fenster beim Einstellen offen bleibt; was man oft wechselt, bleibt draußen (Mockup „Wellen-Leiste mit View-Knopf“ auf der Leinwand „Audio sync – Layout-Varianten“).

**Entscheidung:**
- **Unter den Wellen** steht „Position“ als Regler über die ganze Breite, darunter eine Zeile: Play, Loop, Hear, Ears, Other track, die Knöpfe ±1/10/100 mit dem Versatz, Zoom, „View“ und „Keys“. Ist der Platz knapp, bricht die Zeile um; das Grid ab 76 rem (D145) entfällt.
- **Hinter „View“** (Radix-Popover, öffnet nach oben, rechtsbündig): Height, Shape, Speech; die Deckkraft der Referenz und der anderen Fassung; „Other release“ gefüllt oder als Umriss; „Reset look“ setzt nur diese sechs Werte auf den Standard (Hear, Ears und das Layout bleiben). Das Fenster bleibt offen, solange darin etwas geändert wird, und schließt mit Esc, einem Klick daneben oder „View“. Gespeichert wird wie bisher in `AudioSyncLook` (D148), ohne neue Felder.
- **Tasten bei offenem „View“:** Die Tasten des Tabs (D147) gehen weiter, damit man beim Einstellen abspielen und pausieren kann. Das Fenster trägt `data-keeps-keys`, und `use-audio-sync-keys.ts` zählt ein so markiertes `role="dialog"` nicht als offenes Fenster. Ein fokussierter Regler oder Schalter im Fenster behält Leertaste und Pfeile wie überall (`usesKeys`). „Keys“, andere Dialoge und Menüs sperren die Tasten wie bisher; Zurück per Maus bleibt bei offenem Fenster gesperrt.

**Tests:** `waveform-dock.test.tsx`: Das Fenster bleibt nach Height, „Peaks“ und „Outline“ offen, alle drei werden gespeichert, Esc schließt es; „Reset look“ setzt genau die sechs Werte. `useAudioSyncKeys`: Leertaste spielt bei offenem „View“, nicht bei einem anderen Dialog. Gegenprobe: Ohne `:not([data-keeps-keys])` schlägt der Leertasten-Test fehl. Lage über den Wellen und Umbruch prüft der e2e-Eintrag.

## D177 – Hinweis auf eine neue Muxo-Version (Wunsch des Nutzers)

**Kontext:** Muxo erscheint als ZIP auf GitHub (`docs/releasing.md`). Wer es nutzt, erfährt bisher nur durch Nachsehen, dass es eine neue Version gibt. Der Nutzer wollte einen Hinweis in der App; ein Auto-Updater (Herunterladen und Austausch der exe) ist ein späterer, eigener Schritt.

**Entscheidung:**
- **Suche beim Start**, höchstens einmal in 24 Stunden, abschaltbar in Settings › About („Check for a new version at start“, Standard an). Das ist eine bewusste Ausnahme zu D67 („Muxo geht nicht von selbst ins Netz“), vom Nutzer so gewählt; der Hinweis der Einstellung sagt, dass GitHub dabei IP-Adresse und Muxo-Version sieht. Geht die Uhr zurück, sucht Muxo beim nächsten Start wieder.
- **Quelle:** `https://api.github.com/repos/gitrys/muxo/releases/latest` über den Transport des Tool-Installers (`HttpTransport`: nur HTTPS, Hosts aus `ALLOWED_HOSTS`, Redirects von Hand geprüft, D15). Entwürfe und Vorabversionen lässt GitHub dort weg, deshalb kommt der Hinweis erst nach dem Veröffentlichen. Gilt nur ein Tag `v` + Zahlen mit Punkten; verglichen wird mit `tools::is_newer`.
- **Hinweis:** Lief die Suche an diesem Start und ist die Version neuer, kommt eine Notice „Muxo X is available.“ mit „Release page“. Settings › About zeigt den Stand („Up to date · checked …“, „Muxo X is available.“, „Could not check: …“), „Check now“ sucht sofort. Ein Fehler beim Start bleibt still (Log und About), damit ein Rechner ohne Netz nicht bei jedem Start gewarnt wird.
- **Browser:** „Release page“ öffnet `https://github.com/gitrys/muxo/releases/tag/vX` mit `platform::open_web_page` (Windows `explorer.exe`, Linux `xdg-open`). Die Adresse baut Muxo aus der geprüften Version, nie aus der Antwort; `open_web_page` nimmt nur `https://` ohne Leerzeichen und Anführungszeichen. Es ist die einzige Seite, die Muxo selbst öffnet; die übrigen Adressen in About bleiben zum Kopieren.
- **Gespeichert** als ein JSON-Schlüssel `app_update` in den Einstellungen (Schalter, Zeitpunkt, gefundene Version, letzter Fehler), ohne Migration. Ändert sich der Schalter, während GitHub antwortet, bleibt der neue Stand.
- **Nicht umgesetzt:** Selbst-Update. Vorher bräuchte es eine Signatur, die die Herkunft prüft; SHA-256 aus demselben Release prüft nur die Vollständigkeit.

**Tests:** `core/src/app_update.rs` mit einem Test-Transport (Tag lesen, keine Version abgelehnt, nur höhere Version ist neuer, Adresse aus der Version, einmal am Tag und immer auf Knopfdruck, Fehler wird gemerkt und die gefundene Version bleibt); `platform` (nur `https://`); `core/tests/settings.rs` (Standard, Speichern und Laden); `use-app-update.test.tsx` (Notice nur, wenn die Suche jetzt lief und Neueres fand; Statuszeile); `about-settings.test.tsx` (Schalter, „Check now“, „Release page“, Fehler). Gegenprobe: Ohne die 24-Stunden-Grenze schlagen zwei Tests fehl. Browser öffnen und Hinweis beim Start prüft der e2e-Eintrag.

## D178 – Atmos und DTS:X über das Profil von ffprobe (Meldung des Nutzers)

**Kontext:** Eine WEB-DL-Spur E-AC-3 mit Atmos hieß in Muxo „English EAC3 5.1“ (alte App: „… Atmos“). mkvmerge meldet sie nur als „E-AC-3“; ffprobe nennt `profile: "Dolby Digital Plus + Dolby Atmos"`. Die in D24 angekündigte Erkennung fehlte.

**Entscheidung:**
- **Eigenes Feld:** `Track::audio_profile` hält das Profil der Audiospuren (`None`: nicht gefragt oder ohne Profil; ältere gespeicherte Ergebnisse lesen sich so, ohne Migration). `codec` bleibt mkvmerges Name, weil Remux, Quick-Edit, Audio-Merge und `edits.fits` ihn mit einem frischen `mkvmerge -J` vergleichen.
- **Format:** `Track::format()` hängt „ Atmos“ an, wenn das Profil Atmos nennt und der Codec nicht („E-AC-3 Atmos“), bzw. „ / DTS:X“ („DTS-HD Master Audio / DTS:X“); sonst der Codec. Damit greifen die vorhandenen Einträge der Codec-Liste („EAC3 Atmos“, „DTS-HD MA + DTS:X“). Das Format nutzen das Label in der Spurtabelle, `{codec}` im Namen, die Begründung, die Rangfolge auf einem Platz (`audio_score`: Atmos +50 wie TrueHD Atmos) und die gesehenen Werte (D46).
- **Abfrage:** Nur bei einer E-AC-3- oder DTS-Spur fragt die Analyse ffprobe nach `stream=index,codec_type,profile` (nur die Köpfe, rund 0,03 s je Datei); TrueHD Atmos meldet mkvmerge selbst. Ein Fehler wird geloggt, die Spur zeigt dann den mkvmerge-Codec wie vorher. Zuordnung über Index == Spur-ID wie beim Zählen der Untertitel.
- **Bestand:** Bereits analysierte Dateien bekommen das Profil nur per „Re-analyse“ (vom Nutzer so gewählt); Änderungen bleiben dabei, weil `codec` gleich bleibt.
- **Offen:** DTS:X ist nur mit einer angenommenen Antwort („DTS-HD MA + DTS:X“) getestet; eine echte Datei fehlt. Audio sync liest Spuren selbst mit mkvmerge und zeigt dort weiter „E-AC-3“.

**Tests:** `ffprobe` (aufgezeichnete Antwort einer Atmos-Datei, Zuordnung nur bei Audiospuren, nur E-AC-3 und DTS fragen), `mkvmerge` (Format ohne doppeltes „Atmos“, DTS:X, ohne Profil; altes JSON ohne Feld), `proposal` (Label und Name „EAC3 Atmos“, Atmos vor gleicher EAC3), `core/tests/analysis.rs` (echtes ffprobe an `edge/audio-codecs.mkv`: Profile gelesen, Format unverändert; ohne ffprobe leer), `track-table-type-detail.test.ts` (Tooltip nennt Profil). Gegenprobe: Ohne `format()` im Label kommt „EAC3“ statt „EAC3 Atmos“. Echte Atmos-Dateien kann ffmpeg nicht erzeugen; das prüft der e2e-Eintrag.

## D179 – Region im Spurnamen nur, wenn nötig (Wunsch des Nutzers)

*2026-12-08*

**Kontext:** `{language}` hängte nach D24 alles nach dem ersten Bindestrich in Klammern an: `en-US` wurde zu „Full English (US)“. Der Nutzer wollte „Full English“, ohne die Unterscheidungen zu verlieren, die zählen (`zh-Hans`/`zh-Hant`, zwei Regionen derselben Sprache).

**Entscheidung:**
- **Regel:** Eine Schrift (4 Buchstaben, `Hant`) bleibt immer. Eine Region (2 Buchstaben oder 3 Ziffern vor einem Singleton, `US`, `419`) fällt im Namen weg, außer die Datei hat unter Spuren derselben Art (Video, Audio, Untertitel) dieselbe Sprache in einer anderen Region; dann zeigen alle Spuren dieser Sprache und Art ihre Region. Spuren ohne Region zählen nicht (`pt-BR` neben `pt` heißt „Portuguese“). Es zählt die Sprache, die gilt (von Hand, Zuordnung D158, Korrektur D25); ein eingetippter Name gewinnt.
- **Einstellungen** in den Namensregeln, Bereich „Language in names“: Schalter `regionsOnlyWhenNeeded` (Standard an, auch für gespeicherte Regeln über `serde(default)`, ohne Migration) und Liste `regionsAlways` („Always show the region for“, ab Werk leer; jeder Code mit Region, einmal, geprüft in `RuleSet::checked`). Die Sprachcodes in den Dateien ändern sich nicht, nur die Namen.
- **Vorschau „In your files“:** Aufgeklappt fragt der Editor `preview_language_names(naming)`: jeder Code mit Region oder Schrift aus den analysierten Dateien der Liste, mit Name, Grund, Zahl der Dateien und der Dateien, in denen die Region wegen einer zweiten bleibt. Gelesen aus den vorhandenen Vorschlägen, ohne neue Tabelle; entfernte Dateien zählen nicht (anders als D46).
- **Grenzen:** Die Namen entstehen vor der Entscheidung über Behalten; eine Spur, die das Profil entfernt, zählt für die Region mit. Die Regel gilt je Datei, Episoden einer Serie können verschieden heißen. Die Duplikaterkennung (D25) vergleicht weiter Name und vollständigen Code, kürzere Namen entfernen also keine Spur.

**Tests:** `language` (Region erkennen und entfernen, Name ohne Region mit Schrift), `rules` (alte Regeln ohne Felder, Prüfung der Liste, `shows_region`), `proposal` (zwei Regionen nur bei gleicher Art, `pt` ohne Region, Ausnahme, Schalter aus, von Hand gesetzte Sprache, Vorschau der Codes), `core/tests/proposal.rs` an `edge/language-variants.mkv` (Standard, Ausnahme `pt-BR`, Schalter aus), `language-in-names.test.tsx` (Schalter, Reset, Ausnahme, Vorschau erst beim Aufklappen, leerer Zustand). Gegenprobe: Mit dem Schalter aus kommen die Namen von vorher.

## D180 – Ein Slot mit Enabled schaltet seine Spuren ein (Meldung des Nutzers)

*2026-12-08*

> **Nachtrag D183 (2026-12-10):** Gilt weiter; Disable und das Abschalten durch Slot oder Bedingung gibt es nicht mehr, `enabled_by_rules` prüft nur noch Wert des Nutzers, Datei und Slot.

- **Anlass:** In „The Mosquito Bowl“ (MP4 von einem Streaming-Release) blieb die deutsche Tonspur auf dem Slot `de` mit Haken bei Enabled abgeschaltet. Die MP4 schaltet je Art nur die erste Spur ein (`mkvmerge -J`: alle anderen `enabled_track: false`); in MP4 heißt das eher „nicht die Spur, die von selbst startet“, VLC zeigt sie trotzdem. Muxo übernahm das, weil Enabled nach Regel nur bei Disable unter „Tracks no slot takes“ einschaltete (D138). Der Nutzer las den Haken am Slot als „an“.
- **Entscheidung:** Nimmt ein Slot eine Audio- oder Untertitelspur und hat die Datei sie abgeschaltet, wird sie eingeschaltet, bei Remove, Keep und Disable: „Switched on: slot N of <Profil> (<Slot>) is enabled“ (Link zum Profil). Reihenfolge in `enabled_by_rules`: Wert des Nutzers, dann Abschalten durch Slot oder Bedingung (D139), dann der Slot, dann wie bisher bei Disable alle übrigen behaltenen Spuren. Spuren ohne Slot bei Keep, Video, andere Spuren und Dateien ohne Profil behalten den Wert der Datei.
- **Folgen:** Dateien mit abgeschalteten Spuren auf Slots zeigen eine Änderung mehr (Enabled an); bei MKV geht sie per Quick-Edit. Die Hinweise unter „Audio, in this order“ und „Subtitles, in this order“ nennen es. Tests: `a_slot_track_the_file_switched_off_plays_again` (Remove, Keep, Disable) und `a_subtitle_on_an_enabled_slot_the_file_switched_off_plays_again` schlagen ohne die Änderung fehl; `a_track_no_slot_takes_keeps_the_files_flag_with_keep` und `a_switched_off_slot_or_the_user_keeps_a_track_off` sichern die Grenzen.

## D181 – „Best only“: nur die beste Kopie eines Tons je Audio-Slot (Wunsch des Nutzers)

*2026-12-09*

- **Anlass:** Remuxe von Blu-rays haben neben DTS-HD MA bzw. DTS eine AC3-Spur derselben Sprache („The Odyssey“: „BTM DTS-HD Master“ und „BTM DD 5.1“ in Englisch, „BTM DTS 5.1“ und „BTM DD 5.1“ in Deutsch), Streaming-Releases neben E-AC-3 Atmos eine E-AC-3-Spur ohne („The Mosquito Bowl“). Die AC3-Spur ist für Geräte ohne DTS; der Nutzer braucht sie nicht. Ein Audio-Slot nahm bisher alle Spuren seiner Sprache.
- **Entscheidung:**
  - **Einstellung:** `AudioSlot.best_only` („Best only“ im Slot, rechts neben Default), Standard aus; gespeicherte Regeln ohne das Feld lesen sich als aus (serde-Standard, keine Migration).
  - **Wer verglichen wird:** Hauptton desselben Slots, den die Regeln behalten; Commentary und SDH (Audiodeskription, D98) nie, von Hand behaltene nie, abgeschaltete nur untereinander (wie D139 bei Untertiteln). Nur Spuren mit gleichem Titel ohne Format- und Kanalwörter (`sound_title`: DD, DDP, DTS, DTS-HD, MA, Master, Audio, Atmos, AC3, TrueHD, FLAC, 5.1, 640kbps …): „BTM DD 5.1“ und „BTM DTS-HD Master“ sind beide „btm“, „Kinosynchro DTS“ und „TV-Synchro AC3“ bleiben getrennt. „ES“ bleibt ein Wort (Spanisch aus Spanien neben Latein­amerika).
  - **Wer gewinnt** (`better_copy`): mindestens gleich gutes Format (`audio_quality`: verlustfrei – TrueHD, DTS-HD MA, FLAC, PCM, ALAC –, dann Atmos oder DTS:X, dann DTS-HD HRA, DTS, E-AC-3, AC-3, AAC/Opus/Vorbis, MP3/MP2) und mindestens so viele Kanäle; Stereo und Mono weichen nur einer Spur mit gleich vielen Kanälen (eine 2.0-Spur neben 5.1 kann die Original-Abmischung sein). Bei gleichem Format und gleichen Kanälen bleibt die erste in der Datei. Ohne Kanalzahl wird nicht verglichen.
  - **Grund:** „Removed: track 1 (DTS-HD Master Audio, 6 channels) is a better copy of the same sound; slot 1 of English original (audio en) keeps the best only“, Link zum Profil. Der Schutz „nie alle Tonspuren entfernen“ gilt weiter.
- **Nicht gewählt:** Bitrate als Kriterium (mkvmerge liefert sie nicht verlässlich); eine eigene Reihenfolge der Codecs wie bei den Untertitel-Formaten (D45) – die Stufen sind fest, eine Liste kann folgen; `audio_score` (Reihenfolge im Slot) bleibt unverändert.
- **Folgen:** Tests in `proposal.rs` (beide Fälle, Stereo neben Surround, Titel, Gleichstand und Commentary, von Hand, `sound_title`; die fünf Regel-Tests schlagen ohne den Schritt fehl), `rules.rs` (`best_only_is_off_unless_stored_on`), `profiles-editor.test.tsx`; die Anzeige prüft der Eintrag in `docs/e2e-pending.md`.

## D182 – Forced auf Video und Ton aus der Quelle wird abgeschaltet (Meldung des Nutzers)

*2026-12-10*

- **Anlass:** In „The Odyssey“ (Blu-ray-Remux) haben Video und englischer Hauptton Forced an (`mkvmerge -J` der Quelle). Der Vorschlag schaltet es seit MVP 3a ab („Forced applies to subtitles only“), aber Remux und Quick-Edit schrieben Forced nur für Untertitel (`TrackFlag::applies`, D89). mkvmerge übernahm es also aus der Quelle, und die Tabelle zeigte es nicht, weil Ton und Video keinen Forced-Knopf haben. Auch die Prüfung nach dem Remux (D131) sah nur die Flags der Art.
- **Entscheidung:** `TrackFlag::written(track)`: Geschrieben wird ein Flag, wenn es zur Art gehört oder in der Datei gesetzt ist. Remux, Quick-Edit, `writes_change` bzw. `TrackChanges.flags` und die Prüfung nach dem Remux nutzen diese eine Regel. `applies` und `TRACK_FLAGS` (Knöpfe je Art) bleiben unverändert; Ton und Video bekommen keinen Forced-Knopf.
- **Folgen:** Eine Datei mit Forced auf Ton oder Video hat jetzt eine Änderung („Forced off“ im Why, als Änderung markiert) und lässt sich per Quick-Edit reparieren; schon so geremuxte Dateien zeigen sie nach dem Neuanalysieren. Ohne Profil (`automatic` aus) bleibt der Wert der Datei, wie vorher. Tests: `forced_on_video_or_audio_in_the_source_is_switched_off` (`core/tests/remux.rs`, mit der Prüfung nach dem Remux), `quick_edit_switches_off_forced_on_video_and_audio` (`core/tests/quick_edit.rs`); beide schlagen ohne die Änderung fehl. `assert_matches` prüft Forced jetzt bei jeder Art. Unit-Test `forced_on_video_or_audio_in_the_file_is_a_change_that_is_written`.

## D183 – Muxo schaltet keine Spuren mehr nach Regel ab; ein abgeschalteter Slot nimmt keine Spuren (Wunsch des Nutzers)

*2026-12-10*

- **Anlass:** Player blenden abgeschaltete Spuren nicht aus (D138, „Geprüft“): Jellyfin (ffprobe), Kodi und mpv zeigen sie wie eingeschaltete. „Disable“ wirkte damit wie „Keep“; wer eine saubere Datei will, muss entfernen. Der Nutzer wollte Disable ausbauen und wählte für den Schalter je Slot „Slot ignorieren“ (Variante A im Chat).
- **Entscheidung:**
  - **Regeln:** `Unlisted` hat nur noch `Keep` und `Remove`. `WhenMet` und das Feld `whenMet` je Slot sind weg; eine erfüllte Bedingung entfernt immer (wie D137). Gespeicherte Regeln werden beim Laden umgewandelt (`rules::migrate_disable` in `migrate_stored`): `unlisted: "disable"` → `"remove"`, `whenMet` fällt weg, ein `"disable"` dort entfernt also künftig.
  - **Abgeschalteter Slot:** Das Feld bleibt `enabled`, der Haken heißt im Editor „Active“. Aus: Der Slot nimmt keine Spuren. Ein späterer Slot, der an ist, kann sie nehmen; sonst zählen sie wie Spuren, die kein Slot nimmt: bei Remove „Removed: slot N of <Profil> (<Slot>) is switched off“, bei Keep „Kept: slot N of <Profil> (<Slot>) is switched off, but unlisted tracks are not removed“ (Link zum Profil). Er ist nie der Default-Slot (wie D139). Bei Remove zählen seine Spuren nicht für Bedingungen, weil sie gehen; bei Keep zählen sie wie andere behaltene Spuren.
  - **Enabled nach Regel:** Muxo schaltet nach Regel nichts mehr ab. `enabled_by_rules`: Wert des Nutzers, sonst bleibt eine eingeschaltete Spur an, sonst schaltet ein Slot, der sie nimmt, sie ein (D180), sonst bleibt der Wert der Datei. Der Schutz „otherwise no audio track would play“ entfällt; der Schutz „nie alle Tonspuren entfernen“ bleibt und nennt einen abgeschalteten Slot, wenn er die Spur genommen hätte.
  - **Doppelte und Best only:** Die eigene Gruppe für abgeschaltete Spuren (D139-Nachtrag, D181) entfällt; Spuren, die die Datei oder der Nutzer abgeschaltet hat, werden mit den übrigen verglichen.
  - **Editor:** „Tracks no slot takes“: Keep · Remove. Haken „Active“ mit Tooltip „Off: the slot takes no tracks; they count as tracks no slot takes“; kein „If one is kept“ mehr; der Satz über den Bedingungen eines abgeschalteten Slots sagt, dass sie nichts ändern. Die blasse Anzeige bleibt (D139-Nachtrag), der Name für Screenreader endet auf „(off)“.
- **Nicht gewählt:** Variante B, abgeschaltete Slots löschen und den Schalter entfernen: Der Nutzer behält die Slots, um sie wieder einzuschalten.
- **Folgen:** Bei Remove werden Spuren auf abgeschalteten Slots jetzt entfernt statt abgeschaltet. Schon geremuxte Dateien mit abgeschalteten Spuren auf solchen Slots zeigen nach dem Neuanalysieren den Vorschlag, sie zu entfernen; das geht nur per Remux, nicht per Quick-Edit. Tests: `rules.rs` (`rules_that_switched_tracks_off_now_remove_them`, `slots_are_on_unless_stored_otherwise`), `proposal.rs` (`the_rules_never_switch_a_track_off`, `a_switched_off_slot_takes_no_tracks_and_says_so`, `a_later_slot_takes_what_a_switched_off_slot_would`, `a_switched_off_default_slot_gives_no_default`, `switching_off_every_audio_slot_still_leaves_one_track`, `a_switched_off_slot_does_not_count_for_a_condition`; D180-Tests nur noch mit Remove und Keep), `profiles-editor.test.tsx`, `rule-draft.test.ts`; den Editor prüft der Eintrag in `docs/e2e-pending.md`.

## D184 – Eigene Reihenfolge der Audioformate für „Best only“ (Wunsch des Nutzers)

*2026-12-10*

- **Anlass:** „Best only“ (D181) verglich Formate nach festen Stufen im Code (`audio_quality`); der Nutzer wollte die Reihenfolge selbst sortieren, wie die Untertitel-Formate (D45). D181 hatte das als mögliche Folge genannt.
- **Entscheidung:**
  - **Liste:** `RuleSet.audio_formats`, das beste Format oben, mit den Namen von `Track::format` (mkvmerges Codec, mit „ Atmos“ bzw. „ / DTS:X“ aus dem Audio-Profil; dieselben Namen wie in „Codec names“). Vorgabe in der Reihenfolge von D181: TrueHD Atmos, DTS-HD Master Audio / DTS:X, TrueHD, DTS-HD Master Audio, FLAC, PCM, ALAC, E-AC-3 Atmos, DTS-HD High Resolution Audio, DTS-ES, DTS, E-AC-3, AC-3, AAC, Opus, Vorbis, MP3, MP2. Gespeicherte Regeln ohne das Feld bekommen die Vorgabe (`serde(default)` am `RuleSet`, keine Migration). Beim Speichern: Ränder weg, leere Zeile abgelehnt („Audio formats: …“), doppelte (ohne Groß/Klein) einmal.
  - **Vergleich** (`better_copy`): der Rang in der Liste (`RuleSet::audio_rank`, Groß/Klein egal) statt `audio_quality`; die übrigen Regeln aus D181 bleiben (Kanäle, Stereo neben 5.1, gleiches Format → erste in der Datei). Gleich gut gibt es nicht mehr: TrueHD vor FLAC entscheidet jetzt die Liste, vorher die Datei.
  - **Nicht gelistet:** Ein Format, das die Liste nicht hat, wird nie entfernt und entfernt nichts. Anders als bei den Untertitel-Formaten (D45), wo Nicht-Gelistetes nach unten rutscht: sonst verlöre ein unbekanntes verlustfreies Format gegen AC-3.
  - **Editor:** Settings › Rules › „Duplicates and dubs“ (vorher „Subtitle removal“; die Seite enthält jetzt auch Audio) bekommt den Abschnitt „Audio formats“: Rang, Format, hoch/runter, entfernen, „Add format“, „Reset“ (`RankedList`, neu, eine Spalte mit `ItemActions`). Daneben „Seen, not ranked“ (`SeenWithoutName` mit Titel und Tooltip als Parameter): Audio-Codecs aus analysierten Dateien, die die Liste nicht hat, mit „+“ (Atmos und DTS:X stehen dort nicht einzeln, D46 merkt nur den Codec). Die Seite zählt die Liste zu ihren Änderungen (`partOf`). Der Hinweis über den Audio-Slots und der Tooltip von „Best only“ verweisen auf die Liste.
- **Nicht gewählt:** Gemeinsame Ränge wie bei den Untertitel-Formaten (mehrere Codecs, ein Format): bei Audio gibt es keine Formatnamen zu teilen. Die Liste je Profil oder Slot: eine Rangfolge der Formate hängt nicht vom Film ab.
- **Folgen:** Tests: `rules.rs` (`audio_formats_take_the_default_order_and_are_checked`), `proposal.rs` (`best_only_follows_the_users_order_of_audio_formats` schlägt ohne den Schritt fehl, `best_only_leaves_a_format_the_list_does_not_hold`; die D181-Tests laufen mit der Vorgabe unverändert), `duplicates-editor.test.tsx` (hoch, runter, entfernen, hinzufügen, Reset, „+“), `rule-draft.test.ts` (Seite gilt als geändert); das Layout prüft der Eintrag in `docs/e2e-pending.md`.

## D185 – Unsicheren TMDB-Treffer bestätigen (Wunsch des Nutzers)

*2026-12-10*

- **Anlass:** Ein unsicherer TMDB-Treffer (D29) zeigte das gelbe „TMDB uncertain“, bis der Nutzer über „Change…“ einen Treffer wählte. War der Treffer schon richtig, gab es keinen Weg, die Warnung loszuwerden, ohne denselben Treffer erneut zu suchen.
- **Entscheidung:**
  - **Speichern:** Bestätigen übernimmt die gespeicherte Antwort mit `uncertain = false` und `by_hand = true` (`Library::confirm_tmdb`), wie ein von Hand gewählter Treffer. Kein neues Feld, keine Migration, kein Aufruf bei TMDB; die Antwort liegt wie bisher in `library_files.tmdb` bzw. `series_tmdb` und übersteht den Neustart. Die Begründung heißt danach „TMDB: Titel (Jahr)“, die Datei verlässt „Needs review“, und die Zeile im Dialog zeigt „chosen by you“.
  - **Folgen einer Serie:** Bestätigt wird der Treffer der Serie, er gilt damit für alle Folgen; jede Serie einmal, auch bei mehreren markierten Folgen.
  - **Rückgängig:** „Look up again“ verwirft die Bestätigung wie jede Wahl von Hand; „Change…“ ersetzt sie. Eine spätere automatische Antwort ersetzt sie nicht.
  - **Oberfläche:** Im Rechtsklick-Menü der Dateiliste „Confirm TMDB match (N)“ unter „Original language…“, nur wenn mindestens eine markierte Datei einen unsicheren Treffer hat (`facts.tmdbUncertain` aus dem Backend), und nur für diese Dateien. In den Details steht hinter der gelben Herkunft der Sprache ein Knopf „Confirm“ mit Häkchen. Command `confirm_tmdb_matches(paths)`; alle Pfade werden geprüft, bevor sich etwas ändert.
- **Nicht gewählt:** Ein eigenes Feld „bestätigt“ neben `by_hand`: es hätte dasselbe bedeutet (der Nutzer hat den Treffer festgelegt) und eine zweite Regel für den automatischen Abgleich gebraucht.
- **Folgen:** Tests: `tmdb_library.rs` (`a_confirmed_match_is_no_longer_uncertain_until_looked_up_again`: Serie für alle Folgen, unbekannter Pfad ändert nichts, Neustart, „Look up again“), `file-list-menu.test.ts` (Eintrag nur bei unsicheren Treffern, wirkt auf diese), `original-language-source.test.tsx` (Knopf nur bei unsicherem Treffer). Das Layout prüft der Eintrag in `docs/e2e-pending.md`.

## D186 – Manueller Sync: kein fremder Film im Editor, Play in „Shift“, Schritte ohne Drift (Wunsch des Nutzers)

*2026-12-10*

- **Anlass:** Drei Beobachtungen des Nutzers im Timing-Tab. (1) Nach Film A zeigte der Editor von Film B in „Shift“ das Bild von Film A. (2) „Shift“ hatte keinen Knopf, um die Verschiebung abspielend zu prüfen. (3) In Visual sync ergab „+1 s“ nach „Go to line“ +1.002, zehnmal „−0.1 s“ −0.849, und jedes Play/Pause schob die eingestellte Zeit weiter.
- **Ursachen:**
  - (1) Wer den Timing-Tab verlässt, pausiert das eingebettete mpv nur (D109). Der Editor der nächsten Datei zeigte das Kind-Fenster wieder, mit dem pausierten mpv des vorigen Films darin.
  - (3) Die Schritte ±1 s/±0,1 s waren relative Sprünge in mpv, und die Szene übernahm danach mpvs `time-pos`, also die Zeit eines Bildes. `step` las dabei schon die erste geänderte Zahl, die noch vom Weg dorthin stammen kann. Pause in „Play … and back“ übernahm mpvs Stelle als neue Zeit der Szene (D106).
- **Entscheidung:**
  - **Fremder Film:** `mpv_close_other_video(path)` schließt das eingebettete mpv, wenn es ein anderes Video zeigt (`Shown::embedded_with_other_video`, Pfadvergleich wie `play_at`), und wartet, bis es weg ist. `MpvEditorArea` (neues Prop `video`) ruft es auf, bevor der Platz sich zeigt, und bei jedem Wechsel der Datei. Danach ist der Platz schwarz, bis „Show in mpv“ oder „Go to line“ die neue Datei öffnet. Ein mpv im eigenen Fenster bleibt offen, es steht sichtbar daneben. Dieselbe Datei mit einer anderen Untertitelspur schließt es nicht.
  - **Play/Pause in „Shift“:** Das erste Play wirkt wie „Show in mpv“ (2 s vor der mittleren Zeile, verschoben). Danach spielt Play dort weiter, wo mpv steht, und Pause hält es dort an (`mpv_position` und `mpv_show_at`, kein neuer Command). Wer in mpv selbst pausiert, sieht weiter „Pause“; ein Klick hält dann nur an.
  - **Schritte:** ±1 s und ±0,1 s rechnet Muxo von der Zeit der Szene aus (`steppedPos`), mpv springt absolut und bildgenau dorthin, die Szene behält die gerechnete Zeit. Bildschritte bleiben mpvs `frame-step`; `step` gibt die Stelle erst zurück, wenn sie zweimal gleich gelesen wurde. Steht mpv nicht auf der Szene (nach einer Pause), springt es vor dem Bildschritt dorthin.
  - **Pause in „Play … and back“** (ändert D106): mpv hält an, wo es steht, die Szene behält ihre Zeit, das nächste Play beginnt wieder dort.
  - **„Set A here“:** Steht mpv höchstens 50 ms (etwa ein Bild) neben der Zeit der Szene, gilt die Zeit der Szene, sonst mpvs Stelle (`setPos`). So bleibt eine beim Abspielen gefundene Stelle setzbar.
- **Nicht gewählt:** Den neuen Film beim Öffnen des Editors gleich pausiert in mpv laden: startet mpv ungefragt, auch für Dateien im Netz. Ein eigener Pause-Command für „Shift“: `mpv_show_at` an mpvs Stelle tut dasselbe.
- **Folgen:** Tests: `shown_tests` (`core/src/preview.rs`), `mpv-editor-area.test.tsx` (Schließen vor dem Anzeigen, erneut bei anderer Datei), `manual-sync-panel.test.tsx` (Play/Pause), `visual-sync-mode.test.tsx` (Schritte addieren genau, Play/Pause ändert die Zeit nicht, „Set A here“), `visual-sync.test.ts` (`steppedPos`, `setPos`). Das Warten auf eine stehende Stelle in `step` prüft `the_controlled_mpv_stands_still_steps_and_reloads_its_subtitle` (`core/tests/mpv_ipc.rs`, braucht mpv). Das Bild im Kind-Fenster nur in der App: Eintrag in `docs/e2e-pending.md`.

## D187 – Online-Untertitel über OpenSubtitles, Teil A: Key, Hash, Suche, Cache, Umschalter (Wunsch des Nutzers)

*2026-12-10*

- **Anlass:** Der Nutzer will OpenSubtitles als zweite Quelle neben SubDL (D71–D73). Entscheidungen des Nutzers: eigener API-Key jedes Nutzers (kein in Muxo eingebauter, er stünde im öffentlichen Repo), optionaler Login, der Hash des Videos wird mitgeschickt, mit Schalter in den Settings; im Tab ein Umschalter SubDL / OpenSubtitles, per Setting später auch beide zusammen. Eigene Cache-Tabelle freigegeben. Drei Teile: **A** (dieser) Key, Hash, Suche, Cache, Umschalter; **B** Login, Download mit „Add to file“ / „Save only“, Kontingent; **C** beide Quellen in einer Liste.
- **API** (REST v1, `https://api.opensubtitles.com/api/v1`): Key im Header `Api-Key`, nie in der URL; User-Agent `Muxo v<Version>`, wie OpenSubtitles es verlangt. `GET /subtitles` mit den Parametern **alphabetisch sortiert** und Leerzeichen als `+` (sonst leitet OpenSubtitles um); Titel und Sprachen klein. Film: `tmdb_id`/`imdb_id` (nur Ziffern, ohne `tt` und führende Nullen), `type=movie`; Serie: `parent_tmdb_id`/`parent_imdb_id`, `season_number`, `episode_number`, `type=episode` (die TMDB-ID einer Folge in Muxo ist die der Serie). Sprachen aus den Regeln wie bei SubDL (zwei Buchstaben), `PT` und `ZH` als `pt-br,pt-pt` bzw. `zh-cn,zh-tw`. Bis zu **3 Seiten** (SubDL 5): OpenSubtitles schickt mehr je Seite und erlaubt wenige Anfragen pro Sekunde. Ein Treffer auf zwei Seiten zählt einmal. `[UNKNOWN]` gegen die echte API: nicht von mir ausgeführt (kein Key), Parameter und Felder nach der Dokumentation und gängigen Clients; steht in `docs/e2e-pending.md`.
- **Key-Prüfung** mit `GET /infos/formats` (braucht einen gültigen Key, liefert keine Kontodaten). Keyring-Eintrag `opensubtitles-api-key`, ohne Keyring nur für die Sitzung, wie TMDB und SubDL. Ein neuer oder entfernter Key leert den Cache.
- **Hash** (`opensubtitles/hash.rs`): Dateigröße plus alle 64-Bit-Wörter (little endian) der ersten und letzten 64 KiB, 16 Hexziffern; Dateien unter 64 KiB haben keinen. Nur für die Suche zu **einer** Datei der Liste und nur, wenn „Send the video’s hash“ an ist (Standard an, Wunsch des Nutzers); eine Staffel-Suche schickt keinen (einer je Datei). Lässt sich die Datei nicht lesen, sucht Muxo ohne Hash (Warnung im Log). **Datenschutz:** abweichend von D29/D71 geht damit etwas aus der Datei selbst hinaus, aber weiterhin kein Pfad und kein Name; Settings › OpenSubtitles sagt es unter „What Muxo sends“.
- **Gleiche Form wie SubDL:** Treffer werden zu `SubdlSubtitle`/`SubdlResult` mit neuen Feldern `source`, `file_id`, `foreign_parts_only`, `moviehash_match`, `machine_translated`, `download_count` (alle `serde(default)`, alte SubDL-Einträge im Cache lesen sich weiter). So nutzt der Tab Tabelle, Filter, Hinweise, „Fits“ und Staffel-Markierung (P7a) unverändert, und Teil C muss nur zusammenführen. `present` nimmt OpenSubtitles’ Forced („foreign parts only“) als Vorschlag, ein Hash-Treffer gilt als „Fits“, und eine gewählte Sprache ordnet auch ihre Regionen nach vorn (`PT` → `PT-BR`). `url` ist `opensubtitles:<file_id>` (Schlüssel der Zeile). Treffer mit mehreren Dateien (CDs) werden ausgelassen.
- **Cache:** Tabelle `opensubtitles_cache` (Schema v1, gleiche Form wie `subdl_cache`), Schlüssel aus den sortierten Parametern (Hash eingeschlossen), 24 h, 500 Einträge; Teilergebnisse werden nicht gespeichert.
- **Setting** `online_subtitles` (`source`, `send_moviehash`) in der Tabelle `settings`, ohne Migration.
- **Commands:** `opensubtitles_status`, `set_opensubtitles_key`, `remove_opensubtitles_key`, `opensubtitles_search(query, path, refresh)`, `opensubtitles_search_season(query, paths, refresh)`, `online_subtitles_settings`, `set_online_subtitles_settings`. Die Rückfall-Suche per Name, wenn die TMDB-ID der Datei nichts findet, wie bei SubDL.
- **Oberfläche:** Im Tab links neben dem Suchfeld der Segment-Umschalter „SubDL | OpenSubtitles“, gespeichert; ein Wechsel schickt die gezeigte Suche sofort an die andere Quelle (mit Key). Texte nennen die Quelle (Hinweis ohne Key mit „Open Settings › OpenSubtitles“, „Searching …“, „… has no subtitles“, Refresh). Kontingentzeile nur bei SubDL. Flags: OpenSubtitles’ HI und Forced gefüllt, „MT“ für maschinell/KI übersetzt; Details mit Download-Zahl, „File on OpenSubtitles“, bei Hash-Treffer „found it by your video’s hash“. **Bis Teil B** haben OpenSubtitles-Treffer keine Download-Knöpfe; der Detailbereich sagt „Muxo cannot download from OpenSubtitles yet“. Neue Seite Settings › Services › OpenSubtitles (Key, Hash-Schalter, „What Muxo sends“); About nennt OpenSubtitles. `useSubdlKey` ist jetzt eine Hülle um `useServiceKey`, das auch `useOpenSubtitlesKey` nutzt.
- **Tests:** `core/tests/opensubtitles.rs` (Stand-in und echte SQLite-Datei): Antwort lesen, Key nur im Header, Parameter sortiert, Hash nur wenn gegeben und als „Fits“, kein Pfad/Name in der Anfrage, Seiten bis 3 und doppelte Treffer, Teilergebnis ohne Cache, Cache (Reihenfolge der Sprachen, Hash, Refresh, Ablauf, Neustart, neuer Key), Key prüfen/behalten/entfernen und abgelehnter Key, Rückfall auf den Namen, Staffel. Unit-Tests: Parameter für Film und Folge, Ablehnungen, Kodierung, Lesen der Treffer (CDs, `id` statt `file_id`), Fehlerantworten, Key nie im Fehlertext, Rang der Regionen, Hash (kurze Datei, beide Enden, genau 64 KiB). `core/tests/settings.rs`: Setting übersteht den Neustart. Frontend: Umschalter schickt die Suche an die andere Quelle und speichert ihn, Hinweis ohne Key, Settings-Seite (Key, Fehler, Hash-Schalter), Flags, Hilfsfunktionen.

## D188 – Online-Untertitel über OpenSubtitles, Teil B: Konto, Download, Kontingent (Wunsch des Nutzers)

*2026-12-10*

- **Anlass:** Teil B des Plans aus D187, vom Nutzer freigegeben: optionaler Login, Download mit „Add to file“ / „Export…“, Anzeige der Downloads des Tages.
- **Konto (optional):** Name und Passwort als ein JSON-Eintrag `opensubtitles-account` im Keyring, ohne Keyring nur für die Sitzung (`opensubtitles/login.rs`, wie `Secrets`, aber mit Passwort, das Leerzeichen haben darf). Beim Speichern prüft Muxo sie mit `POST /login`; 401 → „does not accept this user name and password“, nichts wird behalten. Das Passwort geht nie ans Fenster und nie ins Log (`Debug` verdeckt es). Den **Token** hält Muxo nur im Speicher; ein Download mit abgelaufenem Token (401) meldet sich einmal neu an und versucht es noch einmal. `base_url` aus der Anmeldung (VIP-Host) wird nur genommen, wenn es ein Host von `opensubtitles.com`/`.org` ist, sonst `api.opensubtitles.com`.
- **Download:** `POST /download` mit `file_id` (mit Konto samt Token) gibt einen einmaligen Link. Muxo folgt ihm nur bei `https` auf einem Host von OpenSubtitles (ohne Benutzer und Port), höchstens 3 Weiterleitungen, 30 s, 5 MB; der Link steht nie in Meldung oder Log. Fehler: 406 Tageslimit (mit „starts again in …“ und ohne Konto dem Hinweis auf ein Konto), 404/410 nicht mehr da, 429, 401/403.
- **Gleicher Speicher wie SubDL (D72):** Die Datei wird als ZIP mit **einem** Eintrag (OpenSubtitles’ Dateiname, wenn er eine Untertitel-Endung hat, sonst `<file_id>.srt`) im Download-Speicher abgelegt, Schlüssel `opensubtitles:<file_id>`. Damit funktionieren Auswahl, Name nach D34, Flags aus dem Namen, „Add to file“, „Export…“, „Show in folder“ und die Staffel-Abläufe (D169) unverändert, und ein zweites Nehmen innerhalb der Stunde ist kein zweiter Download. Dafür `Subdl::download_with(url, video, fetch)`; `checked_link` nimmt jetzt auch `opensubtitles:<Ziffern>`, SubDL selbst lädt weiter nur `checked_subdl_link`. Die Sprache für den Namen nimmt bei `PT-BR` den Teil vor `-` (`pt`).
- **Kontingent:** `OpenSubtitlesQuota` (übrig, erlaubt, Reset, Konto, VIP) aus Anmeldung, `GET /infos/user` (mit Konto) oder der Antwort eines Downloads (ohne Konto die einzige Quelle). Zeile im Tab nur bei OpenSubtitles („Downloads left today 17 / 20 · account me · resets 21:00“, ab 10 % Rest oder leer in Warnfarbe); der Staffel-Dialog rechnet damit wie mit SubDLs Kontingent.
- **Commands:** `opensubtitles_login_status`, `set_opensubtitles_login`, `remove_opensubtitles_login`, `opensubtitles_account`, `opensubtitles_download(url, path)` (prüft wie `subdl_download`, dass die Datei in der Liste ist); Nehmen und Exportieren über die vorhandenen `subdl_take`/`subdl_export_place`. Der Transport ist jetzt `send(Request)` (Host, Pfad, Parameter, JSON-Body, Token) und `fetch(url)`.
- **Oberfläche:** Download-Knöpfe und der Detailbereich „Download“ auch für OpenSubtitles (der Hinweis aus D187 „cannot download yet“ ist weg); Forced/HI-Herkunft nennt die Quelle („Marked by OpenSubtitles“). Settings › OpenSubtitles: Abschnitt „Account (optional)“ mit Status, Name, Passwort, „Log in“ (erst mit Key) und „Log out“; „What Muxo sends“ nennt den Download.
- **Tests:** `core/tests/opensubtitles.rs`: Download ohne Konto in den Speicher, Wiederverwendung in der Stunde, Export mit Inhalt und Sprache; fremder Link wird nicht geladen, Tageslimit, 404; Anmeldung (falsch, leer, richtig, Body, Status ohne Passwort, Kontingent), Download auf dem VIP-Host mit Token, abgelaufener Token mit neuer Anmeldung und fremdem `base_url`, `/infos/user`, Abmelden. Unit-Tests: Link- und ID-Prüfung, Name des Eintrags, ZIP lesbar, Sprache `PT-BR`, SubDL lädt keine OpenSubtitles-Links. Frontend: Download-Hook wählt die Quelle, Settings (Anmelden, Abmelden, ohne Key gesperrt), Kontingentzeile, Texte. `[UNKNOWN]` gegen die echte API: nicht ausgeführt (kein Key, kein Konto), steht in `docs/e2e-pending.md`.

## D189 – OpenSubtitles: Kontingentzeile vor dem ersten Download und bei Fehlern

- **Anlass:** Der Nutzer sah ohne Login keine Kontingentzeile. Ohne Konto nennt OpenSubtitles die verbleibenden Downloads nur in der Antwort auf `POST /download`; vor dem ersten Download kennt Muxo die Zahl nicht. Außerdem wurde ein Fehler beim Lesen (falscher Login, Limit, Netz) still verschluckt und die Zeile ausgeblendet.
- **Entscheidung:** Ist OpenSubtitles gewählt und ein Key gespeichert, steht nach dem ersten Lesen immer eine Zeile da: der Stand, wenn bekannt; sonst „Without an account up to 5 downloads a day; the count left shows after the first download“ (5 pro Tag ohne Konto, 20 mit kostenlosem Konto laut opensubtitles.tawk.help, Stand 2026-12-10); bei einem Fehler dessen Meldung (`role="alert"`). Die feste Zahl 5 steht nur im Hinweis, gerechnet wird mit ihr nicht.
- **Tests:** `online-subtitles-source.test.tsx`: Hinweis ohne Stand, Fehlermeldung statt Hinweis.

## D190 – Online-Untertitel: beide Quellen in einer Liste (Teil C, Wunsch des Nutzers)

- **Anlass:** Der Nutzer wollte neben dem Umschalter SubDL / OpenSubtitles (D187) auf Wunsch eine gemeinsame Liste, eingeschaltet über eine Einstellung.
- **Einstellung:** `OnlineSubtitles` bekommt `combined` (Settings › OpenSubtitles › Search › „Both services in one list“) und `both` (im Tab gewählt). Beide `serde(default)` aus; ein Wert von vor D190 liest sich ohne Migration (Test `online_subtitles_saved_before_the_combined_list_read_with_it_off`). Schalter aus setzt auch `both` zurück, der Tab zeigt dann wieder die zuletzt gewählte Quelle.
- **Tab:** Mit `combined` hat der Umschalter die dritte Option „Both“. Eine Suche geht dann gleichzeitig an alle Quellen mit Key (`searchAll`, `Promise.allSettled`). `mergeResults` (`src/lib/subdl.ts`) fügt die Antworten zusammen: Sprachen in der gewählten Reihenfolge (wie das Backend, `PT-BR` nach `PT`), in einer Sprache zuerst die passenden Treffer, sonst SubDL vor OpenSubtitles; Zahlen und Seiten addiert, Hinweise mit Namen der Quelle, „From the cache“ nur, wenn beide aus dem Cache kamen. Die Tabelle bekommt die Spalte „Source“, sobald Treffer aus beiden Quellen da sind. Scheitert eine Quelle, steht ihr Fehler über der Liste, die Treffer der anderen bleiben. Fehlt einer Quelle der Key, nennt der Hinweis sie mit dem Weg zu ihren Settings, gesucht wird mit der anderen.
- **Download und Kontingent:** Jeder Treffer lädt über seine eigene Quelle (schon seit D188 über `subtitle.source`) und braucht deren Key. Unter der Suche stehen beide Kontingentzeilen; nach einem Download werden beide neu gelesen. Der Dialog „Add to episodes…“ prüft in der gemeinsamen Liste kein Kontingent, weil die Treffer auf zwei Kontingente gehen.
- **React Compiler:** Ein `Array.find` über `viewSources(source)` für den fehlenden Key ließ den Compiler die `useCallback`s des Tabs verwerfen (Lint-Fehler `preserve-manual-memoization`); deshalb ist `missingKey` als einfacher Ausdruck geschrieben.
- **Tests:** `core/tests/settings.rs` (Neustart, alter Wert), `subdl.test.ts` (Zusammenführen, Hinweise, Cache, Spalte), `online-subtitles-source.test.tsx` („Both“ nur mit Einstellung, Suche an beide mit Spalte, Ausfall einer Quelle), `opensubtitles-settings.test.tsx` (Schalter aus setzt `both` zurück).

## D191 – VobSub (`.idx` + `.sub`) als externer Untertitel (Wunsch des Nutzers)

*2026-12-10*

- **Anlass:** Der Nutzer wollte neben SRT, ASS, SSA und VTT auch VobSub-Dateien hinzufügen können. D34 hatte sie ausgelassen.
- **Entscheidung:**
  - **Die `.idx` steht für das Paar.** `SUBTITLE_EXTENSIONS` (auch in den Bindings, also im Dialog „Add subtitle…“) bekommt `idx`; Seitenleiste, Untertitel-Tab, Ziehen auf eine Datei und die Erkennung neben dem Video (`belongs_to`) zeigen VobSub damit wie die anderen. Eine `.sub` allein ist kein Untertitel, den Muxo hinzufügt: Sie kann MicroDVD-Text sein, und eine VobSub-`.sub` kommt mit ihrer `.idx`. Die Endung `.idx` wird wie die anderen vor dem Lesen der Merkmale abgeschnitten (`Film.de.forced.idx`).
  - **Kopie als Paar:** `external::import` kopiert die `.sub` gleichen Namens mit (im Ordner in beiden Schreibweisen der Endung gesucht, im Archiv als Eintrag daneben). `reserve_name` nimmt beide Namen zugleich, so heißen auch nummerierte Kopien gleich (`A.de (2).idx` + `A.de (2).sub`), sonst fände mkvmerge die Bilder nicht. Fehlt die `.sub`, wird das Hinzufügen mit dem Namen der fehlenden Datei abgelehnt; die automatische Übernahme neben dem Video lässt eine solche `.idx` still aus. Fehlt später die `.sub` der Kopie, gilt die Kopie als fehlend (`sidecar::copy_complete`, Markierung „file not found“ und `remux::missing_external`). „Remove“ löscht beide Dateien der Kopie, nie die des Nutzers.
  - **Ohne Zeichensatz:** VobSub sind Bilder; `--sub-charset` entfällt. Die Zahl der Cues sind die `timestamp:`-Zeilen der `.idx`.
  - **Bearbeitung bleibt bei SRT:** HI-Entfernung, Sync und lose Untertitel (D116) waren schon auf SRT beschränkt und lehnen VobSub mit ihrem bisherigen Grund ab. SubDL-Downloads bleiben bei Text-Untertiteln (`sidecar::TEXT_SUBTITLE_EXTENSIONS`), da ein Archiveintrag `.idx` dort ohne seine `.sub` gespeichert würde.
- **Tests:** VobSub lässt sich mit ffmpeg nicht aus Text erzeugen (`tests/fixtures/README.md`). `core/tests/external.rs` schreibt deshalb ein winziges synthetisches Paar (zwei Bilder zu 8×2 Pixeln) in ein Temp-Verzeichnis, keine Binärdatei im Git: Übernahme neben dem Video ohne einzelne `.idx`, Codec „VobSub“, Sprache und Flag aus dem Namen, 2 Cues, kein Zeichensatz, Remux schreibt die Spur, fehlende `.sub` sperrt den Remux, „Remove“ löscht beide; Ablehnung ohne `.sub`, gleichnamige Kopien, `.idx` aus einem Zip. `sidecar.rs`: Erkennung, Namen, Cues.

## D192 – Datenbank sichern und wiederherstellen (Wunsch des Nutzers)

*2026-12-10*

- **Anlass:** Der Nutzer wollte die Einstellungen exportieren können, „die muxo.db oder so“. Er hat sich für eine Sicherung der ganzen Datenbank entschieden, nicht für einen JSON-Export einzelner Einstellungen.
- **Sichern:** Settings › App › Backup › „Save backup…“ schreibt mit `VACUUM INTO` eine in sich stimmige Kopie, auch während Jobs schreiben (`core/src/backup.rs`). Die Kopie entsteht als `….partial` und ersetzt eine vorhandene Datei erst, wenn sie vollständig ist. Vorgeschlagen wird `muxo-backup-JJJJ-MM-TT.db`.
- **Ohne Geheimnisse:** API-Keys (TMDB, SubDL, OpenSubtitles), der OpenSubtitles-Login und die SSH-Schlüssel der Server liegen nur im Schlüsselbund (D29, D51) und kommen nicht in die Sicherung. So entsteht keine Datei mit Geheimnissen im Klartext. Entscheidung des Nutzers.
- **Wiederherstellen beim nächsten Start:** Die laufende App hält die Datenbank offen. „Restore from backup…“ fragt deshalb erst nach („Replace the settings … at the next start?“), prüft dann die Datei und legt eine Kopie als `muxo.db.restore` in den Datenordner. Geprüft wird: Ist es eine SQLite-Datei mit Muxos `schema_versions`-Eintrag für `settings`, und lässt sie sich öffnen und migrieren? Eine Datei einer neueren Muxo-Version wird mit der Meldung aus D5 abgelehnt. Solange Jobs warten oder laufen, wird abgelehnt. „Cancel restore“ verwirft die wartende Datei. Beim Start setzt `open_db` sie vor dem Öffnen ein: Beide Datenbanken werden auf den gleichen Stand migriert, die alte bleibt als `muxo.db.bak`. Scheitert das, startet Muxo mit der bisherigen Datenbank, die Datei wird zu `muxo.db.restore-failed` (kein erneuter Versuch bei jedem Start), und der Grund erscheint im Fenster.
- **Was aus der Sicherung kommt und was nicht:** Alles kommt aus der Sicherung (Einstellungen, Regeln, Server, Favoriten, Originalsprachen der Serien, Caches) bis auf zwei Ausnahmen. Erstens bleibt die Dateiliste (`library_files`, `loose_subtitles`) die aktuelle, denn sie ist Arbeitsstand. Mit der Liste aus der Sicherung würde Muxo beim Start die Untertitel-Kopien der übrigen Dateien als verwaist löschen (D96), auch bearbeitete. Entscheidung des Nutzers. Zweitens wird die Job-Liste geleert, weil alte Jobs Dateien eines anderen Stands oder PCs nennen. Auch das hat der Nutzer entschieden.
- **Was neu einzurichten ist:** Nach dem Start mit der wiederhergestellten Datenbank zeigt Muxo den Dialog „Database restored“. Er listet nur, was auf diesem PC fehlt, jeweils mit einem Link auf die passende Einstellung: TMDB-Key, SubDL-Key, OpenSubtitles-Key und -Login, Server mit eingerichtetem SSH-Login ohne Schlüssel im Schlüsselbund („Reset the login and set it up again“) sowie gewählte Tool-Ordner, die es hier nicht gibt (Wunsch des Nutzers). Ein Link blendet den Dialog nur aus, sodass der nächste Start wieder listet, was dann noch fehlt. „Close“ beendet ihn endgültig (Einstellung `restore_notice`). Fehlt nichts, erscheint statt des Dialogs ein Toast „Database restored from the backup; nothing is left to set up.“. Das weicht vom vorgelegten Plan ab, der in diesem Fall nichts zeigen wollte, damit der Nutzer eine Bestätigung bekommt.
- **Tests:** `core/tests/backup.rs` deckt ab: Sichern (auch Überschreiben), Wiederherstellen mit der Ausgabeordner-Einstellung aus der Sicherung, aktueller Dateiliste, leerer Job-Liste und dem Hinweis, Abbrechen, die Ablehnung von Text, fremder SQLite-Datei, neuerer Version und fehlender Datei (ohne Reste), einen Fehlschlag beim Start sowie fehlende Tool-Ordner. Komponententests decken die Rückfrage, das Abbrechen und die Meldungen der Seite (`backup-settings.test.tsx`) ab, außerdem Liste, Links, Close/Esc und den Fehlschlag im Dialog (`restore-notice-dialog.test.tsx`).
- **Nachtrag 2026-12-29:** Lässt sich die bisherige Datenbank nicht mehr lesen, kommt auch die Dateiliste aus der Sicherung (D231).

## D193 – Aktivitätszentrum in der Leiste unten (Wunsch des Nutzers, Entwurf E)

*2026-12-11*

- **Anlass:** Der Nutzer vermisste ein Dashboard bzw. Notification Center. Aus mehreren Mockups hat er Entwurf E gewählt: Die Leiste unten (`RemuxBar`, D125) wird zum Aktivitätszentrum; eine Glocke und ein eigener Übersichts-Tab entfallen.
- **Zugeklappt:** Die zwei Zeilen „Job“ und „Batch“ bleiben, wie sie sind. Daneben steht ein Knopf mit vier Zählern: läuft oder wartet, braucht dich, fehlgeschlagen, heute erledigt. Sein Name nennt alle vier in Worten. Braucht etwas den Nutzer, wird der Knopf orange (`warning`). Das Zentrum klappt nie von selbst auf, damit die Arbeit in der Spurtabelle nicht unterbrochen wird (Entscheidung des Nutzers).
- **Aufgeklappt:** Ein Bereich mit fester Höhe (`h-96`) liegt über Dateiliste und Details, direkt über der Leiste. Oben steht ein Systemstreifen: Tools (fehlend, Updates, bereit), TMDB, SubDL, OpenSubtitles mit den Downloads, die heute noch übrig sind, die Server mit online/offline und eine neuere Muxo-Version. Darunter folgen drei Spalten: „Running“ (laufende Jobs, dann wartende, mit Fortschritt und Cancel), „Needs you“ (breiter, Karten mit Aktionen) und „Finished today“. Esc, der Knopf und × schließen ihn, und der Fokus geht zurück auf den Knopf. Ist ein Dialog oder Menü offen, bleibt Esc bei diesem. Auf dem Settings-Tab gibt es weiter keine Leiste (Entscheidung des Nutzers).
- **Nur abgeleitet, nichts gespeichert:** Alle Einträge entstehen aus Zuständen, die das Fenster schon hat: Jobs (`jobs-changed`), Arbeitsstand (`work-changed`), Dateiliste, Tools, Keys, Server und App-Update (`src/lib/activity-center.ts`, reine Funktionen). Ein Eintrag verschwindet von selbst, wenn sein Grund behoben ist, also nach Retry, einem neuen Job auf derselben Datei, einem bestätigten Treffer oder einer wiedergefundenen Datei. „Dismiss“ blendet einen Eintrag nur bis zum Neustart aus; eine neue Ursache (neuer Fehlschlag, neue Version) hat einen neuen Schlüssel und erscheint wieder. Es gibt keine neue Tabelle und keine Migration (Entscheidung des Nutzers). Eine dauerhafte Liste wäre ein eigener Plan.
- **Needs you:** fehlgeschlagene und unterbrochene Jobs, die noch der neueste ihrer Art und ihres Gegenstands sind (Retry, Fehler kopieren). Analyse und TMDB-Abgleich kommen wie bisher aus `analysisStopped`/`tmdbStopped` des Arbeitsstands, auch nach einem Abbruch. Außerdem: unsichere TMDB-Treffer, je Film bzw. Serie eine Karte, mit „Match is right“ (`confirmTmdbMatches`, D185) und „Show in Main“; hinzugefügte Untertitel, deren Kopie fehlt (D34), mit „Show in Main“ auf die erste Spur; nicht mehr gefundene Dateien als eine Karte; OpenSubtitles ab 80 % der Downloads des Tages; neuere Muxo-Version („Release page“) und Tool-Updates („Show tools“). Ein „Find again“ für verschwundene Untertitel gibt es nicht, weil kein Command eine Kopie neu verknüpft. „Show in Main“ führt zur Spur, wo „Remove“ und „Add subtitle…“ schon da sind.
- **Finished today:** Jobs, die seit Mitternacht (Ortszeit) erfolgreich endeten, das neueste zuerst. Remux mit „Open folder“ und dem Hinweis „Differs from the plan“ bzw. Warnungen (D131), Export als SRT mit „Show in folder“ (D65), Sync mit „Play“ (D100; nur für Syncs, die in diesem Fenster gestartet wurden, weil nur dort die Audiospur bekannt ist), Verarbeitung im Untertitel-Tab mit „Show“. Das Backend behält die neuesten 200 Jobs (`KEEP_JOBS`); an einem sehr vollen Tag fehlen also die ältesten.
- **Kontingent ohne Anfrage:** `opensubtitles_account` fragt OpenSubtitles mit Login jedes Mal. Für das Zentrum liefert der neue Command `opensubtitles_quota` nur, was OpenSubtitles zuletzt gesagt hat (`None` vor der ersten Antwort in dieser Sitzung). Er wird beim Start und bei jedem Aufklappen gelesen.
- **Toasts, die entfallen (Entscheidung des Nutzers):** Was ein Job-Ende meldete, steht nur noch im Zentrum: Ende eines Remux-Batches (ta_01, `useRemuxFinished`), Export als SRT (D65, `useSubtitleSaved`), Ende eines Syncs (D68, Toast aus `useSubtitleSynced`), Ende einer Verarbeitung im Untertitel-Tab (D74, `useSubtitlesProcessed`), die Hinweise „Analysis stopped“ und „TMDB lookup stopped“ (D38) und der Hinweis auf eine neuere Muxo-Version (D177). Toasts für direkte Aktionen bleiben („Added 3 files.“, „Path copied.“, Start eines Remux), ebenso die Hinweise „Missing tools“, „Add a key“ (TMDB) und „Add names“ (D46), weil sie zu keinem Job-Ende gehören.
- **Tests:** `src/lib/activity-center.test.ts` deckt jede Art von Eintrag ab: fehlgeschlagener und unterbrochener Job, neuer Job auf derselben Datei, gestoppte Analyse, unsicherer Treffer (gruppiert), fehlender Untertitel, fehlende Datei, Kontingent ab 80 %, App- und Tool-Update, Dismiss, „Finished today“ und den Systemstreifen. `src/components/activity-center.test.tsx` (jsdom, D171) deckt ab: zu am Anfang, Zähler im Namen, orange bei „Needs you“, Auf- und Zuklappen, Esc mit Fokus zurück, Esc bei offenem Dialog, Tab-Reihenfolge und die Aktionen der Karten. Layout, Höhe und Überdeckung prüft der E2E-Lauf (`docs/e2e-pending.md`).
- **Nachtrag (2026-12-11, Entscheidung des Nutzers): Fehlschläge wieder als Toast.** Weil das Zentrum nie von selbst aufklappt, war ein Fehlschlag nur noch am Zähler zu sehen. Nun bekommt ein Job, der in diesem Fenster lief und fehlschlägt, zusätzlich zu seiner Karte in „Needs you“ einen Warn-Toast „<Titel> failed: <Grund>“ mit Retry (`useJobFailed`, `newFailures` in `activity-center.ts`). Fehlschläge von vor dem Start und unterbrochene Jobs (die erst beim Start auffallen) zeigen keinen Toast, damit ein Start keine alten Meldungen wiederholt. „Analysis stopped“ und „TMDB lookup stopped“ sind wieder Hinweise mit Retry wie vor D193 (`analysisStoppedNotice`, `tmdbStoppedNotice`). Erfolgreiche Job-Enden und die neuere Muxo-Version bleiben nur im Zentrum. Tests: `activity-center.test.ts` (`newFailures`), `use-job-failed.test.tsx` (Toast einmal, Retry; kein Toast bei Erfolg und alter Fehlschlag), `activity.test.ts` (die beiden Hinweise).

## D194 – SubSource als dritte Quelle für Online-Untertitel (Wunsch des Nutzers, Teil A)

SubSource (Nachfolger von Subscene) wird neben SubDL und OpenSubtitles durchsucht. Teil A von vier (B Jimaku, C „All“ mit Auswahl der Dienste, D 7-Zip als optionales Tool; Plan vom Nutzer am 2026-12-11 freigegeben).

- **API** (geprüft 2026-12-11 an `https://subsource.net/api-docs`): `https://api.subsource.net/api/v1`, Key im Header `X-API-Key`, kostenlos 60 Anfragen je Minute, 7.200 am Tag. `GET /movies/search` (Text oder IMDb-ID, `type`, `season`), `GET /subtitles?movieId&language` (Sprache als englischer Name wie `english`, bis 100 je Seite), `GET /subtitles/{id}/download` (ZIP). Der Key liegt im Keyring (`subsource-api-key`) und wird vor dem Speichern mit einer Suche nach `tt0133093` geprüft.
- **Kein TMDB-Filter bei SubSource:** Für eine Datei sucht Muxo den Titel als Text (aus dem Dateinamen bzw. TMDB-Treffer, wie SubDLs `name_query`) und nimmt den Eintrag mit der `tmdbId` der Datei; findet sich keiner, den ersten mit Hinweis. Eine freie Suche nur mit `tmdb:ID` lehnt Muxo mit verständlicher Meldung ab.
- **Kein Episodenfilter bei SubSource:** Staffel und Folge liest Muxo aus den Release-Namen (`series::detect`); Treffer ohne Folge gelten als ganze Staffel. Eine Folgensuche behält, was die Folge abdeckt (`covers`).
- **Seiten:** bis drei Seiten je Sprache. Scheitert eine spätere Seite, zeigt Muxo das Teilergebnis mit Hinweis und speichert es nicht im Cache. Eigene Cache-Tabelle `subsource_cache` (ein Tag, „Refresh“ fragt neu, ein neuer Key leert sie).
- **Download:** `subsource:<id>` als URL im Ergebnis; derselbe Download-Speicher wie bei SubDL (D72), also „Add to file“, „Export…“ und die Staffel-Dialoge unverändert. Der Key geht nur an `api.subsource.net`; eine Umleitung folgt Muxo einmal von Hand, ohne Key und nur zu `subsource.net`. Antwort muss ein ZIP sein (höchstens 20 MB).
- **Oberfläche:** Der Umschalter im Tab wird eine Auswahlliste (vier Einträge mit „Both“ sind zu breit für Segmente; Entscheidung des Nutzers). Ein Titel aus der Liste „found N titles“ wird beim eigenen Dienst gesucht (`SubdlTitle.source`), weil seine ID nur dort gilt. Settings › Services › SubSource (Key, „What Muxo sends“), About, Hinweis nach einer Wiederherstellung (`subSourceKey`), Systemstreifen im Aktivitätszentrum. SubSource zählt keine Downloads, also keine Kontingentzeile.
- **„Both“** bleibt in Teil A SubDL und OpenSubtitles; Teil C macht daraus „All“ mit einer Auswahl der Dienste.
- **Tests:** `core/src/subsource/` (Sprachen, Parser, Link-Prüfung), `core/tests/subsource.rs` (Suche, Titelwahl, Seiten, Cache, Key, Fehler, Folgen, Staffel, Download und Export) gegen eine Attrappe des Transports; `online-subtitles-source.test.tsx` (Auswahlliste, Suche bei SubSource, Key-Hinweis, Titel beim eigenen Dienst), `use-subdl-downloads.test.tsx`. Gegen den echten Dienst ungeprüft `[UNKNOWN]`: kein Key vorhanden (`docs/e2e-pending.md`).

## D195 – Jimaku als vierte Quelle für Online-Untertitel (Wunsch des Nutzers, Teil B)

Jimaku (`jimaku.cc`) hat japanische Untertitel für Anime. Teil B des Plans aus D194.

- **API** (geprüft 2026-12-11 an `https://jimaku.cc/api/openapi.json`): `https://jimaku.cc/api`, Key im Header `Authorization`, kostenloses Konto nötig, Limit je IP-Adresse (429). `GET /entries/search?anime=true` mit `tmdb_id=tv:N` bzw. `movie:N` oder `query=<Titel>`; `GET /entries/<id>/files?episode=N` liefert Dateien mit Name und direkter URL auf `jimaku.cc`. Der Key wird vor dem Speichern mit einer Suche nach „frieren“ geprüft und liegt im Keyring (`jimaku-api-key`).
- **Nur Japanisch:** Jede Datei gilt als `JA`. Ist Japanisch nicht unter den gewählten Sprachen, schickt Muxo keine Anfrage (auch ohne Key) und zeigt den Hinweis „choose Japanese among the languages“ (Plan B). Hörgeschädigt, Forced und Download-Zahl gibt es bei Jimaku nicht.
- **Suche:** zuerst nach TMDB-ID, sonst nach Titel; eine reine IMDb-Suche lehnt Muxo mit Meldung ab. Jimaku führt oft einen Eintrag je Staffel: Für Staffel 2 und später wird der Eintrag bevorzugt, dessen Name die Staffel nennt („Season 2“, „2nd Season“, „S2“), sonst der erste; die anderen stehen als Titel-Chips zur Wahl. Nennt die Suche keinen Typ, entscheidet der Eintrag (`flags.movie`).
- **Folgen:** Für eine Folge filtert Jimaku selbst (`episode`); Dateien ohne Folge im Namen gelten dann als diese Folge. Ohne Folge (Staffelsuche) liest Muxo die Folge aus dem Namen: `SxxEyy` wie bei Serien, sonst die letzte allein stehende Zahl mit ein bis drei Ziffern (`[Gruppe] Titel - 05 [1080p].ass`, `05v2`, `EP05`), keine Jahreszahl, Auflösung oder Prüfsumme. Dateien ohne Folge (meist Archive) gelten als ganze Staffel. Absolute Folgennummern späterer Staffeln passen dabei nicht zu `S02E01` `[INFERRED]`.
- **Download:** nur `https://jimaku.cc/…` (Prüfung in `checked_link`). Die Dateien sind öffentlich: Muxo lädt ohne Key und schickt ihn nur, wenn Jimaku mit 401/403 antwortet, dann ohne Umleitung. Eine Umleitung ohne Key folgt Muxo nur über https. Eine einzelne `.srt/.ass/.ssa/.vtt` packt Muxo in ein ZIP mit genau dieser Datei, damit Download-Speicher, „Add to file“, „Export…“ und die Staffel-Dialoge unverändert bleiben; ein `.zip` geht direkt hinein. `.rar` und `.7z` lehnt Muxo bis Teil D mit dem Hinweis ab, sie auf jimaku.cc zu laden. Dateinamen werden aus der URL dekodiert und dürfen keinen Pfad enthalten.
- **Oberfläche:** Eintrag „Jimaku“ in der Auswahlliste, Settings › Services › Jimaku, About, Hinweis nach einer Wiederherstellung (`jimakuKey`), Systemstreifen. Kein Kontingent.
- **Tests:** `core/src/jimaku/` (Suche, Folgen aus Namen, Staffel-Namen, Parser, Link- und Namensprüfung, ZIP aus einer Datei), `core/tests/jimaku.rs` (Suche mit Key im Header, ohne Japanisch keine Anfrage, Staffel-Eintrag, gewählter Eintrag, Cache, Key, Fehler, Staffelsuche, Download als ZIP ohne Key, Key erst auf 401, Fehlerfälle); `online-subtitles-source.test.tsx`, `use-subdl-downloads.test.tsx`. Gegen den echten Dienst ungeprüft `[UNKNOWN]`: kein Key vorhanden, ebenso ob Jimaku Downloads umleitet.

## D196 – „All“: eine Liste aus den gewählten Diensten (Wunsch des Nutzers, Teil C)

„Both“ (D190) wird „All“: eine Liste aus mehreren Diensten, welche, wählt der Nutzer (Entscheidung des Nutzers zu D194: „lass den user doch auswählen welche Services bei all dabei sind“).

- **Einstellung:** `OnlineSubtitles.all_sources` (JSON im bestehenden Eintrag `online_subtitles`, keine Migration): die Dienste, die „All“ durchsucht. Leer heißt: jeder Dienst mit Key (Vorgabe aus dem Plan); so kommt ein neuer Key ohne weiteren Schritt dazu. Gespeichert wird jeder Dienst einmal; ältere Werte ohne das Feld lesen sich als leer. `combined` und `both` behalten ihre Namen, damit gespeicherte Werte gelten.
- **Ort:** neue Seite Settings › Services › Online subtitles mit dem Schalter „All services in one list“ (bisher auf der OpenSubtitles-Seite, wo er nur zwei Dienste meinte) und einem Haken je Dienst, „(no key)“ bei fehlendem Key. Mindestens einer bleibt angehakt; alle angehakt ist wieder die Vorgabe. Die Haken sind aus, solange „All“ aus ist.
- **Tab:** Eintrag „All“ in der Auswahlliste. Gesucht werden die gewählten Dienste mit Key; fehlt einem ausdrücklich gewählten der Key, nennt der Hinweis ihn („Until then only the others are searched“). Jimaku fragt „All“ nur, wenn Japanisch (oder keine Sprache) gewählt ist, außer Jimaku ist der einzige Dienst mit Key; so steht sein Hinweis nicht bei jeder Suche ohne Japanisch in der Liste. Kontingentzeilen und das Nachlesen nach einem Download gelten für SubDL bzw. OpenSubtitles, wenn sie mitgesucht werden. Tabellen- und Kopfzeilen nennen die Dienste („SubDL, SubSource and Jimaku“).
- **React Compiler:** Ein im Render neu gebautes Array, das nach weiteren Hooks noch gelesen wird, lässt den Compiler den ganzen Tab überspringen (wie `Array.find` in D190). Die Dienste von „All“ entstehen deshalb in `useMemo` aus einfachen Werten, und was aus `searched` folgt, wird gleich danach als Wahrheitswert berechnet.
- **Tests:** `core/tests/settings.rs` (Vorgabe leer, jeder Dienst einmal, Neustart, alte Werte), `src/lib/subdl.test.ts` (`allSourcesOf`, `namesOf`, `viewName`, `viewSources`, `wantsJapanese`), `online-subtitles-source.test.tsx` („All“ nur mit Einstellung, nur gewählte Dienste, Hinweis bei fehlendem Key), `online-subtitles-settings.test.tsx` (Schalter, Haken, mindestens einer, alle = Vorgabe).

## D197 – RAR und 7z von Jimaku mit 7-Zip (Teil D)

Jimaku liefert Untertitel auch als RAR oder 7z. Muxo öffnet sie mit dem 7-Zip, das es für die Ordner-Seitenleiste schon sucht (D61), statt eine eigene Bibliothek einzubauen: RAR-Code ist mit der GPL nicht vereinbar, ein eigenes Programm aufzurufen schon (Nachfrage des Nutzers „aber 7-zip kann doch rar öffnen?“, Variante d).

- **Ablauf:** `Jimaku::fetch_file` lädt das Archiv wie bisher, legt es in einen eigenen Ordner unter dem Temp-Ordner (beim Verlassen gelöscht, auch nach Fehlern), liest mit `folders::archive::files` und `read_entry` die Einträge über 7-Zip und packt nur die Textuntertitel (SRT, ASS, SSA, VTT) mit ihren Pfaden in ein ZIP. Dieses ZIP geht in den Download-Speicher wie jedes andere (D72); „Add to file“, „Export…“ und die Staffel-Abläufe bleiben unverändert. Ein Archiv ohne Untertitel und ein kaputtes Archiv enden mit Fehler, nie mit einem leeren ZIP. Größenschranken: je Eintrag die der Seitenleiste, insgesamt die des Downloads.
- **Ohne 7-Zip:** die Meldung nennt Settings › Tools und den Weg über jimaku.cc mit „Add subtitle…“; der Eintrag bleibt in der Liste.
- **Abweichung vom Plan:** Muxo installiert 7-Zip weiterhin nicht selbst. Die Karte unter Settings › Tools sagt wie bisher, woher es kommt (Windows: 7-zip.org oder `tools/7zip/`, Linux: Paket `7zip` und für RAR `7zip-rar`) und erkennt es dann. Ein eigener Installer bräuchte das Windows-Setup von 7-zip.org mit RAR-Unterstützung; das wäre ein eigener Plan.
- **Tests:** `core/tests/jimaku.rs` packt mit dem echten 7-Zip ein 7z (zwei Untertitel in einem Unterordner, eine Textdatei) und prüft das ZIP, dazu Archiv ohne Untertitel und kaputtes Archiv; die Meldung ohne 7-Zip. Die CI hat 7-Zip wie für `folders.rs`. RAR selbst ist nicht automatisch getestet (7-Zip kann kein RAR erzeugen) [UNKNOWN bis zum E2E-Lauf].

## D198 – Jimaku-Archive ohne 7-Zip vorab gesperrt

Nachtrag zu D197 (Frage des Nutzers, was ohne 7-Zip passiert; der Plan sah einen Hinweis vorab vor, D197 meldete es erst beim Klick).

- **Zeile und Details:** Ist 7-Zip nicht gefunden, sind bei einer `.rar`/`.7z`-Datei von Jimaku „Add to file“ und „Export…“ gesperrt, Grund im Tooltip und unter den Knöpfen: „Needs 7-Zip, which opens RAR and 7z archives“. Die Details zeigen dazu „Show 7-Zip“ (Karte in Tools) und „Open on Jimaku“. Solange der Tool-Status noch nicht gelesen ist, wird nichts gesperrt; die Meldung aus D197 bleibt als Rückfall.
- **„Open on Jimaku“:** Muxo öffnet keine beliebigen Adressen. Der neue Command `jimaku_open_page` nimmt den Download-Link, prüft ihn wie `checked_link` (https, jimaku.cc) und öffnet nur die Seite des Eintrags `https://jimaku.cc/entry/<Nummer>` über `platform::open_web_page`.
- **Tests:** `entry_page` (Unit-Test: nur Jimaku-Links mit Nummer), zwei Komponententests in `online-subtitles-source.test.tsx` (ohne 7-Zip gesperrt mit beiden Wegen; mit 7-Zip nicht wegen 7-Zip gesperrt).

## D199 – Dienste im Tab ankreuzen statt „All“

Vorschlag des Nutzers (Screenshot mit Haken vor jedem Dienst): Statt „All“ (D196) mit Auswahl in Settings wählt man die Dienste direkt in der Liste des Tabs.

- **Liste:** Knopf „Search on“, beschriftet mit dem Dienst oder „2 of 4“. Im Popover je Dienst ein Haken („Search SubDL“ …) und der Name. Ein Haken nimmt den Dienst dazu oder heraus und lässt die Liste offen; der letzte Haken ist gesperrt. Ein Klick auf den Namen sucht nur diesen Dienst und schließt die Liste. Dienste ohne Key tragen „(no key)“. Pfeil hoch/runter wechselt zwischen Haken und Namen, Leertaste hakt, Enter auf dem Namen wählt allein. Eigene Komponente `service-picker.tsx` auf dem vorhandenen Popover.
- **Einstellung:** `OnlineSubtitles` ist jetzt `{ sources, sendMoviehash }`; `sources` jeder Dienst einmal in der Reihenfolge der Liste, leer wird SubDL. Ältere Werte liest `StoredOnlineSubtitles` und übernimmt sie: `sources`, sonst „All“ gewählt → dessen Dienste (leer → alle vier, weil vorher jeder mit Key gesucht wurde), sonst der eine `source`. Keine Migration der Tabelle nötig: derselbe Eintrag, beim nächsten Speichern im neuen Format.
- **Entfallen:** Eintrag „All“, Schalter „All services in one list“, die Settings-Seite „Online subtitles“ (D196) und die Helfer `viewSources`, `viewName`, `allSourcesOf`.
- **Suche:** Einer allein wird immer gefragt (das Backend sagt, wenn der Key fehlt). Bei mehreren gehen nur die mit Key hinaus, fehlt allen der Key, alle. Jimaku nur mit Japanisch oder ohne Sprachwahl, außer er bleibt als einziger (D196). Kontingentzeilen für SubDL/OpenSubtitles, sobald sie dabei sind; der Staffel-Dialog prüft nur bei genau einem Dienst mit Kontingent.
- **Tests:** `core/tests/settings.rs` (Vorgabe, Reihenfolge, nie leer, Neustart, Übernahme aller älteren Formen), `online-subtitles-source.test.tsx` (Name wählt allein und schließt, Haken ergibt gemeinsame Liste und „2 of 4“, letzter Haken gesperrt, nur angehakte Dienste, „(no key)“ mit Hinweis).

## D200 – Der Serienordner benennt die Serie auch bei Episodencode im Dateinamen

*2026-12-11*

Anlass: Eine Serie aus Sonarr (`Miss Fishers neue mysteriöse Mordfälle\Season 01\…s01e01…` und `…\Season 02\…mordfaelle.2019.s02e01…`) stand als zwei Gruppen in der Liste, weil nur ein Release-Name das Jahr trägt und der Schlüssel (D18) bisher allein aus dem Dateinamen kam.

- **Entscheidung:**
  - Liegt eine Datei in `<Serie>\Season NN\`, `Staffel NN\` oder neu `Specials\` (Staffel 0), benennt der Serienordner die Serie und bildet den Schlüssel, auch wenn der Dateiname einen Episodencode hat. Staffel und Episode kommen weiter aus dem Dateinamen.
  - Nur wenn Ordner und Dateiname dieselbe Serie meinen: Die Wörter des einen beginnen die des anderen, mit ausgeschriebenen Umlauten (`mysteriöse` = `mysterioese`). So passen `Show` und `Show.2019` oder `Dark (2017)` und `dark`, ein Ordner wie `Downloads\Season 01\` übernimmt die Serie dagegen nicht.
  - Ohne solchen Ordner bleibt alles wie in D18.
- **Begründung:** Der Ordner von Sonarr ist für alle Staffeln gleich, die Release-Namen nicht. Ein Jahr pauschal aus dem Schlüssel zu streichen hätte Serien gleichen Namens (alte und neue Fassung) zusammengelegt; der Nutzer wollte das ausdrücklich nicht.
- **Folgen:**
  - Für solche Serien ändert sich der Schlüssel; gespeicherte Seriensprache und TMDB-Treffer (`series_languages`, `series_tmdb`) unter dem alten Schlüssel greifen nicht mehr, TMDB sucht neu, eine von Hand gesetzte Seriensprache muss neu gesetzt werden. Keine Migration.
  - Angezeigt wird der Ordnername (mit Umlauten), er geht auch in die TMDB- und Untertitelsuche.
  - Liegen Folgen einer Serie teils im Serienordner, teils lose, ergeben sie weiter zwei Gruppen, wenn die Namen voneinander abweichen.

## D201 – Backup mit Keys und Logins, verschlüsselt mit Passwort (Wunsch des Nutzers)

*2026-12-11*

- **Anlass:** Der Nutzer wollte die Datenbank auch mit den Secrets exportieren können, geschützt durch ein Passwort. D192 hatte Keys und Logins bewusst ausgelassen.
- **Wahl beim Sichern:** Settings › App › Backup hat den Schalter „Include keys and logins“ (Standard: aus) mit Passwort und Wiederholung, mindestens 8 Zeichen (Entscheidung des Nutzers; das Backend prüft die Länge ebenfalls). Mitgesichert werden die API-Keys von TMDB, SubDL, OpenSubtitles, SubSource und Jimaku, der OpenSubtitles-Login sowie die SSH-Schlüssel der Server in der Liste. Muxo nimmt die Werte, die es in dieser Sitzung hat, also auch Keys, die ohne Schlüsselbund nur für die Sitzung gelten. Nach dem Sichern leeren sich die Passwortfelder.
- **Zentrale Liste:** `secrets::KeyringEntry` zählt jeden festen Eintrag im Schlüsselbund auf. Die Konstruktoren von `KeyringStore` gehen über `KeyringStore::of`, und ein Test prüft, dass jeder in der Liste steht. Sichern, Import und der Dialog nach einem Restore (`KeyHolders` in `commands/app.rs`) laufen mit erschöpfenden `match`es über die Liste. Ein neuer Dienst lässt sich so nicht vergessen, der Compiler verlangt seine Zuordnung.
- **Verschlüsselung:** Die Schlüssel stehen in einer Tabelle `backup_secrets`, die es nur in der Sicherungsdatei gibt (eine Zeile mit Format 1, Argon2id-Parametern, Salt, Nonce und Chiffrat). Argon2id (19 MiB, 2 Durchläufe, 1 Spur, wie die Empfehlung von RFC 9106 bzw. der Standard des Crates) macht aus Passwort und zufälligem 16-Byte-Salt einen 256-Bit-Schlüssel. AES-256-GCM mit zufälliger 12-Byte-Nonce verschlüsselt das JSON der Schlüssel. Ein falsches Passwort und eine veränderte Datei scheitern am Tag. Die Parameter liegen in der Datei, damit eine spätere Muxo-Version ältere Sicherungen lesen kann. Klartext landet nie auf der Platte oder im Log (`SecretBundle` druckt nur die Namen).
- **Dependencies:** `aes-gcm` 0.11 und `argon2` 0.6 (RustCrypto, MIT/Apache-2.0) sind jetzt direkte Abhängigkeiten von `muxo-core`, beide ohne Standard-Features. Sie waren über russh schon im Baum, es kommt kein neues Paket hinzu (Entscheidung des Nutzers). Die Zufallszahlen kommen aus `rand`, das schon eine direkte Abhängigkeit ist (D51).
- **Import erst nach dem Neustart:** Die Tabelle wandert beim Wiederherstellen mit (D192). Der Dialog „Database restored“ fragt nach dem Passwort („Import keys and logins“). Erst dann kommen die Keys in den Schlüsselbund (sonst für die Sitzung) und in die laufenden Dienste, ohne Prüfung beim Dienst. Der OpenSubtitles-Login wird ohne Token übernommen, der nächste Download meldet sich an. Mit einem TMDB-Key startet die Suche. SSH-Schlüssel werden nur für Server übernommen, die in der Liste stehen. Danach zeigt der Dialog, was noch fehlt. Ein falsches Passwort ändert nichts und lässt einen weiteren Versuch zu. „Close“ verwirft die Schlüssel, ein Link lässt sie für den nächsten Start liegen. So ändert ein abgebrochener Restore keine Keys (Entscheidung des Nutzers).
- **Kein Mitschleppen:** Eine Sicherung ohne Keys entfernt die Tabelle aus der Kopie, auch wenn die laufende Datenbank noch nicht übernommene Schlüssel eines Restores enthält.
- **Tests:** `core/tests/backup.rs` prüft: zu kurzes Passwort, kein Klartext in der Datei, falsches und richtiges Passwort, veränderte Datei, „Close“ verwirft, eine Sicherung ohne Keys trägt keine alten weiter. Dazu kommen ein Test der zentralen Liste in `secrets.rs` und Komponententests für Schalter und Passwortregeln (`backup-settings.test.tsx`) sowie für das Passwortfeld im Dialog (`restore-notice-dialog.test.tsx`).

## D202 – Tastatur und Fokus: ein Fokusring, sichtbare Menüeinträge, Fokus bleibt nach dem Entfernen

*2026-12-11*

Anlass: Audit vom 11.12. (`audit/2026-12-11_gesamtliste-befunde.md`, Paket 1: G2, G3, G4, G12 Teil Flag-Kästchen, G17, G22, G35 Teil Größengriffe; Quellen ta04 A1–A4, A10, ta05 D1, D6, D13, ta02 F5, F18).

- **Ein Fokusring (G2):** `Button` und 13 weitere Stellen zeichneten den Ring mit 50 % Deckkraft und 3 px (2,1–2,5:1 in den hellen Schemas, nötig 3:1). Jetzt überall `ring-2 ring-ring` in voller Farbe, wie an den übrigen 62 Stellen; als Konstante `FOCUS_RING`/`FOCUS_RING_INSET` in `src/lib/focus.ts`. Auch `destructive`-Knöpfe nehmen den gleichen Ring statt eines blassen roten. `contrast.test.ts` prüfte schon `--ring` gegen `background` mit 3:1; das ist jetzt genau das, was gezeichnet wird.
- **Menüeinträge (G3):** Der hervorgehobene Eintrag in Kontext- und „⋯“-Menüs war nur über `bg-accent` markiert (1,1:1). Neu: dieselbe Tönung plus ein 4 px breiter Balken links in `primary` (`MENU_ITEM_HIGHLIGHT`, ≥ 3:1 gegen `popover`, neuer Fall in `contrast.test.ts`). Kein Ring, weil Radix den Eintrag auch beim Hovern hervorhebt; eine kräftigere Tönung (`primary/10` oder `/15`) hätte den Text in Solarized dunkel unter 4,5:1 gedrückt (gemessen im Test, 4,1 bzw. 3,7:1). Die drei Auswahllisten (TMDB-Treffer, Sprachwahl, Cue-Liste im Visual Sync) bekommen den inneren Fokusring.
- **Fokus nach dem Entfernen (G4):** Verlässt die aktuelle Datei die Liste und ist der Fokus dabei verloren gegangen (er lag auf ihrer Zeile, im Detailkopf oder im Menü), springen Fokus und Auswahl auf die nachrückende Zeile, sonst auf die vorige (`successorAfterRemoval`), wie im Explorer. Liegt der Fokus woanders (z. B. „Clear done“), bleibt er dort. Das deckt Entf, das X im Detailkopf und „Remove from list“ im Menü mit einer Stelle ab. Profile und Slots in den Settings sind nicht geändert: ein Profil wird dort über einen Knopf im Profil selbst entfernt, der Fokus fällt danach auf die Seite (offen, siehe unten).
- **Toasts (G17):** Infos halten an, solange die Maus darüber oder der Fokus darin ist, und laufen danach von vorn (WCAG 2.2.1). Infos mit Knopf stehen 10 s statt 6 s.
- **Flag-Kästchen (G12, Teil):** Im Aus-Zustand Rand `border-muted-foreground` (≥ 4,5:1) statt `border-input` (1,2–1,9:1). Die Felder (Token `--input` in 20 Fassungen) bleiben ein eigener Plan.
- **Größengriffe im Audio-Sync (G35, A10):** Die beiden Trennlinien nehmen jetzt den Fokus (Pfeile ±16 px, Home = Standard), mit 2 px Linie im Fokus. Das ändert D175 („die Linien nehmen keinen Fokus“): die Pfeiltasten bleiben bei den Wellen (D147), solange keine Linie den Fokus hat; `separator` zählt in `audioSyncKeyAction` als Bedienelement, das die Pfeile selbst nutzt.
- **Wächter-Test (G22):** `src/test/style-guard.test.ts` liest alle Quelldateien (ohne Kommentare und Tests) und prüft die Verbote aus Abschnitt 9 des Style-Guides plus Schriftgrößen außerhalb der Skala, nacktes `rounded`, `outline-none`, Pixelwerte für Abstände, `bg-white`/`text-black` und den blassen Fokusring; `rounded-full` mit fester Anzahl je Datei (Sperrklinke). Jede Regel hat eine Beispielzeile, die sie fangen muss. Behobene Ausreißer: `text-lg` (Visual Sync → `text-base`), nacktes `rounded` (Seitenleiste), Fortschrittsbalken `rounded-full` → `rounded-pill`, dreimal `outline-none`, `hsl(var(--primary))` in einer Klasse (TMDB-Treffer, jetzt Balken wie in der Trefferliste), Schatten am `outline`-Knopf, „Stop“ im Subtitles-Tab als Abbruch-Stil statt `destructive` (F18). Der Style-Guide nennt keine fehlenden Dateien mehr ohne Hinweis „alte App, in Muxo noch nicht“.
- **Bewusst nicht geändert:** `h-[49px]` der Fußleiste (D125 begründet die Höhe; Höhen prüft der Test nicht, nur Abstände) und der Abschnittskopf der Seriengruppen (`text-xs font-bold uppercase`): ihn auf `text-2xs` zu setzen, machte die erste Ebene kleiner als die zweite; das gehört zu den Bausteinen aus G14.
- **Tests:** `selection.test.ts` (`successorAfterRemoval`), `file-list-remove-focus.test.tsx` (Entf → nachrückende Zeile, letzte Zeile → vorige, Fokus woanders bleibt), `toasts.test.ts` und `toaster.test.tsx` (Maus, Fokus, 10 s mit Knopf, Warnung ohne Uhr), `audio-sync-tab.test.tsx` (Griff per Tastatur), `audio-sync.test.ts` (Pfeil auf `separator`), `contrast.test.ts` (Menübalken), `style-guard.test.ts`. Gegenprobe: ohne das Fokussieren in `file-list.tsx` schlagen die Fokus-Tests fehl.
- **Offen:** Fokus nach „Remove“ eines Profils oder Slots in den Settings; Sichtprüfung der Menüs und des Rings in allen Schemas (`docs/e2e-pending.md`).

## D203 – Jobs-Stand gebündelt, kein Snapshot mehr je analysierter Datei

*2026-12-11*

Anlass: Audit vom 11.12. (`audit/2026-12-11_gesamtliste-befunde.md`, Paket 2: G7 Teil a, G8; Quelle ta07 P1-a, P2-a).

- **`JobsChanged` gebündelt (G7):** Jede Änderung eines Jobs schickte den ganzen Jobs-Stand sofort an das Fenster; bei 1000 Dateien in einer Analyse ≈ 1000 Events und Renders. Jetzt geht er wie `WorkChanged` über den Coalescer (`LIBRARY_SEND_INTERVAL`, 150 ms): nach einer ruhigen Zeit sofort, in einer Folge höchstens einmal je Intervall, und immer der neueste Stand (`coalesce::Latest`). Abbrechen und Wiederholen bekommen kein eigenes `now()`: der erste Event nach einer Pause geht ohnehin sofort, in einer laufenden Folge wartet er höchstens 150 ms.
- **Fehlschläge im Fenster:** Weil ein Job jetzt innerhalb eines Intervalls von „wartet“ direkt auf „fehlgeschlagen“ springen kann, ohne dass das Fenster „läuft“ je sieht, zählte die alte Erkennung („war aktiv, ist jetzt fehlgeschlagen“) solche Fehlschläge nicht. Neu (`jobMarks`/`newFailures` in `activity-center.ts`): ein fehlgeschlagener Job zählt, wenn er neu ist oder sich Zustand, Versuche oder Zeitstempel geändert haben. Der erste Stand nach dem Start gilt als bekannt (`useJobs().loaded`), damit alte Fehlschläge aus der Datenbank keine Meldung auslösen.
- **Kein Snapshot unter dem Lock (G8):** Die Analyse und die übrigen Jobs, die die Bibliothek ändern (Remux, Quick-Edit, Extrahieren, Untertitel, Sync, Audio, TMDB), bauten nach jeder Datei unter dem Library-Lock einen vollständigen `LibrarySnapshot`, den der Empfänger nur weiterreichte. Jetzt melden sie nur „geändert“ (`notify: Arc<dyn Fn()>`); den Snapshot baut der Coalescer der Bibliothek einmal je Intervall außerhalb dieses Pfads. `analyze` meldet dem Fortschritt nur noch `(done, total)`.
- **Messung** (`cargo test -p muxo-core --release --test perf_analysis -- --ignored --nocapture`, nur mkvmerge, Dateien als Hardlinks auf die Fixtures; vorher im Stand e8d06be, nachher mit diesem Plan, gleicher Rechner, nacheinander):

  | Dateien | vorher | nachher |
  |---|---|---|
  | 250 | 3,87 s (15,5 ms/Datei) | 3,77 s (15,1 ms/Datei) |
  | 500 | 7,99 s (16,0 ms/Datei) | 7,81 s (15,6 ms/Datei) |
  | 1000 | 18,19 s (18,2 ms/Datei) | 17,78 s (17,8 ms/Datei) |

  Im Kern also 2–3 % schneller, nicht die 16–36 % aus ta07; ein Lauf je Seite, die Streuung ist nicht bestimmt. Die Zeit je Datei wächst in beiden Ständen mit der Anzahl, der Snapshot war also nicht die Hauptursache. Nicht gemessen: die Zahl der Events und Renders im Fenster (vorher ≈ 1 je Datei, nachher höchstens ≈ 7 je Sekunde nach der Konstruktion des Coalescers); das ist der Teil von G7, den ta07 als „im Fenster noch nicht gemessen“ führt.
- **Tests:** `coalesce.rs` (`Latest` schickt nur den neuesten Wert einer Folge; `now()` sofort und nie doppelt), `core/tests/fixtures.rs` (Analyse meldet `(1,2)`, `(2,2)`), `activity-center.test.ts` und `use-job-failed.test.tsx` (Fehlschlag ohne sichtbares „läuft“ wird gemeldet, alte Fehlschläge beim Start nicht, Wiederholen und erneutes Scheitern zählt wieder). `cargo test --workspace` lief, weil das Job-System berührt ist.

## D204 – Fremde Dateien: 7-Zip ab 25.00, Archiv einmal lesen und begrenzen, Argon2 aus dem Backup begrenzt

*2026-12-11*

Anlass: Audit vom 11.12. (`audit/2026-12-11_gesamtliste-befunde.md`, Paket 3: G9, G30, G31; Quelle ta08 N1–N3). Archive von Jimaku und Backups kommen von außen und dürfen Muxo weder angreifbar machen noch blockieren.

- **7-Zip-Mindestversion (G9, N1):** RAR und 7z von Jimaku öffnet Muxo nur mit 7-Zip ab 25.00 (`SEVEN_ZIP_SAFE_FROM`): ältere Fassungen haben bekannte Lücken beim Lesen solcher Archive, und auf vielen Linux-Systemen ist `7z` noch das seit 2016 unveränderte p7zip 16.02. Unter Linux sucht Muxo deshalb `7zz` (7-Zip selbst) vor `7z`. Die Version fragt `seven_zip_for_downloads` bei jedem Download kurz ab (`7z i`), ein Update zählt also sofort. Ist 7-Zip zu alt oder ohne lesbare Version, gilt das wie „fehlt“ mit eigener Meldung; Settings › Tools zeigt den Hinweis zum Update (`OptionalToolStatus.tooOld`), die Online-Untertitel sperren die Datei vorab mit „Needs 7-Zip 25.00 or newer…“. Die Seitenleiste öffnet Archive des Nutzers weiter mit jedem gefundenen 7-Zip: das sind eigene Dateien, die Sperre dort wäre eine sichtbare Änderung ohne Auftrag.
- **Archiv einmal lesen, Anzahl begrenzen (G30, N2):** Bisher las Muxo für jeden Untertitel das ganze Verzeichnis des Archivs neu und probierte jedes Format durch. Jetzt listet `seven_zip_files` einmal, nur im Format der Endung (`-trar`/`-t7z`), und `read_seven_zip_listed` liest jeden Eintrag aus dieser Liste. Mehr als 500 Untertitel (`MAX_ARCHIVE_SUBTITLES`) weist Muxo ab, bevor einer gelesen wird, mit Verweis auf jimaku.cc; echte Staffelpakete haben einige Dutzend. Die Grenze für die Gesamtgröße (D197) bleibt.
- **Argon2 aus dem Backup (G31, N3):** Die Einstellungen stehen im Backup und kamen bisher ungeprüft in Argon2: 4 Mrd. Durchläufe oder 4 GiB Speicher hätten Muxo hängen lassen oder den Speicher erschöpft, noch bevor das Passwort geprüft ist. Erlaubt sind jetzt 8 MiB bis 1 GiB, 1–20 Durchläufe und 1–8 Lanes (Muxo selbst schreibt 19 MiB, 2, 1; die Spanne lässt einer späteren Fassung Luft nach oben). Alles andere gibt die bekannte Meldung „cannot be read by this Muxo“.
- **Tests:** `tools.rs` (Banner von p7zip 16.02 und 24.09 gesperrt, 25.00 und 26.06 erlaubt, ohne Version gesperrt), `core/tests/jimaku.rs` (501 Untertitel abgewiesen in unter 20 s, zu altes 7-Zip wird nicht gestartet), `core/tests/backup.rs` (zu viele Durchläufe, zu viel Speicher, zu viele Lanes: abgewiesen in unter 5 s), `subdl.test.ts` (`sevenZipUsable`). Ohne die Prüfung in `open_keys` hängt der Backup-Test, ohne die Obergrenze liest der Jimaku-Test 501 Dateien und meldet Erfolg.

## D205 – Gesperrte Knöpfe nennen ihren Grund überall

*2026-12-11*

Anlass: Audit vom 11.12. (`audit/2026-12-11_gesamtliste-befunde.md`, Paket 4: G5; Quellen ta02 F1, ta04 A7). Rund 20 Knöpfe hatten `disabled` und den Grund im `title`. `Button` setzt `disabled:pointer-events-none`, der Tooltip erschien also nie, und Tab übersprang den Knopf. Die Lösung gab es schon (`blockedProps`, D28-Nachtrag), sie war nur an ~6 Stellen im Einsatz.

- **Umgestellt auf `blockedProps`** (bleibt fokussierbar, sieht aus wie gesperrt, Klick ohne Wirkung, Grund im Tooltip und im Namen „…: not possible. Grund“): Abspielen einer Untertitelspur und Entfernen einer hinzugefügten (Spurtabelle), „Show mkvmerge command“ („Waits for the analysis“) und „Re-analyse“ („The analysis waits already“ bzw. gesperrt durch Remux, Quick-Edit oder Audio-Merge) im Detailkopf, „Edit in place“ (bisher von Hand gebaut), „Keep Muxo on top“, „Log in“ bei OpenSubtitles ohne Key, „Remove HI now“ in der HI-Vorschau („Nothing to remove“), „Export…“ und „Add to file“ in der Trefferliste und in den Details der Online-Untertitel, „Clear references“, „Clear other releases“, „Measure all“ und „Add tracks to N files“ im Audio-Sync, Play im Wellen-Dock, alle mpv-Knöpfe im Visual Sync („Show in mpv“, die Schritte, „Go to line“, „Play and back“, „Set A/B here“ mit „mpv shows the other scene: “Show in mpv” first“). Zwei eigene `<button>` ebenso: der Chip „Original language“ (gesperrt während eines Remux) und „Files“ im Audio-Sync (bleibt offen, solange eine Datei fehlt).
- **Neue Variante `ghost`** in `blockedProps` (Hover bleibt durchsichtig).
- **`disabled` bleibt**, wo es keinen Grund in Worten gibt: während etwas lädt oder läuft (`disabled={why === null && busy}`), bei leerer Liste, an Listenenden („Previous“/„Next“), für die Schalter „Move up/down“ in den Settings. Der Manual-Sync-Bereich zeigt seinen Grund schon als Text über den Knöpfen, ihre `title` beschreiben nur die Aktion; dort ist nichts geändert.
- **Nicht in diesem Plan:** Kontextmenü-Einträge der Seitenleiste mit Grund im `title` (Radix sperrt gesperrte Einträge ebenfalls für den Zeiger; dort gehört der Grund als Notiz in den Eintrag, wie es der Style-Guide für Menüs schon vorsieht) und gesperrte Kästchen mit Grund (Untertitel-Tab, Dienstauswahl). Beide brauchen eine eigene Gestalt und bleiben offen.
- **Wächter-Test** (`src/test/blocked-guard.test.ts`, Stufe 2 nach Abschnitt 10): liest alle `.tsx`-Quellen und meldet jeden `<Button>`, der `disabled` hat und im `title` einen Grund trägt (`??` oder eine Variable wie `why`, `blocked`, `…Off`, `…Blocked`); ein `disabled`, das nur ohne Grund gilt (`why === null && …`), ist erlaubt. Gegenprobe: mit den Komponenten aus e8d06be schlägt er fehl.
- **Tests:** `blocked.test.ts` (Variante `ghost`), `file-details-play.test.tsx` (Re-analyse während eines Remux fokussierbar, mit Grund im Namen, Klick ohne Wirkung), `opensubtitles-settings.test.tsx` (Log in ohne Key), `online-subtitles-source.test.tsx` (RAR ohne 7-Zip: Grund im Namen, Klick lädt nichts), `audio-sync-tab.test.tsx` (Namen und Sperre über `aria-disabled`).

## D206 – Hauptansicht ruhiger: kein „Enabled“, Spalten aus einer Quelle, Pillen nur mit Aussage

*2026-12-11*

Anlass: Audit vom 11.12. (`audit/2026-12-11_gesamtliste-befunde.md`, Paket 5: W1, W4, G6, G10, G11, G14, G24). Die Spurtabelle zeigte mehr Zeichen als Aussagen: eine Spalte, die fast nie etwas entschied, gelbe Hinweise für normale Umbenennungen, Pillen, die den Titel wiederholten.

- **„Enabled“ weg (W1):** Muxo schaltet jede behaltene Spur ein (`enabled_by_rules` in `proposal.rs`). Ist das Flag in der Datei aus, wird es mit Begründung „Switched on: …“ eingeschaltet (Slot-Text, wenn ein Slot die Spur nimmt); ein „Enabled“ von Hand aus älteren Ständen wird nicht mehr gelesen. Eine behaltene, aber ausgeschaltete Spur überspringen viele Player; behalten heißt in Muxo deshalb „an“ (Vorschlag W1 des Audits). Die Spalte verschwindet aus Spurtabelle und Bulk-Editor; die Spalte „Changes“ nennt „Enabled on“ weiter, damit sichtbar bleibt, was in die Datei geschrieben wird.
- **Spalten aus einer Quelle (ta05 D14):** Raster, Flag-Raster und Mindestbreite der Spurtabelle kommen aus `src/lib/track-columns.ts`; vorher standen dieselben Zahlen an fünf Stellen. Mindestbreite jetzt 60,75 rem (Buchstaben) bzw. 69 rem (Wörter). Test: `track-columns.test.ts`.
- **Bulk-Matrix lesbar (G24):** farbiger Text auf 15-%-Tönung mit voller Randfarbe statt Vordergrundtext auf starker Tönung (der fiel in Solarized und Everforest dunkel durch den Kontrasttest), Hover nur über den Rand, Kästchen 24 px. Neue Regel im Wächter-Test: farbiger Text auf mehr als 15 % Tönung.
- **Dateiliste verbreiterbar (G6):** Rand ziehen oder Pfeiltasten, 220–520 px, Standard 320 (vorher fest 320). Gespeichert als eigener Schlüssel `file_list_width` in den Einstellungen (keine Migration: die Einstellungen sind Schlüssel-Wert-Paare), beim Laden in die Grenzen geholt. Test: `core/tests/settings.rs`.
- **Chips und Pillen als Bausteine (G14):** `ui/chip.tsx` mit `FilterChip`, `ToggleChip`, `Pill`; die kopierten Klassen in Dateiliste, TMDB-Treffern, Originalsprachen-Dialog, Online-Untertiteln und Spurtabelle nutzen sie.
- **Gelb nur für „bitte prüfen“ (G10):** „was …“ und „no title in the file“ unter einem geänderten Titel sind grau; HI- und Forced-Pillen der Trefferliste sind neutral (gesetzt gefüllt, vermutet umrandet mit „?“). Das ist eine sichtbare Änderung, die das Audit vorschlägt; die Unterscheidung gesetzt/vermutet bleibt über Form und Fragezeichen.
- **Art-Pill nur mit Aussage (W4):** „Full“, „Forced“, „SDH“, „Commentary“ stehen nur, wenn der Titel die Art nicht schon nennt (`kindPillShown`: ganze Wörter wie forced/foreign, full/complete, sdh/hi/cc, commentary).
- **Folgentitel in Staffelgruppen (G11):** unter einer Staffel zeigt die Zeile, was nach dem Episodenkürzel kommt („Pilot.1080p.mkv“ statt „Another.Show.S01E02.Pilot.1080p.mkv“); der volle Name steht im Tooltip. Ohne Kürzel oder ohne Rest bleibt der ganze Name (`episodeRowName`, Test in `file-groups.test.ts`).
- **Tests:** `proposal.rs` (behaltene Spur wird eingeschaltet, mit Begründung; „Enabled“ von Hand ignoriert), `core/tests/settings.rs`, `track-columns.test.ts`, `track-changes.test.ts` (`kindPillShown`), `file-groups.test.ts`, `bulk-editor.test.tsx` (ohne Enabled), `style-guard.test.ts`. Layout (Ziehen, 1280 px, 150 %) in `docs/e2e-pending.md`.

## D207 – Settings speichern sich selbst, mit Undo; Suche; Gruppen neu

*2026-12-11*

Anlass: Audit vom 11.12. (`audit/2026-12-11_gesamtliste-befunde.md`, Paket 6: W8, W9, G1, G19, G20; Quellen ta02 F3, F4, F7, F9, ta05 D6). Entwürfe gingen beim Seiten- oder Reiterwechsel still verloren (File names, TMDB-Grenzen), drei Speichermodelle je Seite, 22 Seiten ohne Suche, „Tools“ an zwei Orten.

- **Regeln speichern sich selbst (W8, ersetzt den ausdrücklichen Speicherknopf aus D26):** `use-rules` speichert 800 ms nach der letzten Änderung (`RULES_SAVE_DELAY_MS`), einmal für eine Folge von Änderungen, weil jedes Speichern alle Vorschläge neu macht (D26). Danach ein Toast „Rules saved. Every file got new proposals.“ mit „Undo“, das die Regeln von vor diesem Speichern zurückschreibt; ein neuer Toast ersetzt den alten. Lehnt das Backend den Entwurf ab, bleibt er mit „Not saved: …“ und „Undo these changes“ stehen, der Punkt an Seite und Reiter zeigt das. Verlassen der Settings speichert, was noch wartet (`flush`). „Save rules“ und „Discard“ entfallen.
- **File names und TMDB-Grenzen (G1):** dasselbe über `useAutoSave` (`hooks/use-auto-save.ts`): speichert nach der Pause und beim Verlassen der Seite, mit Undo; Dateinamen nicht, solange die Vorschau die Vorlage als falsch meldet. Die Schlüssel der Dienste bleiben bei „Check & save“ (Netzaufruf, wie im Audit vorgeschlagen). Die übrigen Seiten speicherten schon beim Ändern.
- **Grenze:** Schließt man das Fenster innerhalb der 800 ms nach einer Änderung, ist sie weg; eine Rückfrage beim Schließen gibt es nicht. Das Fenster ist kurz genug, dass die Rückfrage mehr stört als nützt.
- **Suche (W9, G19):** Feld über der Navigation. `settings-index.ts` hält je Seite die Titel ihrer Abschnitte und Zeilen und Suchwörter („Wake on LAN“, „mpv“, „HI“); alle Wörter der Eingabe müssen vorkommen. Seiten ohne Treffer werden gedimmt, nicht ausgeblendet; unter einem Treffer stehen bis zu drei gefundene Begriffe; Enter öffnet den ersten Treffer. Ein Sprung an den Abschnitt fehlt: die meisten Abschnitte haben keinen Anker. Der Abdeckungstest liest die Seitendateien (wie der Wächter-Test) statt sie zu rendern.
- **Gruppen und Tools (G20):** „Files · Online services · System · App“; System enthält Tools, Servers, Power, Logging, Backup. Die Seite „Tools“ behält ihren Namen (rund 20 Texte nennen „Settings › Tools“) und bekommt oben „Status, install and update in the Tools view“; der Knopf „Tools“ im Kopf steht jetzt auf jedem Reiter und öffnet von dort die Tools-Ansicht in Main. Ein Umzug der ganzen Tools-Ansicht in die Settings wäre der größere Umbau aus dem Audit; er bleibt offen.
- **Nicht gemacht:** „Vorschau aus #3“ aus dem Auftrag ließ sich keinem Befund eindeutig zuordnen; der Rest von G32 (eine `Dot`-Komponente, ta05 D8) bleibt offen.
- **Tests:** `use-rules.test.tsx` (eine Speicherung für mehrere Änderungen, Undo, abgelehnter Entwurf bleibt, `flush`), `use-auto-save.test.tsx` (Undo, Speichern beim Verlassen, Zurückhalten ohne `ready`), `settings-index.test.ts` (Abdeckung, Suche).

**Nachtrag 2026-12-29 (Tiefenanalyse):** Zwei Fehler im Speichern.

- „Reset to defaults“ hielt nicht: Der alte Entwurf blieb stehen und wurde beim Verlassen der Settings zurückgeschrieben. Die Antwort auf den Reset ist jetzt immer der neue Entwurf.
- Beim Speichern waren die Felder gesperrt oder wurden danach neu aufgebaut; der Cursor war weg. Auf den Seiten für Regeln, Dateinamen, TMDB-Grenzen, Untertitel, Sync und Audio Sync bleiben Werte jetzt bedienbar. Knöpfe, die etwas starten (Reset aller Regeln, Schlüssel, silero), bleiben gesperrt, solange etwas läuft.
- Weil man jetzt während des Speicherns weiter ändern kann, laufen die Speichervorgänge nacheinander, der neueste zuletzt (`use-rules`, `use-auto-save`). Seiten, die bei jeder Änderung speichern, nehmen `put` aus `use-backend-value`: Der Wert gilt sofort, eine Ablehnung zeigt wieder den Stand des Backends.
- Das Backend schneidet Leerzeichen am Rand ab. Solange sich Entwurf und gespeicherter Stand nur darin unterscheiden, bleibt der Entwurf stehen (`sameButSpaces`), sonst verlöre „Web “ beim Weitertippen das Leerzeichen.
- **Tests:** `use-rules.test.tsx`, `use-auto-save.test.tsx`, `use-backend-value.test.tsx`, `auto-save-focus.test.tsx`.

## D208 – Online subtitles: nur fehlende Untertitel, FPS, eine Sprachangabe, Quelle als Pille

*2026-12-11*

Anlass: Audit vom 11.12. (`audit/2026-12-11_gesamtliste-befunde.md`, Paket 7: W5, W6, W7, G15, G25, G27, G28; Quellen ta02 F10, F13, F14, F16, ta05 D4, D11).

- **Dateiliste (W5):** zeigt zuerst nur Dateien, denen ein Untertitel fehlt, den die Regeln wollen; Filter-Chips „Missing subtitles · N“ und „All · N“. Die gerade gesuchte Datei oder Staffel bleibt stehen, auch wenn ihr Untertitel inzwischen da ist (`listedForSearch`), sonst verschwände sie unter der Hand. Die Auswahl wird nicht gespeichert: beim Start gilt wieder „Missing“. Hinter dem Label der Zeile steht die Bildrate der ersten Videospur („· 23.976 fps“), zum Vergleich mit der FPS-Spalte der Treffer. Die Pille „Missing: …“ nutzt `Pill` (Warnfarbe bleibt: das ist ein Prüffall).
- **Leerzustand (G28):** fehlt nirgends etwas, sagt die Liste „Every file has the subtitles your profiles ask for.“ mit „Show all files“.
- **Breite (G27):** die Liste nutzt `FileListAside` aus D206 und damit dieselbe gespeicherte Breite wie die Dateiliste in Main; zieht man an einer, folgt die andere.
- **Eine Sprachangabe (W7, G15):** die Spalte „Lang“ entfällt, die Sprache steht nur im Gruppenkopf, dort jetzt mit Kürzel. Über der Tabelle Sprach-Chips (`ToggleChip`, mit Anzahl) ab zwei Sprachen: keine an zeigt alle, sonst nur die gewählten.
- **Quelle (W6):** bei mehreren Diensten steht die Quelle als neutrale Pille vor „Release“, nicht mehr als grauer Text neben „Author“.
- **Filter „Show“ (G25):** Filter-Chips wie in Main statt Segment-Umschalter.
- **Banner schließbar (G28, ta02 F16):** die Banner über dem Inhalt (Library-Warnung, Regelhinweis, Drop-, Jobs-, Remux- und Library-Fehler) sind ein Baustein `AppBanner` mit Kopieren und Schließen; Schließen blendet nur aus, dieselbe Meldung erscheint wieder, wenn sie erneut kommt.
- **Nicht gemacht:** Roving-Tabindex in der Trefferliste (bis zu drei Tab-Stopps je Zeile, ta02 F10 Nebenbefund) und Fehler von Spuraktionen an der Spurtabelle statt oben (F16, zweiter Teil); die übrigen Fassungen von Fehlerzeilen und Leerzuständen (ta05 D11).
- **Tests:** `subdl.test.ts` (`listedForSearch`), `online-subtitles-source.test.tsx` (keine Spalte „Lang“, Sprach-Chips filtern), `app-banner.test.tsx`.

## D209 – „Compare cues“ für zwei gewählte Untertitel, Strg-Klick, gemeinsame Auswahlstile

*2026-12-11*

Anlass: Audit vom 11.12. (Paket 8, W3 mit G13 und G23; ta05 D3, ta02 F6).

- **Strg-Klick (W3):** im Tab Subtitles nimmt Strg+Klick (⌘ am Mac) auf eine Zeile sie in die Auswahl auf oder heraus, wie das Kästchen. Klicks auf Knöpfe, Felder und Menüs in der Zeile zählen nicht. Der Hinweis unter der Tabelle nennt es.
- **Compare cues (W3, G23):** sind genau zwei Zeilen gewählt, bieten Rechtsklick und das „⋯“ beider Zeilen „Compare cues…“. Das öffnet den Vergleich aus D159 mit genau diesen zwei Spuren (`second` im Dialog; die Auswahl im Dialog bleibt änderbar). Gesperrt mit Grund, wenn eine Zeile keinem Video zugeordnet ist, die zwei zu verschiedenen Videos gehören oder eine kein lesbares SRT ist (`comparePair`). Bei drei und mehr Gewählten erscheint der Eintrag nicht.
- **Auswahlstile (G13):** `src/lib/selection-styles.ts` mit `ROW_HOVER`, `ROW_SELECTED`, `ROW_SHOWN_IN_DETAILS`, wie der Style-Guide es vorsah. Die Tabelle im Tab Subtitles und die Trefferliste in Online subtitles nutzen sie; die übrigen Listen (Dateiliste, Queue, Einstellungsnavigation) folgen, wenn sie ohnehin angefasst werden. Die Kontrastfrage (grauer Text auf Tönung) ist damit nicht gelöst.
- **Nicht gemacht:** „⋯“ für einzelne Dateien in der Dateiliste von Main (G23, erster Teil).
- **Tests:** `subtitle-batch.test.ts` (`comparePair`), `subtitles-view.test.tsx` (Strg-Klick, Menüeintrag mit Grund).

## D210 – Taskleiste blinkt, wenn die Jobs im Hintergrund enden

*2026-12-11*

Anlass: Audit vom 11.12. (Paket 8, W10 mit G29; ta02 F20).

- **Was:** Endet der letzte wartende oder laufende Job, während Muxo nicht das aktive Fenster ist, bittet das Fenster um Aufmerksamkeit (`requestUserAttention`, `Informational`): unter Windows blinkt der Taskleistenknopf, bis man das Fenster holt. Der erste Stand nach dem Start zählt nicht als Ende (`jobsEnded`).
- **Abschaltbar:** Settings › Power › „When all jobs are done“ › „Flash the taskbar“, an ab Werk. Neuer Einstellungsschlüssel `finish_attention` (keine Migration), Commands `finish_attention`/`set_finish_attention`; die Rechte-Datei erlaubt `core:window:allow-request-user-attention`.
- **Warum keine Desktop-Benachrichtigung:** Sie bräuchte `tauri-plugin-notification` (Rust und npm), also eine neue Dependency; das ist ein Stoppgrund und bleibt eine Frage an den Nutzer. Das Blinken braucht nichts Neues und erfüllt den Kern (man merkt das Ende, ohne hinzusehen).
- **Linux:** ob und wie der Desktop das zeigt, hängt von ihm ab (Wayland kennt kein einheitliches Blinken); nicht geprüft.
- **G17 (Toast bleibt unter der Maus):** war schon mit Paket 1 erledigt. Erfolge bekommen weiter keinen Toast (D193).
- **Tests:** `finish-attention.test.ts`, `power-settings.test.tsx` (Schalter), `core/tests/settings.rs` (`the_finish_attention_is_on_until_switched_off`).

## D211 – Nutzungsmessung im Entwicklungs-Build, Tab „Usage“

*2026-12-11*

Anlass: Audit vom 11.12. (Paket 8, W2 mit G26; ta05 D12). Ziel: Daten für G23 („⋯“ für Dateien), G32/F11 (zwei Remux-Knöpfe) und G35/F17 (Tastenkürzel).

- **Nur im Entwicklungs-Build** (`import.meta.env.DEV`): ein Release zählt nichts und zeigt den Tab nicht. Die Daten liegen im `localStorage` des Webviews auf diesem PC (Schlüssel `muxo.usage.v1`), nicht in SQLite: keine Tabelle, keine Migration, nichts wird gesendet.
- **Was gezählt wird:** jeder benutzte Bedienteil (Knopf, Menüeintrag, Reiter, Schalter, Kästchen …) je Tab und Art (Klick, Taste, Rechtsklick), dazu jeder Wechsel zwischen Tabs. Ein Rechtsklick außerhalb eines Bedienteils zählt als „a row“ oder „elsewhere“. Der Name ist `data-usage`, sonst der zugängliche Name oder Text; Dateinamen und Zahlen werden ersetzt („Select …“, „Process # selected“), damit gleiche Knöpfe zusammen zählen und keine Dateinamen gespeichert werden.
- **Tab „Usage“:** Liste der Bedienteile nach Häufigkeit mit Heat-Balken, Filter-Chips je Tab, Tabelle der Wechsel zwischen Tabs (Zeile → Spalte, Tönung nach Anteil), „Refresh“, Kopieren als JSON, „Start anew“. Statt einer Heatmap über der Oberfläche eine Heat-Spalte: einfacher und ohne Positionsdaten, die sich mit der Fenstergröße ändern.
- **Farben (G26):** Heat und Fluss-Tönung nutzen `primary`, das jedes Schema setzt. `--chart-*` und `--waveform-added` bleiben bewusst schema-unabhängig (Style-Guide); die Ordner-Seitenleiste färbt Video und Untertitel jetzt mit `category-*` wie die Spurtabelle, Archive neutral (`secondary`). Werte für `--waveform-added` je Schema und dessen Kontrasttest bleiben offen.
- **Tests:** `usage.test.ts`, `usage-label.test.tsx`, `usage-view.test.tsx`.

## D212 – Restpaket des Audits: Dialoge, Lesbarkeit, Erststart, Hinweise

*2026-12-11*

Anlass: Audit vom 11.12. (Paket 9: G16, G18, G21, G33, G34, G36, H1–H5).

- **G18:** `DialogContent` hat `keepOnOutsideClick`. Dialoge mit Eingaben oder Auswahl schließen bei einem Klick daneben nicht mehr: Untertitel zuordnen, Staffel-Untertitel, beste Untertitel der Staffel, „Apply to other files…“, Originalsprache, Sync, Restore-Hinweis mit Passwort. Esc, X und Cancel schließen weiter.
- **G16:** entfernte Spuren, ausgeschaltete Profil-Slots und gedimmte Einträge der Seitenleiste sind grauer Text statt verblasster Block; Play-Symbole (gesperrtes mpv, Cue-Liste) ohne zusätzliche Blässe.
- **G21 (Teil):** die Verschiebe-Pfeile der Spurtabelle sind 18 × 24 px statt 12 × 16 px und haben den Fokusring der App. Zwei übereinanderliegende Pfeile in einer 48-px-Zeile erreichen 24 px Höhe nicht; die kompakte Knopfgröße und die übrigen kleinen Knöpfe bleiben offen.
- **G33:** der Text „not analysed yet“ verweist auf „Analysis stopped“ in Activity statt auf den gesperrten Knopf (reine Textänderung).
- **G34:** die leere Dateiliste sagt beim Erststart ohne TMDB-Schlüssel, wofür er dient, mit „Add a TMDB key“. Der Toast bei vorhandenen Dateien bleibt.
- **H2:** der Restore-Hinweis sagt: nur eigene Sicherungen einspielen, eine Sicherung bringt die Werkzeugordner mit.
- **H3:** enthält die mkvmerge-Zeile ein „"“, warnt der Dialog, sie nur in PowerShell 7 oder bash einzufügen.
- **H4:** `build.chunkSizeWarningLimit` 1600 kB mit Begründung in `vite.config.ts` (ein Bundle mit Absicht, ta07 P3-b). Issue #24 ist nicht angefasst.
- **Nicht gemacht:** G36 (Performance nur nach Messung, ta07 sagt ausdrücklich: erst messen), H1 (Argon2id-Werte, nur nach Rückfrage, D201), H5 (Tabs erst beim dritten Streifen vereinheitlichen).
- **Tests:** `assign-subtitles-dialog.test.tsx` (Klick daneben, schlägt ohne die Änderung fehl), `remux-command-dialog.test.tsx` (Warnung), `file-list-empty.test.tsx`. G16 und G21 sind Optik: E2E-Eintrag.

## D213 – Desktop-Benachrichtigung am Ende der Jobs

*2026-12-11*

Anlass: Antwort des Nutzers auf D210 („ja, eine echte Desktop-Benachrichtigung“).

- **Was:** Enden die Jobs, während Muxo nicht das aktive Fenster ist, zeigt Muxo zusätzlich zum Blinken (D210) eine Benachrichtigung des Systems: „Muxo: all jobs are done“ bzw. „Muxo: jobs ended, some failed“, darunter z. B. „2 jobs done, 1 failed.“ Gezählt werden nur die Jobs, die in diesem Durchlauf warteten oder liefen (`endText`). Beim ersten Mal fragt das System gegebenenfalls nach der Erlaubnis.
- **Einstellung:** derselbe Schalter wie D210, jetzt „Tell me when jobs are done“ (Settings › Power); Schlüssel `finish_attention` bleibt.
- **Neue Dependency:** `tauri-plugin-notification` 2 (Rust, MIT OR Apache-2.0) und `@tauri-apps/plugin-notification` (npm, MIT OR Apache-2.0); `cargo deny check` ohne Lizenzfehler. Rechte: `notification:default`. Unter Linux kommt `zbus` (D-Bus) mit.
- **Einschränkung:** Unter Windows zeigt eine Benachrichtigung aus `npm run tauri dev` als Absender ggf. PowerShell statt Muxo; erst die installierte App hat ihre eigene Kennung. Nicht in der laufenden App geprüft.
- **Tests:** `finish-attention.test.ts` (`endText`), `power-settings.test.tsx` (Schalter).

## D214 – Sicherungspasswort: strengere Werte und Anzeige der Stärke

*2026-12-11*

Anlass: Audit ta08 N4 (H1) und Antwort des Nutzers („Passwortwerte für Sicherung, daneben die Passwortstärke anzeigen“). Ändert D201.

- **Argon2id:** neue Sicherungen mit 64 MiB und 3 Durchläufen (statt 19 MiB, 2). Die Werte stehen wie bisher je Sicherung in der Datei; ältere Sicherungen öffnen mit ihren eigenen Werten. Die Grenzen aus D204 (8 MiB bis 1 GiB, bis 20 Durchläufe) bleiben.
- **Mindestlänge:** 12 Zeichen statt 8, im Backend (`check_password`) und in der Oberfläche. Gilt nur beim Anlegen einer Sicherung; beim Einspielen wird jedes Passwort angenommen, damit alte Sicherungen mit 8 Zeichen weiter aufgehen.
- **Stärke:** unter dem Passwortfeld ein Balken mit „weak / fair / strong“ und den geschätzten Bits (Länge × log2 des Zeichenvorrats; unter 50 schwach, unter 75 mittel). Die Schätzung sieht keine Wörter oder Muster und ist als grobe Schätzung beschriftet; sie sperrt nichts. Dazu der Satz, eine Passphrase aus mehreren Wörtern zu nehmen, weil die Datei Server-Logins und API-Keys enthält.
- **Tests:** `core/tests/backup.rs` (`new_backups_use_the_stronger_key_settings_and_a_longer_password`), `password-strength.test.ts`, `backup-settings.test.tsx`. Dass eine Sicherung mit den alten Werten noch aufgeht, folgt daraus, dass beim Öffnen die Werte aus der Datei gelesen werden (`open_keys`); einen Test mit einer echten alten Datei gibt es nicht.

## D215 – Online subtitles: alle Dateien, Umschalter, in der Zeile nur was fehlt

*2026-12-11*

Korrektur des Nutzers zu D208 (W5): gemeint war nicht, die Liste zu filtern, sondern in der Zeile nur das Fehlende zu zeigen.

- Die Liste zeigt wieder alle Dateien; man will auch für eine Folge mit Untertitel einen besseren laden können. Umschalter „Show all · N“ / „Only missing · N“, Standard „Show all“ (nicht gespeichert). Die gesuchte Datei bleibt bei „Only missing“ wie in D208 stehen.
- In der Zeile stehen keine Kürzel der vorhandenen Untertitel mehr, nur noch die Pille „Missing: …“. Was die Datei hat, steht im Tooltip des Labels („Has: English, German (forced)“).
- FPS in der Zeile und Leerzustand bei „Only missing“ bleiben aus D208.
- **Test:** `online-subtitles-source.test.tsx` (alle Dateien zu Beginn, keine Kürzel, Umschalter); schlägt mit dem alten Standard fehl.

## D216 – „Compare cues“ für zwei gewählte Spuren auch in Main

*2026-12-11*

Korrektur des Nutzers zu D209: gemeint war vor allem die Spurtabelle in Main.

- In der Spurtabelle wählt Strg+Klick (⌘ am Mac) auf eine Untertitelspur sie aus oder wieder ab; Klicks auf Knöpfe und Felder der Zeile zählen nicht. Gewählte Zeilen tragen `ROW_SELECTED` und `aria-selected`.
- Sind genau zwei gewählt, vergleicht „Compare cues…“ im Rechtsklick-Menü und im „⋯“ einer der beiden genau diese zwei (`second` im Dialog aus D209). Hat die andere keine lesbaren Cues, ist der Eintrag gesperrt mit „Track N has no cues Muxo can read.“. Ohne zwei Gewählte gilt weiter D159 (Muxo schlägt den Partner vor).
- Die Auswahl gilt je Datei und ist beim Wechsel der Datei leer. **Nachtrag (Nutzer gefragt, ja):** Esc hebt alle Markierungen auf einmal auf, außer ein Dialog oder Menü ist offen oder ein Feld hat den Fokus; deren Esc geht vor.
- **Tests:** `track-table-compare-cues.test.tsx` (zwei gewählte Spuren, gesperrter Partner, Abwählen).

## D217 – Bulk-Editor: Zeilen in der Reihenfolge des Profils

*2026-12-16*

Wunsch des Nutzers: In der Matrix einer Staffel oder Serie sollen die Zeilen so stehen, wie das Profil die Spuren ordnet, nach Untertitel-Art gruppiert, auch wenn nicht jede Folge jede Art hat (bei Originalsprache EN: Audio EN, Audio DE, Forced EN, Forced DE, Full EN, Full DE). Bisher galt die Dateireihenfolge der ersten Folge, in der eine Spur vorkam.

- `bulkTracks` liefert die Spuren in der Reihenfolge des Vorschlags (`proposal.tracks`, nach Slot aus `sort_key` in `core/src/proposal.rs`), nicht in der Dateireihenfolge. Das Backend bleibt unverändert.
- `bulkView` führt die Reihenfolgen aller Folgen zusammen (`rowOrder`, topologische Sortierung): Jede Folge sagt, welche Zeile vor der nächsten steht. Unter den Zeilen, vor denen nichts mehr stehen muss, kommt die erste nach Art, dann nach erstem Auftreten. So steht Forced EN vor Full EN, auch wenn die erste Folge kein Forced hat.
- Behaltene und entfernte Spuren einer Folge werden nicht verglichen: Der Vorschlag stellt entfernte ans Ende, ein Entfernen in einer Folge würde die Zeile sonst verschieben.
- Widersprechen sich Folgen (Reihenfolge per Hand), gewinnt die zuerst gesehene Zeile; die Arten bleiben in ihren Blöcken. Der Block „entfernt“ (D136) und das Festhalten beim Klick bleiben.
- Folge: Default per Zeile setzt bei zwei Spuren einer Zeile in einer Folge die zuerst vorgeschlagene, nicht mehr die erste der Datei.
- **Grenze:** Hat eine Folge nur Forced EN und eine andere nur Forced DE, sagt keine Folge, welche zuerst kommt; dann entscheidet das erste Auftreten. Sauber ginge das nur mit dem Slot-Index aus dem Backend.
- **Tests:** `bulk-tracks.test.ts` („rows in the profile's order“, Vorschlagsreihenfolge in `bulkTracks`).

## D218 – „Replace source“ läuft nie ein zweites Mal über sein eigenes Ergebnis

*2026-12-29*

Fund der Tiefenanalyse vom 2026-12-29: Endete Muxo nach dem Tausch, aber vor dem Ende des Jobs, bot die Aktivitätsliste „Retry“ an. Der Name des Originals hängt an der Kennung in den Job-Daten, die beim Retry gleich bleibt. Auf einem Netzlaufwerk (kein Papierkorb) ersetzte der zweite Tausch damit das liegen gebliebene Original, lokal kam die Tonspur ein zweites Mal hinzu.

- `MergeParams::reference_stamp` hält Größe und Änderungszeit der Referenz beim Einreihen. Bei „Replace source“ vergleicht `merge` sie, bevor etwas geschrieben wird, und lehnt bei Abweichung ab. Das trifft auch eine Referenz, die jemand anders geändert hat; der gemessene Versatz muss dann ohnehin nicht mehr stimmen.
- Liegt das Original eines früheren Versuchs noch da, lehnen `merge` und `swap_in` ab und nennen beide Dateien. Lässt sich der Name nicht prüfen, gilt er als belegt.
- Jobs aus älteren Versionen haben keinen Stempel; sie laufen weiter und sind durch die Prüfung auf das Original geschützt. Keine Migration, weil die Job-Daten JSON sind.
- **Tests:** `audio_merge.rs` (`a_second_swap_never_replaces_the_original`, `a_job_saved_before_the_stamp_is_read`) und `core/tests/audio_align.rs` (Retry nach dem Tausch mit und ohne liegendes Original).

## D219 – Remux und Quick-Edit schreiben nur mit der analysierten Datei

*2026-12-29*

Fund der Tiefenanalyse vom 2026-12-29: Wurde eine Datei nach der Analyse ersetzt oder geändert, lief der Remux mit dem Plan der alten Spuren, und die Kontrolle danach (D131) verglich nur mit diesem Plan. Quick-Edit verglich Anzahl, Nummer, Art und Codec der Spuren, aber keine Sprache.

- Die Liste behält den Stempel (Größe, Änderungszeit) jeder Analyse auch im Speicher (`Library::analysed_stamp`); in der Datenbank stand er schon. `library::check_unchanged` vergleicht ihn mit der Datei, in beiden Jobs vor dem ersten Schreiben. Ohne Stempel gilt die Datei als geändert.
- Der Job schlägt fehl und nennt den Grund. Muxo analysiert nicht von selbst neu, weil der Nutzer den neuen Vorschlag erst sehen soll. Nach „Re-analyse“ läuft „Retry“ durch.
- Auch eine nur neu gesetzte Änderungszeit zählt als Änderung, wie schon beim Laden der Liste.
- Der Spurvergleich in `quick_edit.rs` bleibt, weil er den Aufruf von mkvpropedit selbst schützt.
- **Tests:** `remux_job.rs` (`a_file_changed_since_its_analysis_is_not_remuxed`), `quick_edit.rs` (`a_file_changed_since_its_analysis_is_not_edited`).

## D220 – Untertitelzeiten: lesen wie mkvmerge, Unlesbares nie als 0

*2026-12-29*

Fund der Tiefenanalyse vom 2026-12-29: `drift::timestamp_ms` las nur genau `HH:MM:SS,mmm` und lieferte sonst 0, wie die alte App. „Shift“ und Visual Sync rechneten mit dieser 0 weiter und schrieben sie zurück: Zeilen mit `0:00:05,000` landeten am Anfang des Films.

- `timestamp_ms` liefert `Option`. Gelesen wird, was auch mkvmerge liest (mit v82 ausprobiert): einstellige Stunden, Minuten und Sekunden, mehr als 99 Stunden, `,` oder `.`, keine oder eine andere Zahl Nachkommastellen (`,5` ist eine halbe Sekunde, `,05` sind 50 ms).
- **Verschieben und Visual Sync** (`retime.rs`) lehnen den ganzen Untertitel ab, wenn eine Zeit unlesbar ist, und nennen die Zeile. Es wird nichts geschrieben. Geschrieben werden Zeiten immer als `HH:MM:SS,mmm`.
- **Prüfung nach dem Sync** (D102): Ein Zeilenpaar mit unlesbarer Zeit wird ausgelassen. Sein vermeintlicher Sprung ließ einen guten Sync ungleichmäßig aussehen.
- **Zeilenliste** (D97): zeigt die Zeit, wie sie in der Datei steht; nur für Position und Vergleich gilt eine unlesbare als 0.
- Die HI-Entfernung übernimmt Zeiten weiter unverändert als Text.
- **Offen:** Blöcke, die nur eine Zeile mit Leerzeichen trennt, liest `srt::parse` weiter als einen.
- **Tests:** `drift.rs`, `retime.rs`.

## D221 – Der Remux-Knopf nimmt nur bereite Dateien und nennt die zu prüfenden

*2026-12-29*

Fund der Tiefenanalyse vom 2026-12-29: „Remux all 11 ready“ stand neben dem Filter „Ready 1“, weil nur der Filter Dateien mit Prüfbedarf weglässt. Und nach dem Remux von fünf ausgewählten Dateien bot der Knopf wieder „Remux 5 selected“ an; ein Klick schrieb alle fünf noch einmal.

- **Eine Regel** (`remuxChoice`, `src/lib/remux-jobs.ts`) für Auswahl, Staffel, Serie und alle: Der Knopf nimmt, was das Backend bereit nennt (D83). Erledigte, gerade geschriebene und nicht analysierte Dateien bleiben draußen; der Tooltip zählt sie.
- **Text:** mit Dateien im Prüfbedarf „Remux all 11 (10 to review)“, sonst wie bisher „Remux all 11 ready“. „Ready“ steht nie neben einer Zahl, die Prüfbedarf enthält.
- **Zweiter Remux** bleibt möglich, aber nur bewusst: „Remux again“ an der Datei oder „Remux“ im Rechtsklick-Menü.
- Ohne Datei ist der Knopf gesperrt mit Grund (Style-Guide §7) statt `disabled`.
- Unter 1280 px Fensterbreite entfällt die sichtbare Beschriftung „Output folder:“ (für Screenreader bleibt sie), damit der längere Text des Knopfs den Fortschritt nicht früher verdeckt als vorher (gemessen: ab etwa 1180 px, wie bisher).
- Die Auswahl selbst bleibt nach dem Remux bestehen, damit weitere Aktionen auf dieselben Dateien möglich sind.
- **Tests:** `remux-jobs.test.ts`, `remux-bar-after-jobs.test.tsx`.

## D222 – Kopf der Staffel- und Serienansicht: Knöpfe unter dem Titel, „Confirm“ an der Warnung

*2026-12-29*

Fund der Tiefenanalyse vom 2026-12-29: Titel, Zähler und bis zu fünf Bedienelemente teilten sich eine Zeile, in der nur der Titel schrumpfen durfte. Bei 1400 × 800 mit offener Ordnerleiste verschwand er. Und die Ansicht warnte „uncertain match“, ohne eine Möglichkeit zum Bestätigen.

- Oben stehen Titel, Staffel, Zähler und „⋯“. Die übrigen Knöpfe stehen in der Zeile der Originalsprache und brechen bei wenig Platz darunter um. Gemessen in Chromium: Der Titel „The Twilight Zone“ bleibt mit Ordnerleiste bis 1120 px Fensterbreite ganz lesbar, ohne Überlappung bis 1000 px.
- „Confirm“ (D185) steht wie bei einer einzelnen Datei neben der Warnung. Der Treffer gehört der Serie, eine Folge genügt deshalb.
- **Tests:** `group-view.test.tsx`; das Aussehen in der App steht in `docs/e2e-pending.md`.

## D223 – Meldungen nennen höchstens drei Dateien, „Copy“ kopiert alle

*2026-12-29*

Fund der Tiefenanalyse vom 2026-12-29: Remux, „Edit in place“, Hinzufügen, Undo und Änderungen an vielen Dateien nannten in der Meldung jede ausgelassene Datei mit Grund. Bei 41 Dateien war sie 2410 px hoch, der Knopf zum Schließen lag außerhalb des Fensters.

- `shortMessage` (`src/lib/short-list.ts`) formuliert eine Meldung zweimal: `text` nennt drei Einträge und „and 38 more“, `full` alle. Gezeigt wird `text`, „Copy“ kopiert `full` (`Toast.full`).
- Zusätzlich ist der Text eines Toasts höchstens 15 rem hoch und scrollt darüber hinaus. Das deckt auch lange Texte ab, die keine solche Liste sind (Papierkorb, Staffelpakete).
- Die Banner über dem Inhalt (`AppBanner`) sind unverändert.
- **Tests:** `short-list.test.ts`, `toaster.test.tsx`.

## D224 – Zustand nie nur über Farbe: Bulk-Matrix, Flags entfernter Spuren, native Kästchen

*2026-12-29*

Fund der Tiefenanalyse vom 2026-12-29.

- **Native Bedienelemente:** `color-scheme` fehlte, leere Kästchen leuchteten in den dunklen Fassungen weiß und fielen stärker auf als angehakte. Es steht jetzt am Grundblock (`light`) und an `.dark` (`dark`) und gilt damit für alle Schemata; `registry.test.ts` prüft es.
- **Flags entfernter Spuren** (D97, Nachtrag 3): grau statt blau, sonst wirkten mehrere Untertitel zugleich als Default. Der Tooltip sagt „on in the file“ bzw. „on, set by you“.
- **Bulk-Matrix:** „6/6“ stand bei behaltenen und entfernten Spuren gleich da. Entfernt trägt jetzt „×“, teilweise „−“, in einer Staffel mit mehreren Spuren je Folge „1/2“; „✓“ steht bei einem eingeschalteten Flag einer Staffel. Die Legende zeigt dieselben Zeichen.
- **Tests:** `registry.test.ts`, `track-table-removed-flags.test.tsx`, `bulk-editor.test.tsx`.

## D225 – Leere Sprachen benennen, Texte ohne Internes

*2026-12-29*

Fund der Tiefenanalyse vom 2026-12-29.

- **Online subtitles:** Gesuchte Sprachen ohne Treffer fehlten einfach in der Liste. Der Kopf der Treffer sagt jetzt „No results in German.“ (`noResultsNote`); sind nicht alle Seiten geladen, „so far: 3 of 7 pages are loaded“. `PT-BR` zählt für das gesuchte `PT`. Ganz ohne Treffer bleibt der bisherige Text.
- **„Add to episodes…“** nennt das Tageskontingent des benutzten Dienstes statt immer das von SubDL; ohne bekanntes Kontingent (SubSource, Jimaku, mehrere Dienste) entfällt der Satz.
- **Lange Hinweise in Settings** (`LongHint`): zwei Sätze sichtbar, der Rest als Liste hinter „More“. Nichts gekürzt.
- **Entscheidungsnummern** wie „(D174)“ standen in zwei Texten von Audio sync; `style-guard.test.ts` meldet sie künftig in jedem Text der Oberfläche. Die Hilfe im Bulk-Editor nennt „Enabled“ nicht mehr (D206).
- **Tests:** `subdl.test.ts`, `online-subtitles-source.test.tsx`, `season-best-dialog.test.tsx`, `profiles-editor.test.tsx`, `style-guard.test.ts`.

## D226 – Unvollständige Quelle: vorher ablehnen, sonst Laufzeit melden

*2026-12-29*

Fund der Tiefenanalyse vom 2026-12-29: Eine abgeschnittene MKV (Kopie abgebrochen oder noch nicht fertig) liest mkvmerge v82 ohne Warnung bis zum Ende und schreibt mit Exit-Code 0 einen verkürzten Film; Muxo meldete „Done“. D219 fängt nur Dateien ab, die nach der Analyse noch wuchsen.

- **Vor dem Schreiben** (`matroska::check_complete`): Das Segment einer MKV nennt am Anfang seine Größe. Ist die Datei kürzer, lehnen Remux und „Edit in place“ ab („… is incomplete: 3.1 of 7.4 GB are there“). Keine Aussage und damit keine Ablehnung bei anderen Formaten und bei unbekannter Größe (Live-Aufnahme).
- **Nach dem Remux:** Ist das Ergebnis mindestens 10 s und 1 % kürzer als die Quelle laut ihrem Kopf, steht das in `differences` („Done · differs from the plan“, wie D131). Das trifft Dateien, deren Größe stimmt, deren Rest aber leer oder unlesbar ist. MP4 nennt mkvmerge ohne Laufzeit, dort entfällt der Vergleich.
- **Gewählt vom Nutzer:** ablehnen statt trotzdem remuxen und melden. Eine beschädigte MKV, der nur das Ende fehlt, lässt sich mit Muxo also nicht mehr remuxen.
- **Grenze:** War eine entfernte Spur deutlich länger als der Film, kommt der Hinweis zu Unrecht; die Datei bleibt in jedem Fall.
- **Tests:** `matroska.rs`, `remux.rs` (Einheitstest der Schwelle), `core/tests/remux.rs` (`an_incomplete_film_is_never_done_without_a_word`), `core/tests/quick_edit.rs` (`an_incomplete_file_is_not_edited`).
- **Nachtrag 2026-12-29, Audio Sync:** „Replace source“ und „New file“ prüfen vor dem Schreiben den Film und die Datei mit der neuen Tonspur genauso. Vorher ersetzte „Replace source“ einen halben Film und meldete Erfolg; ein Längenvergleich hilft dort nicht, weil der Kopf weiter die volle Laufzeit nennt. Test: `core/tests/audio_align.rs` (`an_incomplete_file_is_not_merged`).

## D227 – Unbekannte Originalsprache: Tonspuren vorerst behalten

*2026-12-29*

Fund der Tiefenanalyse vom 2026-12-29: Ohne Originalsprache (kein TMDB-Treffer oder kein TMDB, kein Original-Flag) passt der Platz „Original“ auf keine Spur. Von Englisch und Deutsch blieb nur Deutsch, die Originaltonspur fiel weg, und unter „Review“ stand die Datei nicht.

- **Regel** (`keep_maybe_original`): Hat das Profil einen eingeschalteten Platz „Original“ für Audio, bleibt jede Tonspur ohne Platz, auch eine ohne Sprache, bis die Originalsprache bekannt ist. Danach gelten die Regeln wie bisher.
- **Nicht betroffen:** Kommentarspuren (nie der Originalton), von Hand entfernte Spuren, Dateien mit nur einer Tonspur zur Wahl, Spuren mit einem Platz (auch die doppelten, die „Best only“ entfernt) und Untertitel.
- **Bedingungen** (D137) sehen die vorerst behaltenen Spuren nicht, sonst fiele ihretwegen eine andere weg.
- **Anzeige:** Grund an der Spur, Hinweis über den Spuren, „original language unknown“ in der Dateiliste, und die Datei zählt unter „Review“ (`Proposal.maybe_original`). Blockiert nichts, wie D27.
- **Folge:** Ohne TMDB stehen mehr Dateien unter „Review“.
- **Tests:** `proposal.rs` (vier Fälle), `library/facts.rs`, `core/tests/proposal.rs`. Tests, die eine entfernte englische Tonspur brauchen, setzen jetzt eine Originalsprache.

## D228 – SSH-Einrichtung: Muxos Schlüssel immer in eigener Zeile

*2026-12-29*

Fund der Tiefenanalyse vom 2026-12-29: Endete `authorized_keys` ohne Zeilenumbruch, hängte der Befehl der Einrichtung (D51) Muxos Zeile an den letzten Schlüssel. Muxos Schlüssel galt dann nicht, ein Schlüssel ohne Kommentar auch nicht mehr, und der angezeigte Befehl zum Entfernen löschte die verklebte Zeile samt dem fremden Schlüssel.

- **Eintragen** (`install_command`): Fehlt der letzten Zeile der Umbruch, kommt er vorher dazu. Weiter POSIX sh.
- **Entfernen** (`removeKeyCommand`): nur Zeilen, die mit `restrict,command=` beginnen, also von Muxo stammen.
- **Bewusst nicht:** Bereits verklebte Zeilen repariert Muxo nicht; an fremden Schlüsseln ändert es nichts. Wer eine hat, trennt sie von Hand.
- **Tests:** `ssh.rs` führt den Befehl in einer echten Shell aus (keine Datei, leer, mit und ohne Umbruch, je zweimal), `ssh-guide.test.ts`. Auf einem echten Server nicht geprüft.

## D229 – Fehlende Dateien verlieren nichts (NAS aus)

*2026-12-29*

Fund der Tiefenanalyse vom 2026-12-29: Startete Muxo ohne das NAS, verwarf es die gespeicherte Analyse aller Dateien darauf. War das NAS wieder da, liefen sie neu durch die Analyse, und die nahm „Done“ weg (D27). „Remux all“ hätte sie noch einmal geschrieben.

- **„Missing“ wird nicht mehr gespeichert**, wenn es ein Ergebnis gibt: Die Zeile in `library_files` bleibt, wie sie war. Beim nächsten Start gilt sie wieder, solange Größe und Änderungszeit stimmen (D17).
- **Rückkehr, während Muxo läuft** („Re-analyse“, erneutes Hinzufügen): Die Datei wird neu analysiert, „Done“ bleibt bei gleicher Größe und Änderungszeit (`Library.gone`), auch wenn dazwischen eine Analyse an einem fehlenden Tool scheitert.
- **Unverändert:** Eine geänderte Datei verliert „Done“, ebenso „Re-analyse“ bei einer Datei, die nie fehlte. Muxo merkt weiterhin nicht von selbst, dass das NAS wieder da ist.
- **Tests:** `core/tests/library.rs` (`done_survives_a_start_without_the_file`, `done_goes_when_the_file_comes_back_changed`, `a_deleted_file_is_missing_until_it_comes_back`).

## D230 – „Retry“ hält die Sperren eines neuen Jobs ein

*2026-12-29*

Fund der Tiefenanalyse vom 2026-12-29: Ein wiederholter Job behält seine Nummer. Ein Sync, der neben einem später gestarteten Remux derselben Datei wiederholt wurde, lief deshalb gleichzeitig, und ein wiederholter Remux schrieb den Film ein zweites Mal, obwohl schon ein neuer wartete.

- **Reihenfolge** (`claim_next`, D132): Ein Job wartet auf ältere Jobs seiner Datei und auf jeden, der in der anderen Spur schon läuft.
- **Ablehnen** (`core/src/retry.rs`): „Retry“ prüft dasselbe wie der Auftrag, der den Job anlegt: Remux, Quick-Edit und Audio-Merge schließen sich aus; Sync, HI-Entfernung und „Add as track without HI“ gehen nicht während eines solchen Jobs; je Untertitel läuft nur ein Sync oder eine Verarbeitung, je Tool eine Installation. Wartet oder läuft genau derselbe Job schon, wird ebenfalls abgelehnt.
- **Unverändert:** Ein wiederholter Remux wartet auf einen laufenden Sync, wie ein neuer. Exportieren und Analysieren warten, statt abgelehnt zu werden.
- **Tests:** `core/tests/jobs.rs` (`a_retried_job_waits_for_a_younger_one_of_its_file`, `a_retry_is_refused_like_a_new_job`).

## D231 – Sicherung auch bei beschädigter Datenbank einspielen

*2026-12-29*

Fund der Tiefenanalyse vom 2026-12-29: Eine Sicherung ließ sich nur einspielen, wenn sich die aktuelle Datenbank öffnen ließ, also gerade dann nicht, wenn man sie braucht.

- **Einspielen ohne Datenbank:** „Restore from backup…“ braucht nur den Datenordner. Das Banner „Jobs are unavailable“ hat dafür den Knopf „Restore a backup“.
- **Nicht lesbar** heißt: SQLite meldet die Datei oder ihre Dateiliste als beschädigt, oder sie stammt von einer neueren Muxo-Version (`Db::try_open`). Dann kommt auch die Dateiliste aus der Sicherung (sonst bleibt sie, D192). Eine nur gesperrte oder nicht erreichbare Datenbank zählt nicht dazu; dann scheitert das Einspielen wie bisher und ändert nichts.
- **Nichts geht verloren:** Die alte Datenbank bleibt als `muxo.db.damaged` im Datenordner, samt übrig gebliebenem Journal. `muxo.db.bak` bleibt, wie es war. Kopien hinzugefügter Untertitel, die in der Liste aus der Sicherung fehlen, löscht dieser Start nicht als verwaist (D96), sondern verschiebt sie nach `subtitles-before-restore`.
- **Hinweis:** Der Dialog „Database restored“ nennt beides und erscheint dann auch, wenn nichts einzurichten ist.
- **Tests:** `core/tests/backup.rs` (ganz, halb und nur in der Dateiliste beschädigt, neuere Version, gesperrt, beschädigte Sicherung), `core/tests/external.rs` (`copies_of_a_lost_file_list_are_set_aside`), `restore-notice-dialog.test.tsx`. Der Start der App damit steht in `docs/e2e-pending.md`.

## D232 – Nicht gespeicherte Änderungen holt die nächste Speicherung nach

*2026-12-29*

Fund der Tiefenanalyse vom 2026-12-29: Scheiterte das Speichern der Dateiliste und klappte das nächste, verschwand die Warnung, die erste Änderung fehlte aber nach dem Neustart. Auch die Hinweise vom Laden („… could not be read“) verschwanden mit der nächsten Speicherung.

- **Nachholen** (`Library::save`): Was nicht gespeichert werden konnte, bleibt im Speicher. Die nächste Änderung schreibt alles in der alten Reihenfolge in einer Transaktion. Erst dann geht die Warnung. Muxo versucht es nicht von selbst erneut, und beim Schließen ist verloren, was noch fehlt; das sagt die Warnung.
- **Lehnt die Datenbank eine Änderung wegen ihres Inhalts ab** (Constraint), würde sie alle späteren aufhalten. Sie wird verworfen, und die Warnung nennt das bis zum Neustart.
- **Hinweise vom Laden** bleiben, bis der Nutzer sie schließt (D208).
- **Nicht betroffen:** Regeln und Einstellungen; sie melden den Fehler sofort und ändern dann nichts.
- **Tests:** `core/tests/library.rs` (`what_could_not_be_saved_is_saved_with_the_next_change`, `a_change_the_database_refuses_does_not_block_the_next`, `unreadable_stored_changes_are_dropped_and_reported`).

## D233 – Doppelte Untertitelformate: ein kurzer Untertitel verdrängt keinen vollständigen

*2026-12-29*

Fund der Tiefenanalyse vom 2026-12-29: Bei gleichem Namen und gleicher Sprache bleibt das bevorzugte Format (D25). Eine nicht markierte Forced-SRT mit 30 Einträgen verdrängte so einen vollständigen PGS-Untertitel.

- **Regel** (`remove_duplicate_formats`): Hat ein Untertitel weniger als ein Viertel der Zeilen des längsten seiner Gruppe und dieser mindestens 100, gilt er nicht als Kopie. Beide bleiben, der Grund an der Spur nennt die Zahlen. PGS zählt je Zeile zwei Pakete und wird dafür halbiert.
- **Bewusst nicht:** Der kurze Untertitel wird nicht als Forced markiert; die Erkennung aus der Cue-Anzahl vergleicht weiter nur gleiche Formate (D22). Ohne bekannte Cue-Anzahl bleibt es bei D25.
- **Tests:** `proposal.rs` (`a_short_subtitle_does_not_replace_a_full_one`).

## D234 – Sprachcodes, die mkvmerge nicht kennt

*2026-12-29*

Fund der Tiefenanalyse vom 2026-12-29: `Film.jp.srt` bekam die Sprache `jp`. mkvmerge kennt sie nicht und bricht ab, der Remux scheiterte. Ebenso bei `en-UK` von Hand.

- **Dateinamen** (`language::code_in_name`): Als Sprache zählen nur Codes aus ISO 639, aus drei Buchstaben nur solche mit zweibuchstabigem Gegenstück und acht weitere (`yue`, `fil` …), denn `men` und `new` sind auch Sprachen. Häufige Ländercodes ohne eigene Sprache werden übersetzt (`jp` → `ja`, `cz`, `gr`, `dk`, `ua`, `cn`, `vn`). Alles andere, etwa eine Release-Gruppe, gehört zum Namen.
- **Von Hand** (Spur, Audio Sync): Ein unbekannter Code wird abgelehnt, mit Vorschlag („Did you mean ja?“). Regeln nehmen weiter jeden Code an, weil „Language codes“ gerade falsche Codes zuordnet.
- **Beim Schreiben:** Steht ein solcher Code in der Quelldatei oder aus einer älteren Version in der Liste, übergeben Remux und „Edit in place“ ihn nicht. Die Datei wird geschrieben, eine fehlende Sprache nennt der Vergleich mit dem Plan (D131).
- **Tests:** `language.rs`, `sidecar.rs`, `core/tests/remux.rs` (`a_language_mkvmerge_does_not_know_does_not_stop_the_remux`).

## D235 – Untertitel neben dem Video: jede Schrift und Release-Gruppen

*2026-12-29*

Fund der Tiefenanalyse vom 2026-12-29: Beim Vergleich der Namen zählten nur Buchstaben von a bis z. Zwei japanische Filme desselben Jahres galten als gleich, `Амели.srt` passte zu keinem Video. Und das Ende von `Film-EVO.srt` galt als Sprache, die Datei passte dann nicht mehr zu `Film-EVO.mkv`.

- **Alle Schriften** zählen (`normalized`). Folge: `Amelie.srt` und `Amélie.mkv` gelten nicht als gleich, wie bisher.
- **Neben dem Video** (`read_name_beside`): Beginnt der Name des Untertitels mit dem des Videos, stehen Sprache und Kennzeichen erst dahinter. `Get.It.srt` neben `Get.It.mkv` ist nicht Italienisch.
- **Mindestlänge** für einen sicheren Vorschlag (D44) zählt Zeichen statt Bytes.
- **Tests:** `sidecar.rs`.

## D236 – SRT lesen wie mkvmerge: Trennzeilen mit Leerzeichen, Leerzeilen im Text

*2026-12-29*

Fund der Tiefenanalyse vom 2026-12-29: Enthielt die Zeile zwischen zwei Untertiteln ein Leerzeichen, las Muxo beide als einen. „Remove HI“ und die Synchronisation schrieben sie dann so zurück.

- **Regel** (`srt::parse`): Ein Untertitel beginnt nach einer leeren oder nur aus Leerraum bestehenden Zeile mit Nummer und Zeitzeile. Alles andere nach einer Leerzeile gehört zum Untertitel davor, wie bei mkvmerge `[VERIFIED]` (v82). Bisher ließ Muxo solchen Text weg, er ging beim Zurückschreiben verloren.
- **Unverändert:** Ohne Trennzeile zwischen zwei Untertiteln bleibt es einer, auch bei mkvmerge.
- **Tests:** `srt.rs`.

## D237 – Audio Sync: beide Spuren eines Paars bleiben auch bei kleinem Limit

*2026-12-29*

Fund der Tiefenanalyse vom 2026-12-29: Reicht „Decoded audio“ (D153) nicht für beide Spuren, warf die zweite die erste hinaus. Für Bild und Ton fehlte dann immer eine, und das Dekodieren begann von vorn.

- **Regel** (`audio_align::Room`): Messen und Ton vorbereiten nennen beide Spuren. Beide bleiben samt der Fassung zum Hören, auch über dem Limit. Für zwei lange Filme sind das rund 1,6 GB.
- **Danach** gilt das Limit wieder: Beim nächsten Paar gehen sie als Erste.
- **Tests:** `audio_align.rs`, `core/tests/audio_align.rs` (`both_tracks_of_a_pair_stay_within_a_small_limit`).

## D238 – „Sync to audio“: Tonspuren, die später beginnen

*2026-12-29*

Fund der Tiefenanalyse vom 2026-12-29 und offene Frage aus D141: Begann die Tonspur 1,5 s nach dem Bild, hielt „Sync to audio“ ihren ersten Ton für den Filmanfang. Die Untertitel lagen danach um diese 1,5 s falsch.

- **Regel:** Der herausgeschnittene Ton beginnt wie bei Audio Sync bei Zeit 0 des Films, davor steht Stille. Der Schalter `on_timeline` entfällt, es gibt nur noch diesen Weg.
- **Behaltener Ton** aus einer älteren Version (D122) wird nicht mehr genommen (neuer Name mit `-t0`) und geht mit den alten Regeln weg.
- **Tests:** `core/tests/audio_align.rs` (`the_audio_for_a_sync_lies_on_the_time_of_the_film`), dort statt in `sync.rs`, damit die CI ihn ausführt.

## D239 – Visual sync: Szenen bleiben an ihrer Zeile

*2026-12-29*

Fund der Tiefenanalyse vom 2026-12-29: Die Szenen A und B merkten sich nur die Nummer ihrer Zeile. Entfernte „Remove HI“ davor Zeilen, zeigten beide auf andere, und „Apply“ verschob den Untertitel falsch.

- **Regel** (`findLine`): Eine Szene merkt sich Nummer, Zeit und Text. Gesucht wird die Zeile mit gleicher Zeit und gleichem Text, dann mit gleicher Nummer und gleichem Text (alles verschoben), dann mit gleicher Zeit (Text geändert).
- **Vorgabezeilen** (D105, die fünfte von vorn und hinten) werden festgehalten, sobald an der Szene gearbeitet wurde.
- **Gibt es die Zeile nicht mehr,** beginnt die Szene neu und steht auf „Not set“.
- **Tests:** `visual-sync.test.ts`.

## D240 – mpv im Editor: Abspielen hält das Fenster nicht mehr an

*2026-12-29*

Fund der Tiefenanalyse vom 2026-12-29: „Play“ an einer Zeile hielt die Angabe, was mpv zeigt, gesperrt, bis mpv fertig war. Der Fenster-Thread liest sie, sobald sich der Platz von mpv ändert, und wartete dann mit. Ein mpv im Editor kann sich aber nur schließen, wenn der Fenster-Thread weiterläuft. `[INFERRED]` Beide warteten so bis zu 2 s aufeinander (Frist in `preview::close`); gemessen wurde es nicht.

- **Ein Weg für alle** (`CueMpv::play`): Zeile abspielen und „Show in mpv“ laufen neben dem Fenster, nacheinander. Die Angabe ist nur noch für einen Augenblick gesperrt.
- **Tests:** `commands/mpv.rs` (`what_mpv_shows_can_be_read_while_mpv_starts`).

## D241 – Server hinzufügen: Formular schließt, SSH-Passwort wird genutzt

*2026-12-29*

Fund der Tiefenanalyse vom 2026-12-29: Nach „Add server“ und „Save“ war der Server gespeichert, das Formular blieb aber offen. Ein zweiter Klick legte ihn doppelt an, das eingegebene SSH-Passwort wurde nie benutzt.

- **Ursache:** Das Formular liest die Nummer des neuen Servers aus der Antwort des Backends. React übernimmt die Liste aber erst später, die Nummer war deshalb noch leer.
- **Behoben** in `useBackendValue.update`: Die Antwort wird sofort ausgewertet, nicht erst beim nächsten Zeichnen. Das gilt damit für jeden Aufrufer.
- **Tests:** `servers-settings.test.tsx`.

## D242 – Jimaku: keine Dateien einer anderen Staffel

*2026-12-29*

Fund der Tiefenanalyse vom 2026-12-29: Wer Staffel 2 suchte, bekam Dateien der ersten Staffel als Staffel 2 angeboten. Muxo trug die gesuchte Staffel ein, egal was Datei und Eintrag sagten.

- **Regel:** Die Staffel steht im Dateinamen (`S01E05`, „Season 2“, „2nd Season“, „S2“) oder im Namen des Eintrags. Nennt beides keine, gilt Staffel 1. Dateien einer anderen Staffel fallen weg.
- **Eintrag:** Zuerst einer, der die Staffel nennt, dann einer ohne Angabe. Einer, der eine andere nennt, wird nicht mehr von selbst genommen (auch bei Staffel 1).
- **Bleibt es offen,** etwa bei „The Final Season“, zeigt Muxo keine Dateien, sondern alle gefundenen Titel zur Wahl. Bei einem gewählten Titel gilt die gesuchte Staffel.
- **Folge:** Behaltene Suchen aus der Zeit davor zählen nicht mehr.
- **Tests:** `core/tests/jimaku.rs`, `jimaku/mod.rs`, `online-subtitles-source.test.tsx`. Gegen den echten Dienst weiter ungeprüft (D195).

## D243 – TMDB: ein Film aus einem anderen Jahr ist kein sicherer Treffer

*2026-12-29*

Fund der Tiefenanalyse vom 2026-12-29: Findet TMDB zu Titel und Jahr nichts, sucht Muxo ohne Jahr. Ein gleichnamiger Film aus einem ganz anderen Jahr galt dann als sicher und bestimmte die Originalsprache.

- **Regel** (`best_match`): Liegt das Jahr mehr als eins neben dem aus dem Dateinamen oder kennt TMDB keines, ist der Treffer „uncertain match“. Von gleich ähnlichen Titeln gewinnt der mit passendem Jahr.
- **Ein Jahr Abstand** zählt als passend, denn Festival und Kinostart liegen oft in zwei Jahren.
- **Bestehende Antworten** bleiben, bis man „Look up again“ wählt. Sie zu löschen hieße, alle Titel neu abzufragen.
- **Tests:** `tmdb.rs`.

## D244 – „Remove key“ bei gesperrtem Schlüsselbund

*2026-12-29*

Fund der Tiefenanalyse vom 2026-12-29: War der Schlüsselbund beim Löschen gesperrt, meldete Muxo Erfolg. Der Schlüssel blieb liegen und war nach dem nächsten Start wieder da.

- **Regel:** Liegt ein Schlüssel oder das OpenSubtitles-Konto im Schlüsselbund und ist dieser nicht erreichbar, kommt ein Fehler, und nichts ändert sich. Ohne Schlüsselbund (nur für die Sitzung) klappt das Löschen wie bisher.
- **Unverändert:** „Reset“ eines Servers (D51) klappt auch ohne Schlüsselbund, sonst ließe sich eine wiederhergestellte Einrichtung nie zurücksetzen. Ein liegengebliebener Schlüssel kann nur den Server schlafen legen.
- **Tests:** `secrets.rs`.

## D245 – Schlüssel aus einer Sicherung gelten sofort

*2026-12-29*

Fund der Tiefenanalyse vom 2026-12-29: Nach „Import keys and logins“ (D201) stand beim TMDB-Schlüssel bis zum Neustart „No key“, obwohl Muxo ihn schon benutzte. Das Fenster hatte den Stand nur beim Start gelesen.

- **Regel** (`rereadKeys`): Nach dem Übernehmen liest jede Stelle, die einen Schlüssel oder das OpenSubtitles-Konto zeigt, ihren Stand neu, auch der gerade offene Tab „Online subtitles“.
- **Nebenbei:** `useTmdb` nutzt denselben Baustein wie die anderen Dienste (`useServiceKey`).
- **Tests:** `use-service-key.test.tsx`.

## D246 – mpv: springen, während die Datei noch aufgeht

*2026-12-29*

Der Test in `core/tests/mpv_ipc.rs` scheiterte unter Last ab und zu. Dahinter steckt ein Fehler in Muxo: mpv nennt seine Datei schon, bevor sie offen ist, und lehnt Sprünge bis dahin ab. Wer kurz nach dem Start eine zweite Zeile anklickte, konnte „mpv refused the command“ bekommen.

- **Regel** (`preview::seek_to`): Lehnt mpv den Sprung ab, versucht Muxo es bis zu 3 s lang erneut. Der Knopf blockiert dabei das Fenster nicht (D240).
- **Tests:** Der Test springt jetzt sofort nach dem Start. Unter Last (16 Prozesse auf 4 Kernen) lief er 25 von 25 Mal durch, ohne die Regel 21 von 25 Mal.

## D247 – Gemeinsame Bausteine der Oberfläche: Fehlerzeile, Schlüsselseite, Aufrufe

*2026-12-29*

- **Fehlerzeile** (`components/error-line.tsx`): Fehler unter oder neben dem, was scheiterte, zeigt überall `ErrorLine`: Symbol, Text in der Fehlerfarbe, `role="alert"`. Der Text lässt sich immer markieren und kopieren; vorher ging das an etwa der Hälfte der Stellen nicht. Mit `copy` steht „Copy“ dahinter. Kästen über dem Inhalt bleiben `AppBanner`, Meldungen in der Ecke Toasts; Fehler in einer Tabellenzelle und Warnungen haben eigene Zeilen.
- **Schlüsselseite** (`settings/service-key-section.tsx`): Der Abschnitt „API key“ ist bei TMDB, SubDL, OpenSubtitles, SubSource und Jimaku derselbe Baustein.
- **Aufrufe** (`hooks/use-command-runner.ts`, `outcomeOf` in `lib/backend.ts`): Ein Befehl hinter einem Knopf löscht die letzte Fehlermeldung, ruft das Backend und zeigt eine Ablehnung oder einen Aufruf, der nicht ankam. Dateiliste, Remux und Untertitel-Tab nutzen das statt eigener `try`/`catch`-Blöcke. `useRules` und `useAutoSave` bleiben eigene Abläufe.
- **Tests:** `error-line.test.tsx`, `service-key-section.test.tsx`, `use-command-runner.test.tsx`.

## D248 – Dateien in einem Schritt schreiben: ein Weg

*2026-12-29*

„Erst eine Zwischendatei schreiben, dann umbenennen“ stand an sieben Stellen einzeln, zum Teil ohne die halbe Zwischendatei nach einem Fehler wegzuräumen (volle Platte).

- **Regel** (`core/src/whole_file.rs`): `write` schreibt den Inhalt nach `<Name>.muxo-part` neben dem Ziel und tauscht dann; `take_place` tauscht eine Zwischendatei, die ein Programm geschrieben hat. Nach einem Fehler bleibt die alte Datei und keine Zwischendatei. Der Baustein steht nicht im Plattform-Modul: Er ist unter Windows und Linux derselbe.
- **Nicht dabei:** Remux und Zusammenführen (nie über eine vorhandene Datei), Sicherung und Protokolle (mehrere Dateien zusammen).
- **Tests:** `whole_file.rs`.

## D249 – Die vier Untertitel-Dienste: ein Unterbau, ein Befehl je Aufgabe

*2026-12-29*

SubDL, OpenSubtitles, SubSource und Jimaku hatten Schlüssel, Cache, Netzwerk und Meldungen je einzeln, dazu 24 fast gleiche Befehle.

- **Unterbau** (`core/src/online/`): `Service` (Name und Meldungen), `Keyed` (Schlüssel und Cache), `Http` (Anfragen, Umleitungen, Dateigrenzen) und die Schnittstelle `OnlineService`. Jeder Dienst beschreibt nur noch, was ihn unterscheidet: Adressen, Parameter, Antworten, Bewertung. Die Tabellen der Caches sind unverändert, es gibt keine Migration.
- **Befehle** (`commands/online.rs`): `online_key_status`, `set_online_key`, `remove_online_key`, `online_search`, `online_search_season`, `online_download`, je mit dem Dienst als erstem Wert. Sie ersetzen die gleichnamigen je Dienst aus D71, D72, D187, D194 und D195.
- **Schlüssel und Umleitungen:** Muxo folgt Umleitungen selbst und schickt den Schlüssel nur an denselben Host mit demselben Protokoll. `ureq` hätte Kopfzeilen wie `X-API-Key` an einen fremden Host weitergegeben.
- **Tests:** `online/mod.rs`, `online/http.rs` (lokale Server), die Tests der vier Dienste in `core/tests/`.

## D250 – SSH: Fingerabdruck des Servers bestätigen, bevor Muxo sich anmeldet

*2026-12-29*

Entscheidung von gitrys zum offenen Punkt aus D51: Bisher vertraute Muxo beim ersten Kontakt jedem Host-Schlüssel und schickte gleich das Passwort. Antwortete ein anderer Rechner unter der Adresse, bekam er es.

- **Ablauf:** Kennt Muxo den Server noch nicht, liest es nur den Host-Schlüssel (`unknown_host_key`, keine Anmeldung) und zeigt den Fingerabdruck mit dem Befehl, der ihn auf dem Server ausgibt. Erst nach „It matches“ meldet es sich an, und nur bei genau diesem Schlüssel. „Cancel“ hat den Fokus. Gleich für „Save“ mit Passwort und „Check“ (Weg ohne Passwort-Anmeldung).
- **Das Backend prüft selbst:** `set_up` und `confirm` lehnen ohne bestätigten Fingerabdruck ab.
- **Danach** gilt wie bisher nur der gemerkte Schlüssel; ein geänderter wird auch mit neuer Bestätigung abgelehnt, bis „Reset“ die Einrichtung verwirft (D51). Eingerichtete Server fragen nicht noch einmal.
- **Tests:** `the_password_goes_only_to_the_host_key_the_user_confirmed` (`core/tests/ssh.rs`), `servers-settings.test.tsx`. Auf einem echten Server nicht geprüft.

## D251 – Aufträge für hinzugefügte Untertitel: ein Weg im Backend

*2026-12-29*

„Sync to audio…“ (D68) und die Zeilen des Untertitel-Tabs (D74) prüften und füllten ihre Aufträge in zwei Commands fast gleich. Das stand in der Tauri-Schicht und hatte keine Tests.

- **`core/src/subtitle_queue.rs`** (`SubtitleQueue`): sperrt im Remux und bei einem zweiten Auftrag für denselben Untertitel, sucht die Engine, wählt die Tonspur (D85, D120) und legt Regeln, Werte und Prüfung fest, wie sie gerade eingestellt sind. Die Commands reichen nur noch durch. Verhalten und Meldungen sind unverändert.
- **Tests:** `core/tests/subtitle_queue.rs`, läuft auch auf GitHub, weil keine Engine startet.

## D252 – Sync-Engines: feste Versionen mit Prüfsumme (Wahl von gitrys)

*2026-12-29*

Fund der Tiefenanalyse vom 2026-12-29: pip nahm für ffsubsync, autosubsync, PyTorch und silero jeweils das Neueste, ohne dass Muxo Version oder Prüfsumme kannte (D69). Eine Installation konnte also morgen anders ausfallen als heute. gitrys wählte „Fest vorgeben, mit Prüfsumme“.

- **Listen:** `core/python/engines.txt`, `silero.txt` und `build.txt` nennen jedes Paket samt Abhängigkeiten mit Version und SHA-256 seiner Dateien, für Windows und Linux gemeinsam. Sie sind in Muxo eingebaut; pip läuft mit `--require-hashes` und lehnt alles andere ab. `build.txt` (setuptools) kommt zuerst, weil zwei Pakete nur als Quelltext auf PyPI liegen; `--no-build-isolation` verhindert, dass pip dafür ungeprüft etwas nachlädt. Die benutzte Liste liegt danach als `muxo-….txt` im Python-Ordner.
- **PyTorch 2.15 statt 2.16:** `[VERIFIED]` Seit PyTorch 2.16 (2026-12-17) gibt es `torch.jit.load` nicht mehr, womit silero-vad 6.3 sein Modell lädt; die Probe scheitert dann. Wer silero in dieser Zeit einschaltete, bekam also einen Fehler. Mit 2.15.0+cpu läuft sie. `silero.in` hält die Grenze samt Grund fest.
- **Neue Versionen** kommen damit nur mit einem neuen Muxo. Vorhandene Installationen bleiben, wie sie sind, bis Muxos Python neu installiert oder aktualisiert wird.
- **Listen erneuern:** in `core/python/` den Befehl aus dem Kopf der `.txt` ausführen (`uv`), zuerst `build`, dann `engines`, dann `silero`; danach Python und silero einmal echt installieren und `cargo test -p muxo-core --test sync` mit Muxos Python laufen lassen.
- **Tests:** `every_package_has_its_version_and_checksums` prüft die Listen: jede Zeile mit Version und Prüfsumme, PyTorch in der CPU-Fassung, kein Widerspruch zwischen silero und den Engines. Von Hand unter Linux: Installation nach den Listen, eine falsche Prüfsumme wird abgelehnt, die Sync-Tests mit alass, ffsubsync, autosubsync und silero bestehen. Unter Windows nicht ausgeführt.

## D253 – React Compiler bleibt aus (gemessen)

*2026-12-29*

Fund der Tiefenanalyse vom 2026-12-29: Kommentare und Einträge (D190, D196) reden vom React Compiler, im Build ist er aber nicht eingeschaltet. Nur seine Lint-Regeln laufen (`eslint-plugin-react-hooks`), zum Beispiel `preserve-manual-memoization`.

- **Messung** (gebautes Frontend in Chromium mit nachgebildetem Backend, 60 `JobsChanged` je Lauf, zwei Läufe, Rechenzeit je Ereignis):

  | Dateien in der Liste | ohne Compiler | mit Compiler |
  |---|---|---|
  | 101 | 8 ms | 4 ms |
  | 501 | 22 bis 24 ms | 8 bis 9 ms |

  Alle Tests der Oberfläche bestehen auch mit ihm. Dafür wächst das Bundle von 1,17 auf 1,46 MB, und `vite build` braucht 14 statt 1 s. Nötig wären drei neue Pakete für den Build (`@rolldown/plugin-babel`, `@babel/core`, `babel-plugin-react-compiler`, alle MIT); die schnelle Rust-Fassung (`oxc-transform-react`) gilt noch als experimentell.
- **Entscheidung:** Er bleibt aus. `JobsChanged` und `LibraryChanged` kommen höchstens alle 150 ms (D36, D203); 22 ms davon merkt man nicht, den langsameren Start im Entwicklungsmodus schon.
- **Neu prüfen**, wenn Listen über etwa 1000 Dateien üblich werden oder die Rust-Fassung als stabil gilt.
