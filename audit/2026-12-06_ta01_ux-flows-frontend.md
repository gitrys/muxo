# Audit ta01 – UX-Flows und Frontend-Logik

*2026-12-06 · nur gelesen, keine Codeänderungen · Stand b95478e*

## Grundlage und Grenzen

- **Vorlage:** `tiefenanalyse/ta_01_UX-Flows.md`. **Vorgänger:** `audit/2026-11-22_ta01_ux-flows.md` (ta01) und `audit/2026-11-25_frontend-logik.md` (A1–A5).
- **Methode:** zweistufig. Ein Auditor hat den Code gelesen und Befunde geliefert. Eine Gegenprüfung hat jede Fundstelle selbst gelesen und versucht, den Befund zu widerlegen: Guards, frühe `return`s, `catch`- und Fallback-Zweige, Tests in `core/tests/` und `src/**/*.test.ts`, Begründungen in `docs/decisions.md`. Urteile: „bestätigt“, „abgeschwächt“, „widerlegt“. Nur bestätigte und abgeschwächte Befunde gelten als Befunde.
- **Nur gelesen:** Read, Grep, `git log`/`show`. **Kein cargo, kein npm, keine Tests, App nicht gestartet.** Alle Aussagen über Laufzeitverhalten sind aus dem Code abgeleitet (`[INFERRED]`), außer wo Messwerte aus `docs/decisions.md` zitiert werden (dann mit Quelle).
- **Kennzeichnung:** `[VERIFIED]` im Code nachgesehen (Fundstelle), `[INFERRED]` daraus geschlossen (Herleitung genannt), `[HYPOTHESIS]` unbestätigt (Prüfweg genannt).
- **Geprüft (Auditor):** `src/App.tsx` vollständig; die Hooks `use-jobs`, `use-library`, `use-power`, `use-remux`, `use-remux-finished`, `use-work` u. a.; die Komponenten Bulk-Editor, Gruppenansicht, Server-Menü, Remux-Status, Dateiliste, Ordner-Seitenleiste (Papierkorb), Untertitel-Tab (Menüs, Fehlerzeile), Zuordnungsdialoge, Audio-Sync-Tab (Schreib-, Mess- und Abbruchpfade); im Backend die zugehörigen Commands und `core` (jobs, audio_merge, library, history, edits, work, power).
- **Nicht oder nur teilweise geprüft:** waveform-dock, offset-chart, `audio-batch.ts` im Detail, Visual- und Manual-Sync-Panel im Detail, `track-table.tsx` (nur über die Vorgänger), Settings-Seiten, SubDL-Download-Ablauf, Tools-Panel, mpv-Einbettung. Offen blieb auch, ob ein schneller Doppelklick im Bulk-Editor einen leeren Verlaufsschritt anlegt oder den Done-Status ohne echte Änderung zurücksetzt (`core/src/edits.rs:60-95`); deshalb kein Befund dazu.
- **Nur im laufenden Fenster prüfbar:** Breite und seitliches Scrollen der Bulk-Matrix bei vielen Folgen (D136/D157); Lesbarkeit von Fußleiste, Menü „Then: …“ und Countdown-Dialog; Rückfrage „Replace N references?“ über den Wellen; Toasts mit langen Texten; ob das Fenster bei B2 tatsächlich einfriert und wie lange; ob das Rennen aus B6 auftritt.

## Gesamturteil

Die Reibungspunkte der beiden Vorgänger-Audits sind behoben; die Kern-Flows (Einlesen, Remux, Quick-Edit, Übertragen von Änderungen, Bulk-Editor) haben Rückmeldung und Anschluss. Die neuen Befunde liegen fast alle in den jüngsten Funktionen (Audio-Sync D141–D156, Server-Schlaf D162) und an Stellen, wo bestehende Schutzregeln beim Hinzufügen neuer Job-Arten nicht mitgezogen wurden: „Replace source“ verwirft offene Handänderungen ohne Warnung (B1), zwei synchrone Commands fragen die Platte auf dem Hauptthread ab, entgegen D114 (B2), und die Rückfrage vor „Suspend“ kennt Audio-Merges nicht (B3). Datenverlust an Nutzerdateien wurde nicht gefunden. Die übrigen drei Befunde sind kleinere Rückmelde- und Konsistenzlücken. Die Gegenprüfung hat keinen Befund widerlegt, vier aber abgeschwächt, und eine falsche Nebenbehauptung zu `recover` korrigiert (B3).

## Übersicht

| Nr. | Befund | Kategorie | Priorität | Urteil der Gegenprüfung |
|---|---|---|---|---|
| B1 | „Replace source“ verwirft alle offenen Muxo-Änderungen der gelisteten Datei ohne Vorwarnung | Fehler | P2 | bestätigt |
| B2 | Audio-Merge-Start und Export-Pfad fragen die Platte auf dem Hauptthread ab | Fehler | P2 | bestätigt |
| B3 | Rückfrage vor „Suspend“ übersieht Audio-Merge- und Export-Jobs | Fehler | P3 (war P2) | abgeschwächt |
| B4 | Abgelehnte Cancel/Retry-Befehle bleiben in Main unsichtbar und erscheinen später im Untertitel-Tab | Fehler | P3 | abgeschwächt (Auslöser enger) |
| B5 | „Restore original“ überschreibt Sync- und HI-Ergebnisse ohne Rückfrage | Verbesserung | P3 | abgeschwächt (Szenario korrigiert, Nutzerentscheidung) |
| B6 | Start-Snapshot von Dateiliste und Jobs kann ein neueres Event überschreiben | Best Practice | P3 | abgeschwächt (Rennen unbelegt) |

## Befunde

### B1 – „Replace source“ im Audio-Sync verwirft ohne Vorwarnung alle Muxo-Handänderungen der gelisteten Datei · Fehler · P2

- **Fundstelle:** `core/src/audio_merge.rs:626-647` (Neuanalyse nach dem Merge), `core/src/library/mod.rs:710-716` (`set_result` verwirft die Änderungen), `core/src/edits.rs:213-224` (`fingerprint`) und `:408-410` (`fits`), `core/src/audio_merge.rs:109-118` (`new_track_place`), `core/src/library/history.rs:232-236`, `src/lib/audio-sync.ts:370-373` (`replaceQuestion`), `src/components/audio-sync/audio-sync-tab.tsx:1211` (Rückfrage im Stapel).
- **Evidenz:**
  - `[VERIFIED]` Nach einem erfolgreichen Merge mit `ReplaceSource` wird eine gelistete Referenz neu analysiert und `set_result` aufgerufen (`audio_merge.rs:632-645`).
  - `[VERIFIED]` `set_result` setzt `file.edits = FileEdits::default()`, sobald `!file.edits.fits(&tracks)`, und schreibt den Hinweis „Your changes were dropped because the tracks of the file changed.“ (`mod.rs:710-716`).
  - `[VERIFIED]` `fits` vergleicht den gespeicherten Fingerabdruck (`Vec<TrackPrint>` mit ID, Art, Codec, Sprache aller eigenen Spuren) als Ganzes mit dem neuen (`edits.rs:213-224, 408-410`). Der Merge fügt eine Spur hinter der letzten Tonspur ein (`new_track_place`, `track_order`, D142-Nachtrag). Damit ist der Vec länger und die IDs der folgenden Spuren verschieben sich: Bei nicht leeren Änderungen passt der Vergleich nie.
  - `[VERIFIED]` Die Rückfrage nennt nur den Papierkorb („Replace … ? The original goes to the Recycle Bin.“, bzw. „Replace N references? The originals go to the Recycle Bin.“). Der Audio-Sync-Tab prüft nirgends, ob die Referenz gelistet ist und Änderungen hat (Grep nach `edits` in `src/components/audio-sync/`, `src/lib/audio-sync.ts`, `src/lib/audio-batch.ts` ohne Treffer).
  - `[INFERRED]` Verlauf: Ein Wiederherstellen des Bulk-Schritts trifft auf `edits.fits(tracks) == false` und wird mit „Its tracks changed since“ übersprungen (`history.rs:232-236`). Die Änderungen kommen über Ctrl+Z/Ctrl+Y nicht zurück.
  - `[VERIFIED]` D141 sagt nur „Liegt die Datei in der Bibliothek, wird sie neu analysiert (wie Quick-Edit)“. Bei Quick-Edit stehen die Änderungen vorher in der Datei, hier nicht. Kein Test in `core/tests/` deckt „gelistete Datei mit Änderungen, dann Replace source“ ab (Grep nach „dropped because the tracks“ ohne Treffer).
- **Szenario:** Eine Staffel mit 10 Folgen steht in Main; im Bulk-Editor wurde „English SDH“ in allen Folgen entfernt und Default/Original umgestellt, noch kein Remux → im Audio-Sync-Tab wird eine deutsche Tonspur vorbereitet, „Add tracks to 10 files“ mit „Replace source“ geklickt und „Replace 10 references? The originals go to the Recycle Bin.“ bestätigt → nach jedem Merge sind die Bulk-Änderungen der Folge weg, nur ein Hinweis je Datei; der Verlauf stellt sie nicht wieder her. Übersieht der Nutzer die Hinweise, remuxt er später ohne die gewünschten Änderungen.
- **Gegenprüfung:** bestätigt. Kein Guard im Frontend oder Backend, keine Ausnahme in `fits` für eingefügte Spuren, kein Test. Folge: verlorene Arbeit mit Hinweis, kein Schaden an der Datei, daher P2.
- **Vorschlag:** Das Backend überträgt die Änderungen auf die neue Spurfolge, bevor `set_result` läuft: Die Stelle der neuen Spur ist bekannt (`new_track_place`), die IDs dahinter verschieben sich um 1; Änderungen umnummerieren und den Fingerabdruck neu setzen. Mindestens sollte die Rückfrage mit einem Wert aus dem Backend warnen („Muxo changes on N listed files will be dropped“). Regressionstest in `core/tests/audio_align.rs`: gelistete Datei mit Änderung, dann Replace source, danach steht die Änderung auf derselben Spur.

### B2 – Start eines Audio-Merge und Vorschlag für den Export-Pfad fragen die Platte auf dem Hauptthread ab · Fehler · P2

- **Fundstelle:** `src-tauri/src/lib.rs:2890-2900` (`start_audio_merge`, synchron), `core/src/audio_merge.rs:471-480` (`folder.is_dir()`), `:496-505` (`is_file()` von Referenz und Zweitdatei), `:511`; `src-tauri/src/lib.rs:2454-2475` (`subtitle_export_path`, synchron, unter `library::lock`), `core/src/extract.rs:112-124` (`free_path`, `exists()` in Schleife), `:162-167` (`export_path`). Aufrufer: `src/components/audio-sync/audio-sync-tab.tsx:718-756` (`startMerge`, `addAll` nacheinander mit `await`), `src/hooks/use-library.ts:324`.
- **Evidenz:**
  - `[VERIFIED]` Beide Commands sind `fn`, nicht `async fn`. D114 hält fest: „Tauri führt [synchrone Commands] auf dem Hauptthread aus“, und stellt deshalb Plattenabfragen auf `run_blocking` mit `reach::check_*` um. `remux_files` macht es so (`lib.rs:949-968`).
  - `[VERIFIED]` `start_audio_merge` → `audio_merge::enqueue` ruft `reference.is_file()`, `Path::new(&request.other).is_file()` und bei „Other folder“ `folder.is_dir()` ohne Zeitgrenze auf. In `audio_merge.rs` und im Command gibt es keinen `reach::`-Aufruf.
  - `[VERIFIED]` `subtitle_export_path` hält `library::lock` und ruft `extract::export_path` → `free_path` → `exists()` im Ordner des Videos auf.
  - `[VERIFIED]` Herkunft: `subtitle_export_path` entstand in a994e3f (2026-11-30) und war beim D114-Commit d974332 (2026-12-02) schon synchron; D114 nennt nur `extract_subtitle` und behauptet für die Export-Dialoge „das Fenster bleibt aber bedienbar“. Das trifft für diesen Command nicht zu. `start_audio_merge` entstand später (f568f46, 2026-12-04, D141).
  - `[INFERRED]` Dauer: D161 maß bei einem Server, der nicht antwortet, 42 s für eine Ordnerabfrage und 33 s für das Löschen einer Datei, ohne Zwischenspeicher zwischen den Aufrufen („bei 20 Dateien über 10 Minuten“). Im Fenster selbst nicht gemessen.
- **Szenario:** Die Referenzen einer Staffel liegen auf dem NAS und sind im Audio-Sync-Tab gemessen; danach schläft das NAS ein (Leerlauf oder „Then: sleep NAS“, D162, nach dem Ende der Messjobs) → „Add tracks to 10 files“ → jeder der 10 nacheinander gesendeten `start_audio_merge`-Aufrufe blockiert den Hauptthread bis zur SMB-Zeitüberschreitung; das Fenster reagiert minutenlang nicht, ohne Anzeige und ohne Abbrechen, und wirkt abgestürzt. Ebenso friert „Export as SRT…“ an einer Spur einer Datei auf dem schlafenden NAS das Fenster ein; solange die Sperre gehalten wird, kommt auch kein Analyse-Ergebnis an.
- **Gegenprüfung:** bestätigt. Keine `tauri::command(async)`-Markierung, kein vorgeschalteter `reach`-Aufruf im Frontend oder Backend. Einschränkung: Beim Audio-Merge muss der Server zwischen Messen und Schreiben eingeschlafen sein; beim Export reicht eine gelistete Datei auf einem schlafenden Server. Die Dauer ist aus D161 übernommen.
- **Vorschlag:** Beide Commands `async` machen und die Prüfungen über `run_blocking` mit `reach::check_path`/`check_folder` laufen lassen (wie `remux_files` nach D161). In `subtitle_export_path` die Spur unter der Sperre holen und `free_path` ohne Sperre im Hintergrund ausführen. Regressionstest wie in D161 (nur Windows, `\\192.0.2.1\films`, Antwort < 4 s).

### B3 – Rückfrage vor „Suspend“ eines Servers übersieht laufende Audio-Merge- und Export-Jobs · Fehler · P3

- **Fundstelle:** `core/src/work.rs:20-37` (`WriteKind`, `of`), `:286-292` (`view.writing`), `src/components/server-menu.tsx:88-91` (Rückfrage nur bei `writing > 0`), `:119-122` (Text „remuxes or Quick-Edits“); vgl. `core/src/power.rs:40` (`WRITE_KINDS`).
- **Evidenz:**
  - `[VERIFIED]` `WriteKind::of` kennt nur `remux` und `quick-edit`; `view.writing` zählt nur diese. Das Server-Menü fragt nur bei `writing > 0` und suspendiert sonst sofort.
  - `[VERIFIED]` `audio-merge` (D141, `Lane::Write`, `audio_merge.rs:588-590`) schreibt eine neue Datei oder ersetzt die Quelle; `extract` schreibt ein SRT neben das Video. Beide zählen nicht.
  - `[VERIFIED]` In `docs/decisions.md` keine bewusste Entscheidung, Audio-Merges von der Rückfrage auszunehmen; D141 kam nach D51 und D83, `WriteKind` wurde nicht erweitert.
  - `[VERIFIED]` Korrektur zur Nebenbehauptung des Auditors: `recover` läuft beim Start nur für Jobs im Zustand „running“ (`core/src/jobs.rs:641-650`, `recover_interrupted`). Scheitert ein „Replace source“ zwischen den beiden Umbenennungen und auch das Zurückbenennen, endet der Job als „failed“ mit einer Meldung, die Original (`Name.muxo-<tag>.original.mkv`) und Teildatei nennt (`audio_merge.rs:363-379`); beide Dateien bleiben, zurückbenannt wird nicht automatisch, sondern von Hand.
- **Szenario:** Im Audio-Sync-Tab laufen 10 Merges mit „Replace source“ auf Dateien des NAS, kein Remux → Kopfzeile › Server-Menü › „Suspend NAS“ → ohne Rückfrage schläft das NAS; der laufende Merge scheitert, die wartenden scheitern einer nach dem anderen. Teildateien auf dem NAS bleiben ggf. liegen, weil auch das Aufräumen den Server braucht.
- **Gegenprüfung:** abgeschwächt, P2 → P3. Der Mechanismus hält. Die Folge ist kleiner als beschrieben: Kein Datenverlust, die Jobs scheitern sichtbar und lassen sich nach dem Aufwecken erneut starten. Der Fall „Schlaf genau zwischen zwei Umbenennungen“ braucht ein Zeitfenster von Millisekunden, und dort benennt `recover` nicht zurück (siehe oben); auch dann bleiben beide Dateien erhalten und die Meldung nennt sie.
- **Vorschlag:** `writing` im Backend aus allen schreibenden Job-Arten bilden (gemeinsame Liste oder über `Lane::Write`), den Dialogtext neutral fassen („N writing jobs …“). Rust-Test in `work.rs` neben dem vorhandenen (`work.rs:1036`): `writing` zählt `audio-merge`. Ob auch `WRITE_KINDS` in `power.rs` Audio-Merges als Auslöser nehmen soll, entscheidet der Nutzer.

### B4 – Abgelehnte Abbruch- und Wiederholen-Befehle bleiben in Main unsichtbar und tauchen später im Untertitel-Tab auf · Fehler · P3

- **Fundstelle:** `src/hooks/use-jobs.ts:58-66` (`send` setzt `actionError`), `:76-77`; `src/App.tsx:277-278` (Datei-Details), `:460` (Hinweis „Analysis stopped“), `:634-655` (Fehlerzeilen in Main: nur `remux.error` und `library.error`), `:842` (Untertitel-Tab: `library.error ?? jobs.actionError`), `:886` (Tools-Panel), `:973-974` (Fußleiste); `src/components/remux-status.tsx:102` (Abbruch je ID); `core/src/jobs.rs:466` und `:525-527` (`not_in_state`).
- **Evidenz:**
  - `[VERIFIED]` `actionError` wird nur im Tools-Panel und im Untertitel-Tab angezeigt; Main zeigt es nicht, obwohl Fußleiste, Datei-Details und Hinweise dieselben `cancelJob`/`retryJob` nutzen. `actionError` wird erst beim nächsten `send` geleert.
  - `[VERIFIED]` Das Backend lehnt den Abbruch eines nicht mehr wartenden und nicht laufenden Jobs ab („Job N cannot be cancelled: it is cancelled.“) und ein Retry eines Jobs, der nicht „failed/cancelled/interrupted“ ist. Den Abbruch eines laufenden Jobs zweimal lehnt es nicht ab (`jobs.rs:455-466`: Flag erneut gesetzt).
- **Szenario:** In Main läuft ein Remux; der Nutzer klickt in der Fußleiste oder in den Datei-Details „Cancel“ bzw. „Retry“, während der Job gerade endet oder schon von anderer Stelle wiederholt wurde → das Backend lehnt ab, Main zeigt nichts → wechselt der Nutzer später in den Untertitel-Tab, steht dort oben rot „Job 57 cannot be cancelled: it is succeeded.“ ohne Bezug zu diesem Tab.
- **Gegenprüfung:** abgeschwächt (Auslöser enger), P3 bleibt. Der Mechanismus ist `[VERIFIED]`. Der Auslöser des Auditors (zweimal schnell „Cancel all“) ist eng: Jeder Abbruch ruft `publish()` und schickt sofort `JobsChanged`, der zweite Klick muss davor liegen. Realistischer ist ein Klick, der mit dem Ende des Jobs zusammenfällt. Folge: fehlende Rückmeldung und eine veraltete Fehlermeldung in einem fremden Tab, kein Schaden.
- **Vorschlag:** `actionError` in Main als Fehlerzeile oder Toast anzeigen und nicht in fremde Tabs tragen (z. B. Toast je Aufruf statt gemeinsamem Zustand). Alternativ im Backend den Abbruch eines schon beendeten Jobs als „nichts zu tun“ statt als Fehler werten.

### B5 – „Restore original“ überschreibt Sync- und HI-Ergebnisse ohne Rückfrage, auch für viele Untertitel auf einmal · Verbesserung · P3

- **Fundstelle:** `src/components/subtitles/subtitles-view.tsx:518-526` (Zeilenmenü), `:584-590` (Mehrfachmenü, erster Eintrag), `src/App.tsx:309` (Main, Datei-Details), `:853`; `docs/decisions.md` D103 (ab Zeile 1569), D117 (ab 1782), D118 (ab 1797).
- **Evidenz:**
  - `[VERIFIED]` Der Menüeintrag ruft `actions.restore` direkt auf, ohne Dialog, auch bei Mehrfachauswahl („Restore original (N)“). In Main ebenso über `restoreSubtitle`.
  - `[VERIFIED]` D103 schreibt die Sicherung über Muxos Kopie; die aktuelle Fassung wird nicht aufbewahrt. „Restore original“ ist laut D103/D104 ausdrücklich das Rückgängig für Sync, HI-Entfernung und manuelle Verschiebung; die Toasts von Manual- und Visual-Sync sagen „“Restore original” undoes it.“
  - `[VERIFIED]` D118 hat mit dem Nutzer festgelegt, welche Aktionen fragen; „Restore original“ ist dort nicht genannt (es ist keine Entfernen-Aktion).
  - `[INFERRED]` Der Verlauf (D63) deckt Spuränderungen ab, nicht den Inhalt der Untertitel-Kopien: Nach einem Restore gibt es keinen Weg zurück zur ausgerichteten Fassung.
- **Szenario (korrigiert):** Mehrere hinzugefügte Untertitel wurden per „Visual sync“ (D105) von Hand ausgerichtet → im Untertitel-Tab fünf Zeilen markieren, Rechtsklick, versehentlich den ersten Eintrag „Restore original (5)“ klicken (bei einer Zeile: „Restore original“ direkt unter „Preview HI removal…“) → alle fünf Kopien stehen sofort wieder auf dem Stand beim Hinzufügen; die Ausrichtung von Hand ist verloren.
- **Gegenprüfung:** abgeschwächt. Das Szenario des Auditors stimmte im Detail nicht: Im Mehrfachmenü gibt es „Preview HI removal…“ nicht (D117: nur für einen Untertitel), „Restore original (N)“ ist dort der erste Eintrag. Kein Defekt, sondern eine Lücke im Schutz vor Fehlklicks bei einer bewusst als Rückgängig gebauten Funktion; die Rückfrage-Liste aus D118 ist mit dem Nutzer abgestimmt. P3 als Verbesserung, Entscheidung beim Nutzer.
- **Vorschlag:** Mit dem Nutzer klären: bei N > 1 immer fragen oder den Schalter aus D118 mitnutzen (Eintrag dann „Restore original…“). Alternative: vor dem Wiederherstellen die aktuelle Fassung sichern und einmal „Undo restore“ anbieten.

### B6 – Start-Snapshot von Dateiliste und Jobs kann ein neueres Event überschreiben · Best Practice · P3

- **Fundstelle:** `src/hooks/use-library.ts:113-143`, `src/hooks/use-jobs.ts:23-55`; Vergleich: `src/hooks/use-work.ts:15-38` (`heard`), `src/hooks/use-power.ts:19-48` (`changed`), `src/hooks/use-servers.ts:23`.
- **Evidenz:**
  - `[VERIFIED]` `use-work`, `use-power` und `use-servers` verwerfen die erste Command-Antwort, wenn schon ein Event kam („An event is newer than the first answer …“ bzw. „The snapshot must not replace a newer change that arrived before it.“). `use-library` (`apply(result.data)`) und `use-jobs` (`setSnapshot(result.data)`) übernehmen die Antwort immer.
  - `[VERIFIED]` `LibrarySnapshot_Serialize` und `JobsSnapshot_Serialize` tragen keine Sequenznummer (`src/bindings.ts:2276-2279`, `:2482ff`).
  - `[HYPOTHESIS]` Ob Tauri ein Event vor der Antwort eines früher gestellten Commands zustellt, ist nicht geprüft (Antworten und Events laufen über verschiedene Wege). Prüfbar mit Logging der Ankunftsreihenfolge in der laufenden App beim Start mit einer „pending“-Datei.
- **Szenario:** Beim Start analysiert das Backend sofort die letzte Datei mit Status „pending“ → das Fenster registriert den Listener und fragt `library_snapshot`; das Event „Datei fertig“ trifft vor der älteren Antwort ein → die Liste zeigt die Datei weiter als „analysing“, bis zum nächsten `LibraryChanged`.
- **Gegenprüfung:** abgeschwächt. Die Uneinheitlichkeit ist belegt, das Rennen nicht; während einer Analyse folgen meist weitere Events, die den Stand richtigstellen. Best Practice, kein belegter Fehler; P3 wegen Konsistenz und geringem Aufwand.
- **Vorschlag:** Das `heard`-Muster aus `use-work` in `use-library` und `use-jobs` übernehmen; klein und risikoarm.

## Seit dem letzten Audit behoben

Laut Auditor im Code nachgesehen; die Gegenprüfung hat #1, #2, #3 und #7 stichprobenartig bestätigt.

- ta01 #1 Nach dem Hinzufügen die erste neue Datei auswählen: `src/App.tsx:134-145` (`showAdded`, `nothingSelected`).
- ta01 #2 Meldung am Ende einer Remux-Charge mit „Open folder“: `src/hooks/use-remux-finished.ts:11-36`.
- ta01 #3 „need review“ ansteuerbar, unsichere TMDB-Treffer: Filter „Review“ (`src/lib/file-filter.ts:13-16, 35`, `facts.needsReview` aus dem Backend).
- ta01 #4 Spuränderungen auf gleich aufgebaute Dateien übertragen: ApplyEditsDialog (D62) und Bulk-Editor (D128).
- ta01 #5 Leiste bei Einzelauswahl „Remux all N ready“: `src/lib/remux-jobs.ts:127`, `src/App.tsx:230-236`.
- ta01 #6 Sperrgrund von Quick-Edit sichtbar: bewusst zurückgenommen (Commit 7d3f4d9, D28-Nachtrag); Grund in `title`/`aria-label`, Knopf per `aria-disabled` mit der Tastatur erreichbar. Kein Befund mehr.
- ta01 #7 Ordnerdialog des Ausgabeordners nahe der Datei: `src/hooks/use-remux.ts:38-62` (`nearFile`, `outputDirDialogStart`).
- Frontend-Logik (2026-11-25) A1–A5: umgesetzt (D82–D86, D89). Stichprobe ohne Regression: Kein Code in `src/` liest Ergebnisse aus `message`/`title` von Jobs; die Bulk-Logik nutzt den Sperrgrund des Backends (`facts.subtitles.saveBlocked`, `bulk-tracks.ts:506`).

## Verworfen in der Gegenprüfung

Keiner. Alle sechs Befunde halten im Mechanismus; vier wurden abgeschwächt (B3–B6). Verworfen wurde nur die Nebenbehauptung in B3, `recover` benenne eine zwischen den Umbenennungen gescheiterte Quelle beim nächsten Start zurück: `recover` läuft nur für beim Start noch laufende Jobs (`core/src/jobs.rs:641-650`).

## Empfohlene Reihenfolge

1. **B1** – Änderungen bei „Replace source“ übertragen oder mindestens warnen (verlorene Arbeit, leicht zu übersehen).
2. **B2** – `start_audio_merge` und `subtitle_export_path` asynchron mit `reach`-Prüfung (Muster aus D114/D161 vorhanden).
3. **B3** – `writing` um Audio-Merge und Export erweitern (kleine Änderung in `work.rs`, Test daneben).
4. **B4** – `actionError` in Main anzeigen, nicht in fremde Tabs tragen.
5. **B6** – `heard`-Muster in `use-library` und `use-jobs` (klein, kann mit B4 in einem Plan laufen).
6. **B5** – erst nach Rückfrage beim Nutzer (Rückfrage oder „Undo restore“).
