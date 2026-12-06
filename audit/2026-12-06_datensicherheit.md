# Audit Datensicherheit (Dateien und Zustand)

*2026-12-06 · nur gelesen, keine Codeänderungen · Stand b95478e*

## Grundlage und Grenzen

- **Vorlage:** In `tiefenanalyse/` gibt es keinen eigenen Prompt für Datensicherheit. Am nächsten liegt `ta_08_Security.md`, dessen Schwerpunkt aber Angriffe sind, nicht Datenverlust. Die Prüfregeln stammen deshalb aus AGENTS.md Abschnitt 1 (Evidenz) und Abschnitt 8 (Audits). Prioritäten richten sich nach der Folge: P1 Datenverlust oder zerstörte Nutzerdatei, P2 falsche Erfolgsmeldung oder verlorene Arbeit, P3 kleinere Fehler und Wartbarkeit, P4 Stil.
- **Vorgänger-Audit:** keines zu diesem Thema (in `audit/` liegen nur UX-, Architektur-, Performance-, Frontend-Logik- und Regel-Audits).
- **Methode:** Ein Auditor hat den Code gelesen und zehn Befunde geliefert. Eine Gegenprüfung hat danach jeden Befund am Code zu widerlegen versucht: Fundstellen selbst gelesen, Guards, Tests in `core/tests/` und `src/**/*.test.ts`, Oberflächenpfade und `docs/decisions.md` geprüft, Zeilennummern korrigiert. Urteil je Befund: bestätigt, abgeschwächt oder widerlegt. Nur bestätigte und abgeschwächte Befunde zählen als Befunde.
- **Nicht ausgeführt:** kein `cargo`, kein `npm`, keine Tests, keine App. Im selben Ordner lief parallel ein Testlauf. Alle Aussagen kommen aus dem Quelltext. Nach AGENTS.md ist damit nichts „ausgeführt und beobachtet“, und das Laufzeitverhalten ist überall ungeprüft. Beim `trash`-Crate 5.4.0 wurde nur der Quelltext in `~/.cargo/registry` gelesen.
- **Nicht oder nur oberflächlich geprüft:** Server und SSH (D162), mpv und Vorschau, Ordner-Watcher, TMDB, Rotation von Log und Crash-Log, Favoriten-Datenbank, Fensterzustand, Linux-Sonderfälle (SIGPIPE, Papierkorb auf CIFS) und Kindprozesse, die nach dem Schließen weiterlaufen. Das Frontend wurde nur dort gelesen, wo es für Sperren und Retry-Wege zählt.
- **Kennzeichnung:** `[VERIFIED]` im Code nachgesehen, `[INFERRED]` daraus geschlossen (Herleitung genannt), `[HYPOTHESIS]` unbestätigt (Prüfweg genannt), `[UNKNOWN]` nicht feststellbar.

## Gesamturteil

Die Schreibpfade, die Nutzerdateien berühren, sind sorgfältig gebaut. Remux, Extract, Audio-Merge und Untertitel-Verarbeitung schreiben in eine Teildatei und benennen erst nach einer Prüfung um. Die Quelle wird beim Remux nur gelesen. Migrationen laufen in Transaktionen, und Fehler beim Speichern der Liste werden sichtbar gemeldet. Einen Befund der Stufe P1 hat die Gegenprüfung nicht bestätigt. Die zwei gewichtigsten Punkte betreffen den Zustand, nicht die Dateien: Die Migration v8 (D163) löscht entgegen ihrer eigenen Zusage die „Done“-Markierung aller analysierten Dateien, was zu doppelten Remuxes einer ganzen Staffel führen kann. Ohne Sperre gegen eine zweite Instanz erklärt ein zweiter Start die laufenden Jobs des ersten für unterbrochen. Die übrigen Befunde sind enge Rennen, fehlende Einzelsperren und Lücken in der Rückmeldung (P3). Der Befund zum Retry eines unterbrochenen „Replace source“ ist widerlegt, weil die Oberfläche für Audio-Merge kein Retry anbietet.

## Übersicht

| Nr. | Befund | Kategorie | Priorität | Urteil der Gegenprüfung |
|---|---|---|---|---|
| B1 | Migration v8 löscht die Remux- und Quick-Edit-Markierung aller analysierten Dateien (DS-01) | Fehler | P2 | bestätigt (eingegrenzt auf v8) |
| B2 | Keine Sperre gegen eine zweite Instanz (DS-04) | Fehler | P2 | bestätigt |
| B3 | „Replace source“ übernimmt die Netzlaufwerk-Prüfung von D58 nicht (DS-02) | Best Practice | P3 (vorher P2) | abgeschwächt |
| B4 | Gleichzeitiges Hinzufügen von Untertiteln verwirft einen still (DS-05) | Fehler | P3 (vorher P2) | abgeschwächt |
| B5 | „Remove“ eines hinzugefügten Untertitels ohne Sperre gegen laufende Sync/HI-Jobs (DS-06) | Fehler | P3 | bestätigt |
| B6 | „Replace source“ verwirft die Handänderungen an der Referenz (DS-07) | Verbesserung | P3 | bestätigt |
| B7 | Aufräumen nach Absturz bei Audio-Merge, Extract, Untertitel-Verarbeitung synchron beim Start (DS-08) | Verbesserung | P3 | abgeschwächt |
| B8 | Freier Zielname per `exists()` und ersetzendes `fs::rename` (DS-09) | Best Practice | P3 | abgeschwächt |
| B9 | Einstellungen fallen still auf den Speicher zurück (DS-10) | Verbesserung | P3 | abgeschwächt |
| – | Retry eines unterbrochenen „Replace source“ (DS-03) | – | – | widerlegt |

## Befunde

### B1 – Migration v8 (D163) löscht die Remux- und Quick-Edit-Markierung aller analysierten Dateien · Fehler · P2

**Fundstelle:** `core/src/library/mod.rs:76-79` (Migration v8 mit Kommentar „The user's changes, TMDB answers and remux marks stay.“), `core/src/library/load.rs:293-299` (`stored_status`), `core/src/library/mod.rs:736-747` (`set_result`), `core/src/analysis.rs:130-136`, `core/src/remux.rs:744-746` (`ready_for_remux`), `core/tests/library.rs:639-689`, `docs/decisions.md` D163 („Alte Analysen“).

**Evidenz:**
- `[VERIFIED]` v8 setzt `file_size` und `file_modified` aller Zeilen mit `status = 'ready'` auf NULL. Erledigte Dateien haben ebenfalls den Status `ready`.
- `[VERIFIED]` `stored_status` gibt über `self.size?` dann `None` zurück. Die Datei landet in `to_analyze` und wird beim Start neu analysiert.
- `[VERIFIED]` Die Analyse ruft `set_result` auf. Dort steht ohne Bedingung `file.remuxed = None` und in der SQL-Anweisung `remuxed = NULL` (mod.rs:737 und 746).
- `[VERIFIED]` D163 sagt dagegen: „Änderungen von Hand bleiben …, TMDB-Antworten und Remux-Stand ebenso.“ Der Regressionstest `a_list_analysed_before_frame_rates_is_read_once_more_and_keeps_the_changes` prüft nur die Handänderung, nicht `remuxed`.
- `[VERIFIED]` `ready_for_remux` verlangt `file.remuxed.is_none()`.
- `[INFERRED]` Also stimmt die Zusage aus D163 für den Remux-Stand nicht. Der Kommentar an der Migration verspricht dasselbe und ist ebenfalls falsch.

**Szenario:** Eine Liste mit 40 Episoden ist mit Schema v7 gespeichert, 30 davon sind schon geremuxt oder per Quick-Edit bearbeitet („Done“, standardmäßig ausgeblendet). Der Nutzer startet Muxo ab Commit f9557e3. Die Migration läuft, und alle 40 Dateien werden neu analysiert. Falsches Ergebnis: Die 30 Dateien sind nicht mehr „Done“ und erscheinen wieder in der Liste. „Remux N ready“ nimmt sie wieder auf, und ein Klick remuxt sie ein zweites Mal als „Name (2).mkv“ in den Ausgabeordner (Zeit und Plattenplatz). „Clear done“ findet sie nicht mehr. Ziel und Zeitpunkt in der Spalte `remuxed` sind überschrieben und lassen sich nicht wiederherstellen.

**Gegenprüfung:** Für die Migration hält der Befund. Nicht haltbar ist die Ausweitung „jede neue Analyse“: D27 legt ausdrücklich fest, dass eine Änderung von Hand „ebenso eine neue Analyse“ die Markierung wegnimmt. Bei einer normalen Neuanalyse oder einer geänderten Datei ist das gewollt. Der Fehler ist also eng: v8 erzwingt eine Neuanalyse aus einem technischen Grund (Bildrate), und D163 sagt den Erhalt des Remux-Stands zu. Die Analyse mit `Err` (z. B. ein fehlendes Tool) löscht die Markierung ebenfalls, das deckt D27 aber genauso ab. `[UNKNOWN]` Ob der Nutzer Muxo seit f9557e3 (2026-12-06 01:49) schon gestartet hat und die Markierungen damit bereits verloren sind.

**Vorschlag:** In `set_result` einen Parameter oder eigenen Weg für „Neuanalyse nur wegen fehlender Felder“ vorsehen, der `remuxed` behält, solange der Fingerabdruck der Spuren gleich bleibt. Alternativ markiert v8 die Zeilen gezielt (z. B. eigene Spalte oder Kennzeichen), und `set_result` behält `remuxed` für diese eine Neuanalyse. Den D163-Test um eine gesetzte Remux-Markierung erweitern (schlägt heute fehl). Ist v8 beim Nutzer schon gelaufen, lässt sich der Stand nicht zurückholen. Das im Commit offen sagen.

**Nachprüfung an der Datenbank des Nutzers** (nachträglich, nur lesend mit `mode=ro`, `portable_data/muxo.db` des Hauptordners): `[VERIFIED]` `schema_versions` meldet für `library_files` die Version 8, v8 ist also gelaufen. Alle 8 gelisteten Dateien sind `ready`, haben wieder einen Zeitstempel und tragen eine Remux-Markierung. Deren `atMs` liegt am 2026-12-06 nach dem v8-Commit (01:49). Die Markierungen entstanden also nach der Migration. `[UNKNOWN]` Ob es vorher Markierungen gab, die v8 gelöscht hat. v8 läuft kein zweites Mal, für den Nutzer ist der Schaden damit abgeschlossen oder nie eingetreten. Der Befund bleibt als Muster für künftige Migrationen mit erzwungener Neuanalyse relevant, Priorität deshalb praktisch P3.

### B2 – Keine Sperre gegen eine zweite Muxo-Instanz · Fehler · P2

**Fundstelle:** `src-tauri/src/lib.rs:5269-5270` (Builder nur mit `tauri_plugin_dialog`), `core/src/jobs.rs:338-348` (`JobManager::start`), `core/src/jobs.rs:641-681` (`recover_interrupted`), `core/src/jobs.rs:762-822` (`claim_next`), `core/src/jobs.rs:908-923` (Job-Ende ohne Zustandsprüfung), `core/src/remux.rs:697-711` (`RemuxKind::recover`), `core/src/db.rs:41-42`, `core/src/library/mod.rs:858-874` (`save`), `core/src/work.rs:444`.

**Evidenz:**
- `[VERIFIED]` Es gibt kein Single-Instance-Plugin und keine Lock-Datei (grep in `src-tauri`, `core/src`). `db.rs:41` rechnet ausdrücklich mit „a second app instance“, und D-Eintrag bei `docs/decisions.md:2325` hält fest: „Muxo hat keine Einzel-Instanz-Sperre.“ Das ist eine Feststellung, keine Entscheidung gegen eine Sperre.
- `[VERIFIED]` `recover_interrupted` nimmt jeden Job mit `state = 'running'`, ruft dessen `recover` auf und setzt ihn auf `interrupted`, ohne zu prüfen, ob ein anderer Prozess ihn ausführt.
- `[VERIFIED]` `RemuxKind::recover` löscht die Teildatei. `claim_next` sieht danach keinen laufenden Job mehr und startet in der zweiten Instanz den nächsten wartenden Schreibjob.
- `[VERIFIED]` `work.rs:444` zeigt einen unterbrochenen Remux als fehlgeschlagen mit Retry an.
- `[VERIFIED]` Das Job-Ende schreibt `UPDATE jobs SET state = ?2 … WHERE id = ?1` ohne Bedingung auf den alten Zustand.
- `[VERIFIED]` Die Liste speichert je Datei einzelne Spalten (`UPDATE … WHERE path`), nicht die ganze Liste. `set_result` schreibt dabei `edits` aus dem eigenen Speicher mit.
- `[INFERRED]` Die zweite Instanz überschreibt mit ihrem älteren Stand eine Handänderung der ersten, sobald sie dieselbe Zeile schreibt (z. B. bei einer Analyse). Es gewinnt also der letzte Schreiber je Zeile, nicht je Liste.
- `[HYPOTHESIS]` Unter Windows scheitert das Löschen der offenen Teildatei vermutlich an der Freigabe (mkvmerge hält sie offen), unter Linux gelingt es. Prüfbar mit einem Remux und einem zweiten Start.

**Szenario:** Instanz A remuxt seit 20 Minuten eine Folge, weitere Remuxes warten. Der Nutzer startet Muxo erneut über die Verknüpfung. Falsches Ergebnis: B markiert A's laufenden Job als „interrupted“ und bietet Retry an. B beginnt sofort den nächsten wartenden Remux, parallel zu A, entgegen D132. Unter Linux löscht B A's `.partial.mkv`, und A's Job endet nach voller Laufzeit mit „mkvmerge could not remux“. Ein Retry in B startet denselben Job mit derselben Teildatei ein zweites Mal. Handänderungen in A können durch B's älteren Stand überschrieben werden.

**Gegenprüfung:** Der Mechanismus ist im Code belegt, ein Guard fehlt. Ein zweiter Start ist bei einer Desktop-App mit Verknüpfung realistisch. Bestätigt bei P2.

**Vorschlag:** `tauri-plugin-single-instance` einsetzen, das die vorhandene Instanz nach vorn holt (Lizenz nach D21 prüfen, `cargo deny check`). Alternativ eine exklusive Lock-Datei im Datenordner, und ein zweiter Start endet mit einer Meldung. Eigener Plan, weil neue Dependency.

### B3 – „Replace source“ übernimmt die Netzlaufwerk-Prüfung von D58 nicht · Best Practice · P3

**Fundstelle:** `core/src/audio_merge.rs:252-255` (`recycle`), `core/src/audio_merge.rs:357-395` (Tausch und Papierkorb), Vergleich `core/src/folders/mod.rs:158`, `198`, `259`. `docs/decisions.md` D58 und D141.

**Evidenz:**
- `[VERIFIED]` `recycle` ruft `trash::delete` direkt auf. `platform::is_network_path` wird nur in `folders/mod.rs` verwendet.
- `[VERIFIED]` D58 verweigert den Papierkorb auf Netzlaufwerken, „wo Löschen endgültig wäre“. D141 sagt „dann das Original in den Papierkorb (`trash`, wie D58)“, übernimmt aber diese Prüfung nicht.
- `[VERIFIED]` `trash` 5.4.0 unter Windows setzt `FOF_NO_UI | FOF_ALLOWUNDO | FOF_WANTNUKEWARNING` und sammelt Fehler je Element. Der Kommentar dort sagt: „with `FOF_NO_UI` a refused item is skipped, not asked about“. Ein übersprungenes Element ergibt einen Fehler, und Muxo lässt das Original dann liegen und nennt es (`kept_original`).
- `[VERIFIED]` Unter Linux legt das Crate auf einem fremden Volume nach `$topdir/.Trash-<uid>` oder ersatzweise in den Papierkorb im Home-Ordner. Es löscht nicht endgültig.
- `[UNKNOWN]` Was Windows auf einem SMB-Laufwerk tatsächlich tut, wurde nicht ausgeführt.

**Szenario:** Film.mkv liegt auf dem NAS. Der Nutzer fügt in Audio sync eine Tonspur mit „Replace source“ hinzu. Die Annahme des Auditors war, dass das Original dann endgültig gelöscht wird. Nach dem Crate-Code ist das nicht belegt. Wahrscheinlicher ist unter Windows, dass das Original liegen bleibt und die Meldung es nennt. Unter Linux landet es in einem versteckten `.Trash-<uid>` auf der Freigabe, das unter Windows keiner sieht, oder es wird als Kopie über das Netz in den Home-Papierkorb geschoben (bei einem Film mehrere GB).

**Gegenprüfung:** Abgeschwächt. Der Datenverlust aus dem ursprünglichen Szenario ist nicht belegt, das Crate spricht dagegen. Es bleibt die Abweichung von D58, die ihre Sperre gerade wegen dieses Risikos „im Zweifel“ verhängt, und ein unklares Verhalten auf Netzlaufwerken. P3 statt P2.

**Vorschlag:** Vor dem Papierkorb `platform::is_network_path` prüfen und auf Netzlaufwerken das Original wie bei `kept_original` liegen lassen und in der Meldung nennen. Einen Prüfschritt mit einer SMB-Freigabe in `docs/e2e-pending.md` aufnehmen.

### B4 – Gleichzeitiges Hinzufügen von Untertiteln verwirft einen still · Fehler · P3

**Fundstelle:** `core/src/library/subtitles.rs:8-21` (`externals_of`), `core/src/library/subtitles.rs:25-46` (`add_external`), `src-tauri/src/lib.rs:457-507` (`add_subtitles`), `core/src/extract.rs:337-352` (`ExtractKind::add`), `core/src/subdl/download.rs:322-333` (`add_saved`), `src-tauri/src/lib.rs:4092-4141` (`subdl_take`), `src/hooks/use-subdl-downloads.ts:73-122`.

**Evidenz:**
- `[VERIFIED]` Alle drei Wege holen die nächste ID unter der Sperre der Liste, geben die Sperre frei, kopieren und lesen den Untertitel (`external::import` mit `mkvmerge identify`) und rufen erst danach `add_external` unter einer neuen Sperre auf.
- `[VERIFIED]` `add_external` überspringt einen Eintrag mit schon vergebener ID ohne Fehler und gibt nur die Anzahl zurück. `ExtractKind::add` und `add_saved` werfen diesen Rückgabewert weg und melden Erfolg („Added …“ bzw. `Saved`).
- `[VERIFIED]` Die Kopie im Datenordner wird nicht gelöscht. Sie hat einen eigenen Namen (`free_name`), überschreibt also nichts.
- `[VERIFIED]` Die SubDL-Oberfläche sperrt nur je Untertitel-URL (`phaseOf(subtitle.url)`), zwei verschiedene Untertitel laufen parallel.
- `[INFERRED]` Damit es kollidiert, müssen zwei Importe derselben Datei innerhalb einer `mkvmerge identify`-Laufzeit (Bruchteile einer Sekunde bis wenige Sekunden) liegen, nach unterschiedlich langen Downloads.

**Szenario:** Film X ohne hinzugefügte Untertitel. Der Nutzer klickt im SubDL-Fenster kurz nacheinander „Add to file“ für die deutsche und die englische Fassung, und beide Downloads enden fast gleichzeitig. Beide bekommen ID 1000 (`FIRST_ID`). Falsches Ergebnis: Nur einer erscheint als Spur. Der andere wird als hinzugefügt gemeldet, fehlt aber, und seine Kopie bleibt verwaist im Datenordner. `[INFERRED]` `remove_orphans` räumt sie beim Start nicht weg, weil es nur Ordner von nicht mehr gelisteten Videos entfernt.

**Gegenprüfung:** Abgeschwächt. Die Lücke ist im Code da, das Zeitfenster aber schmal, und die fehlende Spur ist in der Spurtabelle sofort sichtbar. Die Variante des Auditors „Untertitel ziehen und sofort Remux“ setzt einen Klick innerhalb des Imports voraus und ist nicht realistisch. P3 statt P2.

**Vorschlag:** `add_external` vergibt die ID selbst (bzw. bei Kollision die nächste freie), statt zu überspringen. Einen Rückgabewert 0 in Extract und SubDL als Fehler behandeln und die Kopie mit `remove_copy` löschen. Regressionstest mit zwei verschränkten Importen.

### B5 – „Remove“ eines hinzugefügten Untertitels ohne Sperre gegen laufende Sync/HI-Jobs · Fehler · P3

**Fundstelle:** `src-tauri/src/lib.rs:516-531` (`remove_subtitle`), Vergleich `src-tauri/src/lib.rs:630`, `655-671`, `722`, `757`. `core/src/library/subtitles.rs:8-21`, `core/src/sync.rs:1157-1162`, `core/src/library/subtitles.rs:66-84` (`external_synced`), `core/src/external.rs:378-388` (`free_name`), `src/components/file-details.tsx:410-412`, `src/components/track-table.tsx:1098-1110`, `src/lib/subtitle-batch.ts:204-206`.

**Evidenz:**
- `[VERIFIED]` `remove_subtitle` prüft nur `ensure_not_remuxing`. `remove_loose_subtitle`, `retime_subtitle` und `restore_subtitle` prüfen zusätzlich `ensure_no_subtitle_job`.
- `[VERIFIED]` Der Mülleimer in der Spurtabelle von Main (`AddedMark`) hat keine Job-Prüfung. Nur der Untertitel-Tab sperrt über `removable`.
- `[VERIFIED]` Die nächste ID ist „höchste + 1“, eine entfernte höchste ID wird wieder vergeben. `free_name` gibt nach dem Löschen der Kopie wieder denselben Namen.
- `[VERIFIED]` Ein laufender Sync schreibt sein Ergebnis per Teildatei und Rename auf den beim Start bestimmten Kopie-Pfad und ruft danach `external_synced(path, id)` auf.

**Szenario:** Der Sync von Untertitel 1000 (Film.de.srt) läuft. Der Nutzer entfernt ihn in Main über den Mülleimer und fügt dieselbe Datei neu hinzu, um von vorn zu beginnen. Sie bekommt wieder ID 1000 und denselben Kopie-Namen. Falsches Ergebnis: Der alte Sync überschreibt die frische Kopie mit seinem Ergebnis, markiert die Spur als geändert und meldet Erfolg. Ohne erneutes Hinzufügen scheitert der Job am Ende mit einer unverständlichen Meldung („Track 1000 is no added subtitle.“ oder ein Pfadfehler), oder eine verwaiste Kopie bleibt liegen.

**Gegenprüfung:** Bestätigt bei P3. Die Folge ist begrenzt: Die Sicherung der neu hinzugefügten Kopie (`backup_of`, D103) bleibt bestehen, „Restore original“ holt den Ausgangsstand zurück.

**Vorschlag:** In `remove_subtitle` `ensure_no_subtitle_job(&jobs, &path, track_id)` aufrufen und den Mülleimer in Main bei aktivem Job sperren. Regressionstest für die Sperre.

### B6 – „Replace source“ verwirft die Handänderungen an der Referenz · Verbesserung · P3

**Fundstelle:** `core/src/audio_merge.rs:626-646`, `core/src/library/mod.rs:708-716`, `core/src/edits.rs:202-225` (`TrackPrint`, `fingerprint`), `core/src/edits.rs:407-410` (`fits`).

**Evidenz:**
- `[VERIFIED]` Nach dem Ersetzen wird die gelistete Referenz neu analysiert und `set_result` aufgerufen.
- `[VERIFIED]` Der Fingerabdruck umfasst ID, Art, Codec und Sprache aller eigenen Spuren. Die neue Tonspur steht hinter den Tonspuren (`new_track_place`, D142-Nachtrag), also verschieben sich die IDs der Untertitel, und die Spurliste wird länger. `fits` schlägt damit immer fehl, sobald es Änderungen gibt.
- `[VERIFIED]` `set_result` verwirft dann alle Änderungen mit dem Hinweis „Your changes were dropped because the tracks of the file changed.“
- `[VERIFIED]` Der Audio-sync-Tab warnt vor dem Ersetzen nicht davor (grep in `src/lib/audio-sync.ts` und `audio-sync-tab.tsx`). D141 und D142 nennen diese Folge nicht.

**Szenario:** Der Nutzer hat in Main für Film.mkv Spuren abgewählt, Namen und Sprachen korrigiert und noch nicht geremuxt. Dann fügt er in Audio sync die deutsche Tonspur mit „Replace source“ hinzu. Falsches Ergebnis: Alle Handänderungen an Film.mkv sind weg, nur ein Hinweis bleibt. Der nächste Remux nimmt den Standardvorschlag statt der Planung des Nutzers.

**Gegenprüfung:** Bestätigt. Der Schutz in `set_result` ist allgemein richtig (Änderungen dürfen nicht die falschen Spuren treffen). Hier kennt Muxo die Verschiebung aber genau, weil es sie selbst verursacht hat. Mit Hinweis also kein stiller Verlust, deshalb P3.

**Vorschlag:** Nach einem eigenen Merge die Änderungen umrechnen (IDs ab `new_track_place` um eins verschieben, Fingerabdruck neu setzen). Alternativ vor „Replace“ warnen, wenn die Referenz Handänderungen hat.

### B7 – Aufräumen nach Absturz bei Audio-Merge, Extract und Untertitel-Verarbeitung synchron beim Start · Verbesserung · P3

**Fundstelle:** `core/src/jobs.rs:348` und `652-664`, `src-tauri/src/lib.rs:5416` (`start_jobs` im Setup), `core/src/audio_merge.rs:434-450` (`recover_files`), `core/src/audio_merge.rs:659-664`, `core/src/extract.rs:440-457`, `core/src/subtitle_process.rs:507-518`, Vergleich `core/src/remux.rs:697-711`.

**Evidenz:**
- `[VERIFIED]` `recover_interrupted` läuft in `JobManager::start` und damit synchron im Tauri-Setup.
- `[VERIFIED]` `RemuxKind::recover` lagert das Löschen in einen eigenen Thread aus, mit der Begründung aus D161 („the output folder may be on a server that is off“). Die `recover` von Audio-Merge (`is_file`, `exists`, `rename`), Extract (Exportziel) und Untertitel-Verarbeitung (Teildatei neben der losen Datei) greifen dagegen direkt zu.
- `[VERIFIED]` Gegenbefund: `Library::load` liest beim selben Start schon synchron die Metadaten jeder gelisteten Datei (`FileStamp::of` → `fs::metadata`, `load.rs:148`, `mod.rs:387-388`).
- `[HYPOTHESIS]` Auf einem schlafenden SMB-Server blockiert jeder Zugriff bis zum Timeout. Prüfbar: Merge auf dem NAS starten, Muxo per Taskmanager beenden, NAS schlafen legen, Start bis zur bedienbaren Oberfläche messen.

**Szenario:** Ein „Replace source“ auf dem NAS wird durch Absturz unterbrochen, danach schläft das NAS. Beim Start hängt Muxo für weitere SMB-Timeouts.

**Gegenprüfung:** Abgeschwächt. Liegt die Referenz in der Liste, wartet der Start wegen `Library::load` ohnehin auf das NAS, und `recover` fügt kaum etwas hinzu. Spürbar wird es nur bei Pfaden, die nicht gelistet sind (Exportziel von Extract, nicht gelistete Merge-Referenz). Folge: ein verzögerter Start, kein Datenverlust.

**Vorschlag:** Diese `recover` wie bei Remux in einen eigenen Thread verlegen. Ob auch `Library::load` den Start auf Netzpfaden blockieren darf, wäre ein eigener Plan (nicht Teil dieses Befunds).

### B8 – Freier Zielname per `exists()` und ersetzendes `fs::rename` · Best Practice · P3

**Fundstelle:** `core/src/remux.rs:290-313` (`target_path`), `core/src/remux.rs:540-548` (Rename), `core/src/audio_merge.rs:341-350`, Gegenbeispiel `core/src/subdl/download.rs:228` (`create_new(true)`).

**Evidenz:**
- `[VERIFIED]` `target_path` hält einen Namen für frei, wenn `!path.exists()`. Der Kommentar „Never the source itself (it exists, so it is never free)“ hängt allein an dieser Abfrage.
- `[VERIFIED]` Laut Rust-Dokumentation liefert `Path::exists` bei jedem Fehler der Metadatenabfrage `false`. `fs::rename` ersetzt ein vorhandenes Ziel (Windows `MoveFileExW` mit `MOVEFILE_REPLACE_EXISTING`, Linux `rename`).
- `[HYPOTHESIS]` Die Abfrage müsste scheitern und das Rename Millisekunden später gelingen. Bei einem SMB-Aussetzer scheitert in der Regel beides.

**Szenario:** Ausgabeordner gleich Quellordner auf dem NAS, Umbenennen aus, also ist der geplante Name der Quellname. Beim Remux-Ende scheitert die Abfrage von „Film.mkv“ kurz, das Rename gelingt. Die neue Datei würde das Original ohne Rückfrage ersetzen.

**Gegenprüfung:** Abgeschwächt. Der Code-Fakt ist belegt, ein realistischer Ablauf aber nicht. Die Folge wäre schwer, deshalb bleibt es ein Hinweis zur Absicherung (P3).

**Vorschlag:** `Path::try_exists` verwenden und einen Fehler als „belegt, abbrechen“ werten. Besser: den Namen wie in SubDL mit `create_new` reservieren oder nicht ersetzend umbenennen (im Plattform-Modul).

### B9 – Einstellungen fallen still auf den Speicher zurück · Verbesserung · P3

**Fundstelle:** `src-tauri/src/lib.rs:5368-5371`, `core/src/settings.rs:533-542` (`in_memory`), `core/src/settings.rs:547-580` (`load`), `core/src/settings.rs:986-990` (`write`), `core/src/settings.rs:1030-1038` (`read`), `core/src/db.rs:42` und `79`.

**Evidenz:**
- `[VERIFIED]` Scheitert `Settings::load`, nutzt Muxo `Settings::in_memory()` und schreibt nur `log::error`. `write` gibt ohne Datenbank `Ok(())` zurück. Anders als bei der Liste (`Library::unsaved` mit sichtbarer Warnung) erfährt die Oberfläche davon nichts.
- `[VERIFIED]` `read` scheitert nur an einem Fehler der Datenbank. Ein nicht lesbarer Wert zählt als nicht gesetzt. Die Datenbank läuft ohne WAL mit 5 s Busy-Timeout, und `Library::load` hat sie unmittelbar vorher erfolgreich gelesen.
- `[INFERRED]` Auslöser sind damit ein I/O-Fehler genau zu diesem Zeitpunkt oder eine zweite Instanz (B2), die länger als 5 s schreibend sperrt.

**Szenario:** Beim Start scheitert ein Lesezugriff auf `settings`. Der Nutzer sieht Standardwerte (kein Ausgabeordner, Standard-Namensregeln), stellt alles neu ein, und jede Änderung meldet Erfolg. Nach dem Neustart sind sie weg, und bis dahin liefen Remuxes mit den Standardregeln.

**Gegenprüfung:** Abgeschwächt. Die stille Rückfallebene ist belegt, der Auslöser aber sehr unwahrscheinlich.

**Vorschlag:** Wie bei der Liste eine sichtbare Warnung („Settings could not be read and are not saved: …“) an die Oberfläche geben oder Speichern in diesem Zustand mit verständlichem Fehler ablehnen.

## Verworfen in der Gegenprüfung

- **DS-03 – Retry eines unterbrochenen „Replace source“ fügt die Tonspur doppelt ein:** Die Oberfläche bietet für `audio-merge` nirgends Retry an. `FileWork` kennt nur Remux und Quick-Edit (`core/src/work.rs:22-35`), der Audio-sync-Tab zeigt „stopped when Muxo closed“ ohne Knopf (`src/lib/audio-sync.ts:238-239`) und vergisst seinen Job beim Neustart, und das Retry im Untertitel-Tab gilt nur für Untertitel-Jobs. Wird zwischen Tausch und Papierkorb unterbrochen, bleibt das Original als `…muxo-<tag>.original.mkv` liegen, es geht also nichts verloren. Latent bleibt: `JobManager::retry` (`core/src/jobs.rs:510-531`) prüft nichts, und `fs::rename(reference, &original)` würde ein vorhandenes Original ersetzen. Das zählt, sobald jemand ein Retry für Audio-Merge einbaut.

## Empfohlene Reihenfolge

1. **B1** (P2): D163-Zusage einlösen, Regressionstest mit gesetzter Remux-Markierung. Eilt, weil jeder Start mit einer v7-Datenbank die Markierungen löscht.
2. **B2** (P2): Einzel-Instanz-Sperre (neue Dependency, eigener Plan mit Lizenzprüfung).
3. **B5** (P3): fehlende Sperre in `remove_subtitle`, kleiner Fix mit Test.
4. **B4** (P3): ID-Vergabe in `add_external` zusammenführen, Rückgabewert prüfen.
5. **B6** (P3): Handänderungen nach eigenem Merge umrechnen oder vorher warnen.
6. **B3** (P3): Netzlaufwerk-Prüfung vor dem Papierkorb von „Replace source“, dazu E2E-Eintrag.
7. **B9**, **B7**, **B8** (P3): Warnung für Einstellungen, Aufräumen in eigenem Thread, nicht ersetzendes Umbenennen.
