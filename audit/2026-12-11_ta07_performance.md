# Audit ta_07 – Performance (Wiederholung)

*2026-12-11 · Stand: Commit `635a1fb` (v0.10.1) · Prompt: `tiefenanalyse/ta_07_Performance.md` · Vorgänger: `audit/2026-11-22_ta07_performance.md`*

## Grundlage und Grenzen

- **Schwerpunkt:** was seit dem 22.11. dazukam (Aktivitätszentrum D193, Audio-Sync D141 ff., vier Online-Untertiteldienste D72/D190 ff., Mehrfachauswahl, Serien nach Ordner) und der Stand der offenen Punkte aus Issue #24.
- **Untersucht:** Event-Weg Backend → Oberfläche (`src-tauri/src/lib.rs`, `core/src/jobs.rs`, `core/src/analysis.rs`, `core/src/library/`), die Job-Arten mit `context.progress`, `src/App.tsx` mit den dauerhaft eingehängten Tabs, `src/hooks/use-jobs.ts`, `use-work.ts`, `src/lib/activity-center.ts`, Timer und Listener, die vier Dienste (Cache, parallele Suche), Audio-Sync (Wellenform, Abspiel-Events), Build.
- **Messungen** (Cloud-Container, Linux, 4 Kerne, Intel Xeon, ext4; **nicht** der Windows-Rechner des Nutzers, nicht WebKitGTK):
  - `vite build` mit Source Map, Zuordnung der Bytes zu Modulen über `@jridgewell/trace-mapping`; Kompilierzeit des Bundles in Node 22 (`vm.Script`, V8).
  - Messprogramm `perf-probe` außerhalb des Repos (Release, `Cargo.lock` des Projekts) gegen `muxo_core` mit den 35 Fixtures aus `tests/fixtures/`, für 250/500/1000 Dateien als Symlinks auf diese Fixtures; MKVToolNix (mkvmerge v82.0) und ffprobe aus Ubuntu-Paketen.
  - **A/B-Vergleich:** dieselbe Messung gegen eine Kopie von `core` außerhalb des Repos, in der `analyze_with_subtitles` nach dem Speichern keinen Snapshot baut (`git archive` nach `/tmp`, eine Stelle geändert). Im Repo wurde nichts geändert.
  - `perf-probe-job`: die Analyse als echter Job (`JobManager`, SQLite-Datei auf ext4), mit 0 bzw. 200 älteren Jobs; gezählt werden `JobsChanged`-Snapshots und ihre JSON-Größe.
- **Nicht gemessen** `[UNKNOWN]`: React-Renderzeit im Fenster (kein laufendes Tauri-Fenster im Container), Windows-Laufwerk F:, WebKitGTK unter WSLg. Messanleitung jeweils beim Befund.
- Kennzeichnung wie in AGENTS.md (`[VERIFIED]`, `[INFERRED]`, `[HYPOTHESIS]`, `[UNKNOWN]`). Keine Codeänderung durch dieses Audit.

## Gesamturteil

Die Maßnahmen vom 23.11. (D36: `LibraryChanged` gebündelt, Job-Historie auf 200 gekürzt) sind vorhanden und wirken `[VERIFIED lib.rs:697-711, jobs.rs:67, 725-750]`. Seitdem sind zwei Muster dazugekommen bzw. geblieben, die mit der Länge der Dateiliste wachsen:

1. **Jeder Analyse-Worker baut nach jeder Datei einen vollständigen Snapshot unter dem Lock, der dann weggeworfen wird.** Nachgewiesen: Bei 1000 Dateien dauert die Analyse dadurch 36 % länger (9,7 s statt 7,1 s), bei 500 Dateien 16 %. Kleiner Fix.
2. **`JobsChanged` ist nicht gebündelt.** Die Analyse schickt je Datei ein Event mit allen Jobs (bis ~48 kB), und jedes Event rendert die ganze App neu, inzwischen mit vier dauerhaft eingehängten Tabs. Wahrscheinlich die heutige Hauptlast im Fenster während großer Analysen; die Renderzeit ist nicht gemessen.

Kein P0. Das Bundle hat sich verdoppelt (1,15 MB), kostet aber gemessen nur ~17 ms Kompilierzeit; Code-Splitting bringt hier keinen messbaren Nutzen.

## Kennzahlen

| Messgröße | 22.11. | heute | Quelle |
|---|---|---|---|
| JS-Bundle | 439,8 kB (125,7 kB gzip) | **1153,1 kB (330,0 kB gzip)**, ein Chunk, 2443 Module | `vite build` |
| CSS-Bundle | 38,7 kB | 76,0 kB (14,7 kB gzip) | `vite build` |
| Kompilieren des Bundles in V8 | – | 17,1 ms Median (7 Läufe) | Node 22, `vm.Script` |
| npm-Laufzeitpakete | 8 | 12 (dazu 4 Radix-Pakete) | `package.json` |
| Snapshot-JSON je Datei (Fixture-Mischung mit `many-tracks.mkv`) | ~16 kB | 19 kB | perf-probe |
| Snapshot-JSON je Datei (ohne `many-tracks.mkv`) | ~7 kB | 7,3 kB | perf-probe `--no-many` |
| JSON eines Jobs | ~200 B (geschätzt) | 372 B (realistischer Remux-Job) | perf-probe |

Analyse mit 4 Workern, im Speicher (Fixture-Mischung, je 2 Läufe):

| Dateien | heute | ohne Snapshot je Datei (A/B) | Mehrzeit | `snapshot()` bei voller Liste | JSON bei voller Liste |
|---|---|---|---|---|---|
| 35 | 275–318 ms | 257–269 ms | – (Rauschen) | 0,38 ms | 668 kB |
| 250 | 1968–1978 ms | 1831–1833 ms | +7 % | 2,66 ms | 4,7 MB |
| 500 | 4176–4204 ms | 3603–3622 ms | **+16 %** | 5,29 ms | 9,4 MB |
| 1000 | 9661–9752 ms | 7096–7175 ms | **+36 %** | 11,69 ms | 19,2 MB |

Je Datei: heute 7,9 → 9,8 ms (wächst mit N), ohne Snapshot konstant 7,1–7,3 ms `[VERIFIED]`.

Analyse als Job mit SQLite (`perf-probe-job`):

| Dateien | 0 ältere Jobs | 200 ältere Jobs | `JobsChanged`-Events | JSON aller Events (200 ältere Jobs) |
|---|---|---|---|---|
| 250 | 2141 ms | 2163 ms | 254 | 12,1 MB |
| 500 | 4655 ms | 4661 ms | 504 | 24,0 MB |
| 1000 | 10 574 ms | 10 933 ms | 1004 | 47,8 MB |

## Befunde

Einordnung je Befund: **nachgewiesen** (gemessen), **wahrscheinlich** (Ursache belegt, Wirkung im Fenster nicht gemessen), **theoretisch**, **Best Practice**.

### P1 – `JobsChanged` je Analyse-Schritt, ungebündelt, und jedes Event rendert die ganze App mit allen Tabs · wahrscheinlich · P1 (nach Messung)

1. **Problem:** Während einer Analyse kommt je analysierter Datei ein `JobsChanged` mit **allen** Jobs (bis zu 200 alte plus die neuen). Jedes rendert `App` neu, und damit Dateiliste, Spurtabelle bzw. Gruppenansicht, `SubtitlesView`, `OnlineSubtitlesTab`, `AudioSyncTab`, Aktivitätszentrum. Bei 1000 Dateien in ~10 s sind das ~100 Renders der ganzen App je Sekunde.
2. **Evidenz:**
   - **Ein Event je Datei:** Der Analyse-Job ruft je fertiger Datei `context.progress` auf `[VERIFIED core/src/analysis.rs:243-265]`; `progress` schreibt die Datenbank und ruft `publish()` `[VERIFIED jobs.rs:279-289]`, das alle Jobs liest und sendet `[VERIFIED jobs.rs:646-667]`. In der App geht das direkt als `JobsChanged(snapshot).emit` raus, ohne `Coalescer` `[VERIFIED src-tauri/src/lib.rs:509-515]` (anders als `LibraryChanged` und `WorkChanged`, die gebündelt sind `[VERIFIED lib.rs:697-711, 744-768]`).
   - **Gemessen:** 1004 Events bei 1000 Dateien; mit 200 älteren Jobs 47,8 MB JSON insgesamt, bis 201 Jobs je Event `[VERIFIED perf-probe-job]`. Bei 15,2 ms/MB für die Auswertung per `eval` (Messung vom 22.11.; Tauri 2.13.0 stellt weiter per `eval` zu `[VERIFIED tauri-2.13.0/src/webview/mod.rs:2385-2386, event/mod.rs:194-236]`) sind das ~0,7 s reine Auswertung, verteilt auf die Analyse `[INFERRED]`. Das allein ist tragbar.
   - **Der Render ist der teure Teil:** `useJobs` setzt bei jedem Event neuen State in `App` `[VERIFIED use-jobs.ts:23-31, App.tsx:209]`. Es gibt kein `React.memo` im ganzen Frontend und keinen React Compiler im Build `[VERIFIED grep "memo(" src; kein babel-plugin-react-compiler in package.json; memo_cache_sentinel nur in react-dom]`. Die Tabs „Subtitles“, „Online“ und „Audio sync“ und die Dateiliste sind dauerhaft eingehängt und nur versteckt `[VERIFIED App.tsx:794-796, 919-966; D71, D108, D142]`, rendern also bei jedem Event mit.
   - **Nicht memoisierte Ableitungen im Render von `App`:** `runningEntries`, `needsYouEntries` (vier Durchläufe über alle Dateien), `finishedTodayEntries` (je erfolgreichem Job heute ein `files.find`, also bis 200 × N Vergleiche) und `systemStrip` laufen bei jedem Render `[VERIFIED App.tsx:567-597, activity-center.ts:355-361, 381, 431-436]`.
   - **Seit dem 23.11. neu:** Die Messung damals (420 Dateien, Rückstand der Oberfläche 0,2 s) lief, bevor `SubtitlesView`, `OnlineSubtitlesTab`, `AudioSyncTab` und das Aktivitätszentrum bei jedem Event mitrendern `[INFERRED aus den D-Nummern: die Messung gehörte zu D36; D71, D108, D142 und D193 kamen danach]`. Ob die Oberfläche bei 500–1000 Dateien heute mithält, ist `[UNKNOWN]`.
   - **Weitere Quellen ungebündelter `JobsChanged`:** Remux und Merge je Prozent von `mkvmerge`, Tool-Installation je Prozent des Downloads `[VERIFIED tool_install.rs:603-619]`, Sync/Audio-Abgleich nach Fortschritt der Engine. Diese sind langsam (wenige Events je Sekunde) und daher unkritisch `[INFERRED]`. Während eines großen Remux-Stapels wächst die Job-Liste in der Sitzung über 200 hinaus (gekürzt wird nur beim Start `[VERIFIED jobs.rs:344-350]`), ein Event trägt dann z. B. 700 Jobs ≈ 260 kB `[INFERRED: 372 B je Job]`.
3. **Ursache:** D36 hat nur `LibraryChanged` gebündelt; `JobsChanged` blieb „ein Event je Schritt“. Die Tabs wurden später bewusst dauerhaft eingehängt (Zustand bleibt), wodurch jeder App-Render teurer wurde.
4. **Lösung** (in dieser Reihenfolge):
   - **a) `JobsChanged` bündeln** wie `WorkChanged`: Der Notify-Callback von `JobManager::start` legt den neuesten Snapshot ab und ruft `Coalescer::soon()`; der Sende-Thread schickt höchstens alle ~150 ms den dann neuesten Stand. Commands, die eine sofortige Antwort brauchen (z. B. `cancel_job`, `retry_job`), rufen `now()`. Nur in `src-tauri`, `core` unverändert.
   - **b) Nur wenn die Messung nach a) noch Renderzeit über ~16 ms je Event zeigt:** die versteckten Tabs mit React 19.3s `<Activity mode="hidden">` umhüllen (rendert Versteckes mit niedriger Priorität und hält den State) oder `React.memo` für die Tabs mit stabilen Props. Ableitungen des Aktivitätszentrums in `useMemo` an `jobs.jobs`/`files`.
5. **Erwarteter Gewinn** `[INFERRED]`: a) Bei 1000 Dateien in ~10 s höchstens ~67 statt ~1000 App-Renders aus `JobsChanged`, und 48 MB → ~3 MB Event-JSON. b) Renderzeit je Event ohne die versteckten Tabs; Größe `[UNKNOWN]` bis zur Messung.
6. **Aufwand:** a) klein (eine Struktur wie `WorkSender`, zwei Tests); b) mittel.
7. **Risiko:** a) gering bis mittel. Zu prüfen ist jede Stelle, die einen Übergang eines Jobs sehen muss: `useJobFailed`, `newFailures` (D193), `useRecheckAfterInstall`. Ein Job, der in unter 150 ms von `queued` über `running` nach `succeeded` geht, ist danach nur noch im Endzustand sichtbar. Das ist für Logik, die den Endzustand vergleicht, kein Problem; für Logik, die „war gerade running“ erwartet, schon. b) `<Activity>` hängt beim Verstecken die Effekte ab (Listener, z. B. `audioPlayChanged` in `audio-sync-tab.tsx:895`); das ändert Verhalten und braucht eigene Tests.
8. **Nebenwirkungen:** Fortschrittsanzeigen aktualisieren bis zu 150 ms später; Taskleisten-Fortschritt ist schon gebündelt (`WorkChanged`).

**Messung vor der Umsetzung** (Nutzer, ~10 Minuten, Windows und WSL):
- ~500 Dateien hinzufügen (z. B. `_111movies` plus Kopien), mit gefüllter Job-Historie (nach etwas Nutzung).
- In `npm run tauri dev` DevTools › Performance während der Analyse aufzeichnen: Dauer der React-Commits bei `jobsChanged`; dazu: scrollt die Liste, nimmt sie Klicks an?
- Fußzeile „Analysis“ gegen Backend-Zeit aus `muxo.log` wie am 23.11.
- **Bewertung:** Bleibt die Liste bedienbar und der Rückstand < 0,5 s, sinkt der Befund auf P2 (a bleibt als kleiner Fix sinnvoll).

### P2-a – Analyse (und TMDB) bauen je Ergebnis einen ganzen Snapshot unter dem Lock, der weggeworfen wird · nachgewiesen · P2

1. **Problem:** Nach jeder analysierten Datei klont der Worker die komplette Liste mit allen Spuren und Vorschlägen und berechnet die `facts` jeder Datei, während er den Library-Lock hält. Die App wirft diesen Snapshot ungelesen weg; der Sende-Thread baut ihn beim Senden ohnehin neu. Die Kosten wachsen quadratisch mit der Länge der Liste.
2. **Evidenz:**
   - **Gebaut unter dem Lock:** `library.snapshot()` im Block mit `library::lock(library)` `[VERIFIED analysis.rs:143-163]`; `snapshot()` klont jede Datei und berechnet `facts()` `[VERIFIED library/mod.rs:508-525]`.
   - **Weggeworfen:** `library_notifier` ignoriert das Argument und ruft nur `sender.soon()` `[VERIFIED lib.rs:614-619]`; der Sende-Thread holt den Stand selbst `[VERIFIED lib.rs:701-707]`. Issue #24 nennt das bereits.
   - **Gemessen (A/B):** 1000 Dateien 9,66–9,75 s statt 7,10–7,18 s (+36 %), 500 Dateien +16 %, 250 Dateien +7 %; ohne Snapshot bleibt die Zeit je Datei bei ~7,2 ms konstant `[VERIFIED perf-probe vs. perf-probe-ab, je 2 Läufe]`.
   - **Dieselbe Form an weiteren Stellen:** `tmdb.rs:950, 985` (je TMDB-Antwort), `remux.rs:756`, `quick_edit.rs:257`, `extract.rs:403`, `subtitle_process.rs:431/456/471`, `sync.rs:1800`, `audio_merge.rs:1127` `[VERIFIED grep]`. Außer TMDB passiert das einmal je Job und ist harmlos; die TMDB-Suche über viele Filme hat dieselbe Form wie die Analyse, ist aber durch 10 Anfragen/s begrenzt `[INFERRED]`.
   - **Folge für die Bedienung:** Solange ein Worker den Lock hält, warten Commands wie `edit_track` oder `library_snapshot`; bei 1000 Dateien ~12 ms je Datei, die Worker sperren sich gegenseitig `[INFERRED: snapshot() 11,69 ms bei 1000 Dateien]`.
   - **Echte Dateien:** Die Fixture-Mischung hat 19 kB JSON je Datei (durch `many-tracks.mkv` mit 251 Spuren); ohne sie 7,3 kB. Echte Dateien mit 10–30 Spuren liegen dazwischen, der Effekt also zwischen ~1,6 s und ~5,8 s Lock-Zeit bei 1000 Dateien `[INFERRED: Spalte „est. lock time“ beider Läufe]`.
3. **Ursache:** Die Callback-Signatur `on_done(LibrarySnapshot, …)` bzw. `Notify = Fn(LibrarySnapshot)` stammt aus der Zeit vor D36. Seit D36 braucht niemand mehr den Inhalt.
4. **Lösung:** Der Notify-Callback der Job-Arten nimmt keinen Snapshot mehr (`Arc<dyn Fn() + Send + Sync>`), `analyze_with_subtitles` ruft `on_done(done, total)`. Tests, die den Snapshot im Callback prüfen, lesen ihn stattdessen danach aus der Library.
5. **Gewinn:** 1000 Dateien −2,6 s (−27 %), 500 Dateien −0,6 s; der Lock ist je Datei nur noch für das Speichern belegt `[VERIFIED A/B]`.
6. **Aufwand:** klein bis mittel (mechanisch in ~9 Dateien in `core`, `lib.rs`, Tests anpassen).
7. **Risiko:** gering. Der einzige Verbraucher (`library_notifier`) liest den Inhalt nicht. Ohne Job-System (D16) läuft die Analyse mit einem Callback, der ebenfalls nur `sender.soon()` ruft `[VERIFIED lib.rs:665-673]`.
8. **Nebenwirkungen:** keine sichtbaren.

### P2-b – Event-Größe einer Änderung von Hand wächst mit der Liste · nachgewiesen (Größe), Wirkung wahrscheinlich bei > 1000 Dateien · P2 (bestehender P1-b aus dem 22.11.)

1. **Problem:** Eine Änderung von Hand (Spur, Sprache, Regel) schickt sofort den vollen Snapshot (`send_library` → `now()`), also bei 1000 Dateien 7–19 MB `[VERIFIED lib.rs:768-778; perf-probe]`.
2. **Evidenz:** Auswertung per `eval` ~15 ms/MB `[VERIFIED 22.11.]` → ~110–290 ms je Klick bei 1000 Dateien, dazu der Render `[INFERRED]`. Bei 420 echten Dateien (~3,8 MB) ~60 ms `[INFERRED]`.
3. **Ursache, Lösung, Aufwand, Risiko:** unverändert wie P1-b im Audit vom 22.11. (Teil-Events mit den geänderten Einträgen, Zusammenführen in `use-library.ts`). Weiterhin nur, wenn Listen über ~500–1000 Dateien üblich sind oder WebKitGTK zu langsam ist.

### P3-a – Fortschritt schreibt je Analyse-Schritt in SQLite · Hypothese (Windows) · P3

1. **Problem:** Jede analysierte Datei ergibt zwei Schreib-Transaktionen: Ergebnis (`set_result`) und Fortschritt (`UPDATE jobs`) `[VERIFIED analysis.rs:150, jobs.rs:281-286]`, beide mit `journal_mode=delete` und vollem `fsync` (D-Stand vom 22.11., P3-a dort).
2. **Evidenz:** Hier auf ext4 kostet der Job-Weg kaum etwas (10,6 s im Job gegen 9,7 s im Speicher bei 1000 Dateien) `[VERIFIED]`. Auf Windows lag das Backend am 23.11. bei 15,9 ms je Datei, hier bei 7–8 ms; ob das an `fsync` auf F:, an größeren echten Dateien oder an der Hardware liegt, ist offen `[HYPOTHESIS]`. Prüfweg: gleiche 420 Dateien, einmal mit Datenordner auf C: (SSD) und einmal auf F:.
3. **Lösung (nur bei Bedarf):** Fortschritt der Analyse höchstens alle ~100 ms schreiben (das Ergebnis weiter je Datei). Würde zugleich P1 im Backend entlasten. WAL bleibt wegen Netzlaufwerken nicht empfohlen.
4. **Aufwand:** klein. **Risiko:** gering (Fortschritt nach einem Absturz etwas älter).

### P3-b – Bundle 1,15 MB, Vite warnt · Best Practice ohne messbaren Nutzen · P3 (Issue #24)

1. **Problem:** Das Bundle hat sich seit dem 22.11. von 440 kB auf 1153 kB vergrößert; Vite warnt ab 500 kB.
2. **Evidenz:** Größte Anteile: `react-dom` 203 kB, `audio-sync-tab.tsx` 35 kB, `tailwind-merge` 29 kB, `lucide-react` 27 kB, `track-table.tsx` 27 kB, `online-subtitles-tab.tsx` 24 kB, `App.tsx` 21 kB, `subtitles-view.tsx` 21 kB, `waveform-dock.tsx` 19 kB `[VERIFIED Source Map]`. Kompilieren in V8 17 ms `[VERIFIED Node 22]`; Laden lokal über Tauris Protokoll ohne Netzwerk.
3. **Ursache:** Funktionsumfang; keine unnötige Dependency gefunden (alle 12 Laufzeitpakete genutzt).
4. **Lösung:** Kein Code-Splitting. Lazy Loading der Tabs widerspricht D71/D108/D142 (Tabs sind beim Start eingehängt, damit der erste Besuch sofort bereit ist) und spart höchstens wenige ms Kompilierzeit. Empfehlung: `build.chunkSizeWarningLimit` mit Begründung anheben oder die Warnung so stehen lassen; den Bundle-Punkt in Issue #24 schließen.
5. **Gewinn:** keiner messbar. **Aufwand:** trivial. **Risiko:** keins.
6. **Offen:** Die Zeit des **ersten Renders** mit allen eingehängten Tabs ist `[UNKNOWN]`; falls der Start träge wirkt, dort messen (DevTools › Performance beim Start), nicht am Bundle.

### P3-c – Dateiprüfung beim Start vor dem Fenster · Hypothese · P3 (unverändert)

Wie P3-b vom 22.11.: `Library::load` ruft je Eintrag `FileStamp::of` (→ `fs::metadata`), bevor `restore_window` das Fenster zeigt `[VERIFIED library/load.rs:148, lib.rs:1263, 1410]`. Weiter nicht bestätigt; Prüfweg unverändert (Datei von getrennter Netzfreigabe).

## Ohne Befund (neu seit dem 22.11. geprüft)

- **Timer:** `power-countdown.tsx` (250 ms, nur während des Countdowns), `use-activity-center.ts` (60 s für „heute“), `logging-settings.tsx` (2 s, nur mit eingeschaltetem „Auto“ und offener Seite; liest begrenzt `RECENT_LINES`/`RECENT_BYTES`) `[VERIFIED]`. Kein weiteres `setInterval`.
- **Server-Prüfung:** alle 15 s (3 s für 3 min nach einer Änderung), sendet `ServerStatusChanged` nur bei Änderung `[VERIFIED servers/monitor.rs:18-22, 215]`.
- **Audio-Sync:** Abspiel-Position höchstens alle 100 ms, nur bei Änderung, Listener nur im Audio-Tab `[VERIFIED commands/audio.rs:51-56, 214-262; audio-sync-tab.tsx:895]`. Wellenform: Peaks je sichtbarem Ausschnitt mit Verzögerung, ältere Antworten verworfen, Canvas statt DOM `[VERIFIED waveform-dock.tsx:165-197, 1055]`. Decodierter Ton durch einstellbares Limit begrenzt (`DECODED_LIMIT_*`).
- **Online-Dienste:** Jeder der vier Dienste hat einen Antwort-Cache mit Höchstalter und -zahl `[VERIFIED subdl/mod.rs:1238-1295 und Gegenstücke]`; „Alle Dienste“ fragt parallel (`Promise.allSettled`) `[VERIFIED online-subtitles-tab.tsx:176]`; Kontingent-Abfragen nur bei aktivem Tab `[VERIFIED online-subtitles-tab.tsx:358-364]`.
- **Serien nach Ordner, Mehrfachauswahl:** Gruppieren und Filtern linear und in `useMemo` an `files` `[VERIFIED file-list.tsx:153-190, file-groups.ts]`; Auswahl über `Set`.
- **`WorkChanged`:** gebündelt, `useWork` gibt ein stabiles Objekt zurück `[VERIFIED use-work.ts:51]`.
- **TMDB, Datenbank-Abfragen, Release-Profil:** unverändert wie am 22.11. (Cache, Limit, Primärschlüssel, `lto`, `codegen-units = 1`).
- **Mobile:** nicht relevant. Schwächere Hardware und WebKitGTK verstärken P1 und P2-b; die Linux-Messung aus Issue #24 fehlt weiterhin.

## Priorisierung

| Prio | Befund | Art | Bezug Issue #24 |
|---|---|---|---|
| P1 | `JobsChanged` ungebündelt, je Event ganze App mit allen Tabs | wahrscheinlich (Messung nötig) | „JobsChanged still sends all jobs“, P2-b |
| P2 | Snapshot je Analyse-Ergebnis unter dem Lock, weggeworfen | nachgewiesen (+36 % bei 1000 Dateien) | „snapshot under the lock“ |
| P2 | Voller Snapshot je Änderung von Hand | Größe nachgewiesen, Wirkung ab ~1000 Dateien wahrscheinlich | P1-b |
| P3 | Zwei `fsync`-Transaktionen je analysierter Datei | Hypothese (Windows) | – |
| P3 | Bundle 1,15 MB | Best Practice ohne Nutzen | Bundle-Punkt |
| P3 | Dateiprüfung vor dem Fenster | Hypothese | – |

## Nutzen und Aufwand

- **Hoher Nutzen, geringer Aufwand:**
  - P1-a: `JobsChanged` bündeln wie `WorkChanged`;
  - P2-a: Snapshot aus den Notify-Callbacks entfernen (gemessen −27 % Analysezeit bei 1000 Dateien).
- **Hoher Nutzen, hoher Aufwand:**
  - P2-b: Teil-Events (nur bei sehr großen Listen oder langsamem WebKitGTK);
  - P1-b: versteckte Tabs per `<Activity>` oder `memo` (nur nach Messung).
- **Geringer Nutzen, geringer Aufwand:**
  - P3-a: Fortschritt der Analyse drosseln;
  - P3-b: Vite-Warnung begründet anheben, Bundle-Punkt in #24 schließen;
  - Ableitungen des Aktivitätszentrums in `useMemo`.
- **Geringer Nutzen, hoher Aufwand:**
  - Code-Splitting der Tabs;
  - Virtualisierung der Dateiliste ohne Messung;
  - Fenster vor der Dateiprüfung zeigen (P3-c, ohne Bestätigung).

## Empfehlung

1. Ein Folgeplan mit P1-a und P2-a zusammen (beide klein, beide in Rust, gemeinsamer Test mit vielen Dateien). P2-a ist schon nachgewiesen; P1-a ist billig genug, um es ohne vorherige Messung zu machen, die Messung danach zeigt, ob P1-b nötig ist.
2. Danach die Messung im Fenster (Windows und WSL, ~500 Dateien) wie unter P1 beschrieben; das erledigt auch den offenen Punkt „Measure on Linux“ in Issue #24.
3. P2-b, P1-b nur, wenn diese Messung noch spürbare Wartezeiten zeigt. Den Bundle-Punkt in Issue #24 mit Verweis auf dieses Audit schließen.
