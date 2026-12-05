# Feature-Inventar der alten App

Alle Funktionen von MKV Track Worker (`../_dev_trackworker`) mit ihrer Einstufung für Muxo, damit beim Neubau nichts unbemerkt verloren geht.

Erstellt am 2026-11-21 aus dem Code der alten App: Oberfläche (`src/components`, `src/hooks`), IPC-Handler (`electron/handlers`), Config-Schema (`shared/config/schema.ts`), Tastenkürzel (`src/lib/keyboard-shortcuts.ts`) und Kontextmenüs. Die Fundstellen beziehen sich auf die alte App.

**Einstufung:**
- **MVP:** wird im MVP übernommen (siehe `PROJECT_BRIEF.md`)
- **Später:** wird übernommen, aber nach dem MVP
- **Weglassen:** wird nicht übernommen

Die Einstufungen sind am 2026-11-21 mit dem Nutzer abgestimmt. Diese Liste ist maßgeblich; spätere Änderungen werden hier nachgetragen.

---

## 1. Dateien einlesen und Warteschlange

| # | Funktion | Fundstelle | Einstufung | Anmerkung |
|---|---|---|---|---|
| 1.1 | Dateien und Ordner per Dialog oder Drag & Drop hinzufügen | `add-media-buttons.tsx`, `main-drop-surface.tsx`, `scan-directory` | MVP | Dieselben 24 Videoendungen wie die alte App (D17); Ordner in allen Tiefen, unlesbare Ordner werden übersprungen und gemeldet |
| 1.2 | Ordner rekursiv durchsuchen, mit Ausschlüssen für Ordner und Dateinamenmuster | `exclusions-card.tsx`, `ignored_directories`, `ignored_filename_patterns` | MVP | Rekursiv seit 1a (D17); Ausschlüsse in 7b mit Platzhaltern statt Regex, ohne „Specials“, nur innerhalb hinzugefügter Ordner (D31) |
| 1.3 | Warteschlange getrennt nach Filmen und Serien, Serien nach Staffeln gruppiert | `main-queue.tsx`, `group-videos-by-series.ts` | MVP | Nötig für die Originalsprache je Serie (4.3); Erkennung siehe D18 (seit MVP 1b); Serie oder Staffel rechts mit allen Folgen zum Bearbeiten seit D126; Bulk-Editor (Spuren für alle Folgen behalten oder entfernen) seit D128, Default und Original dort seit dem D128-Nachtrag, Enabled und Sprache aller Folgen seit D157 |
| 1.4 | Suche in der Warteschlange, erledigte Dateien ein- und ausblenden | `main-queue.tsx` („Search queue“, „Show done“) | MVP | Suche seit MVP 1b; „Show done“/„Clear done“ mit dem Remux (MVP 4), weil es vorher keine erledigten Dateien gibt; umgesetzt in 4b: standardmäßig ausgeblendet, Leiste unter der Liste (D27, Nachtrag 4b) |
| 1.5 | Mehrfachauswahl: Strg/Umschalt-Klick, Strg+A, Esc, Pfeiltasten | `use-queue-multi-select.ts`, `keyboard-shortcuts.ts` | MVP | Tastaturbedienung laut Brief; seit MVP 1b |
| 1.6 | Dateien aus der Liste entfernen (Entf, zweimal drücken) | `main-queue.tsx`, `use-delete-video-handler.ts` | MVP | |
| 1.7 | Datei im Explorer zeigen | `reveal-path`, `reveal-in-explorer.ts` | MVP | Läuft über das Plattform-Modul (Windows/Linux) |
| 1.8 | Liste und Änderungen überstehen einen Neustart | `use-session-restore.ts`, `video-list.json`, `session-cache/` | MVP | In Muxo über SQLite statt JSON; die Liste mit Analyseergebnis seit MVP 1a, die Spuränderungen mit MVP 3 |
| 1.9 | Externe Untertitel (SRT neben dem Video) beim Einlesen automatisch mit hinzufügen | `import_sidecar_subtitles`, `add-sidecar-subtitles` | MVP | In 8: beim Analysieren (Einlesen, Neu-Analysieren, Start), SRT/ASS/SSA/VTT mit dem Namen des Videos, abschaltbar unter Settings › Files › Adding files (D34) |

## 2. Ordner-Seitenleiste

| # | Funktion | Fundstelle | Einstufung | Anmerkung |
|---|---|---|---|---|
| 2.1 | Dateibrowser neben der Warteschlange (Ordner öffnen, eine Ebene hoch, Tastaturnavigation) | `folder-sidebar/` | Später | Auf Wunsch des Nutzers vorgezogen (D37): Teil 1 Navigation mit Pfad, „Hoch“, Namensfilter, Tastatur, Tippen springt zum Namen, Zeitgrenze 5 s ohne Einfrieren |
| 2.2 | Favoriten-Ordner | `favorite-list.tsx`, `favorite_folders` | Später | Vorgezogen (D37, Teil 1): Tabelle `favorite_folders`, umbenennen, verschieben, entfernen; jeder Favorit merkt sich seinen Unterordner |
| 2.3 | Ordner beobachten, neue Dateien seit dem letzten Besuch markieren | `watch-favorite-folder`, `mark-folder-seen` | Später | „Neu seit dem letzten Besuch“ (D56) und Beobachten des offenen Ordners (D57) umgesetzt |
| 2.4 | Filter nach Dateiart, Sortierung, einstellbare Breite | `folderSidebarVisibleKinds`, `folderSidebarSort`, `resize-handle.tsx` | Später | Vorgezogen (D37, Teil 1), gespeichert in `settings`; dazu Einklappen auf eine schmale Leiste |
| 2.5 | Dateien in den Papierkorb verschieben | `trash-favorite-entries` | Später | Umgesetzt (D58): Kontextmenü und Entf, ohne Rückfrage, nicht auf Netzlaufwerken |
| 2.6 | Untertitel aus Archiven (ZIP/RAR) entpacken | `extract-archive-entry` | Später | ZIP umgesetzt (D59): öffnen wie ein Ordner, Untertitel direkt aus dem Archiv lesen, ohne Temp-Ordner; RAR/7z mit externem 7-Zip (D61) |
| 2.7 | Untertitel aus der Seitenleiste einer Datei zuordnen (Alt+Enter, Kontextmenü) | `folder-sidebar.tsx` | Später | Braucht 2.1; das Hinzufügen selbst (7.1) ist MVP. Teil 2a (D43): Ziehen auf eine Datei der Liste oder auf die offene Datei; Teil 2b (D44): Alt+Enter, Kontextmenü mit „Add to file ▸“ und Vorschlag, Kennzeichen und „fits“ an passenden Untertiteln; „Already added to …“ an Untertiteln und Status der Videos (D55) |

## 3. Analyse und Spurtabelle

| # | Funktion | Fundstelle | Einstufung | Anmerkung |
|---|---|---|---|---|
| 3.1 | Analyse je Datei | `analyze-file` | MVP | `mkvmerge -J` + `ffprobe` statt MediaInfo (D4); als paralleler Job mit Untertitel-Anzahl seit MVP 2 (D19) |
| 3.2 | Spurtabelle mit Typ, Sprache, Titel, Codec und Flags | `track-table/` | MVP | |
| 3.3 | Vergleich mit der Datei: was sich ändert, die ursprünglichen Werte | `original-track-list.tsx`, `track-original-diff.ts`, `track-changes.ts` | MVP | In 3c-2b-1 (D23, Nachtrag): „Changes“ je Spur (seit D53-Nachtrag im Why-Bereich und im Tooltip des Why-Knopfs) und „was …“ bei Sprache und Name, alles in einer Tabelle |
| 3.4 | Entfernte Spuren eingeklappt oder ausgeklappt anzeigen (Einstellung) | `track-list-card.tsx`, `removed_tracks` | MVP | In 7c: Settings › Appearance „Expanded“ (Standard) oder „Collapsed“; die Gruppe „Removed N“ klappt per Klick auf und zu (D32) |
| 3.5 | Titel umbenennen (F2), Sprache ändern, Flags umschalten, Spur aktivieren/deaktivieren | `track-row.tsx`, `use-track-table-edit.ts` | MVP | Flags und aktivieren/deaktivieren in 3c-2a (D23); Titel und Sprache in 3c-2b-1; F2 (Name) und Strg+L (Sprache) in 3c-2b-2 |
| 3.6 | Spuren behalten/entfernen und Reihenfolge ändern | `track-table.tsx` | MVP | Behalten/Entfernen in 3c-2a (D23); Reihenfolge von Hand (Pfeile, Alt+↑/↓) in 3c-2b-2; Ziehen mit der Maus später |
| 3.7 | „Why these values?“: Erklärung, welche Regel einen Wert gesetzt hat | `track-why.tsx` | MVP | Umgesetzt in 3a: Jede Entscheidung trägt ihre Begründung, „Why“ je Spurzeile (D22); je Wert neben der Änderung, mit Link zur verantwortlichen Einstellung (D53-Nachtrag, D54) |
| 3.8 | Alle Änderungen einer Datei zurücksetzen (Revert) | `queue-row-menu.tsx`, `use-session-revert-handler.ts` | MVP | Revert je Datei und je Spur in 3c-2a (D23) |
| 3.9 | Undo/Redo von Spuränderungen (Strg+Z, Strg+Y) | `undo-last-mutation`, `redo-last-mutation` | Später | Umgesetzt (D63): eine Historie über alle Dateien im Speicher, Knöpfe vor „Revert all changes“, Ctrl+Z, Ctrl+Y, Ctrl+Shift+Z; ohne hinzugefügte Untertitel |
| 3.10 | Spuränderungen gesperrt, solange die Datei geremuxt wird | `video-inspector.tsx` | MVP | In 4a: Spuränderungen, Verschieben, Zurücksetzen und Re-analyse gesperrt, solange die Datei auf den Remux wartet oder geremuxt wird; Backend lehnt ab, Tabelle `inert` mit Hinweis (D27) |

## 4. TMDB und Originalsprache

| # | Funktion | Fundstelle | Einstufung | Anmerkung |
|---|---|---|---|---|
| 4.1 | Titel automatisch bei TMDB finden, Originalsprache übernehmen | `find-tmdb-match`, `get-original-language` | MVP | D10; in 6a als Job: Filme nach Titel und Jahr aus dem Dateinamen, Serien einmal über den Seriennamen, unsichere Treffer markiert; Vorrang von Hand > TMDB > Datei-Flag (D29) |
| 4.2 | Auswahldialog: TMDB-Suche nach Titel, Trefferliste mit Poster, Sprache direkt wählen | `language-selection-modal.tsx` | MVP | Korrektur laut Brief; in 6b als Suche in den Details (kein Dialog): Filme und Serien nach Ähnlichkeit, Wahl je Datei oder Serie bleibt von Hand, „Not on TMDB“, „Look up again“; ohne Poster; Sprache direkt wählen = Originalsprache von Hand (D29 Nachtrag 6b) |
| 4.3 | Originalsprache für eine ganze Serie oder Staffel setzen | `main-inspector.tsx`, `series-language-resolve.ts` | MVP | Von Hand in 3c-1 (D22, Nachtrag); gilt auch für später hinzugefügte Folgen |
| 4.4 | Originalsprache für die Auswahl setzen (Kontextmenü) | `queue-row-menu.tsx` | MVP | Von Hand für die Mehrfachauswahl in 3c-1 (D22, Nachtrag) |
| 4.5 | TMDB-Cache mit Höchstalter und Anfragebegrenzung | `tmdb`-Config (`cache_max_age_days`, `max_requests_per_second`) | MVP | Cache in SQLite: in 6a Treffer 30 Tage, „nicht gefunden“ einen Tag, höchstens 10 Anfragen je Sekunde; seit 7a einstellbar unter Settings › TMDB „Cache and limits“ (D29, D30) |
| 4.6 | TMDB-API-Key verwalten | `set-tmdb-api-key`, `tmdb-card.tsx` | MVP | über `keyring`: in 6a Settings › TMDB, Prüfung bei TMDB vor dem Speichern, ohne Schlüsselbund nur für die Sitzung (D29) |

## 5. Regeln für die Spurvorschläge

| # | Funktion | Fundstelle | Einstufung | Anmerkung |
|---|---|---|---|---|
| 5.1 | Profile für die Spurreihenfolge je Originalsprache (Englisch, Deutsch, andere), mit Audio- und Untertitelarten (Forced, Full, SDH, Commentary) | `proposed_tab_rows`, `track-proposal-lists.ts` | MVP | Kern der Vorschläge. In Muxo erweitert (D12): Profile frei festlegbar statt fest EN/DE/andere; Engine und Standardprofile in 3a (D22), Editor und Speichern in SQLite in 3d-1 (D26) |
| 5.2 | Bevorzugte Sprachen | `preferred-languages-section.tsx` | MVP | |
| 5.3 | Regeln für Audio: Dub-Schlüsselwörter, Format-Priorität, Umgang mit doppelten Formaten | `track-proposal-rules-card.tsx` | MVP | Dub-Filter und Format-Priorität in 3b-2 (D25); Format-Priorität gilt für doppelte Untertitel; im Editor in 3d-2 (D26); seit D45 mit den Formatnamen eine Liste „Subtitle formats“ (Reihenfolge = Rang) |
| 5.4 | Regeln für Untertitel: Quelle der Flags, Flag aus dem Titel, Titel aus dem Flag, Schlüsselwörter für Forced/SDH/Commentary, SDH-Doppelfilter | `subtitle-handling-card.tsx` | MVP | Kategorie aus Flags und Schlüsselwörtern (ganzes Wort) in 3a (D22); „Quelle der Flags“ entfällt, sie war wirkungslos; „Titel aus dem Flag“ = Namen nach Art in 3b-1 (D24); SDH-Doppelfilter entfällt (war abgeschaltet, D25), stattdessen je SDH-Slot „Only without Full“ (D129); Schlüsselwörter und Cue-Regel im Editor in 3d-2, mit Testfeld für Titel (D26) |
| 5.5 | Sprachkorrektur: Schlüsselwörter im Titel → Sprachcode | `language-correction-card.tsx` | MVP | In 3b-2 (D25): nur bei `und`, ganze Wörter, nie Video; im Editor in 3d-2 (D26) |
| 5.6 | Audio-Bezeichnungen: Zuordnung für Kanäle, Codec-Namen und Formate | `mapping-table-card.tsx` | MVP | Für die automatisch erzeugten Spurnamen; Kanal- und Formatnamen in 3b-1 (D24), Codec-Namen von mkvmerge statt MediaInfo; Kanal- und Codec-Namen im Editor in 3d-3, Formatnamen in 3d-2 (D26) |
| 5.7 | Sprachcodes: Namen für ISO-639-Codes | `language-codes-card.tsx` | MVP | Englische Namen aus `isolang` in 3b-1 (D24), Region/Schrift in Klammern; nicht einstellbar (feste Liste aus `isolang`). Zuordnung von Codes zu einer anderen Sprache (`nb` → `no`) einstellbar unter Language correction › Same language (D158) |
| 5.8 | Vorlagen für Spurnamen (Video, Audio, Untertitel) und Dateinamen, Titel aus dem Dateinamen | `renaming-templates-card.tsx` | MVP | Vorlagen für Video, Audio, Untertitel in 3b-1 (D24); Videotitel = Dateiname ohne Endung. Dateinamen-Vorlage und Titel aus dem Dateinamen mit Remux (MVP 4) bzw. TMDB (MVP 6). Vorlagen und Video-Regel im Editor in 3d-3, mit Vorschau und Prüfung der Platzhalter (D24, D26). Dateinamen-Vorlagen für Filme und Folgen, Titel von TMDB in gewählter Sprache oder aus dem Dateinamen, Settings › File names (D127). `{format}` in Untertitel-Vorlagen (D130) |

## 6. Remux und Quick-Edit

| # | Funktion | Fundstelle | Einstufung | Anmerkung |
|---|---|---|---|---|
| 6.1 | Remux aller bereiten Dateien oder der Auswahl (Strg+Enter, Kontextmenü) | `bottom-control-bar.tsx`, `use-remux-queue.tsx` | MVP | In 4a als Backend-Job je Datei: Knopf unten (Auswahl oder alle bereiten) und „Remux“ je Datei; Kontextmenü umgesetzt in D52 (Zeile, Auswahl, Serie/Staffel); Strg+Enter noch offen, nur nach Rückfrage (AGENTS.md §11) |
| 6.2 | Ausgabeordner wählen, auf den Quellordner zurücksetzen, Hinweis bei Abweichung von den Einstellungen | `bottom-control-bar.tsx`, `use-output-path.ts` | MVP | In 4a ein fester Ausgabeordner (Entscheidung des Nutzers), Wahl über „Change…“, gespeichert in `settings`; kein Zurücksetzen auf den Quellordner; „Open“ öffnet ihn seit 4b (D27) |
| 6.3 | Fortschritt gesamt und je Datei | `bottom-control-bar.tsx`, `use-remux-progress.ts` | MVP | In 4a: Banner „Remuxing 2 of 5 files“ mit Gesamtfortschritt, Prozent je Datei in Liste und Details (D27) |
| 6.4 | Remux abbrechen | `cancel-remux` | MVP | In 4a je Datei und „Cancel all“; die Zwischendatei wird gelöscht (D27) |
| 6.5 | Rückfrage, wenn die Zieldatei schon existiert | `remux-overwrite-dialog.tsx` | MVP | In 4a ersetzt: statt Rückfrage automatisch ein freier Name „Film (2).mkv“ (Entscheidung des Nutzers); die Quelle wird nie überschrieben (D27) |
| 6.6 | Hinweis auf Dateien mit unbekannter Spursprache | `bottom-control-bar.tsx` | MVP | In 4b: der Vorschlag nennt behaltene Audio- und Untertitelspuren ohne Sprache (`unknownLanguages`), Warnung über der Spurtabelle, „language unknown“ in der Liste, „N need review“ in der Leiste; blockiert nichts (D27, Nachtrag 4b) |
| 6.7 | Erledigte Dateien erneut remuxen | `bottom-control-bar.tsx` | MVP | In 4a: „Remux again“ je Datei oder über die Auswahl; „Remux N ready“ lässt erledigte Dateien aus (D27) |
| 6.8 | Fortschritt in der Taskleiste | `set-taskbar-progress` | Später | Umgesetzt (D90): Fortschritt des Remux-Laufs am Taskleisten-Knopf, aus dem Arbeitsstand des Backends; unter Linux nur mit libunity (z. B. GNOME mit Dock) |
| 6.9 | Probelauf: nur den `mkvmerge`-Befehl erzeugen, nicht ausführen | `processing.dry_run`, `run-remux-job.ts` | Später | Umgesetzt (D90): Knopf „Show mkvmerge command“ in den Details zeigt den Befehl zum Kopieren, mit denselben Prüfungen wie der Remux; kein globaler Schalter wie in der alten App |
| 6.10 | Quick-Edit mit `mkvpropedit`, einzeln oder für die Auswahl, mit Rückfrage | `quick-edit-file`, `queue-row-menu.tsx` | MVP | In MVP 5: Job je Datei, einzeln („Edit in place“ in den Details) und für die Auswahl, Rückfrage in derselben Zeile, Grund bei gesperrtem Knopf; Abgleich mit der Analyse direkt vorher, Neuanalyse danach, „Done · edited in place“ (D28) |

## 7. Untertitel

| # | Funktion | Fundstelle | Einstufung | Anmerkung |
|---|---|---|---|---|
| 7.1 | Externe Untertitel zu einer Datei hinzufügen, mit Sprache und Flags je Datei | `add-subtitle-modal.tsx`, `add-sidecar-subtitles` | MVP | In 8: „Add subtitle…“ in den Details; Kopie im Datenordner, Spur im Vorschlag wie die eigenen (Regeln, Änderungen je Spur), Remux mit Zeichensatz; Sprache und Flags aus dem Dateinamen (D34) |
| 7.2 | Untertitel den Folgen einer Staffel zuordnen | `allocate-subtitles-modal.tsx` | Später | Umgesetzt (D60): Ziehen auf den Staffelkopf oder Kontextmenü, Dialog mit Vorbelegung nach Staffel/Folge; Sprache und Flags danach in der Spurtabelle |
| 7.3 | Hinzugefügten Untertitel wieder entfernen, Ordner für hinzugefügte Untertitel | `delete-subtitle-file`, `added_subtitles_directory` | MVP | In 8: „Remove“ an der Spur löscht Muxos Kopie, nie das Original; der Ordner ist fest `subtitles/<Video>_<Hash>/` im Datenordner, nicht einstellbar (D34) |
| 7.4 | Untertitelspur als SRT extrahieren, auch mit HI-Entfernung | `track-row.tsx`, `use-subtitle-extract-actions.ts` | Später | Umgesetzt (D65, D66): „⋯“ › Save as SRT / without HI / Add as track without HI, Speicherort wählbar |
| 7.5 | Untertitel-Tab: Stapelverarbeitung von SRT-Dateien (Video zuordnen, HI entfernen, synchronisieren, Status, Stopp) | `subtitles-batch/`, `subtitles-tab.tsx` | Später | Umgesetzt (D74, #11 Teil 4a): Tab „Subtitles“ mit allen hinzugefügten Untertiteln als Zeilen, Zuordnen-Dialog beim Hinzufügen, HI und Sync als ein Job je Zeile, Status, Stopp; Vorschau mit echten Cues folgt in Teil 4b. Untertitel ohne Video (D116): HI entfernen, Ergebnis als `<Name>.no-hi.srt` neben der Datei |
| 7.6 | Sync mit wählbarer Engine (alass, ffsubsync, autosubsync) und wählbarer Audiospur | `autosubsync-invoke-settings.tsx`, `subtitles-batch-table-row.tsx` | Später | Teilweise (D68, D69, D70): ein hinzugefügter SRT-Untertitel mit alass, ffsubsync (auch mit silero, zuschaltbar) oder autosubsync, Audiospur wählbar, Engines als Beschreibung mit Optionen in Settings › Subtitle files; Stapel im Untertitel-Tab (D74) |
| 7.7 | HI-Entfernung mit Vorschau und Einstellungen (leere und reine Musik-Cues entfernen) | `remove-hi-preview-dialog.tsx`, `remove-hi-settings-panel.tsx` | Später | Umgesetzt (D66): Settings › Subtitle files mit den Regeln der alten App und Live-Vorschau an Beispiel-Cues; HI-Entfernung im Stapel im Untertitel-Tab (D74); Vorschau mit echten Cues je Zeile, Punkt „würde ändern“ (D75) |
| 7.8 | Untertitel-Vorschaufenster: Cue-Liste mit Filter, Doppelklick spielt ab dieser Stelle | `subtitle-preview-app.tsx` | Später | Umgesetzt (D75) als feste, einklappbare Seitenleiste im Untertitel-Tab statt eigenem Fenster, für die angeklickte Zeile; ein von Muxo gesteuertes mpv springt zum Cue |
| 7.9 | Online-Untertitel über SubDL: Suche, Treffer, Download, Kontingent, Cache, API-Key | `online-subtitles-tab/`, `subdl-handlers.ts` | Später | Umgesetzt (D71, D72): Key, Suche, Cache in SQLite, Tab „Online subtitles“ mit Treffern, Filtern und Details; Download mit „Add to file“ / „Save only“, Auswahl im Archiv, Kontingent. Nicht übernommen: das Ziel „Untertitel-Tab“ der alten App (Muxos Untertitel-Tab ist #11 Teil 4) |

## 8. Vorschau mit mpv

| # | Funktion | Fundstelle | Einstufung | Anmerkung |
|---|---|---|---|---|
| 8.1 | Film mit einer bestimmten Untertitelspur abspielen | `track-row.tsx`, `use-movie-mpv-playback.ts` | Später | Umgesetzt (D64): Play-Knopf an jeder Untertitelspur, mpv als eigenes Fenster (D6), mpv optional wie 7-Zip; seit D115 unter Windows per Knopf installiert und aktualisiert |
| 8.2 | Untertitel nach dem Sync in mpv prüfen | `subtitles-batch-table-row.tsx` | Später | Umgesetzt (D68): „Play“ in der Meldung nach dem Sync |
| 8.3 | Wiedergabegeschwindigkeit einstellen | `playback-speed.ts` | Später | Umgesetzt (D64): Settings › Tools › mpv, 0,5× bis 2× |

## 9. Tools

| # | Funktion | Fundstelle | Einstufung | Anmerkung |
|---|---|---|---|---|
| 9.1 | Pfade der externen Tools einstellen | `binaries-card.tsx` | MVP | In 7a ein Ordner je Paket (MKVToolNix, ffmpeg) unter Settings › Tools, der allein gilt; mpv mit der Funktion, die es braucht (D30) |
| 9.2 | Tool-Updater: Versionen, Changelog, Installation, Backups löschen | `tool-update-panel.tsx`, `tool-update-handlers.ts` | MVP (Teil) | D15: Status (Version, Fundort) und Installation fehlender Tools unter Windows im MVP; D67: „Check for updates“ und „Update to X“ per Knopf, alass auch unter Linux; Versionswahl, Changelog, Verlauf und Sicherungen verwalten später (#15). Unter Linux sonst nur Installationshinweis |
| 9.3 | assy-cli aktualisieren, Python-Laufzeit installieren | `assy-cli-upgrade-panel.tsx`, `install-python-runtime` | Später | Umgesetzt anders (D69): kein assy-cli; Paket „Python (sync engines)“ (python-build-standalone mit ffsubsync und autosubsync) per Knopf installieren und aktualisieren |
| 9.4 | Pfade für MediaInfo, mkvinfo, MKVToolNix-GUI, 7-Zip | `binaries`-Config | Weglassen | Durch D4 ersetzt bzw. nicht mehr gebraucht |

## 10. Server (WOL/SSH)

| # | Funktion | Fundstelle | Einstufung | Anmerkung |
|---|---|---|---|---|
| 10.1 | Serverliste mit Wake-on-LAN | `wol-card.tsx`, `send-wol` | Später | Umgesetzt in D50: Settings › Servers, „Send Wake on LAN“ im Server-Knopf |
| 10.2 | Server per SSH in den Ruhezustand schicken, mit Countdown | `suspend-server`, `use-suspend-countdown.tsx` | Später | Mit `russh` (D4). Umgesetzt in D51: eigener ed25519-Schlüssel je Server, `restrict,command=…`, polkit oder sudo, Anleitung in Settings › Servers, „Suspend“ im Server-Knopf ohne Countdown (Rückfrage nur bei laufendem Remux) |
| 10.3 | Statusleiste mit Online-Status der Server, Port-Erkennung | `system-status-bar.tsx`, `check-system-status`, `detect-server-ports` | Später | Online-Status umgesetzt in D50 (Prüf-Port je Server, Knopf in der Kopfleiste); keine automatische Port-Erkennung |
| 10.4 | SSH-Zugangsdaten verschlüsselt speichern | `set-wol-server-credential`, `credentials.enc` | Später | Umgesetzt in D51 anders als in der alten App: kein Passwort gespeichert, nur Muxos privater Schlüssel im Schlüsselbund |

## 11. Oberfläche und App

| # | Funktion | Fundstelle | Einstufung | Anmerkung |
|---|---|---|---|---|
| 11.1 | Dark und Light | `theme`, `night_mode` | MVP | In 7c: System, Light oder Dark, Standard System; auch die Titelleiste (D32) |
| 11.2 | Theme-Galerie und eigenes Farbschema | `theme-gallery.tsx`, `custom-theme-settings.tsx`, `scheme-picker.tsx` | Später | Vorgezogen, teils umgesetzt: die zehn Schemas mit Auswahl in Settings › Appearance (D76) und „Custom“ (D77); die Galerie „Preview“ fehlt noch |
| 11.3 | UI-Zoom mit Strg+Mausrad und Zoom-Anzeige | `use-ctrl-wheel-zoom.ts`, `zoom-indicator.tsx` | Später | Vorgezogen (D78): 70–130 %, Strg + Mausrad, Strg + Plus/Minus/0, „− Wert +“ in Settings › Appearance, Anzeige über dem Kopf |
| 11.4 | Fenstergröße und -position merken, Mindestgröße | `ui-window-card.tsx`, `window`-Config | MVP | Mindestgröße 800×600 seit dem Grundgerüst; in 7c Größe, Position und „maximiert“ beim Schließen gespeichert, wiederhergestellt nur auf einem vorhandenen Bildschirm (D32) |
| 11.5 | Übersicht der Tastenkürzel in den Einstellungen | `keyboard-shortcuts-card.tsx` | MVP | Eine Liste für Anzeige und Verhalten, wie in der alten App; in 7c `src/lib/shortcuts.ts`, Seite Settings › Keyboard (D32) |
| 11.6 | Meldungen in der App (Toasts) mit Fehlertext zum Kopieren | `toast-viewer.tsx`, `toast-copy-text.ts` | MVP | In 7d: Erfolgsmeldungen als Toasts unten rechts (Info verschwindet nach 6 s, Warnung bleibt mit „Copy“), Fehler bleiben an ihrer Stelle mit „Copy“ (D33) |
| 11.7 | Meldungsverlauf, Dauer und Größe einstellbar | `notifications-card.tsx`, `notification-db.ts` | Später | |
| 11.8 | Desktop-Benachrichtigungen des Systems | `enable_native` | Später | |
| 11.9 | Rückfragen in der App statt System-Dialogen | `in-app-confirm-host.tsx` | MVP | Erfüllt: Rückfragen stehen in der App (Quick-Edit, Reset, Entfernen per zweimal Entf); System-Dialoge nur für Datei- und Ordnerwahl (D33) |
| 11.10 | Logdatei mit einstellbarer Stufe, Log-Ordner öffnen | `logging-card.tsx`, `open-log-folder` | MVP | In 7d: `logs/muxo.log` im Datenordner, Stufen Error/Warn/Info/Debug, ab 5 MB nach `muxo.log.1`, Settings › Logging mit „Open log folder“ (D33) |
| 11.11 | Protokoll der Nutzeraktionen | `action_logging_enabled` | Später | |
| 11.12 | Suche in den Einstellungen, Hilfe-Tooltips je Einstellung | `settings-sections.ts`, `setting-help-tooltip.tsx` | Später | |

## 12. Nicht übernommen (Infrastruktur der alten App)

| # | Funktion | Fundstelle | Einstufung | Anmerkung |
|---|---|---|---|---|
| 12.1 | JSON-Dateien, Config-Migrationen des alten Formats | `portable_data/`, `shared/config/migrate.ts` | Weglassen | D5, D8 |
| 12.2 | Eigene verschlüsselte Datei für Zugangsdaten mit AES-Fallback | `credentials.enc` | Weglassen | `keyring` (D4) |
| 12.3 | Test-Harness für KI-Laufzeittests (MCP `trackworker-harness`) | `scripts/ai-harness/` | Später | Funktioniert mit Tauri nicht, muss neu gebaut werden |
| 12.4 | IPC-Fuzz-Tests | `npm run test:fuzz` | Später | Für Tauri-Commands neu zu bauen |
