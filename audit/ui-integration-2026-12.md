# Audit – Zusammenspiel der Oberfläche (UI-Integration)

*2026-12-06 · Stand: Commit `b95478e` (D164) · Auftrag: Gesamtreview der UI, Schwerpunkt Audio Sync, Online subtitles, Subtitles-Tab und übergreifende Muster*

> **Stand 2026-12-06 (nach dem Audit):** P3 umgesetzt (C2, C3, C4, A3, A8; C4 zusätzlich am Knopf „Search“ der Online subtitles). A5 ist teilweise überholt: Seit `1a99d5a` (D141-Nachtrag) behält „Replace source“ die Änderungen von Hand. P2 umgesetzt (D167): A5 Sperre in Main während des Einmuxens, A6 „After jobs“ auch nach Audio-Merge (das Power-Menü steht weiter nur auf Main, siehe P1), C7 dieselbe Prüfung für beide Wege zum Sync. P1 umgesetzt (D125-Nachtrag): D1 Fußleiste mit Job/Batch und „Then: …“ auf allen Arbeitsreitern (Ausgabeordner und Remux-Knopf nur auf Main), C1 Untertitel-Verarbeitung und das Vorbereiten zum Anhören in der Leiste. P5 und P6 umgesetzt (D160-Nachtrag): gemeinsamer Gruppenkopf, Klappzustand je Liste (getrennt von Main), Online-Liste gruppiert (B1) mit Ladezustand (B5). P4 (Audio sync an Main anbinden) gestrichen (2026-12-08, Entscheidung des Nutzers). P7a umgesetzt (D169): eine Suche je Staffel aus Main (Menü des Staffelkopfs, Staffelansicht) und aus dem Online-Reiter, Abdeckung und Passung je Folge vom Backend; „Add to file“ nur für einen Treffer genau einer gelisteten Folge, Pakete folgen mit P7b. Statt einer neuen Spalte „Episodes“ zeigt die vorhandene Spalte „Episode“ die Abdeckung. P7b ist geteilt: P7b-1 umgesetzt (D169-Nachtrag), ein Paket über den Dialog aus D60 auf die Folgen verteilen, als Commands wie D72, eine Sammelmeldung mit „Show in Main“; P7b-2 umgesetzt (D169-Nachtrag): „Add to episodes…“ je Sprache, bester Einzeltreffer je Folge mit HI nach den Regeln, Kontingent vorher, eine Meldung. P8 umgesetzt (D80-Nachtrag): C5 „Edit in Subtitles tab…“ an hinzugefügten Spuren und „Open N added subtitle(s) in Subtitles tab“ im Bulk edit, C6 „Show in Main“ bleibt in der gezeigten Staffel oder Serie, C9 „Rules for “without HI”…“ auch im Subtitles-Tab (statt doppelter Einträge), C8 Hinweis im Leerzustand. P9 umgesetzt (D160-Nachtrag): C10 Subtitles-Tab nach Movies, Serie, Staffel und „Without a video“ gruppiert, eigener Klappzustand; Kopfkästchen und Shift wirken auf die gezeigten Zeilen. P10 umgesetzt (D52-Nachtrag): D3 Dateimenü als `MenuEntry`, „⋯“ an den Gruppenköpfen in Main und im Kopf der Staffelansicht.

## Grundlage und Grenzen

- Untersucht: `src/App.tsx`, `src/lib/navigation.ts`, `src/components/app-tabs.tsx`, `src/components/ui/menu-entries.tsx`, `src/lib/toasts.ts`, `src/lib/activity.ts`, `src/components/file-list*.tsx`, `src/components/group-view.tsx`, die Komponenten unter `src/components/audio-sync/`, `src/components/online-subtitles/` und `src/components/subtitles/`, dazu die Hooks und Libs, das Backend nur, wo es das Verhalten der Oberfläche entscheidet (`core/src/work.rs`, `core/src/power.rs`, `core/src/subdl/`, `src-tauri/src/lib.rs`), außerdem `docs/decisions.md` (D52, D71/D72, D74, D80, D94, D108, D117, D125–D128, D141–D164) und `docs/style-guide.md`.
- Drei Teilbereiche (Audio Sync, Online subtitles, Subtitles-Tab) wurden von Hilfsagenten gelesen. Die folgenreichsten Aussagen habe ich selbst im Code nachgeprüft (markiert mit „geprüft“). Zeilennummern aus den Teilberichten sind nicht alle einzeln nachgeprüft; eine war falsch und ist korrigiert (`use-subdl-downloads.ts`).
- **Kein Lauf der App, keine Tests, keine Codeänderung.** Kennzeichnung: `[VERIFIED]` = im Code gesehen, `[INFERRED]` = daraus geschlossen (Weg genannt), `[HYPOTHESIS]` = noch zu prüfen, `[UNKNOWN]` = nicht feststellbar.
- `visual-sync-mode.tsx` und `mpv-editor-area.tsx` wurden nur überflogen; ihr Innenleben ist `[UNKNOWN]`.

## Kurzfassung

Jeder Reiter ist für sich sorgfältig gebaut. Zusammen wirken sie wie **vier Inseln um Main**:

1. **Verbindungen sind Einbahnstraßen oder fehlen.** Main → Online subtitles gibt es nur für *eine* Datei. Main → Subtitles und Main ↔ Audio sync gibt es gar nicht. Online subtitles → Main und Audio sync → Main gibt es ebenfalls nicht. Nur Subtitles → Main („Show in Main“) existiert.
2. **Was im Hintergrund läuft, sieht man nur in Main**, und auch dort nicht alles. Die Fußleiste mit „Job“/„Batch“ steht nur auf dem Main-Tab. Die Untertitel-Verarbeitung (Remove HI/Sync als Batch) fehlt auch dort. Eine Audio-Spur, die gerade eingemuxt wird, sperrt die Datei in Main nicht sichtbar.
3. **Vier Listen, vier Bauarten.** Main hat eine gruppierte, klappbare Liste mit gemerktem Zustand (D160). Online subtitles, Subtitles und Audio sync haben je eine eigene flache Liste mit eigenem Auswahlmodell, ohne Serien-/Staffelgruppen.
4. **Gleiche Begriffe, verschiedene Wege:** „Remove HI“ (Subtitles-Tab, ändert die Kopie) gegenüber „Add as track without HI“ (Main, schreibt eine neue Datei). „Sync“ hat im Subtitles-Tab und in Main je einen eigenen Einstieg mit eigener Engine-Wahl und eigenem Schutz vor Doppelstarts.

Die Bausteine für eine Verbindung sind schon da: `jump()`/`Place` mit Rückweg (D80), das Anfrage-Muster `{…, seq}` (`onlineRequest`, `audioDrop`), `MenuEntry` (D94), die reinen Gruppierungsfunktionen in `file-groups.ts` und der Hook für den Klappzustand (D160). Die meisten Verbesserungen sind deshalb klein bis mittel.

---

## 1. Was gut ist

- **Rückweg nach Links (D80)** `[VERIFIED App.tsx:366-456, navigation.ts]`: Ein Sprung merkt sich die Herkunft samt Spur und offenem Dialog. „Back to …“ und die Maustasten führen zurück. Ein sauberes, getestetes Konzept (`navigation.test.ts`), das man für alle neuen Verbindungen wiederverwenden kann.
- **Ein Menü aus einer Liste (D94)** `[VERIFIED menu-entries.tsx]`: Track-Tabelle, Bulk-Editor, Subtitles-Tab und Editor zeichnen „⋯“ und Rechtsklick aus denselben Daten. Gesperrte Einträge nennen ihren Grund.
- **Reiter bleiben gemountet** `[VERIFIED App.tsx:801-860]`: Suche, Ergebnisse, Audio-Messung und Editor überstehen den Reiterwechsel.
- **Main als Drehscheibe ist gut ausgebaut**: Staffel-/Serienansicht mit Bulk-Editor (D126/D128/D157/D164), gemerkter Klappzustand (D160), Rechtsklick-Menü auf Dateien und Staffelköpfen (D52/D60), Hinweise statt Banner (D38).
- **Subtitles-Tab als Batch-Werkzeug**: Häkchen je Spalte mit Shift-Bereich, Vorschau „without HI“, Mehrfach-Rechtsklick (D117), Leerzustand und Fehlerbanner nach Style-Guide `[VERIFIED subtitles-view.tsx:253-272, 580-613, 768-789]`.
- **Gemeinsame Regeln im Backend**: Remove HI im Subtitles-Tab und „Add as track without HI“ in Main nutzen dieselben HI-Regeln (`settings.hi_rules()`) `[VERIFIED laut Teilbericht, lib.rs:2374/2524/2918]`. Audio-Jobs schreiben in dieselbe Schreibspur und denselben Ausgabeordner wie der Remux `[VERIFIED App.tsx:813]`.
- **Hintergrundarbeit hält den PC wach**, auch bei Audio-Jobs (`power.rs:234`, Teilbericht).

---

## 2. Befunde

Einstufung nach Folge: **Muss** = falsche Anzeige, verlorene Eingaben oder Sackgasse. **Sollte** = vermeidbare Klicks oder fehlender Anschluss. **Kann** = Stimmigkeit und Pflege.

### A. Audio sync

| # | Befund | Evidenz | Folge für den Nutzer | Stufe |
|---|---|---|---|---|
| A1 | **Kein Weg aus Main in Audio sync.** Nichts springt mit `jump({tab:"audio"})` dorthin. Der Reiter bekommt keine `files` und kennt die Bibliothek nicht. | `[VERIFIED, geprüft]` grep `tab: "audio"` findet nur den Typ in `navigation.ts:33`; Props in `App.tsx:810-816` | Für eine Staffel muss man die Dateien noch einmal per Dialog oder Ziehen aus dem Explorer holen, obwohl sie in Main schon gruppiert stehen. | Sollte |
| A2 | **Der Rückweg-Knopf erscheint dort nie.** `back` braucht einen Eintrag in der Historie. Ein von Hand gewählter Reiter leert sie, und es gibt keinen Sprung hinein. | `[INFERRED]` aus A1 und `showTab` `App.tsx:119-122` | Totes Bauteil (`BackButton`) ohne Wirkung. | Kann (löst sich mit A1) |
| A3 | **Der Hinweis auf den Ausgabeordner führt ins Leere.** Ist kein Ordner gesetzt, sagt die gesperrte Option „No output folder is set in Settings“. Settings hat aber keine Wahl dafür; gewählt wird er nur in der Fußleiste von Main. | `[VERIFIED, geprüft]` `audio-sync-tab.tsx:1056`; grep `outputDir`/„Output folder“ in `components/settings` ohne Treffer; Wahl in `RemuxBar` `App.tsx:961` | Der Nutzer sucht in Settings vergeblich und muss erraten, dass die Wahl in Main unten liegt. | **Muss** |
| A4 | **Ergebnis kommt nicht in Main an.** Bei „New file“ wird die neue Datei nicht in die Liste aufgenommen. Es gibt kein „Show in Main“ und kein „Add to list“, nur „Show in folder“. Es gibt keinen Toast. | `[VERIFIED, Teilbericht]` `audio-sync-tab.tsx:1623-1634`; `job.outcome {kind:"audioMerged", path}` steht in den Bindings bereit | Nach dem Einmuxen muss man die Datei von Hand in Main hinzufügen, um Spuren zu prüfen oder zu remuxen. | Sollte |
| A5 | **Main sperrt eine Datei nicht sichtbar, solange eine Audio-Spur eingemuxt wird.** `WriteKind` kennt nur Remux und Quick-Edit. Bei „Replace source“ wird die Datei danach neu analysiert; ungespeicherte Änderungen von Hand fallen dann mit dem Hinweis „Your changes were dropped…“ weg. | `[VERIFIED, geprüft]` `core/src/work.rs:20-36`; `[INFERRED, Teilbericht]` Fingerabdruck der Spuren `library/mod.rs:709-716`, `edits.rs:408-410` | Wer in Main an derselben Datei arbeitet, sieht keine Sperre, bekommt bei Änderungen nur eine Fehlermeldung des Backends und verliert danach seine Bearbeitung. | **Muss** |
| A6 | **„After jobs“ (Herunterfahren usw.) wirkt nicht nach Audio-Jobs.** Nur Remux und Quick-Edit lösen es aus. Das Power-Menü steht nur in der Fußleiste von Main. | `[VERIFIED, geprüft]` `core/src/power.rs:38-40` (`WRITE_KINDS`) | Wer 20 Folgen einmuxen lässt und „Shut down“ wählt, findet den PC morgens noch an. Ob das gewollt ist, muss der Nutzer entscheiden. | Sollte (Entscheidung) |
| A7 | **Eigene Bausteine statt der gemeinsamen:** eigenes Lesen der Spuren (`audioTracks`), eigenes Spurlabel, Sprache als freies Textfeld statt der Sprachwahl aus Main, eigene Job-Zeile (`JobLine`), Fehler als Inline-`Note` statt Toast/Hinweis, keine Menüs, Episodenpaare nur im React-Zustand (nach Neustart weg). | `[VERIFIED, Teilbericht]` `audio-sync-tab.tsx:151-268, 1483-1493`; `audio-sync.ts:74-89`; Episodencode doppelt: `core/src/series.rs:263-268` und `file-groups.ts:49-54` | Die Bedienung fühlt sich anders an als in Main; Pflege doppelt. Teils bewusst (D150/D152: Codec zählt anders als im Bulk-Editor). | Kann |
| A8 | **Veraltete Texte:** Das Drop-Overlay sagt „fill the next slot“ (seit D150 geht ein Drop an die Gruppe mit weniger Dateien). Der Tools-Hinweis sagt, der Film laufe im Tab (seit D155 nicht mehr). | `[VERIFIED, geprüft]` `App.tsx:529`; `[VERIFIED, Teilbericht]` `tools-settings.tsx:192` | Irreführende Erklärung. | Kann |
| A9 | **Rechtsklick in der Episodenliste tut nichts** (kein Menü, Browser-Menü abgeschaltet). | `[VERIFIED, Teilbericht]` keine Menü-Imports in `components/audio-sync/`; `useNoBrowserMenu` `App.tsx:438` | Kein Weg zu „Open“, „Remove pair“, „Show in Main“ über den gewohnten Rechtsklick. | Kann |

**Vorschläge zur Anbindung** (Aufwand grob: S < 1 Tag, M ≈ 1–2 Tage, L mehr):

1. **„Sync audio…“ im Rechtsklick-Menü der Dateiliste** (eine oder mehrere Dateien als Referenz). Das geht nach dem Muster von „Search subtitles online“: Anfrage `{paths, slot, seq}` plus `jump({tab:"audio"})`. Damit funktioniert auch der Rückweg. `addFiles(paths, slot)` gibt es schon. **S**
2. **Staffelkopf (Dateiliste) und Kopf der Staffelansicht: „Audio sync for this season…“.** Die Folgen kommen aus `findGroup`/`groupFilesOf` als Referenzen, danach öffnet sich der Dialog „Add other releases…“. **S–M**
3. **Audiospur in der Track-Tabelle: Menü „Sync another release to this track…“.** Setzt `referenceChoice` (`audio-batch.ts:38`). Audiozeilen haben heute kein Menü. **M**
4. **Ergebnis zurück nach Main:** „Show in Main“ bei „Replace source“ und „Add to list“ bei „New file“, beides in der fertigen Job-Zeile. Dazu ein Abschluss-Toast für den Batch wie `useRemuxFinished`. **S**
5. **Gemeinsame Job-Anzeige**, siehe Plan P1. Dazu die Sperre in Main (A5), Plan P2.
6. **Ausgabeordner:** „Choose…“ direkt in Audio sync statt des falschen Hinweises (A3). **S**

### B. Online subtitles

| # | Befund | Evidenz | Folge für den Nutzer | Stufe |
|---|---|---|---|---|
| B1 | **Flache Liste ohne Serien/Staffeln**, ohne Suche, ohne Filter, ohne Pfeiltasten. Jede Zeile ist ein eigener Tab-Stopp. | `[VERIFIED, geprüft]` `online-subtitles-tab.tsx:276-335` (`subdlFiles.map`) | Bei zwei Serien mit je 3 Staffeln: 60 Zeilen ohne Ordnung nach Staffel, und nichts lässt sich zuklappen. | Sollte (Nutzerwunsch) |
| B2 | **Suche und Übernahme nur für eine Datei.** Die Anfrage aus Main ist `{path, seq}`. Das Menü bietet „Search subtitles online“ nur bei genau einer Datei, nicht auf Staffel- oder Serienköpfen und nicht in der Staffelansicht. „Add to file“ geht an genau die gesuchte Datei. | `[VERIFIED]` `App.tsx:101-102, 330-333`; `file-list-menu.tsx:110-116`; `use-subdl-downloads.ts:47` (ein `file`) | Für eine Staffel mit 10 Folgen: 10 × Datei wählen, suchen, Treffer wählen, „Add to file“. | Sollte (Nutzerwunsch) |
| B3 | **Die Technik für Staffeln ist schon halb da:** Das Formular erlaubt eine Staffel ohne Episode. Ergebnisse tragen `full_season`, `episode_from/end` und werden als „Full season“ bzw. „S01 · E01–E10“ beschriftet. Ein Archiv bleibt eine Stunde im Cache; ein zweiter Download desselben Pakets für die nächste Folge lädt nicht neu. Der Eintrag im Archiv wird nach Staffel/Episode gewählt. | `[VERIFIED, Teilbericht]` `subdl.ts:80-81, 130-141`; `core/src/subdl/mod.rs:683-687`; `core/src/subdl/download.rs:28, 134-149, 384-423` | Gute Ausgangslage: Ein Paket für viele Folgen lässt sich schon heute per Schleife über Download und Übernahme verteilen. | – |
| B4 | **Kein Rückweg nach Main nach „Add to file“.** Der Toast hat nur beim Export „Show in folder“; der Reiter hat keine Sprung-Funktion. | `[VERIFIED, geprüft]` `use-subdl-downloads.ts:107-120`; Props `App.tsx:802-808` | Um die neue Spur zu prüfen oder zu remuxen, muss man Main von Hand öffnen und die Datei suchen. | Sollte |
| B5 | **Kein Ladezustand:** Bis die Liste geladen ist, steht dort „No files in the list“ und „Add files in Main, or search by title.“ | `[VERIFIED, geprüft]` `online-subtitles-tab.tsx:280-296` | Kurz eine falsche Aussage beim ersten Öffnen. | Kann |
| B6 | **Keine Menüs** (Treffer: Download, Add to file; Dateien: Show in Main). Laut D94 bewusst verschoben, in `docs/beobachtungen.md:64` noch offen. | `[VERIFIED]` D94 „Nicht in diesem Schritt“ | Uneinheitlich zu den anderen Reitern. | Kann |
| B7 | **„Same release“ (Fit) rechnet das Backend nur gegen *einen* Dateinamen.** | `[VERIFIED, Teilbericht]` `core/src/subdl/mod.rs:394-409` | Für eine Staffelsuche muss das Backend Fit je Folge liefern. | Voraussetzung für B2 |

**Was sich wiederverwenden lässt (Gruppierung wie in Main):**

- `[VERIFIED]` Die reinen Funktionen in `src/lib/file-groups.ts` (`groupFiles`, `visibleOrder`, `expandSeries`, `collapseSeasons`, `keptCollapsed`, `seasonLabel`, `episodeCode`) brauchen nur `LibraryFile[]` und ein `Set`. Sie passen direkt.
- `[VERIFIED, Teilbericht]` `SubdlFile` hat keine Serienfelder, nur das Label als Text (`core/src/subdl/mod.rs:337-355`). Die Gruppierung verbindet die Listen über `path` mit `files` (die Prop ist schon da), oder das Backend ergänzt das Feld `series`.
- `[VERIFIED]` Der Gruppenkopf `SectionHeader` ist privat in `file-list.tsx:561-650`. Seine Main-Teile (Ziehen auf eine Staffel, Auswahl der Gruppe, `data-group` fürs Menü) sind schon optionale Props, also leicht in eine eigene Datei zu ziehen. Den Rest von `FileList` (Mehrfachauswahl, Tasten, Arbeitszustand) nicht wiederverwenden.
- `[VERIFIED, geprüft]` Der Klappzustand (D160) liegt in SQLite (`settings`, Schlüssel `collapsed_groups`) und kommt über `useCollapsedGroups()` (`hooks/use-collapsed-groups.ts`), das einmal liest und nacheinander speichert.
- `[INFERRED]` **Achtung:** Riefen beide Listen den Hook unabhängig auf, hätten sie zwei React-Zustände auf denselben Schlüssel, und jedes Speichern überschriebe den anderen mit einem veralteten Stand (beide Reiter bleiben gemountet). Deshalb zwei Wege:
  - **Getrennt** (Empfehlung): ein eigener Schlüssel je Liste (`collapsed_groups_online`), der Schlüssel von Main bleibt unverändert, also keine Migration. Man klappt im Online-Reiter anders zu als in Main, weil man dort etwas anderes sucht.
  - **Gemeinsam**: den Hook in `App` heben und an beide Listen geben. Kein Backend-Umbau, aber Zuklappen im Online-Reiter klappt auch Main zu.

**Was eine Staffel-/Seriensuche braucht:**

- Anfrage `{target: {kind:"file", path} | {kind:"group", id}, seq}` und Menüeinträge auf Staffel- und Serienköpfen sowie ein Knopf in der Staffelansicht.
- Abfrage: die Abfrage der ersten Folge ohne `episode`, je Staffel eine Suche (je Suche höchstens 5 × 30 Treffer, `mod.rs:35-38`).
- `[HYPOTHESIS]` SubDL kennt `full_season=1` als Filter. Prüfen: SubDL-API-Doku und eine echte Anfrage.
- Zuordnung der Treffer zu Folgen: eine neue reine Funktion (Staffel/Episode/Bereich gegen `file.series`).
- Übernahme vieler Folgen: nacheinander `subdlDownload` und `subdlTake`; das Archiv-Cache spart Downloads. Folgen ohne eindeutigen Treffer gehen in einen Dialog nach Art von D60. Dessen Übernahme muss `subdlTake` nutzen, sonst gehen Sprache und Forced/HI aus SubDL verloren.
- Kontingent: SubDL zählt Downloads. Vor dem Start die erwarteten Downloads gegen `remaining` zeigen und bei HTTP 429 anhalten.
- **Entscheidung nötig:** Bulk-Download als Job (Abbruch, Fortschritt, übersteht einen Neustart; AGENTS.md: langlaufende Aktionen sind Jobs) oder wie bisher Commands (D72).
- Ein Sammel-Toast statt eines Toasts je Folge, mit „Show in Main“.

### C. Subtitles-Tab

| # | Befund | Evidenz | Folge für den Nutzer | Stufe |
|---|---|---|---|---|
| C1 | **Die Untertitel-Verarbeitung fehlt in der Fußleiste.** `add_other_work` führt `subtitle-process` nicht auf. Die Fußleiste steht ohnehin nur auf Main. | `[VERIFIED, geprüft]` `core/src/work.rs:354-368`; `App.tsx:956` | 40 Untertitel laufen, der Nutzer wechselt nach Main und startet einen Remux: Die Leiste zeigt die Untertitel-Arbeit nicht, nur am Ende ein Toast. | **Muss** |
| C2 | **Der Abschluss-Toast nennt den Reiter, hat aber keinen Knopf** („Details in the Subtitles tab.“). | `[VERIFIED, geprüft]` `use-subtitle-batch.ts:155-171` (kein `action`) | Sackgasse: Man muss selbst hinwechseln. | Sollte |
| C3 | **Die Auswahl wird nicht bereinigt**, wenn Zeilen verschwinden (z. B. nach „Remove from the video“). Die Fußleiste zählt `selected.size`, die Ziele nur die noch vorhandenen Zeilen. | `[VERIFIED, geprüft]` keine Bereinigung in `use-subtitle-batch.ts`; `subtitles-view.tsx:754, 1057-1060`; `subtitle-batch.ts:173`. `[INFERRED]` Szenario: 3 Zeilen gewählt → entfernt → „3 selected“ und „Process 0 selected“. Prüfen: in der App nachstellen (bleiben entfernte Zeilen gelistet, entfällt der Fehler). | Falsche Zählung, ein gesperrt wirkender Hauptknopf. | **Muss** |
| C4 | **Gesperrte Knöpfe verstecken ihren Grund.** „Process“ (Kopf und Zeile) und „Restore original“ tragen den Grund nur im `title`. `Button` hat `disabled:pointer-events-none`, deshalb erscheint der Tooltip nicht. Der Style-Guide (§7, „Gesperrt mit Grund“) verlangt dafür `aria-disabled`. | `[VERIFIED, geprüft]` `subtitles-view.tsx:747-755`; `ui/button.tsx:9`; `[INFERRED]`, dass kein Tooltip kommt (Browserverhalten bei `pointer-events: none`) | „Process“ ist grau, weil die Sync-Engine fehlt, und nichts sagt das. | **Muss** |
| C5 | **Kein Weg aus Main in den Subtitles-Tab.** Weder das Menü einer hinzugefügten Spur noch der Bulk-Editor oder die Staffelansicht bieten „Edit / Remove HI in Subtitles tab“. | `[VERIFIED, Teilbericht]` grep `tab: "subtitles"` nur in Typ und Tests | Für einen hinzugefügten Untertitel gibt es Remove HI, die HI-Vorschau und „Adjust timing…“ nur im anderen Reiter, und Main verweist nicht dorthin. | Sollte |
| C6 | **„Show in Main“ verlässt die Staffelansicht.** Es öffnet immer die einzelne Datei (`group: null`). | `[VERIFIED]` `App.tsx:849` | Wer aus dem Bulk-Editor kam, landet in der Einzelansicht; zurück nur per „Back“. | Kann |
| C7 | **Zwei Wege zum Sync mit verschiedenem Schutz:** `process_subtitles` lehnt ab, wenn auf der Spur schon ein Sync läuft; `sync_subtitle` (Main) prüft das nicht. Eine Sync aus Main erscheint im Subtitles-Tab als „Running…“, lässt sich dort aber nicht stoppen. | `[VERIFIED, Teilbericht]` `lib.rs:2701-2763, 2925, 3043` | Ein zweiter Sync auf die schon bearbeitete Kopie; kein Abbruch von dort, wo man ihn sieht. | Sollte |
| C8 | **„Remove HI“ hat zwei Bedeutungen:** Im Subtitles-Tab ändert es Muxos Kopie eines *hinzugefügten* Untertitels (wiederherstellbar). In Main/Bulk-Editor erzeugt „Add as track without HI“ aus einer *eingebetteten* Spur eine neue Datei neben dem Video (D66). Eingebettete Spuren erscheinen im Subtitles-Tab gar nicht. | `[VERIFIED, Teilbericht]` `subtitle-batch.ts:49-54`; `track-table.tsx:764-768`; `bulk-editor.tsx:472-499` | Eine Staffel mit eingebettetem SDH → Subtitles-Tab → leere Liste. Man muss wissen, dass der Weg über den Bulk-Editor geht. | Sollte (Erklärung im Leerzustand; Zusammenlegung wäre groß) |
| C9 | **Menüs von Main und Subtitles-Tab laufen auseinander:** „Rules for “without HI”…“ und „Compare cues…“ nur in Main; „Adjust timing…“, „Retry“ und die HI-Vorschau nur im Subtitles-Tab; andere Reihenfolge. | `[VERIFIED, Teilbericht]` `track-table.tsx:646, 716-727`; `subtitles-view.tsx:477-573` | Wer in beiden Reitern arbeitet, findet Einträge nicht wieder. | Kann |
| C10 | **Flache Tabelle ohne Serien/Staffeln**, Reihenfolge nach dem gespeicherten Stand der Bibliothek statt nach Serie/Staffel/Folge wie in Main. | `[VERIFIED]` kein Import von `file-groups.ts`; `[INFERRED]` Reihenfolge (prüfen: S01E02 vor S01E01 hinzufügen) | Bei vielen Folgen schwer zu überblicken; anders sortiert als Main. | Sollte |
| C11 | **Während Main noch analysiert, steht „No subtitles yet“** (nicht fertige Dateien werden übersprungen, es gibt keinen Zustand „analysing“). | `[INFERRED, Teilbericht]` `subtitle-batch.ts:50` | Falsche Leermeldung direkt nach dem Hinzufügen. | Kann |

### D. Übergreifend

| # | Befund | Evidenz | Folge für den Nutzer | Stufe |
|---|---|---|---|---|
| D1 | **Fußleiste (Job/Batch, Ausgabeordner, Power-Menü) nur auf Main.** Sie kennt aber Audio- und Sync-Jobs. | `[VERIFIED, geprüft]` `App.tsx:956`; `activity.ts:18, 58-72` | Auf Subtitles, Online und Audio sync sieht man nicht, was sonst läuft (z. B. ein Remux), und kann „After jobs“ nicht setzen. Jeder Reiter hat stattdessen eine eigene Anzeige. | **Muss** (zusammen mit C1) |
| D2 | **Verbindungskarte** (siehe Tabelle unten): Fast jede Verbindung fehlt oder geht nur in eine Richtung. | `[VERIFIED]` grep auf `jump(` und `tab: "…"` | Viele Reiterwechsel und erneutes Suchen derselben Datei. | Sollte |
| D3 | **Dateiliste und Staffelkopf haben nur Rechtsklick, kein „⋯“.** Das Menü der Dateiliste ist von Hand gebaut (`ContextMenuItem`), nicht aus `MenuEntry`. Der Kopf der Staffelansicht hat Knöpfe, aber kein Menü. | `[VERIFIED, geprüft]` `file-list-menu.tsx:78-140`; grep „Ellipsis“: nur Bulk-Editor, Subtitles, Editor, Track-Tabelle | Neue Einträge (Audio sync, Online für die Staffel) müssten an zwei Stellen von Hand gepflegt werden. Wer Rechtsklick nicht kennt, findet die Staffel-Aktionen nicht. | Kann (Voraussetzung für P4/P7, wenn die Einträge auch in die Staffelansicht sollen) |
| D4 | **Drei Arten von Klappzustand:** Dateiliste (gemerkt, D160), Episoden in der Staffelansicht (lokal, startet mit „need review“ offen), Bulk-Editor (D157). Online, Subtitles und Audio haben keinen. | `[VERIFIED]` `use-collapsed-groups.ts`; `group-view.tsx:150-180` | Uneinheitlich, aber teils begründet. Für neue Listen ein gemeinsamer Hook mit eigenem Schlüssel je Liste. | Kann |
| D5 | **Vier Listen mit eigener Auswahllogik:** Main (Mehrfachauswahl, Pfeile, Strg+A, Esc), Online (Klick sucht sofort, keine Tasten), Subtitles (Häkchenspalten, Klick tut nichts, Doppelklick öffnet), Audio (Doppelklick/„Open“). | `[VERIFIED]` `file-list.tsx:196-245`; `online-subtitles-tab.tsx:291-335`; `subtitles-view.tsx:871-875`; `audio-batch-list.tsx:187-241` | Jede Liste muss man neu lernen. Tasten nachzurüsten braucht laut AGENTS §11 eine Rückfrage. | Kann |
| D6 | **Werkzeuge an zwei Orten:** die Ansicht „Tools“ (Knopf nur im Kopf von Main, Installieren/Updates) und Settings › Tools (Ordner je Paket). | `[VERIFIED]` `App.tsx:543-558`; `settings-view.tsx:97-102`; `tools-settings.tsx:14-16` | Verlinkt (D80), aber man muss wissen, was wo steht. Eher Präferenz. | Kann |
| D7 | **Fehlermeldungen je Reiter anders:** Main mit Banner oben, Subtitles mit eigenem Banner, Online inline unter der Liste, Audio als Inline-`Note`. Erfolg teils als Toast, teils nur inline (Audio). | `[VERIFIED]` `App.tsx:617-657`; `subtitles-view.tsx:768-789`; `online-subtitles-tab.tsx:285-290`; Teilbericht Audio | Gleiche Lage, anderes Aussehen. Für Erfolg von Hintergrundarbeit fehlt in Audio die Meldung, wenn man den Reiter verlassen hat. | Sollte (für Audio) |

**Verbindungskarte** `[VERIFIED]` (✔ vorhanden, ✖ fehlt):

| von \ nach | Main (Datei) | Main (Staffel/Serie) | Subtitles | Online | Audio sync |
|---|---|---|---|---|---|
| **Main: Datei** | – | ✔ | ✖ | ✔ (nur 1 Datei) | ✖ |
| **Main: Staffel/Serie** | ✔ | – | ✖ | ✖ | ✖ |
| **Main: Spur** | – | – | ✖ | ✖ | ✖ |
| **Subtitles** | ✔ „Show in Main“ | ✖ (verlässt die Gruppe) | – | ✖ | ✖ |
| **Online** | ✖ | ✖ | ✖ | – | ✖ |
| **Audio sync** | ✖ | ✖ | ✖ | ✖ | – |
| **Toasts nach Hintergrundarbeit** | Remux: Ordner öffnen | – | Batch: ✖ kein Knopf | Add: ✖ | kein Toast |

---

## 3. Doppelte Konzepte (Überblick)

| Konzept | Stellen | Bewertung |
|---|---|---|
| Listen mit Serien-/Staffelgruppen | nur Main (`file-groups.ts`) | Wiederverwenden statt neu bauen (P5) |
| Episodencode „S01E02“ | `core/src/series.rs:263-268` und `file-groups.ts:49-54` | Klein; bei Gelegenheit eine Quelle |
| Remove HI | Subtitles-Tab (Kopie ändern) / Main (neue Datei) | Gleiche Regeln, verschiedene Ergebnisse; erklären statt sofort zusammenlegen |
| Sync | Subtitles-Batch / `SyncDialog` in Main | Gleiche Engines, verschiedener Schutz vor Doppelstarts (C7) |
| Job-Anzeige | Fußleiste Main / Zeilenstatus Subtitles / `JobLine` Audio / Phasen in Online | Eine gemeinsame Leiste plus Zeilenstatus wäre stimmiger (P1) |
| Spurlabel und Sprache | Track-Tabelle / Audio sync (eigenes Label, freies Textfeld) | Kann |
| `fileName`-Hilfsfunktion | `audio-batch.ts:139` und `season-subtitles-dialog` | Kleinigkeit |

---

## 4. Verbesserungen als getrennte kleine Pläne (priorisiert)

Jeder Plan ist für sich freigebbar, mit einem Commit je Plan. Der Aufwand ist grob geschätzt, nicht gemessen.

| Prio | Plan | Ziel | Betroffene Bereiche | Aufwand |
|---|---|---|---|---|
| 1 | **P3 – Kleine Fehler mit falscher Anzeige** | C3 Auswahl bereinigen; C4 gesperrte Knöpfe mit sichtbarem Grund (`aria-disabled` nach Style-Guide §7); A3 „Choose…“ für den Ausgabeordner in Audio sync statt Verweis auf Settings; A8 veraltete Texte; C2 Knopf „Show“ im Abschluss-Toast | `use-subtitle-batch.ts`, `subtitles-view.tsx`, `subtitle-editor.tsx`, `audio-sync-tab.tsx`, `App.tsx`, `tools-settings.tsx` | S |
| 2 | **P1 – Gemeinsame Job-Anzeige** | `subtitle-process` (und `audio-sound`) in die Aktivitäten; die Fußleiste oder eine kompakte Fassung mit Job/Batch und Power-Menü auf Subtitles, Online und Audio sync (Layout mit dem festen Dock in Audio sync klären) | `core/src/work.rs`, `src/lib/activity.ts`, `App.tsx`, `remux-status.tsx`, `audio-sync-tab.tsx` | M |
| 3 | **P2 – Schutz beim Einmuxen und doppelten Sync** | Audio-Merge sperrt die Datei in Main sichtbar (`WriteKind`); `sync_subtitle` bekommt dieselbe Prüfung wie `process_subtitles`; Entscheidung, ob „After jobs“ auch nach Audio-Merge gilt | `core/src/work.rs`, `core/src/power.rs`, `src-tauri/src/lib.rs`, Bindings, Texte | M |
| 4 | **P4 – Audio sync an Main anbinden** | „Sync audio…“ im Dateimenü; „Audio sync for this season…“ auf dem Staffelkopf und in der Staffelansicht; Ergebnis zurück („Show in Main“, „Add to list“, Abschluss-Toast); Rückweg per `jump` | `App.tsx`, `file-list-menu.tsx`, `group-view.tsx`, `audio-sync-tab.tsx` | S–M |
| 5 | **P5 – Gemeinsamer Gruppenkopf und Klappzustand je Liste** (Voraussetzung für P6/P9) | `SectionHeader` in eine eigene Datei; `useCollapsedGroups(list)`; eigener Speicherschlüssel je Liste, Main unverändert | `file-list.tsx`, neuer `group-section-header.tsx`, `use-collapsed-groups.ts`, `core/src/settings.rs`, `src-tauri/src/lib.rs`, Bindings, `core/tests/settings.rs` | S–M |
| 6 | **P6 – Online subtitles gruppiert und klappbar** | Filme/Serien/Staffeln wie in Main, Klappzustand gemerkt, Ladezustand (B5) | `online-subtitles-tab.tsx`, ggf. `src/lib/subdl-groups.ts` mit Tests | M |
| 7 | **P7a – Staffel/Serie online suchen** | Anfrage für eine Gruppe aus Main (Menü, Staffelansicht) und aus dem gruppierten Online-Reiter; eine Suche je Staffel; Spalte „Episodes“; Fit je Folge vom Backend | `App.tsx`, `file-list-menu.tsx`, `group-view.tsx`, `online-subtitles-tab.tsx`, `subdl.ts`, `core/src/subdl/mod.rs`, `src-tauri/src/lib.rs` | M–L |
| 8 | **P7b – Staffel online übernehmen** | „Best per episode“ / „Pack to season“ nacheinander; Dialog nach Art von D60 für unklare Folgen; Kontingent vorher zeigen; ein Sammel-Toast mit „Show in Main“; Entscheidung Job oder Commands | wie P7a, dazu `use-subdl-downloads.ts`, ggf. neuer Job in `core` | L |
| 9 | **P8 – Main ↔ Subtitles-Tab verbinden** | „Edit in Subtitles tab…“ an hinzugefügten Spuren (Track-Tabelle, Bulk-Editor); „Show in Main“ bleibt in der Staffelansicht, wenn die Datei dazugehört; Menüs angleichen (C9); Hinweis im Leerzustand auf „Add as track without HI“ (C8) | `App.tsx`, `track-table.tsx`, `bulk-editor.tsx`, `subtitles-view.tsx`, `navigation.ts` (Place mit Zeile) | M |
| 10 | **P9 – Subtitles-Tab nach Serie/Staffel gruppieren** | Gruppen wie in Main, eigener Klappzustand | `subtitles-view.tsx`, `subtitle-batch.ts` (nach P5) | M |
| 11 | **P10 – Menü der Dateiliste auf `MenuEntry` und „⋯“ an Gruppenköpfen** | Einträge einmal als Daten, wiederverwendbar im Kopf der Staffelansicht; vereinfacht P4/P7a | `file-list-menu.tsx`, `file-list.tsx`, `group-view.tsx`, `lib/file-menu.ts` | M |

**Empfohlene Reihenfolge:** P3 → P2 → P1 (zuerst falsche Anzeigen und Datenverlust), dann die gewünschten Verbindungen P4 und P5 → P6 → P7a → P7b, danach P8–P10. P10 lohnt sich vor P4/P7a, wenn die neuen Einträge auch als Knopf oder „⋯“ in der Staffelansicht stehen sollen.

## 5. Offene Entscheidungen für den Nutzer

1. Klappzustand im Online-Reiter (und später im Subtitles-Tab): **getrennt von Main** (empfohlen) oder **gemeinsam**?
2. Bulk-Download aus SubDL: **als Job** (Abbruch, Fortschritt, übersteht einen Neustart) oder **wie bisher als Commands** (D72)?
3. Soll „After jobs“ (Herunterfahren, Ruhezustand, Server schlafen) auch nach **Audio-Merge** gelten?
4. Fußleiste auf allen Arbeitsreitern: **dieselbe Leiste** oder eine **kompakte Fassung** ohne Ausgabeordner und Remux-Knopf?
5. Tasten für die neuen Listen (Pfeile, Esc wie in Main): laut AGENTS §11 nur nach Rückfrage. Gewünscht?

## 6. Nicht geprüft

- Laufzeitverhalten (keine App gestartet); alle Klickfolgen sind aus dem Code abgeleitet.
- SubDL-API für `full_season` (`[HYPOTHESIS]`).
- Innenleben von `visual-sync-mode.tsx` und `mpv-editor-area.tsx`.
- Die alte App (`../_dev_trackworker`) wurde für dieses Audit nicht verglichen.
