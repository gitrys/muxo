# Audit: Logik im Frontend, die ins Backend gehört

*2026-11-25 · Anlass: Plan „Probelauf und Taskleisten-Fortschritt“; die Remux-Batch-Rechnung hätte doppelt existiert*

**Maßstab:** D7 / AGENTS.md §10: „Das Backend besitzt den Zustand. Die Oberfläche schickt nur Absichten und zeigt den Stand an.“ Daraus abgeleitet:

- **Ins Backend** gehört alles, was über Dateien, Spuren, Jobs oder Vorschläge *entscheidet*, also wer bereit, erledigt, gesperrt oder erlaubt ist, was sich ändert und was als Standard gilt. Ebenso jede Regel, die das Backend schon selbst hat (Doppelung), und alles, was ein Ergebnis aus Meldungstexten des Backends herausliest.
- **Im Frontend** bleibt, was nur betrifft, *wie* etwas aussieht oder bedient wird: Formulierung, Sortierung und Gruppierung der Anzeige, Auswahl, Ziehen, Tasten, Fokus, Theme. Dazu kommt Zustand, den es im Backend noch nicht gibt, etwa ein ungespeicherter Entwurf im Editor.

**Untersucht:** alle Dateien in `src/lib/` und `src/hooks/` (ohne Tests). Die Komponenten habe ich nach typischen Mustern durchsucht (`JOB_KINDS`, `status.status ===`, `state === "…"`, `.filter(… keep|kind|state)`, Regex) und die Treffer gelesen. `[VERIFIED]` heißt hier: Quelltext gelesen. Nichts davon ist zur Laufzeit beobachtet.

---

## A. Gehört ins Backend

Die Priorität richtet sich nach der Folge: Wo zwei Stellen dieselbe Regel haben, können sie auseinanderlaufen. Dann zeigt die Oberfläche etwas anderes an, als das Backend tut.

### A1 – Doppelte Regeln mit nachweisbarer Abweichung · P1

| Fundstelle | Gegenstück im Backend | Evidenz |
|---|---|---|
| `lib/track-changes.ts` `diffOf` + `lib/track-flags.ts` `flagsFor` („was ändert sich an der Spur“, welche Flags je Spurart) | `proposal::writes_change`, `remux::track_options` | `[VERIFIED]` Gleiche Regel, verschieden geschrieben. Der Name wird im Frontend mit `(value ?? "") !== (inFile ?? "")` verglichen, im Backend mit `value != in_file`. |
| `lib/subdl.ts` `isHearingImpaired` (HI aus SubDL-Flag und Hinweisen; „no HI“ hat Vorrang) | `core/src/subdl/download.rs:185` | `[VERIFIED]` Gleiche Regel an zwei Stellen. Das Frontend nutzt sie für den Filter und als Startwert des HI-Schalters beim Download. |

- **Fehlerszenario (A1, Name):** Eine Spur hat in der Datei keinen Namen (`null`), der Vorschlag setzt `""`. → Das Frontend zeigt „keine Änderung“, das Backend zählt sie in `writes_change` als Änderung (`Some("") != None`). → Die Spurtabelle sagt „unverändert“, während Quick-Edit und `QuickEdit.changed` sie mitzählen. `[INFERRED]` Ob der Vorschlag `Some("")` überhaupt erzeugt, habe ich nicht geprüft. Prüfen lässt sich das mit einem Test in `proposal.rs`.
- **Lösung:** Das Backend schickt je Spur im Vorschlag, was sich ändert (zum Beispiel `changes: { moved, language, name, flags: [...] }`) und welche Flags gelten. `diffOf` und `flagsFor` fallen weg, `changeRows` formuliert nur noch Texte. Für SubDL schickt das Backend je Treffer `hearingImpaired` als fertige Entscheidung.

### A2 – Ergebnisse aus Meldungstexten gelesen · P1 · **erledigt (D82)**

> Umgesetzt am 2026-11-25: `Job.outcome` (`JobOutcome::SubtitleSaved`, `SyncEnded`). Bei der Umsetzung kamen zwei weitere Stellen dazu: `tools-panel.tsx:320` (`title.startsWith("Update")`, jetzt wird der Titel angezeigt) und `reveal_saved_subtitle` in der App-Schicht (las den Pfad aus `message`, jetzt aus `outcome`).

| Fundstelle | Was gelesen wird |
|---|---|
| `lib/subtitle-batch.ts` `rowStatus`, `processSummary` | `/not applied/i` in `job.message` → „Sync nicht übernommen“ |
| `lib/subtitle-sync.ts` `describeSyncEnded` | `job.message.startsWith("Not applied")` |
| `lib/subtitle-extract.ts` `describeExtractEnded` | `job.title.startsWith("Add ")` → „als Spur hinzugefügt“ statt „gespeichert“ |

- **Fehlerszenario:** Der Text im Backend wird umformuliert („Sync refused: …“). → Das Frontend meldet einen abgelehnten Sync als „Done“ und grün, und „Play“ wird angeboten, obwohl die Kopie unverändert ist. Das wäre eine falsche Erfolgsmeldung.
- **Lösung:** Jobs bekommen ein strukturiertes Ergebnis (zum Beispiel `outcome: "applied" | "notApplied" | "saved" | "added"`) statt eines freien Texts, aus dem man es herausliest.

### A3 – Abgeleiteter Datei- und Job-Zustand · P2 · **erledigt (D83, D84)**

> Rest umgesetzt am 2026-11-25 (D84): Fakten je Datei im Snapshot (`facts`), `added_subtitles`, Aktionen je Datei, Aktivitäten, abgebrochene Arbeiten, Installationsjobs und ausstehende Updates aus dem Backend.

> Umgesetzt am 2026-11-25: `remuxBatch`, `latestRemuxJobs`/`remuxOf`/`isRemuxing`/`isDone`, die Zahl für „Remux N ready“, `quickEditable` und `writingJobs` kommen als `WorkView` aus dem Backend (`core/src/work.rs`, Event `WorkChanged`). Offen bleibt der Rest der Tabelle unten: `fileMenu`, `needsReview`/`tmdbUncertain`, `sidebarStatus` (Untertitel), `activities` außer Remux, Tools-Panel, `pendingUpdate`, `languageSource`.

Diese Funktionen bestimmen, wo eine Datei steht. Mehrere davon gibt es im Backend schon als Regel.

| Fundstelle | Entscheidet | Backend heute |
|---|---|---|
| `lib/remux-jobs.ts` `remuxBatch` | Remux-Lauf: x von y, Fortschritt, aktive IDs | – (soll für die Taskleiste dazukommen, Anlass dieses Audits) |
| `lib/remux-jobs.ts` `latestRemuxJobs`, `remuxOf`, `isRemuxing`, `isDone` | wartet / läuft / fehlgeschlagen / erledigt, gesperrt | `remux::busy_reason`, `ensure_not_remuxing` (Sperre); „erledigt“ über `remuxed` |
| `App.tsx:197` (Zahl für „Remux N ready“) | welche Dateien „bereit“ sind | `remux::ready_to_remux`: gleiche Regel doppelt |
| `lib/remux-jobs.ts` `needsReview`, `lib/tmdb-match.ts` `tmdbUncertain` | „Review“ nötig | – |
| `lib/remux-jobs.ts` `quickEditable` | Quick-Edit jetzt möglich | `Proposal.quick_edit` + `busy_reason`, nur zusammengesetzt |
| `lib/file-menu.ts` `fileMenu`, `quickEditWhy` | welche Aktion für welche Datei erlaubt ist (Remux, Re-analyse, Revert, Untertitel, Zeigen) | Die Commands prüfen beim Ausführen dasselbe noch einmal. |
| `lib/remux-jobs.ts` `writingJobs` | wie viele Jobs gerade schreiben (Rückfrage vor Suspend, D51) | – |
| `lib/sidebar-status.ts` `sidebarStatus` | Video „in der Liste“ / „erledigt“; Untertitel „schon hinzugefügt“ (Abgleich über Dateinamen ohne Groß-/Kleinschreibung) | – |
| `lib/original-language.ts` `languageSource` (Zweig vor der Analyse) | Herkunft der Originalsprache: eigene → Serie → TMDB | dieselbe Reihenfolge im Vorschlag (`originalLanguageReason`) |
| `lib/activity.ts` `activities`, `analysisStoppedNotice`, `tmdbStoppedNotice` | was gerade läuft, was abgebrochen ist | – |
| `components/tools-panel.tsx:280–325` | Installationsstand je Paket aus Jobs | – |
| `lib/tool-updates.ts` `pendingUpdate` | ob ein Update aussteht (installierte gegen neueste Version) | Die Update-Prüfung liefert `newer`, aber nicht gegen den aktuellen Stand. |

- **Fehlerszenario (Beispiel `App.tsx:197`):** Das Backend ändert `ready_to_remux`, etwa weil eine fehlende hinzugefügte Untertiteldatei die Datei ausschließt. → Der Knopf zeigt „Remux 5 ready“, gestartet werden 4, und eine Meldung „1 skipped“ erscheint. Das ist nur verwirrend, nichts geht verloren. Heute weicht `ready_to_remux` schon ab: Es fragt `busy_reason` auch für Quick-Edit ab, `isRemuxing(remuxOf(...))` dagegen nur für den neuesten Remux- oder Quick-Edit-Job. `[INFERRED]` Ob das sichtbar wird, habe ich nicht geprüft.
- **Lösung:** Das Backend schickt je Datei einen fertigen Status im `LibrarySnapshot`, etwa `work: { state: waiting|running|failed|done, jobId, progress }`, `locked`, `needsReview`, `actions: { remux, quickEdit: Result<…>, reanalyse, revert, addSubtitle }`. Dazu kommt mit `JobsChanged` eine Zusammenfassung: Remux-Lauf, Aktivitäten, Zahl der schreibenden Jobs, Installationsstand. Das Frontend zeigt das nur noch an.

### A4 – Fachliche Standardwerte und Fähigkeiten · P2 · **erledigt (D85)**

> Umgesetzt am 2026-11-25: Standard-Audiospur (`facts.sync_audio`, optionale Spur in den Commands), Prüfungen je Untertitelspur (`facts.subtitles`), `FolderEntry.opens`/`closed_reason`, SubDL-Konto im Suchergebnis.

| Fundstelle | Was | Begründung |
|---|---|---|
| `lib/subtitle-sync.ts` `defaultAudio`, `lib/subtitle-batch.ts` `rowAudio` | welche Audiospur ein Sync standardmäßig nimmt („erste behaltene“, D68) | `[VERIFIED]` Der Command `sync_subtitle` verlangt `audio_track_id: u32`, also kennt nur das Frontend den Standard. Ein Stapel-Sync ohne gewählte Spur hängt so an einer Regel der Oberfläche. |
| `lib/folder-sidebar.ts` `opensLikeFolder`, `archiveHint` | welche Archive sich öffnen lassen (ZIP; RAR/7z nur mit 7-Zip) | Das Backend öffnet die Archive und weiß, was es kann; die Liste der Endungen steht doppelt. |
| `lib/subtitle-batch.ts` `batchRows` (`srt` per Regex auf den Pfad), `blockedReason` | ob HI-Entfernung oder Sync für eine Zeile möglich ist | Das Backend prüft das beim Start ohnehin; der Grund sollte mitkommen. |
| `lib/subtitle-extract.ts` `saveBlocked` | ob eine Spur als SRT gespeichert werden kann | Nutzt schon `TEXT_SUBTITLE_CODECS` aus den Bindings. Die Regel steht nur im Frontend, die Liste kommt aus dem Backend. **Grenzfall**, gering. |
| `lib/subdl.ts` `withRequests` | Kontingent nach einer Suche fortschreiben | Das Backend zählt die Anfragen ohnehin (`subdl/mod.rs:925`) und sollte das neue Kontingent selbst zurückgeben. |

### A5 – Kleine Doppelungen von Konstanten · P3 · **erledigt (D86)**

> Umgesetzt am 2026-11-25: `ZOOM_LIMITS` und `SSH_KEY_COMMENT_PREFIX` als Konstanten der Bindings, Stelle der Folgen-Kennung aus `series::episode_code_span` (`match_episodes`, `episode_codes`).

| Fundstelle | Backend | Anmerkung |
|---|---|---|
| `lib/zoom.ts` `ZOOM.min/max` | `ZOOM_MIN/ZOOM_MAX` in `settings.rs` | Ein Test sichert den Gleichstand. Besser wäre eine Konstante über `tauri-specta`, wie `JOB_KINDS`. |
| `lib/ssh-guide.ts` `removeKeyCommand` (` muxo-server-${id}`) | Kommentar des Schlüssels beim Anlegen | Das Namensschema des Schlüssels steht im Frontend. Das Backend sollte den Befehl liefern. |
| `lib/season-subtitles.ts` `episodeCodeParts` (Regex für S01E02/1x02) | `series.rs` erkennt Folgen | Dient nur zum Hervorheben. Weicht er ab, ist nur die Markierung falsch. Optional: Das Backend liefert die Fundstelle mit. |

---

## B. Bleibt im Frontend, mit Begründung

| Bereich | Dateien | Begründung |
|---|---|---|
| **Formulierung von Ergebnissen** | `describe*` in `remux-jobs`, `use-library`, `same-tracks`, `tool-updates`, `subdl` (`savedText`, `quotaText`, `cachedText`), `folder-sidebar` `trashMessage`, `list-status`, `history` `describeStepped`, `seen-values` `newUnnamedText` | Sie machen aus strukturierten Ergebnissen des Backends Sätze. Mehrzahl, Uhrzeit im lokalen Format und Zahlenformat sind Sache der Anzeige. Voraussetzung: Sie *lesen* nur Struktur, nicht Text (sonst A2). |
| **Anordnen der Anzeige** | `file-groups` (`groupFiles`, `visibleOrder`, `seasonLabel`, `episodeCode`), `language-dialog` (`shownResults`, `searchLanguages`, `resultCounts`), `subdl` (`filterGroups`, `resultColumns`, `episodeLabel`), `folder-sidebar` `visibleEntries`, `removed-segments` `filterCues` | Sortieren, Gruppieren und Filtern dessen, was das Backend geliefert hat, ändern keine Daten. Die Sortierung nach Namen hängt von der Sprache der Oberfläche ab (`Intl.Collator`). Die Serien-*Zuordnung* (`series.key`) kommt schon vom Backend. |
| **Aufbereiten für die Anzeige** | `track-changes` `changeRows` (Texte), `keptPositions`, `file-heading`, `subtitle-sync` `audioChoices` (Beschriftung), `sidebar-subtitles` `subtitleChips`, `tmdb-match` (`describeMatch`, `matchTone`, `percentOf`, `posterUrl`), `servers` (`overallState`, Labels, Farben), `language-dialog` `languageLabel`, `removed-segments` `removedSegments` | Sie formen Werte des Backends nur in Text, Farbe oder Markierung um. `matchTone` stuft eine Zahl nur farblich ein (80 % / 60 %) und entscheidet nichts. `removedSegments` ist ein Textvergleich für die Vorschau und ändert keine Datei. |
| **Ungespeicherter Entwurf im Editor** | `rule-draft` (ganz), `seen-values` `unnamedChannels`/`unnamedCodecs`, `hi-preview` (`ownCues`, `rulesChanged`, `cueOutcome`) | Der Entwurf existiert nur im Fenster, bis er gespeichert wird. Das Backend prüft beim Speichern die ganze Regelmenge (`set_rules`). Auswertungen am Entwurf müssen den Entwurf sehen. Wo eine Regel des Backends nötig ist, wird sie schon gefragt (`use-title-check`, `use-name-preview`). |
| **Eingaben vor dem Absenden** | `subdl` (`formOf`, `parseSearchText`, `queryOf`, `languageCode`, `downloadBlocked`, `initialFlags`*), `zoom` `nextZoom`, `rule-draft` `digitsOf`, `season-subtitles` (`initialAssignment`, `byEpisode`, `mergeAdded`), `subtitle-batch` (`groupByVideo`, `processTargets`) | Daraus entsteht die *Absicht*, die das Formular schickt. Das Backend prüft jede Anfrage erneut (Kommentar in `subdl.ts`, `set_zoom`, `add_subtitles`). *`initialFlags` nutzt `isHearingImpaired`, siehe A1. |
| **Bedienung** | `selection`, `file-menu` `rowMenuTargets`/`afterMenuCloses`, `app-drag`, `app-drag-source`, `drop-plan`, `shortcuts`, `select-all`, `mouse`, `navigation`, `linked`, `reason-source`, `toasts`, `folder-sidebar` (Breite, Pfad-Teile, Typ-Suche, `createRequestGate`), `subtitle-batch` (`keysBetween`, `columnState`) | Mausklicks, Tasten, Ziehen, Fokus, Sprünge und Meldungen gehören zum Fenster. Davon kommt nichts im Backend vor, und nichts davon wird gespeichert. `drop-plan` entscheidet nur, *welche* Absicht ein Ablegen auslöst. Die Sperre (`locked`) kommt aus A3. |
| **Erster Anblick vor der Antwort des Backends** | `theme`, `folder-sidebar` `cachedLook`/`initialSidebar` | Das Fenster muss vor der ersten Antwort etwas zeichnen (D32, D81). Die Einstellung des Backends ersetzt das sofort. Es ist eine Kopie für den Start, keine eigene Wahrheit. |
| **Zustand des Fensters, der nicht in die Datenbank gehört** | `use-subtitle-batch` (Häkchen HI/Sync, Auswahl), `use-subdl-downloads` (Schalter je Treffer, Stand des laufenden Aufrufs), `showDone`, `fileFilter` | Das ist Auswahl vor einer Aktion, wie eine Markierung, kein Datenzustand (D74). Er geht bei einem Neustart bewusst verloren. `use-subdl-downloads` verfolgt nur einen laufenden Command-Aufruf (`subdl_download`), keinen Job. |
| **Aufruf-Helfer** | `backend`, `utils` | Technik. |

---

## C. Grenzfälle (Entscheidung offen)

- **`lib/file-groups.ts`, Wahl des Serien-Namens** („die erste Schreibweise mit Großbuchstaben“): Das ist eine Anzeige-Regel. Weil aber Kontextmenü und Staffel-Dialog über diese Gruppen Dateien auswählen („Remux Staffel“), könnte die Gruppierung auch vom Backend kommen. Solange `series.key` vom Backend stammt, bleibt die Auswahl richtig. **Empfehlung:** bleibt.
- **`lib/track-changes.ts` `keptPositions` / `track-table.tsx` `movable`** (Verschieben nur innerhalb der eigenen Spurart): Die Regel steht auch in `library/edits.rs`. Die Knöpfe zu sperren ist Anzeige, die Regel selbst ist doppelt. **Empfehlung:** zusammen mit A1, das Backend schickt `movable: { up, down }` je Spur.

---

## D. Vorschlag zur Reihenfolge (je ein eigener Plan)

1. **A2:** strukturiertes Job-Ergebnis statt Textsuche. Klein, beseitigt das Risiko einer falschen Erfolgsmeldung.
2. **A3, Teil Remux:** `remuxBatch`, `remuxOf`/`isDone`/`isRemuxing`, die Zahl der bereiten Dateien, `quickEditable`, `writingJobs` ins Backend (Status je Datei + Lauf-Zusammenfassung). Danach baut der Plan „Probelauf und Taskleiste“ darauf auf, ohne doppelte Rechnung.
3. **A1:** Änderungen je Spur, Flags je Spurart und `movable` aus dem Backend; SubDL-HI als fertiges Feld.
4. **A3, Rest:** `fileMenu`-Fähigkeiten, `needsReview`, `sidebarStatus`, `activities`, Stand der Installation, `pendingUpdate`, `languageSource`.
5. **A4 und A5.**

Jeder Schritt ändert Bindings und Snapshot. Die bisherigen Frontend-Tests der verschobenen Funktionen werden zu Rust-Tests mit denselben Fällen. Danach werden die Frontend-Funktionen gelöscht, nicht doppelt gepflegt.

---

## A1 umgesetzt (D89, 2026-11-25) – Audit abgeschlossen

- Flags je Art (`TrackFlag`, Konstante `TRACK_FLAGS`), `changes` und `movable` je Spur, `suggested` je SubDL-Treffer kommen aus dem Backend; `diffOf`, `keptPositions`, `flagsFor`, `movable`, `isHearingImpaired` sind aus dem Fenster entfernt.
- Korrektur zum Befund: Der beschriebene Fehlerfall (leerer Name) tritt nicht auf; A1 war eine doppelte Regel ohne aktuelle Abweichung. Eine andere Abweichung kam heraus: Flags für Spuren der Art „other“ (siehe D89).
- Grenzfall „Verschieben“ (Abschnitt C) mit erledigt; „Serienname in der Gruppierung“ bleibt bewusst im Fenster.
- Damit sind A1–A5 erledigt.
