# Audit ta_07 – Performance

*2026-11-22 · Stand: Commit `5933e66` · Prompt: `tiefenanalyse/ta_07_Performance.md`*

## Grundlage und Grenzen

- Untersucht: der Weg einer Änderung vom Backend in die Oberfläche (`core/src/analysis.rs`, `core/src/library/`, `core/src/jobs.rs`, `src-tauri/src/lib.rs`, `src/hooks/use-library.ts`, `src/hooks/use-jobs.ts`), die Oberfläche (`src/App.tsx`, `src/components/`), SQLite (`core/src/db.rs`, Schemas), TMDB (`core/src/tmdb.rs`), Build (`vite.config.ts`, `Cargo.toml`, `npm run build`) und der Tauri-Quellcode 2.12.7 aus dem Cargo-Cache.
- **Messungen** (alle auf dem Entwicklungsrechner, Windows 11; nicht auf schwächerer Hardware):
  - Ein Messprogramm außerhalb des Repos (`perf-probe`, Release-Build mit dem `Cargo.lock` des Projekts) analysiert die 29 echten Dateien aus `tests/fixtures/` mit `muxo_core` und misst Größe und Kosten des Snapshots, den jedes `LibraryChanged`-Event trägt. Für größere Listen vervielfacht es die analysierten Einträge unter anderen Pfaden.
  - Node 24 (V8, dieselbe Engine wie WebView2 unter Windows) misst, was die Webview für ein Event dieser Größe tun muss.
  - Schreibkosten von SQLite auf einer Wegwerf-Datenbank (Laufwerk C:; die App-Datenbank liegt auf F:, dort nicht gemessen).
- **Nicht gemessen:** das tatsächliche Verhalten im Fenster mit großen Listen (React-Render, Bedienbarkeit während einer Analyse). Es gibt keine DOM-Testumgebung (kein jsdom/happy-dom), und lange Browser-Automation ist nach AGENTS.md nicht vorgesehen. Die Messanleitung dafür steht bei P1.
- Kennzeichnung: `[VERIFIED]` im Code nachgesehen oder gemessen, `[INFERRED]` daraus geschlossen (Herleitung genannt), `[HYPOTHESIS]` plausibel, aber unbestätigt (mit Prüfweg), `[UNKNOWN]` nicht feststellbar.
- Keine Codeänderung durch dieses Audit.

## Gesamturteil

Für die heutigen Testmengen (rund 30 Dateien) ist Muxo schnell: Die Analyse der 29 Fixtures dauert rund 400 ms `[VERIFIED: perf-probe, 4 Worker]`, und das Bundle ist klein. Es gibt **ein strukturelles Problem, das mit der Länge der Dateiliste quadratisch wächst**: Jede Änderung schickt die komplette Liste per `eval` in die Webview (P1). Es trifft genau den Kernablauf des Briefs („ganze Ordner auf einmal“) und die Anforderung „die Oberfläche bleibt dabei bedienbar“. Ab etwa 250 Dateien ist es nach den Teilmessungen wahrscheinlich spürbar. Alles andere ist klein, theoretisch oder erst nach langer Nutzung relevant.

## Kennzahlen

| Messgröße | Wert | Quelle |
|---|---|---|
| JS-Bundle | 439,8 kB (125,7 kB gzip), ein Chunk | `npm run build` |
| CSS-Bundle | 38,7 kB (7,6 kB gzip) | `npm run build` |
| npm-Laufzeitpakete | 8 (React, Tauri-API, Dialog-Plugin, lucide, cva, clsx, tailwind-merge) | `package.json` |
| Analyse der 29 Fixtures | 394–414 ms im Speicher, 425–530 ms mit gespeicherter Liste | perf-probe, je 2 Läufe |
| Snapshot nach der Analyse der Fixtures | 463 kB JSON, davon 266 kB `many-tracks.mkv` (251 Spuren) | perf-probe |
| Übertragene Snapshots während dieser Analyse | 29 Events, zusammen 7,6–8,1 MB | perf-probe |
| Eintrag je Datei | Median 6,0 kB (5 Spuren); Mittel ohne `many-tracks.mkv` 7,0 kB; rund 1 kB je Spur, davon ~0,7 kB Vorschlag | perf-probe + Node |
| Commit einer Schreib-Transaktion | 3,9 ms | perf-probe, 200 Inserts |
| Jobs in der Entwicklungsdatenbank | 24 | `sqlite3` read-only |

Snapshot-Kosten bei gleich großen Einträgen (7 kB je Datei):

| Dateien | Snapshot | Rust: Klonen + Serialisieren | Webview: Event-Skript auswerten | zum Vergleich `JSON.parse` |
|---|---|---|---|---|
| 100 | 0,70 MB | ~1 + ~1,4 ms | 9,5 ms | 1,6 ms |
| 250 | 1,75 MB | ~2,4 + ~3,3 ms | 25,0 ms | 3,6 ms |
| 500 | 3,50 MB | ~5,0 + ~6,2 ms | 53,4 ms | 7,4 ms |
| 1000 | 7,01 MB | ~13 + ~14 ms | 106,4 ms | 13,9 ms |

Die Rust-Spalte stammt aus perf-probe mit der Fixture-Mischung (dort etwas größere Snapshots: 1,75 / 4,09 / 7,90 / 16,09 MB). Die Webview-Spalte stammt aus Node 24 mit genau dem Skript, das Tauri erzeugt.

## Befunde

Einordnung je Befund: **nachgewiesen** (gemessen), **wahrscheinlich** (Teilmessungen belegen die Ursache, die Wirkung im Fenster ist nicht gemessen), **theoretisch** (kein heutiger Nutzen messbar), **Best Practice** (kein konkreter Nutzen).

### P1 – Jede Änderung schickt die ganze Dateiliste per `eval`; eine Analyse kostet quadratisch viel · wahrscheinlich · P1

1. **Problem:** Nach jeder analysierten Datei, jeder TMDB-Antwort, jedem Remux-Ende und jeder Änderung von Hand schickt das Backend einen vollständigen `LibrarySnapshot` mit allen Dateien, Spuren und Vorschlägen.
   - Eine Analyse von N Dateien schickt N Snapshots wachsender Größe, zusammen etwa N²/2 Einträge.
   - Jedes Event wertet die Webview als JavaScript-Skript auf ihrem Haupt-Thread aus.
2. **Evidenz:**
   - **Snapshot je Datei:** `analyze_with_subtitles` ruft je gespeichertem Ergebnis `library.snapshot()` (Klon aller Dateien) und `on_done(snapshot, …)` auf `[VERIFIED core/src/analysis.rs:126-140, library/mod.rs:427-433]`; der Analyse-Job reicht das an `notify` weiter `[VERIFIED analysis.rs:237-238]`. Remux, Quick-Edit und TMDB-Lookup haben denselben `library_notifier` `[VERIFIED src-tauri/src/lib.rs:1112-1126]`.
   - **Zustellung per `eval`:** Tauri 2.12.7 stellt Events als Skript `(function () { … fn({event, payload: <JSON>}, …) })()` per `webview.eval` zu `[VERIFIED tauri-2.12.7/src/event/mod.rs:194-205, webview/mod.rs:2230-2231]`.
   - **Kosten je Event:** gemessen rund 15 ms je MB (Tabelle oben); das ist etwa 7× so teuer wie `JSON.parse` derselben Daten `[VERIFIED: Node 24]`.
   - **Summe einer Analyse** `[INFERRED: Σ k·7 kB·15,2 ms/MB für k = 1…N]`: 100 Dateien ≈ 0,5 s, 250 ≈ 3,3 s, **500 ≈ 13 s**, 1000 ≈ 53 s reine Auswertezeit im Haupt-Thread.
   - **Vergleich mit der Analysedauer:** Die Analyse selbst braucht mit 4 Workern ≈ 14 ms je Datei `[VERIFIED: 400 ms / 29 Fixtures]`, für 500 Dateien also wenige Sekunden. Die Webview wäre damit länger beschäftigt, als die Analyse dauert; die Events stauen sich und die Oberfläche reagiert kaum `[INFERRED]`.
   - **Dazu kommen nicht gemessene Kosten** `[UNKNOWN]`: der React-Render (siehe P2-b) und WebKitGTK unter Linux, das in D14 bei der Tabelle rund 14× langsamer war als WebView2 (55 ms statt 4 ms).
   - **Echte Dateien sind größer:** Die Fixtures haben im Median 5 Spuren. Echte Dateien mit 15–30 Spuren ergeben 15–30 kB je Eintrag; das verdoppelt bis vervierfacht alle Werte `[INFERRED: ~1 kB je Spur]`.
3. **Ursache:** Das Modell „Backend schickt den ganzen Stand“ (Architekturregel: Backend besitzt den Zustand) ist bei kleinen Listen richtig und einfach. Es skaliert aber mit Länge × Häufigkeit. Hinzu kommt der langsame Zustellweg (`eval` statt `JSON.parse`).
4. **Lösung** (in dieser Reihenfolge, jeweils erst nach der Messung im Fenster):
   - **a) Bündeln** in der App-Schicht: Statt bei jedem Aufruf zu senden, setzt `library_notifier` nur ein „geändert“-Flag. Ein einziger Sende-Thread holt höchstens alle ~150 ms den **dann aktuellen** Snapshot unter dem Lock und sendet ihn. Am Ende kommt der letzte Stand immer an. Das behebt auch den Nebenbefund N1 (Reihenfolge).
   - **b) Teil-Events**, falls Listen über ~300 Dateien üblich sind: `LibraryFilesChanged { files }` nur mit den geänderten Einträgen. Der volle Snapshot bleibt für strukturelle Änderungen (Hinzufügen, Entfernen, Regeln); das Frontend ersetzt Einträge nach Pfad.
   - **Nicht empfohlen als erster Schritt:**
     - Umstieg auf Tauri-`Channel`s: ab 8 kB per `fetch` + `JSON.parse` `[VERIFIED tauri-2.12.7/src/ipc/channel.rs:34-36, 293-318]`, aber neben `tauri-specta`-Events ein zweiter Weg.
     - Kürzere Einträge, z. B. `reason: null` und `manual: false` weglassen: macht die TS-Typen optional, bringt nur einen konstanten Faktor.
5. **Erwarteter Gewinn** `[INFERRED]`:
   - a) Die Zahl der Events ist durch die Dauer begrenzt statt durch N: 500 Dateien in ~7 s ≈ 50 Events statt 500. Die Summe sinkt von ~13 s auf ~1,5–2,5 s. Ein einzelnes Event kostet bei 500 Dateien aber weiter ~53 ms.
   - b) Ein Event kostet unabhängig von der Listenlänge ~0,1 ms (7 kB).
6. **Aufwand:** a) klein (eine Struktur mit Flag und Sende-Thread in `src-tauri`, `core` unverändert); b) mittel (Backend muss die geänderten Pfade nennen, `use-library.ts` muss zusammenführen, plus Tests).
7. **Risiko:**
   - a) gering: Die Oberfläche sieht Zwischenstände bis zu ~150 ms später; Tests prüfen den Endstand.
   - b) mittel: Zwei Event-Arten müssen konsistent bleiben (Reihenfolge, Teil-Event für eine inzwischen entfernte Datei).
8. **Nebenwirkungen:**
   - a) Der Messwert „Analysis: … ms“ in der Fußzeile kann bis zu ~150 ms später enden.
   - b) Die Objekte unveränderter Dateien behalten ihre Identität; erst dadurch würde `React.memo` für Zeilen und Tabelle überhaupt wirken (siehe P2-b).

**Prüfung vor der Umsetzung:**
- **Aufbau:** Ordner mit ~300 Kopien bzw. Hardlinks einer Fixture hinzufügen, unter Windows und WSL.
- **Messen:**
  - Fußzeile „Analysis“;
  - ob die Dateiliste während der Analyse scrollt und Klicks annimmt;
  - optional DevTools › Performance in `npm run tauri dev`.
- **Bewertung:** Bleibt die Oberfläche bedienbar, gilt P2 statt P1.

### P2-a – Die Job-Historie wächst unbegrenzt; jeder Fortschrittsschritt liest und sendet alle Jobs · theoretisch heute, wahrscheinlich nach langer Nutzung · P2

1. **Problem:** Jeder Fortschrittsschritt eines Jobs liest **alle** Jobs aus SQLite und sendet sie als `JobsChanged`, ebenfalls per `eval`. Erledigte Jobs werden nie gelöscht.
2. **Evidenz:**
   - **Je Schritt alles lesen und senden:** `JobContext::progress` schreibt in die Datenbank und ruft `publish()` auf; das führt `SELECT … FROM jobs ORDER BY id DESC` ohne Grenze aus und sendet das Ergebnis `[VERIFIED core/src/jobs.rs:189-199, 406-425]`.
   - **Nie gelöscht:** In `core` und `src-tauri` gibt es kein `DELETE FROM jobs` `[VERIFIED grep]`.
   - **Wachstum:** Remux und Quick-Edit legen einen Job je Datei an `[VERIFIED remux.rs:474-500, quick_edit.rs:259-286]`. Ein Remux meldet bis zu ~100 Schritte je Datei (Prozent aus `mkvmerge`), eine Analyse einen je Datei.
   - **Heute:** 24 Jobs in der Entwicklungsdatenbank, kein messbares Problem `[VERIFIED]`.
3. **Ursache:** Der Snapshot ist „alle Jobs“, gedacht für eine kurze Liste. Ein Aufräumen gibt es nicht.
4. **Lösung:** Beim Start erledigte Jobs löschen, die älter als z. B. 30 Tage sind oder über die letzten 200 hinausgehen; laufende, wartende und fehlgeschlagene behalten.
5. **Gewinn** `[INFERRED: ~200 Byte JSON je Job, 15 ms/MB]`: Bei 10 000 Jobs (≈ 2 MB je Event) spart das je Fortschrittsschritt ~30 ms Auswertung plus das Lesen von 10 000 Zeilen. Heute kein Gewinn.
6. **Aufwand:** klein (eine Abfrage beim Start, ein Test).
7. **Risiko:** gering. Zu prüfen ist, ob die Oberfläche alte Jobs braucht: „Done“ kommt aus `LibraryFile.remuxed`, nicht aus dem Job. `remuxOf` und `latestRemuxJobs` nutzen nur den jüngsten Job je Datei `[VERIFIED src/lib/remux-jobs.ts]`.
8. **Nebenwirkungen:** Alte Fehlermeldungen verschwinden nach der Frist aus der Tools-Ansicht.

### P2-b – Jedes Event rendert App, ganze Dateiliste und offene Spurtabelle neu · wahrscheinlich · P2 (nur zusammen mit P1 behandeln)

1. **Problem:** Jedes `LibraryChanged` und jedes `JobsChanged` rendert `App` neu, mit allen Zeilen der Dateiliste und der Spurtabelle der offenen Datei. Das gilt auch, wenn sich an der offenen Datei nichts geändert hat.
2. **Evidenz:**
   - `apply` übernimmt den Snapshot als neues Objekt `[VERIFIED use-library.ts:85]`.
   - Gruppieren und Filtern hängen per `useMemo` an `files` und laufen damit bei jedem Snapshot neu `[VERIFIED file-list.tsx:82-91]`.
   - Die Dateiliste ist nicht virtualisiert `[VERIFIED]`.
   - Die Spurtabelle mit 251 Zeilen brauchte in D14 4 ms (Windows) bzw. 55 ms (WSLg) bis zur Anzeige; heute ist sie größer (964 Zeilen Code) und nicht neu gemessen `[UNKNOWN]`.
   - Während eines Remux kommen bis zu ~100 `JobsChanged` je Datei.
3. **Ursache:** Jeder Snapshot wird frisch deserialisiert, dadurch sind alle Objekte neu. `React.memo` würde deshalb **nichts** sparen: Die flache Prüfung schlägt immer fehl.
4. **Lösung:** Keine Memoization allein. Erst wenn P1-b die Identität unveränderter Einträge erhält, lohnt `memo` für `FileLine` und `TrackTable`. Virtualisierung der Dateiliste nur, wenn die Messung zu P1 nach dem Bündeln noch Render-Zeit über ~16 ms je Event zeigt.
5. **Gewinn:** `[UNKNOWN]` bis zur Messung.
6. **Aufwand:** klein nach P1-b; Virtualisierung mittel (Tastaturbedienung, Gruppen, Mehrfachauswahl).
7. **Risiko:** Virtualisierung berührt Tastatur und Fokus (ta_01/ta_04).
8. **Nebenwirkungen:** keine ohne Umsetzung.

### P3-a – SQLite schreibt mit Rollback-Journal und vollem `fsync` · nachgewiesen, aber klein · P3

1. **Problem:** Jeder gespeicherte Analyse-Schritt und jede Änderung von Hand ist eine eigene Transaktion mit Journal `delete` und `synchronous=FULL`.
2. **Evidenz:**
   - `db.rs` setzt nur `busy_timeout` und `foreign_keys`, kein WAL `[VERIFIED core/src/db.rs:72-74]`; `PRAGMA journal_mode` liefert `delete` `[VERIFIED]`.
   - 3,9 ms je Commit `[VERIFIED perf-probe]`.
   - Mit gespeicherter Liste dauert die Analyse der Fixtures 425–530 statt 394–414 ms, also +1–4 ms je Datei `[VERIFIED]`. Das läuft auf Worker-Threads, aber unter dem Library-Lock; ein Command wartet höchstens einige ms `[INFERRED]`.
3. **Ursache:** SQLite-Voreinstellung.
4. **Lösung (nur bei Bedarf):** `journal_mode=WAL` mit `synchronous=NORMAL`.
5. **Gewinn:** ~3 ms je Datei; neben den ~55 ms für `mkvmerge` je Datei und Worker kaum spürbar.
6. **Aufwand:** klein.
7. **Risiko:** WAL braucht `-wal`/`-shm`-Dateien neben der Datenbank und funktioniert nicht auf Netzlaufwerken. Für eine portable App, die auch von einem solchen Ort laufen kann, ist das ein echtes Risiko.
8. **Empfehlung:** nicht umsetzen, solange keine Messung Bedarf zeigt.

### P3-b – Beim Start eine Dateiprüfung je Eintrag, bevor das Fenster erscheint · Hypothese · P3

1. **Problem:** `Library::load` ruft für jeden gespeicherten Eintrag `std::fs::metadata` auf, nacheinander, im `setup`. Das Fenster ist bis dahin versteckt `[VERIFIED library/load.rs:143, library/mod.rs:342-353, lib.rs setup]`.
2. **Evidenz:** Auf lokaler Platte vernachlässigbar `[INFERRED]`. Liegen die Dateien auf einem nicht erreichbaren Netzlaufwerk oder einer schlafenden Platte, kann jeder Aufruf blockieren, und das Fenster erscheint entsprechend spät `[HYPOTHESIS]`.
   - **Prüfweg:** Eine Datei von einer Netzfreigabe hinzufügen, die Freigabe trennen, Muxo starten und die Zeit bis zum Fenster messen.
3. **Lösung (nur wenn bestätigt):** Fenster zuerst zeigen und die Prüfung im Hintergrund nachholen. Der Zustand „wird geprüft“ fehlt heute.
4. **Aufwand:** mittel. **Risiko:** mittel (Startablauf, Jobs von vorher).

### Beobachtung – `ffprobe` liest die ganze Datei, wenn Untertitelzählungen fehlen · inhärent

- `ffprobe -count_packets` läuft nur, wenn `mkvmerge` für eine Untertitelspur keine Zählung liefert `[VERIFIED core/src/ffprobe.rs:39-59, 105-109]`. Es demultiplext dann die ganze Datei.
- Bei großen Dateien auf langsamer Platte dauert das Minuten. Das Zeitlimit von 10 Minuten reicht dafür `[VERIFIED ffprobe.rs:16]`; die Analyse läuft im Job mit Fortschritt und Abbruch.
- Wie oft echte Dateien keine Zählung mitbringen, ist `[UNKNOWN]`. Keine Empfehlung, weil die Zählung fachlich gebraucht wird (Forced-Erkennung).

### Nebenbefund N1 (kein Performance-Thema) – Snapshots können in vertauschter Reihenfolge ankommen · Hypothese

- **Code-Struktur:** Ein Analyse-Worker baut seinen Snapshot unter dem Lock, sendet ihn aber erst nach dem Entsperren `[VERIFIED analysis.rs:126-140]`. Ein zweiter Worker (oder ein Command wie `edit_track`) kann dazwischen sperren, einen neueren Snapshot bauen und ihn **vorher** senden.
- **Fehlerszenario:**
  - **Ausgangslage:** zwei Worker, die letzten zwei Dateien.
  - **Ablauf:** Worker A baut S1 und entsperrt; Worker B baut S2 (mit beiden Ergebnissen) und sendet; dann sendet A den älteren S1.
  - **Ergebnis:** Die Oberfläche zeigt die Datei von B weiter als „nicht analysiert“. Der Job schickt am Ende keinen abschließenden Snapshot `[VERIFIED analysis.rs:229-248]`, deshalb bleibt das so, bis ein anderes Ereignis die Liste schickt.
- **Status:** nicht beobachtet; das Zeitfenster ist klein (Serialisieren einiger ms).
- **Prüfweg:** Test mit zwei Workern und künstlicher Verzögerung zwischen Snapshot und Senden.
- **Behebung:** durch P1-a mit (ein Sende-Thread holt den Stand zum Sendezeitpunkt). Ohne P1-a ginge auch ein abschließender Snapshot am Job-Ende.

## Ohne Befund

- **Ladezeit, TTFB, FCP, LCP, CLS:**
  - Das Bundle kommt lokal über Tauris Protokoll, ohne Netzwerk. 126 kB gzip in einem Chunk sind für eine App mit einer Ansicht angemessen; Code-Splitting brächte nichts.
  - Das Fenster startet versteckt und erscheint erst nach `setup` mit dem zuletzt genutzten Theme `[VERIFIED lib.rs, main.tsx]`: kein weißes Aufblitzen, keine Layout-Verschiebung durch nachladende Ressourcen.
- **Dependencies:** 8 Laufzeitpakete, alle genutzt (ta_06). lucide wird über benannte Imports eingebunden und per Tree Shaking gekürzt.
- **Ressourcen:** keine Bilder und keine Web-Fonts (`index.css` lädt nur Tailwind); keine Source Maps im Build (Vite-Voreinstellung).
- **Timer und Listener:** kein `setInterval` und kein Polling `[VERIFIED grep]`; nur kurze `setTimeout` (Kopieren, Löschbestätigung, Toasts). Event-Listener für `libraryChanged` und `jobsChanged` werden beim Unmount abgemeldet `[VERIFIED use-library.ts:92-123, use-jobs.ts]`.
- **Netzwerk (TMDB):**
  - jede Serie nur einmal angefragt `[VERIFIED library/tmdb.rs:8-17]`;
  - Antworten in `tmdb_cache` zwischengespeichert, Limit 10 Anfragen je Sekunde, einstellbar `[VERIFIED tmdb.rs:40-98]`;
  - keine doppelten oder unnötigen Requests gefunden.
- **Datenbank:**
  - Alle Abfragen laufen über Primärschlüssel (`path`, `series_key`, `id`, `(kind, title, year)`) oder lesen bewusst ganze kleine Tabellen; kein N+1, keine fehlenden Indizes für vorhandene Abfragen `[VERIFIED Schemas]`.
  - Einzige Ausnahme ist die unbegrenzte `jobs`-Abfrage (P2-a).
- **Build:** Release-Profil mit `lto = true`, `codegen-units = 1`, `opt-level = 3`, `strip = true` `[VERIFIED Cargo.toml]`.
- **Parallelität:** Die Analyse läuft mit bis zu 4 Workern (begrenzt auf die Kernzahl), Remux und Quick-Edit nacheinander im Job-Worker. Das ist angemessen, weil beide I/O-gebunden sind.
- **Mobile:** nicht relevant (keine Mobile-Version laut Brief). Schwächere Hardware und Linux verstärken P1 und P2-b; Messung siehe P1.

## Priorisierung

| Prio | Befund | Art |
|---|---|---|
| P1 | Ganze Dateiliste je Änderung per `eval`, quadratisch bei der Analyse | wahrscheinlich |
| P2 | Job-Historie unbegrenzt, je Fortschritt komplett gelesen und gesendet | theoretisch heute |
| P2 | Render von App, Liste und Tabelle bei jedem Event | wahrscheinlich, Teil von P1 |
| P3 | SQLite ohne WAL | nachgewiesen, klein |
| P3 | Dateiprüfung beim Start vor dem Fenster | Hypothese |
| – | N1: Snapshots in vertauschter Reihenfolge (Korrektheit) | Hypothese |

## Nutzen und Aufwand

- **Hoher Nutzen, geringer Aufwand:**
  - P1-a, Snapshots bündeln mit einem Sende-Thread (behebt auch N1);
  - vorher die Messung im Fenster mit ~300 Dateien.
- **Hoher Nutzen, hoher Aufwand:**
  - P1-b, Teil-Events mit Zusammenführen im Frontend; danach `memo` für Zeilen und Tabelle (P2-b). Nur wenn Listen über ~300 Dateien üblich sind.
- **Geringer Nutzen, geringer Aufwand:**
  - P2-a, Job-Historie beim Start kürzen (wird mit der Zeit wichtiger);
  - P3-a, WAL (wegen Netzlaufwerken nicht empfohlen).
- **Geringer Nutzen, hoher Aufwand:**
  - Umstieg der Events auf `Channel`s;
  - Virtualisierung der Dateiliste ohne Messung;
  - Fenster vor der Dateiprüfung zeigen (P3-b, ohne Bestätigung).

## Empfehlung

1. Messung im Fenster wie unter P1 beschrieben (Nutzer, ~10 Minuten).
2. Bestätigt sie das Problem: Folgeplan für P1-a (klein, behebt auch N1) und P2-a (klein).
3. P1-b und P2-b nur, wenn nach P1-a einzelne Events bei realistischen Listen noch spürbar sind.

## Nachtrag 2026-11-23: Messung im Fenster und Umsetzung

- **Messung** (Nutzer, Windows): 420 Dateien aus `_111movies` hinzugefügt, zu 31 schon gelisteten; zusammen 451 Dateien mit 3436 Spuren.
  - Analysiert wurden nur die 420 neuen; Job 25 hat genau diese Pfade `[VERIFIED: params von Job 25]`. Die 31 schon gelisteten waren nach früheren Analyse-Jobs vermutlich die 30 Dateien aus `tests/fixtures/` (darunter `many-tracks.mkv` mit 251 Spuren) und eine echte Datei `[INFERRED: params der Jobs 3–21; die Einträge sind inzwischen entfernt]`. Sie machten jeden Snapshot von Anfang an um rund 0,5 MB größer.
  - Fußzeile „Analysis“: 16 330 ms vom Hinzufügen bis zum Endstand in der Oberfläche; „Table shown after“: 30 ms `[VERIFIED: Bildschirmfoto]`.
  - Analyse-Job 25 im Backend: 12,2 s (23:20:27,37 bis 23:20:39,59) `[VERIFIED: Tabelle jobs, muxo.log]`.
  - Die Oberfläche lag am Ende also bis zu 4,1 s hinter dem Backend; darin steckt auch die nicht gemessene Zeit vor dem Jobstart (Suchen, Eintragen) `[INFERRED]`.
  - Mit ~9 kB je neuem Eintrag (geschätzt) und ~0,5 MB für die schon gelisteten Dateien ergibt die Rechnung aus P1 rund 15 s Auswertung im Haupt-Thread, also eine fast durchgehende Auslastung über die ganze Analyse `[INFERRED]`. Ob die Liste bedienbar blieb, ist nicht festgehalten `[UNKNOWN]`.
  - Das Backend brauchte 29 ms je analysierter Datei (12,2 s / 420) statt 14 ms bei den Fixtures. Ob das am Senden je Datei auf den Worker-Threads liegt oder an größeren Dateien, ist offen `[HYPOTHESIS]`; prüfbar mit derselben Messung nach P1-a.
- **Umgesetzt** (D36):
  - P1-a: `LibraryChanged` gebündelt über `core/src/coalesce.rs`; behebt auch N1.
  - P2-a: alte Jobs beim Start löschen. Abweichend von der Lösung oben nicht nach Alter, sondern nur nach Anzahl (neueste 200), und ein fehlgeschlagener oder unterbrochener Job bleibt, solange er der neueste seiner Datei ist. Grund: Die Oberfläche nimmt den neuesten Job einer Datei als ihren Zustand.
- **Messung nach P1-a** (Nutzer, Windows, dieselben 420 Dateien aus `_111movies`, diesmal ohne weitere Dateien in der Liste: 420 Dateien, 3010 Spuren; Job 34 hat dieselben Pfade wie Job 25 `[VERIFIED: params]`):
  - Fußzeile „Analysis“: 6862 ms; „Table shown after“: 52 ms `[VERIFIED: Bildschirmfoto]`.
  - Analyse-Job 34: 6,66 s (23:36:18,63 bis 23:36:25,29) `[VERIFIED: muxo.log]`.
  - Rückstand der Oberfläche am Ende: höchstens 0,2 s statt bis zu 4,1 s `[VERIFIED: Differenz der beiden Werte]`.
  - Je analysierter Datei: Fußzeile 16,3 ms statt 38,9 ms, Backend 15,9 ms statt 29,0 ms `[VERIFIED: Rechnung aus den Werten oben]`.
  - Dass auch das Backend schneller wurde, passt zur Hypothese oben (Senden auf den Worker-Threads). Zwei Störgrößen sind nicht davon getrennt `[INFERRED]`: Im ersten Lauf waren die Snapshots durch die 31 schon gelisteten Dateien größer, und beim zweiten Lauf lagen die Dateien womöglich schon im Cache des Systems.
  - Bedienbarkeit während der Analyse ist nicht festgehalten `[UNKNOWN]`.
- **Ergebnis:** P1 ist für Listen dieser Größe behoben. P1-b und P2-b nur, wenn deutlich größere Listen oder Linux (WebKitGTK) noch Bedarf zeigen.
