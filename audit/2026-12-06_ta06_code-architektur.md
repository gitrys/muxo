# Audit ta06 – Code und Architektur

*2026-12-06 · nur gelesen, keine Codeänderungen · Stand b95478e*

## Grundlage und Grenzen

- **Vorlage:** `tiefenanalyse/ta_06_Code-Architektur-Audit.md`. **Vorgänger:** `audit/2026-11-22_ta06_code-architektur.md` (Stand `016764f`) und die Regelprüfung `audit/2026-11-25_regeln-2-15.md`.
- **Methode:** Ein Auditor hat den Code gesichtet und Befunde geliefert; eine skeptische Gegenprüfung hat jede Fundstelle selbst gelesen, nach Guards, Tests und Begründungen in `docs/decisions.md` gesucht und jeden Befund bestätigt, abgeschwächt oder verworfen. Zeilennummern sind nach der Gegenprüfung korrigiert.
- **Werkzeuge:** nur Read, Grep, `git log/show`, `wc -l`, `awk`. Es liefen **kein** cargo, **kein** npm, **keine** Tests, **kein** Clippy und **kein** Typecheck (im selben Ordner lief ein Testlauf). Was nur Clippy oder die laufende App belegen kann, ist nicht verifiziert.
- **Kennzeichnung:** `[VERIFIED]` im Quelltext oder in der Historie gelesen; `[INFERRED]` daraus geschlossen (Weg genannt); `[HYPOTHESIS]` unbestätigt, mit Prüfweg; `[UNKNOWN]` nicht feststellbar.
- **Nicht geprüft:** die destruktiven Pfade in `remux.rs`, Quick-Edit, SubDL-Download, `tool_install`, `python_env` im Detail (Sicherheit gehört zu ta_08); Laufzeitverhalten (Reihenfolge Event/Antwort in B1, Netzlaufwerk in B5); ungenutzte Dependencies und toter Code (keine Skripte über alle `pub fn`/Exports wie am 22.11.); die rund 66.000 neuen Zeilen seit dem Vorgänger nur gezielt nach Regeln und Hotspots, nicht vollständig.

## Gesamturteil

Die Pflichtregeln aus AGENTS.md halten weiter: `core` kennt Tauri nicht, alle 186 Commands liefern `Result<…, AppError>`, `unsafe` steht nur an den sieben erlaubten Stellen in `platform.rs`, jede mit `#[expect(unsafe_code, reason)]`, und die Befunde B1–B9 des Vorgängers sind behoben. Kein Befund führt zu Datenverlust oder einer Sicherheitsfolge; es gibt nichts in P1 oder P2. Die Schulden liegen im Wachstum: Die App-Schicht `src-tauri/src/lib.rs` hat sich seit dem 22.11. fast vervierfacht und trägt Zustandslogik ohne Tests, und zwei bereits gelöste Fehlerklassen tauchen in neuem Code wieder auf (Konstanten von Hand kopiert; Start-Snapshot ohne Schutz gegen ein neueres Event). Am lohnendsten sind B1, B2 und B4, alle klein im Aufwand.

## Übersicht

| Nr. | Befund | Kategorie | Priorität | Urteil der Gegenprüfung |
|---|---|---|---|---|
| B1 | Start-Snapshot kann in `use-library` und `use-jobs` einen neueren Event-Stand überschreiben | Fehler | P3 | abgeschwächt (Laufzeit unbelegt, enges Zeitfenster) |
| B2 | Neue Grenzwerte wieder von Hand zwischen Rust und Oberfläche kopiert | Best Practice | P3 | bestätigt |
| B3 | App-Schicht `lib.rs` fast vervierfacht, mit Zustandslogik ohne Tests | Verbesserung | P3 | bestätigt (Größenreihe korrigiert) |
| B4 | Feste Schriftgrößen statt Token, zwei davon unter der 11-px-Untergrenze | Best Practice | P3 | bestätigt |
| B5 | Ordner hinzufügen ohne Erreichbarkeitsprüfung | Verbesserung | P4 | abgeschwächt (P3 → P4, Hypothese) |
| B6 | Import ohne Video als eigene Schleife in der App-Schicht | Verbesserung | P4 | abgeschwächt (P3 → P4, Pfadvergleich kein Unterschied zu core) |
| B7 | `AudioSyncTab` ist eine Komponente mit rund 1400 Zeilen | Verbesserung | P4 | abgeschwächt (P3 → P4, Teile schon ausgelagert) |
| B8 | Direkte `spawn_blocking`+`map_err` neben dem Helfer `run_blocking` | Verbesserung | P4 | bestätigt |
| B9 | Rest des alten B4: ganze Liste kopiert, um eine Datei zu finden | Verbesserung | P4 | bestätigt |
| B10 | `platform.rs` wächst zum Sammelmodul | Verbesserung | P4 | bestätigt |
| B11 | Kopie von `NameList` im Dialog „Edit in place“ | Präferenz | P4 | bestätigt |
| B12 | Parameternamen von `make_symlink` entgegen der std-Konvention | Präferenz | P4 | abgeschwächt (Doc-Kommentar nennt die Bedeutung) |

## Befunde

### B1 – Start-Snapshot kann in `use-library` und `use-jobs` einen neueren Event-Stand überschreiben · Fehler · P3

- **Fundstelle:** `src/hooks/use-library.ts:111-143` (Antwort gesetzt in Zeile 131), `src/hooks/use-jobs.ts:23-55` (Zeile 43). Vergleich: `src/hooks/use-work.ts:15-36`, `src/hooks/use-power.ts:20-44`, `src/hooks/use-servers.ts:24-41`.
- **Evidenz:**
  - `[VERIFIED]` Beide Hooks abonnieren das Event und fragen parallel den Snapshot ab; die Antwort wird ohne Vergleich gesetzt: `if (result.status === "ok") apply(result.data)` bzw. `setSnapshot(result.data)`.
  - `[VERIFIED]` `use-work.ts:15` schützt denselben Ablauf mit `heard` („An event is newer than the first answer, so the answer must not replace it“), `use-power` und `use-servers` mit `changed`.
  - `[VERIFIED]` Der Coalescer sichert die Reihenfolge nur zwischen seinen eigenen Sendungen (`core/src/coalesce.rs:7-8`); `library_snapshot` (`lib.rs:275`) und `jobs_snapshot` (`lib.rs:4533`) lesen den Stand unabhängig davon. Die Snapshots tragen keine Revisionsnummer.
  - `[VERIFIED]` Beim Start laufen wartende Jobs sofort (`core/src/jobs.rs:7-8`), die Analyse startet im Setup neu (`lib.rs:5523-5528`).
  - `[INFERRED]` Command-Antwort und Event erreichen das WebView über verschiedene Wege; ihre Reihenfolge ist nicht garantiert. `use-work` setzt genau das voraus.
  - `[HYPOTHESIS]` Ob die Überholung in der Praxis eintritt, ist nicht beobachtet. Prüfbar mit einem Frontend-Test, der Event und Command injiziert und das Event vor der Antwort liefert.
- **Szenario:** Muxo startet mit einem wartenden Analyse-Job → das Backend berechnet die Antwort auf `jobsSnapshot` (Job wartet), kurz danach endet der Job, und `JobsChanged` (fertig) erreicht das Fenster vor der Antwort → die ältere Antwort überschreibt „fertig“; da danach keine Änderung mehr kommt, zeigen Banner und Fortschritt den Job bis zur nächsten Änderung als wartend. In `use-library` bleibt entsprechend eine Datei als „wird analysiert“ stehen.
- **Gegenprüfung:** Code-Lücke bestätigt, kein Guard und kein Test gefunden (`use-library.test.ts` prüft nur die Textfunktionen). **Abgeschwächt:** Die Folge tritt nur ein, wenn das überholte Event die letzte Änderung vor einer Ruhepause war; jede spätere Änderung heilt den Stand. Keine Daten betroffen, nur die Anzeige. P3 bleibt.
- **Vorschlag:** Den `heard`/`changed`-Schutz in `use-library` und `use-jobs` übernehmen, am besten als gemeinsamer Hook für alle fünf Kopien des Musters (gleiche Regel überall), mit einem Regressionstest „Event vor Antwort“. Aufwand: klein.

### B2 – Neue Grenzwerte wieder von Hand zwischen Rust und Oberfläche kopiert · Best Practice · P3

- **Fundstelle:** `src/components/settings/audio-sync-settings.tsx:7-10`; `src/components/settings/sync-settings.tsx:211-214` und `270-274`.
- **Evidenz:**
  - `[VERIFIED]` `DECODED_LIMIT_DEFAULT_GB = 20 / MIN 1 / MAX 500` (Kommentar „as `audio_align::DECODED_LIMIT_*`“) ↔ `core/src/audio_align.rs:41-43`.
  - `[VERIFIED]` `VISUAL_LINES_DEFAULT = 5`, `VISUAL_LINE_MAX = 99` ↔ `core/src/sync.rs:888` und `VisualLines::default` (`sync.rs:898-905`).
  - `[VERIFIED]` `KEEP_AUDIO_DEFAULT { limitGb: 5 }`, `AUDIO_LIMIT_MIN_GB = 1 / MAX 500` ↔ `core/src/sync.rs:853-865`.
  - `[VERIFIED]` Keine davon steht in der `.constant(...)`-Liste (`lib.rs:5222-5244`); die Werte stimmen heute überein. Kein Test vergleicht sie.
  - `[VERIFIED]` `DecimalField` (`sync-settings.tsx:482-520`) verwirft Eingaben außerhalb von `min`/`max` der Oberfläche; das Backend kürzt in `SyncSettings::checked` (`sync.rs:924-927`) bzw. `set_decoded_audio_gb` auf seine eigenen Grenzen.
  - Dieselbe Fehlerklasse wurde nach dem 25.11. (Punkt 2) über Bindings-Konstanten gelöst (`SIDEBAR_WIDTHS`, `FILTERABLE_KINDS`, `NEW_SERVER`); D122 und D153 haben sie neu eingeführt.
- **Szenario:** Ein späterer Plan senkt `AUDIO_LIMIT_MAX_GB` in Rust auf 200 → der Nutzer gibt in Settings 400 GB ein → das Feld nimmt 400 an, das Backend kürzt still auf 200, der Wert springt nach dem Speichern ohne Erklärung. Umgekehrt (Grenze erhöht) lässt das Feld die neue Grenze nicht zu, und der zugängliche Name nennt den alten Bereich. Typecheck und Tests bleiben grün.
- **Gegenprüfung:** bestätigt. Heute kein Fehler, aber dieselbe Klasse, die schon einmal als Befund galt.
- **Vorschlag:** Die Grenzen wie `ZOOM_LIMITS` als Konstanten über tauri-specta ausgeben und im Frontend nur diese nutzen. Aufwand: klein.

### B3 – App-Schicht `lib.rs` fast vervierfacht, mit Zustandslogik ohne Tests · Verbesserung · P3

- **Fundstelle:** `src-tauri/src/lib.rs` (5615 Zeilen); z. B. `AudioSound`/`SoundSession` mit `player_for`, `end`, `forget` (`1831-1869`), `apply_wish` (`1960`), `set_mpv_in_editor` (`1616`), `CueMpv` (`1675`), `MpvPin` (`2097`), `add_loose_subtitles` (`539-614`).
- **Evidenz:**
  - `[VERIFIED]` Größe (`git show <rev>:src-tauri/src/lib.rs | wc -l`): 1421 Zeilen am 22.11. (`016764f`, Stand des Vorgängers), 3463 am Ende des 25.11. (`f07e8fe`), 4260 am Ende des 01.12., heute 5615. *Korrektur:* Der Auditor nannte 284 / 2669 / 3745; diese Reihe ließ sich nicht nachvollziehen.
  - `[VERIFIED]` 186 `#[tauri::command]`, ein Testmodul ab Zeile 5550 mit 2 `#[test]`.
  - `[VERIFIED]` Die Datei enthält Ablauf- und Zustandslogik, z. B. `forget` vergleicht per `Arc::ptr_eq`, damit ein alter Watcher keine neue Sitzung löscht; `player_for` entscheidet über Dateien und Stopp-Flag, ob ein Player weiterverwendet wird. AGENTS.md §10 beschreibt `app` als „dünne Tauri-Schicht“.
  - `[VERIFIED]` Die Tests gegen echte Dateien liegen in `core/tests/` und erreichen diese Logik nicht.
- **Szenario:** Ein späterer Plan ändert die Bedingung in `player_for` oder `forget` → ein alter Watcher löscht die neue Sitzung, oder es spielt der Ton des vorigen Paars → kein automatischer Test schlägt an; der Fehler zeigt sich erst im manuellen UI-Test. Wartbarkeitsbefund, kein heute beobachteter Fehler.
- **Gegenprüfung:** bestätigt, Zahlen und Zeilennummern korrigiert.
- **Vorschlag:** Schrittweise, nur zusammen mit der nächsten Änderung im jeweiligen Bereich: (1) Zustandslogik ohne Tauri-Bezug nach `core` (Ton-Sitzung zu `sound.rs`, Import ohne Video als `external::import_loose`) und dort testen; (2) Commands nach Themen auf Untermodule verteilen, ohne neue Abstraktion. Aufwand: mittel.

### B4 – Feste Schriftgrößen statt Token, zwei davon unter der 11-px-Untergrenze · Best Practice · P3

- **Fundstelle:** `src/components/bulk-editor.tsx:257` (`text-[10px]`), `265`, `559`, `600`, `757` (`text-[11px]`); `src/components/audio-sync/offset-chart.tsx:86` (`text-[10px]`).
- **Evidenz:**
  - `[VERIFIED]` Das Token `--text-2xs: 11px` existiert (`src/index.css:165`) und wird an 114 Stellen genutzt.
  - `[VERIFIED]` AGENTS.md §10: „Farben, Radien und Schriftgrößen nur über die Tokens“; `docs/style-guide.md:167`: „Untergrenze 11 px. Nichts darunter … Keine Zwischenwerte“.
  - `[VERIFIED]` Das SVG in `offset-chart.tsx` hat `width={width}` ohne `viewBox`-Skalierung; die 10 px gelten also tatsächlich. Keine begründete Ausnahme in `docs/decisions.md` gefunden.
- **Szenario:** Der Bulk-Editor zeigt die Folgennummern im Kopf der Matrix mit 10 px → der Nutzer liest auf einem Bildschirm mit normaler Skalierung → die Nummern und die Achsenbeschriftung des Offset-Diagramms liegen unter der vereinbarten Untergrenze und sind schwer lesbar. Hebt ein späterer Plan `--text-2xs` an, bleiben die sechs Stellen zurück.
- **Gegenprüfung:** bestätigt.
- **Vorschlag:** `text-[11px]` und `text-[10px]` → `text-2xs`, oder eine bewusst begründete Ausnahme für SVG-Achsen in den Style-Guide. Aufwand: sehr klein.

### B5 – Ordner hinzufügen ohne Erreichbarkeitsprüfung · Verbesserung · P4

- **Fundstelle:** `src-tauri/src/lib.rs:282-318` (`add_paths`), `core/src/scan.rs`.
- **Evidenz:**
  - `[VERIFIED]` `add_paths` ruft `scan::collect_video_files_excluding` in `spawn_blocking` ohne `reach::check_host`, Zeitgrenze, Fortschritt oder Abbruch; `scan.rs` enthält kein `reach`/`timeout`.
  - `[VERIFIED]` Andere Plattenzugriffe prüfen vorher (`check_host`/`check_folder`/`check_path` mit `offline_server_in`, z. B. `lib.rs:966`, `1006`, `2502`, `3253`, `4313`).
  - `[VERIFIED]` `use-library.ts:147-161` zeigt während `addPaths` keinen Ladezustand. Das Fenster bleibt bedienbar (async).
  - `[VERIFIED]` Aufrufer: Systemdialog, Ziehen aus dem Dateimanager, Ordner-Seitenleiste („Add this folder“, Kontextmenü; `folder-sidebar.tsx:172-185`, `404`, `647`).
- **Szenario:** `[HYPOTHESIS]` Ein Ordner eines schlafenden Servers steht noch in der Ansicht der Seitenleiste → der Nutzer wählt „Add this folder“ → die Suche wartet auf die SMB-Zeitgrenzen des Systems ohne Anzeige; der Nutzer weiß nicht, ob etwas passiert. Prüfen: Ordner eines ausgeschalteten Servers hinzufügen und die Zeit bis zur Meldung messen.
- **Gegenprüfung:** **abgeschwächt, P3 → P4.** Laufzeit unbelegt; schon am 25.11. als „beobachten“ geführt (`2026-11-25_regeln-2-15.md:76`). Keine Daten betroffen; ein erneuter Versuch meldet nur „already listed“. Systemdialog und Dateimanager zeigen einen ausgeschalteten Server meist gar nicht erst an, der realistische Weg ist eine stehengebliebene Ansicht.
- **Vorschlag:** Vor der Suche je Wurzelpfad `reach::check_host(path, offline_server_in(...))`, nicht erreichbare Wurzeln als `skipped` mit Grund melden. Aufwand: klein.
- **Erledigt 2026-12-08:** `5100f96`: `add_paths` fragt jeden gewählten Pfad vorher mit `reach::check_host` (`scan::collect_reachable_video_files`); ein nicht erreichbarer steht mit Grund in `skipped`. Test in `core/tests/fixtures.rs`, echter Server in `docs/e2e-pending.md`, D114-Nachtrag.

### B6 – Import ohne Video als eigene Schleife in der App-Schicht · Verbesserung · P4

- **Fundstelle:** `src-tauri/src/lib.rs:539-614` (`add_loose_subtitles`).
- **Evidenz:**
  - `[VERIFIED]` Die Schleife „schon bekannt? überspringen; nur SRT; `external::import(…)`; Fehler sammeln“ steht im Command, während der Import zu Videos seit dem Fix des alten B1 `external::import_all` in core nutzt (`core/src/analysis.rs:170`, `lib.rs:480`).
  - `[VERIFIED]` Die Schleife ist keine reine Kopie: Sie filtert auf SRT, nutzt die feste ID `library::LOOSE_ID` und den Pfad des Nutzers als Schlüssel statt eines Videos.
  - `[VERIFIED]` *Korrektur:* Auch `import_all` in core vergleicht exakt (`e.original == key`, `core/src/external.rs:197`), ebenso `Library::add_loose` (`core/src/library/loose.rs:131`). Der exakte Pfadvergleich ist also kein Unterschied zwischen App-Schicht und core.
- **Szenario:** Ändert sich die Regel für „bekannt“ (z. B. Vergleich mit `platform::paths_equal`), muss sie in `import_all` und im Command getrennt geändert werden; der Command hat keinen Test (`core/tests/loose.rs` prüft `add_loose`, nicht die Schleife) → wird eine Stelle vergessen, gilt dieselbe Datei an einer Stelle als bekannt, an der anderen nicht.
- **Gegenprüfung:** **abgeschwächt, P3 → P4.** Der fachliche Teil (Groß-/Kleinschreibung unter Windows) betrifft core genauso und ist kein Befund dieser Stelle; es bleibt Wartbarkeit.
- **Vorschlag:** Die Schleife als `external::import_loose(…)` nach core und dort testen; der Command ruft nur noch auf. Aufwand: klein.

### B7 – `AudioSyncTab` ist eine Komponente mit rund 1400 Zeilen · Verbesserung · P4

- **Fundstelle:** `src/components/audio-sync/audio-sync-tab.tsx:277-1680`.
- **Evidenz:**
  - `[VERIFIED]` `export function AudioSyncTab` reicht von Zeile 277 bis zum Dateiende (1680). Darin 28 Hook-Aufrufe, davon 10 `useEffect` (`grep -oE "\buse[A-Z]…\("` ab Zeile 277). *Korrektur:* Der Auditor nannte 39 Hooks und 11 Effekte.
  - `[VERIFIED]` 20 Commits an der Datei, alle seit dem 25.11.
  - `[VERIFIED]` Teile sind bereits eigene Komponenten: `AudioBatchList` (382 Zeilen), `FileSlot`, `OffsetChart`, `WaveformDock` (1162 Zeilen); Logik liegt getestet in `lib/audio-batch.ts` u. a.
  - `[VERIFIED]` Dass die Paarliste einen Neustart nicht übersteht, ist bewusst entschieden (D150, `docs/decisions.md:2444`) und deshalb kein Befund.
- **Szenario:** Eine Änderung an Einzelansicht, Tasten, Ton oder Schreiben berührt dieselbe Funktion mit 10 Effekten → eine Wechselwirkung zwischen Effekten (z. B. Fokus und Ton beim Blättern) bleibt unbemerkt → sie zeigt sich erst im manuellen Test.
- **Gegenprüfung:** **abgeschwächt, P3 → P4.** Die Liste ist schon ausgelagert, der Vorschlag des Auditors also teilweise erledigt; der Zustandsteil ist eine bewusste Entscheidung.
- **Vorschlag:** Optional, mit der nächsten größeren Änderung: Einzelansicht und Schreibleiste mit je eigenem Hook herauslösen. Aufwand: mittel.
- **Erledigt 2026-12-08:** `6ace547`: Aussehen (`useAudioSyncLook`) und Ton-Bereitschaft (`useSoundReady`) als Hooks mit eigenen Tests; `useOwnJobs` in eigener Datei. Das Abspielen selbst bleibt im Tab (hängt an Markierung und Ansicht).

### B8 – Direkte `spawn_blocking`+`map_err` neben dem Helfer `run_blocking` · Verbesserung · P4

- **Fundstelle:** `src-tauri/src/lib.rs`; Helfer `run_blocking` in `3748-3755`.
- **Evidenz:** `[VERIFIED]` 35 × `tauri::async_runtime::spawn_blocking` (eine davon im Helfer), 28 × `run_blocking(`. Rund 29 der 34 direkten Aufrufe mappen den Join-Fehler danach von Hand auf `AppError::Internal(format!("… failed: {e}."))` (Näherung: `map_err` innerhalb von 12 Zeilen nach dem Aufruf), also genau das, was `run_blocking` tut.
- **Szenario:** Soll die Behandlung eines abgestürzten Hintergrund-Threads geändert werden (z. B. ein Eintrag im Crash-Log, D20) → das muss an rund 30 Stellen geschehen → einzelne bleiben beim alten Verhalten.
- **Gegenprüfung:** bestätigt, Zahl als Näherung.
- **Vorschlag:** Direkte Aufrufe mechanisch auf `run_blocking("…", …)` umstellen, gut zusammen mit B3. Aufwand: klein.
- **Erledigt 2026-12-08:** `b4b46d6`: alle 35 direkten Aufrufe über `run_blocking`; nur der Helfer ruft `spawn_blocking`.

### B9 – Rest des alten B4: ganze Liste kopiert, um eine Datei zu finden · Verbesserung · P4

- **Fundstelle:** `src-tauri/src/lib.rs:3180-3196` (`reveal_remuxed`), `3051-3062` (`match_subtitles`).
- **Evidenz:** `[VERIFIED]` `reveal_remuxed` nutzt `library::lock(&library).snapshot().files.into_iter().find(|f| f.path == path)`, obwohl `Library::file(&str)` existiert (`core/src/library/mod.rs:485`). `match_subtitles` klont den Snapshot nur für Pfad und Name.
- **Szenario:** Bei einer langen Liste kopiert „Show remuxed file“ alle Dateien mit allen Spuren und Vorschlägen unter der Sperre der Bibliothek, während Analyse-Jobs auf dieselbe Sperre warten. Kein falsches Ergebnis, unnötige Arbeit.
- **Gegenprüfung:** bestätigt.
- **Vorschlag:** `library.file(&path).and_then(|f| f.remuxed.clone())` bzw. eine Iteration über Referenzen. Aufwand: sehr klein.
- **Erledigt 2026-12-08:** `99ef5dd`: `reveal_remuxed` über `Library::file`, `match_subtitles` über `Library::files`.

### B10 – `platform.rs` wächst zum Sammelmodul · Verbesserung · P4

- **Fundstelle:** `core/src/platform.rs` (2119 Zeilen, Testmodul ab Zeile 1695).
- **Evidenz:**
  - `[VERIFIED]` 696 Zeilen am 22.11. (`016764f`), 1259 am Ende des 25.11. (`f07e8fe`), heute 2119. `[UNKNOWN]` Auf welchen Stand sich die 1011 Zeilen des Auditors für den 25.11. beziehen.
  - `[VERIFIED]` Die Pflichtregel bündelt hier alle Systemunterschiede: Prozesse, Pfadvergleich, mpv-IPC, Kind-Fenster, Energiezustände, verbundene Laufwerke, Links, Dateimanager. Die sieben `#[expect(unsafe_code, reason)]` stehen in Zeile 1080, 1187, 1238, 1284, 1337, 1451, 1560; in `mpv_link.rs` steht „unsafe“ nur im Kommentar.
- **Szenario:** Wer die Energiefunktionen (D133/D134) ändert, liest sich durch mpv-Fenster- und Pfadcode; die sieben `unsafe`-Blöcke sind in einer großen Datei schwerer zu überblicken. Kein Fehler.
- **Gegenprüfung:** bestätigt.
- **Vorschlag:** Optional `platform/` mit Unterdateien (`process.rs`, `window.rs`, `power.rs`, `paths.rs`), öffentliche API per `pub use` unverändert; AGENTS.md müsste dann den Pfad nennen. Aufwand: klein bis mittel.
- **Erledigt 2026-12-08:** `2f89346`: `core/src/platform/` mit `mod.rs`, `process.rs`, `mpv.rs`, `network.rs`, `window.rs`, `power.rs`; API per `pub use` gleich, AGENTS §10 angepasst, D172.

### B11 – Kopie von `NameList` im Dialog „Edit in place“ · Präferenz · P4

- **Fundstelle:** `src/components/file-list-menu.tsx:23`, `176-195`; `src/components/name-list.tsx`.
- **Evidenz:** `[VERIFIED]` Beide definieren `MAX_NAMES = 8` und dieselbe Liste „erste 8, dann ‚and N more‘“ mit identischen Klassen; der Dialog zeigt als Tooltip den Pfad statt des Namens.
- **Szenario:** Wird Zahl oder Darstellung der Namensliste geändert (D117/D118) → der Dialog „Edit in place“ ändert sich nicht mit → zwei Rückfragen zeigen ihre Dateien verschieden.
- **Gegenprüfung:** bestätigt.
- **Vorschlag:** `NameList` um ein optionales `title` je Eintrag erweitern und im Dialog nutzen. Aufwand: sehr klein.
- **Erledigt 2026-12-08:** `b4e1a73`: `NameList` mit optionalem `title`, der Dialog „Edit in place“ nutzt sie.

### B12 – Parameternamen von `make_symlink` entgegen der std-Konvention · Präferenz · P4

- **Fundstelle:** `core/src/platform.rs:268-283`; Aufrufer `core/src/python_env.rs:684`.
- **Evidenz:** `[VERIFIED]` `make_symlink(link, target)` ruft `std::os::unix::fs::symlink(link, target)`; std erwartet `(original, link)`. Hier ist `link` der Inhalt des Links und `target` der Ort, an dem er entsteht. Der Doc-Kommentar sagt das ausdrücklich („Creates the symbolic link `target` pointing to `link`“). Der einzige Aufrufer ist korrekt.
- **Szenario:** Ein künftiger Aufrufer liest die Namen wie bei std (`link` = neuer Link) und vertauscht die Argumente → unter Windows nicht prüfbar (`SYMLINKS` false) → unter Linux entstünde der Link am falschen Ort.
- **Gegenprüfung:** **abgeschwächt** (P4 bleibt): Der Doc-Kommentar nennt die Bedeutung, das Risiko besteht nur beim Lesen der Signatur allein.
- **Vorschlag:** Parameter in `(points_to, at)` umbenennen. Aufwand: sehr klein.
- **Erledigt 2026-12-08:** `make_symlink(points_to, at)` in `core/src/platform/mod.rs`, der Doc-Kommentar nennt die std-Namen; am Aufrufer heißt die Variable `points_to`.

## Seit dem letzten Audit behoben

Vom Auditor gemeldet; in der Gegenprüfung stichprobenartig nachgesehen (`[VERIFIED]` wo vermerkt).

- **Alt-B1** (doppelter Untertitel-Import): behoben, `external::import_all` (`core/src/external.rs:184`), genutzt in `analysis.rs:170` und `lib.rs:480` `[VERIFIED]`. Neue Schleife für Untertitel ohne Video siehe B6.
- **Alt-B2** (Job-Namen doppelt): behoben, `.constant("JOB_KINDS", jobs::JOB_KINDS)` (`lib.rs:5228`) `[VERIFIED]`.
- **Alt-B3** (sieben gleiche Hooks): behoben, `src/hooks/use-backend-value.ts` `[VERIFIED]`.
- **Alt-B4** (Snapshot-Kopie für eine Datei): weitgehend behoben, `Library::file` (`core/src/library/mod.rs:485`) `[VERIFIED]`; Rest siehe B9.
- **Alt-B5** (`library.rs` mit sieben Aufgaben): behoben, `core/src/library/` mit `done`, `edits`, `facts`, `history`, `languages`, `load`, `loose`, `subdl`, `subtitles`, `tmdb` `[VERIFIED]`.
- **Alt-B6** (`App.tsx` als Sammelbecken): behoben, `src/components/file-details.tsx`, `hooks/use-remux-finished.ts`, `hooks/use-recheck-after-install.ts` `[VERIFIED]`. `App.tsx` ist aber wieder auf 1004 Zeilen gewachsen (ohne eigenen Befund).
- **Alt-B7** (Einstellungen an zwei Stellen): behoben, `apply_*`-Funktionen `lib.rs:188-212` `[VERIFIED]`.
- **Alt-B8** (`edit_notice`): behoben, laut Auditor heißt das Feld `notice` (`core/src/library/edits.rs:233`).
- **Alt-B9** (`Ready.tracks` zweideutig): behoben, `Track::is_own()` (`core/src/mkvmerge.rs:83`) `[VERIFIED]`.
- **Regeln 25.11., Punkt 2** (Konstanten doppelt): behoben für `SIDEBAR_WIDTHS`, `FILTERABLE_KINDS`, `NEW_SERVER` `[VERIFIED lib.rs:5233-5235]`; neue Fälle siehe B2.
- **Regeln 25.11., Punkt 4** (Command ohne `Result`): behoben, laut Auditor 186/186.
- **Regeln 25.11., Punkt 5** (stille Fehler im Frontend): behoben (D87); neue stille `catch`-Zweige (`assign-subtitles-dialog.tsx:49`, `bulk-tracks.ts:431-449`) sind laut Auditor kommentiert und ohne Datenfolge (nicht gegengeprüft).
- **Regeln 25.11., Punkt 7** (Plattform-Weichen): behoben, `paths_equal`, `NULL_DEVICE`, `SYMLINKS`/`make_symlink` in `platform.rs:252-283` `[VERIFIED]`. Einzige Weiche in der App-Schicht: `window_handle` (`lib.rs:2188/2197`, braucht Tauris `hwnd()`), vertretbar.
- **Regeln 25.11., Punkt 11** (Fix ohne Regressionstest): Regel neu gefasst; laut Auditor hat seit dem 25.11. jeder `fix:`-Commit Test oder Testdatei außer `ee8c8f5` („Text only“, begründet). Nicht gegengeprüft.
- **Regeln 25.11., Punkte 13/14**: laut Audit-Nachtrag D87 erledigt, nicht erneut geprüft.

## Verworfen in der Gegenprüfung

Kein Befund wurde vollständig widerlegt. Verworfen wurden Teilaussagen:

- B6 (Auditor A4): Der „fachliche“ Teil, die App-Schicht vergleiche Pfade anders als core, trifft nicht zu, weil `import_all` und `add_loose` in core ebenfalls exakt vergleichen.
- B7 (Auditor A5): Der Zustandsverlust bei einem Neustart ist eine bewusste Entscheidung (D150), kein Befund.
- B3, B7, B10: Größenangaben, Hook-Zahlen und Zeilennummern des Auditors waren teils falsch und sind oben korrigiert.

## Empfohlene Reihenfolge

1. **B1** – Schutz `heard`/`changed` in `use-library` und `use-jobs` mit Regressionstest (klein; einzige Stelle mit möglicher falscher Anzeige).
2. **B2** – Grenzwerte als Bindings-Konstanten (klein; schließt die schon einmal gelöste Klasse wieder).
3. **B4** – Schriftgrößen auf `text-2xs` (sehr klein).
4. **B9**, **B11** – je sehr klein, bei Gelegenheit.
5. **B6** und **B8** zusammen mit dem ersten Schritt von **B3** (Logik nach core, `run_blocking` überall), wenn der jeweilige Bereich ohnehin geändert wird.
6. **B5** erst messen (Ordner eines ausgeschalteten Servers hinzufügen), dann entscheiden.
7. **B7**, **B10**, **B12** optional, nur mit der nächsten größeren Änderung im jeweiligen Bereich.
