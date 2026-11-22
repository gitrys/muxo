# Audit ta_06 – Code und Architektur

*2026-11-22 · Stand: Commit `016764f` · Prompt: `tiefenanalyse/ta_06_Code-Architektur-Audit.md`*

## Grundlage und Grenzen

- Untersucht: `core/src` (Domäne), `src-tauri/src/lib.rs` (App-Schicht), `src/` (Oberfläche), die Abhängigkeiten in `Cargo.toml` und `package.json`. Zahlen stammen aus `wc -l`, `grep` und einfachen Skripten über den Quelltext (Befehle im Verlauf der Sitzung); Funktionslängen sind Näherungen (Abstand zwischen zwei `fn`-Zeilen).
- Kennzeichnung: `[VERIFIED]` im Code nachgesehen, `[INFERRED]` daraus geschlossen.
- Keine Codeänderung durch dieses Audit. Sicherheit (z. B. `"csp": null` in `tauri.conf.json`) und Laufzeit gehören zu ta_08 bzw. ta_07 und sind hier nur vermerkt.

## Gesamturteil

Die Architektur passt zur Größe der App und ist nicht überbaut. Die Pflichtregeln aus AGENTS.md halten:

- `core` kennt Tauri nicht `[VERIFIED: „tauri“ in core/src nur als Teststring in logging.rs]`; die App-Schicht übersetzt Commands in Aufrufe von `core`.
- Typen kommen aus Rust (`tauri-specta`, `src/bindings.ts` erzeugt); jeder Command liefert `Result<_, AppError>`.
- Langlaufendes läuft als Job (Status, Fortschritt, Abbruch, Wiederholen, Neustart); Daten liegen in SQLite mit Migrationen je Tabelle.
- Keine Panics außerhalb von Tests (Clippy-Regeln), kein `unsafe`.
- **Keine ungenutzten Dependencies:** jedes npm-Laufzeitpaket und jedes Crate hat Verwendungen `[VERIFIED]`. **Kein toter Code:** keine öffentliche Funktion in `core` ohne Aufrufer, keine Export-Leiche im Frontend `[VERIFIED: Skripte über alle pub fn / export]`.
- Abstraktionen gibt es nur, wo sie Tests ermöglichen (`TmdbTransport`, `SecretStore`, `JobKind`) – angemessen.

Die Schulden liegen nicht in der Struktur, sondern in **Wiederholung** (Frontend-Hooks, ein doppelter Ablauf im Backend, Job-Namen), in **zwei großen Dateien mit vielen Aufgaben** (`library.rs`, `App.tsx`) und in **Zustand, der an zwei Stellen gehalten wird** (Einstellungen). Nichts davon ist ein Fehler heute; alles macht die nächste Änderung fehleranfälliger.

## Kennzahlen

| Datei | Zeilen | davon Code (ohne Testmodul) | Bemerkung |
|---|---|---|---|
| `core/src/proposal.rs` | 2546 | 1433 | Regel-Engine, eine Domäne |
| `core/src/library.rs` | 1468 | 1468 (Tests in `core/tests`) | 32 öffentliche Methoden |
| `src-tauri/src/lib.rs` | 1421 | 1408 | 52 Commands, Setup, Fenster |
| `src/components/track-table.tsx` | 964 | – | Tabelle mit Unterkomponenten |
| `src/App.tsx` | 797 | – | App, Auswahl-, Datei-Details, 3 Hooks |

Längste Funktionen (Näherung): `Library::load` ~200, `propose_with` ~157, `RuleSet::checked` ~145, `RuleSet::default` ~145 (Daten), `run()` in `lib.rs` ~127 Zeilen.

## Befunde

Einordnung je Befund: **notwendig** (verhindert absehbare Fehler), **sinnvoll** (deutlicher Nutzen, geringes Risiko), **optional** (Nutzen kleiner als Aufwand oder nur bei Bedarf), **Stil** (Geschmack, keine Änderung empfohlen).

### B1 – Doppelter Ablauf „Untertitel-Dateien übernehmen“ (DRY) · sinnvoll · P2

- **Zustand:** Die Schleife „für jede Datei: schon bekannt? überspringen; sonst `external::import(…, next)` und `next += 1`; Fehler sammeln“ steht zweimal: `core/src/analysis.rs` (`import_sidecars`, Zeile ~167) und der Command `add_subtitles` in `src-tauri/src/lib.rs` (~257) `[VERIFIED]`.
- **Problem / Prinzip:** DRY; außerdem liegt Ablauflogik in der App-Schicht, die laut AGENTS.md dünn sein soll (Separation of Concerns).
- **Szenario:** Ändert sich die Regel für „bekannt“ (z. B. Vergleich ohne Groß-/Kleinschreibung unter Windows), muss sie an zwei Stellen geändert werden; wird eine vergessen, kommt dieselbe Datei beim Hinzufügen von Hand zweimal dazu, bei der Automatik nicht.
- **Lösung:** `external::import_all(mkvmerge, store, video, originals, known, next) -> (Vec<ExternalSubtitle>, Vec<SkippedPath>)` in `core`; beide Stellen rufen sie auf.
- **Vorteil:** eine Regel, testbar in `core`; der Command wird dünn. **Nachteil:** keiner nennenswert. **Aufwand:** klein.

### B2 – Job-Namen doppelt in Frontend und Backend (Single Source of Truth) · sinnvoll · P2

- **Zustand:** Die Job-Arten stehen in Rust (`JOB_KIND`) und als Kopie in fünf Frontend-Dateien: `REMUX_KIND`, `QUICK_EDIT_KIND` (`lib/remux-jobs.ts`), `ANALYSIS_KIND`, `TMDB_KIND`, `TOOL_INSTALL_KIND` (je eigene Komponente); `"tool-install"` steht zusätzlich als Literal in `App.tsx:760` `[VERIFIED]`.
- **Szenario:** Wird eine Job-Art in `core` umbenannt, kompiliert alles weiter, aber Banner, Fortschritt und „Remux beendet“-Meldung finden ihre Jobs nicht mehr – still, ohne Testfehler.
- **Lösung:** die Namen wie `VIDEO_EXTENSIONS` als Konstante über `tauri-specta` ausgeben (`.constant("JOB_KINDS", …)`) und im Frontend nur noch diese nutzen.
- **Vorteil:** Umbenennen bricht den Typecheck statt die Laufzeit. **Nachteil:** keiner. **Aufwand:** klein.

### B3 – Gleiches Muster in sieben Hooks (DRY, KISS) · sinnvoll · P2

- **Zustand:** `use-appearance`, `use-exclusions`, `use-log-settings`, `use-sidecar-setting`, `use-tmdb-limits`, `use-rules`, `use-tmdb` laden je einen Wert, halten `error`/`busy`, speichern mit demselben `status === "ok" … catch String(e)`-Ablauf `[VERIFIED: grep „const [busy, setBusy]“; 50 × String(e) in hooks/components]`. Einen Helfer dafür gibt es nur in `use-tmdb.ts` (`run`).
- **Problem:** Jede neue Einstellung kopiert ~50 Zeilen; kleine Unterschiede schleichen sich ein (z. B. ob ein Fehler beim Laden den Wert auf `null` lässt).
- **Lösung:** ein Hook `useBackendValue(read, write)` (Laden mit „active“-Schutz, `save`, `error`, `busy`) und der vorhandene `run`-Helfer nach `lib/`. Die fünf einfachen Einstellungs-Hooks werden je ein paar Zeilen; `use-rules` und `use-tmdb` bleiben eigen (Entwurf bzw. Key-Logik).
- **Vorteil:** weniger Code, einheitliches Verhalten. **Trade-off:** eine kleine generische Abstraktion; lohnt sich ab der Zahl, die schon da ist. **Aufwand:** klein bis mittel.

### B4 – Ganze Liste kopiert, um eine Datei zu finden · sinnvoll · P2

- **Zustand:** Remux- und Quick-Edit-Job und ihr Einreihen holen eine Datei über `library.snapshot().files.into_iter().find(…)` (`remux.rs:369`, `remux.rs:463/482`, `quick_edit.rs:205/264`); `snapshot()` klont **alle** Dateien mit allen Spuren und Vorschlägen `[VERIFIED library.rs:606]`.
- **Problem:** KISS/Effizienz: die Absicht „gib mir die Datei X“ ist hinter einer Kopie der ganzen Liste versteckt; bei großen Listen unnötige Arbeit unter der Sperre der Bibliothek.
- **Lösung:** `Library::file(path) -> Option<&LibraryFile>` (und für das Einreihen eine Iteration über Referenzen). Der Snapshot bleibt für die Ereignisse an das Frontend.
- **Vorteil:** klarer, weniger Kopien. **Nachteil:** keiner. **Aufwand:** klein. (Messung der Wirkung: ta_07.)

### B5 – `library.rs` trägt sieben Aufgaben (SRP, Cohesion) · sinnvoll · P3

- **Zustand:** 1468 Zeilen, 32 öffentliche Methoden für: Liste, Laden/Migrieren, Analyseergebnis, Änderungen je Spur, Remux-/Quick-Edit-Vermerk, TMDB-Antworten, Seriensprachen, externe Untertitel, Regel-Speicher `[VERIFIED]`. `Library::load` allein ~200 Zeilen.
- **Problem:** Wer eine Aufgabe ändert, liest die anderen mit; `load` mischt SQL, Prüfung und Aufbau.
- **Lösung:** dieselbe Struktur `Library`, aber als Modul mit Unterdateien (`library/load.rs`, `library/tmdb.rs`, `library/external.rs`, `library/edits.rs`), `load` in Lesen der Zeilen und Aufbau einer Datei getrennt. **Keine** neue Abstraktion, kein Umbau der Daten.
- **Vorteil:** kleinere Lesestücke, gezielte Änderungen. **Trade-off:** reine Verschiebung, Diff groß, Risiko gering (Tests decken ab). **Aufwand:** mittel. Nur angehen, wenn die nächste größere Änderung an der Bibliothek ansteht.

### B6 – `App.tsx` als Sammelbecken, Props über drei Ebenen (SoC, Komponentenstruktur) · sinnvoll · P3

- **Zustand:** `App.tsx` (797 Zeilen) enthält App, `SelectionDetails`, `FileDetails` (21 Props), `FileContent` und drei Hooks (`useRemuxFinished`, `useRecheckAfterInstall`, `useAppVersion`) `[VERIFIED]`. Werte wie `removedCollapsed` oder `onRemoveSubtitle` laufen App → `FileDetails` → `FileContent` → `TrackTable`.
- **Problem:** Jede neue Detail-Funktion ändert vier Signaturen (in MVP 7c und 8 zweimal so geschehen).
- **Lösung:** `FileDetails`/`FileContent`/`SelectionDetails` nach `components/file-details.tsx`, die Hooks nach `hooks/`. Statt 21 einzelner Rückrufe ein Objekt `actions` (z. B. aus `useLibrary` gebündelt). Kein globaler Store nötig.
- **Vorteil:** kürzere Dateien, weniger Durchreichen. **Trade-off:** ein gebündeltes `actions`-Objekt ist weniger explizit als einzelne Props; React-Context wäre noch kürzer, versteckt aber den Datenfluss – nicht empfohlen. **Aufwand:** mittel.

### B7 – Einstellungen an zwei Stellen gehalten (Single Source of Truth) · optional · P3

- **Zustand:** Tool-Ordner, TMDB-Grenzen, Untertitel-Automatik und Log-Stufe stehen in `Settings` **und** in einem Laufzeitobjekt (`ToolLocator`, `Tmdb`, `SubtitleStore`, `log::max_level`); jeder Setter und der Start gleichen beides von Hand ab `[VERIFIED lib.rs: set_folders, set_limits, set_sidecars, logging::set_level]`. Heute sind alle Stellen abgeglichen.
- **Szenario:** Ein künftiger Setter speichert in `Settings`, vergisst das Laufzeitobjekt: die Einstellung wirkt erst nach einem Neustart.
- **Lösung (wenn nötig):** je Einstellung eine Funktion `apply_*` in der App-Schicht, die Setter und Start beide aufrufen. Ein gemeinsamer Beobachter-Mechanismus wäre Overengineering.
- **Trade-off:** der heutige Zustand ist einfach und überschaubar (vier Stellen); die Änderung lohnt erst bei weiteren Laufzeit-Einstellungen. **Aufwand:** klein.

### B8 – `edit_notice` trägt auch Meldungen, die keine Änderung betreffen (Least Astonishment) · optional · P3

- **Zustand:** Das Feld heißt `edit_notice` („warum deine Änderungen verworfen wurden“), `Library::note` schreibt dort seit MVP 8 auch „Not added: Film.de.srt (…)“ hinein `[VERIFIED library.rs:158, note]`.
- **Problem:** Der Name sagt etwas anderes als der Inhalt. **Lösung:** in `notice` umbenennen (Rust, Bindings, eine Stelle im Frontend). **Aufwand:** klein. Nur zusammen mit B5 oder B6 sinnvoll, sonst reine Kosmetik.

### B9 – `Ready.tracks` hat zwei Bedeutungen (Least Astonishment) · optional · P3

- **Zustand:** Im Speicher enthält `FileStatus::Ready.tracks` eigene **und** externe Spuren, gespeichert wird nur der eigene Teil; `with_external` und ein Filter in `set_result` halten das auseinander `[VERIFIED library.rs]`; `remux::arguments` und der Fingerabdruck der Änderungen filtern selbst.
- **Szenario:** Neuer Code, der `tracks` speichert oder an mkvmerge als Spuren der Datei gibt, ohne zu filtern, würde externe Spuren in die Spalte schreiben bzw. als `0:1000` adressieren.
- **Lösung:** Helfer `own_tracks()` auf `LibraryFile`/`FileStatus` und überall nutzen; ein Kommentar am Feld. Ein eigenes Feld für externe Spuren im Status wäre sauberer, ändert aber Bindings und Frontend – nicht lohnend. **Aufwand:** sehr klein.

### B10 – Lange, aber zusammenhängende Dateien · Stil · keine Änderung

- `proposal.rs` (1433 Zeilen Code), `track-table.tsx` (964), `rules.rs` (`default()` 145 Zeilen Daten) sind groß, behandeln aber je **ein** Thema und sind gut getestet. Aufteilen nach Größe allein bringt hier keinen Nutzen.
- Exporte, die nur in der eigenen Datei genutzt werden (z. B. `COMMON_LANGUAGES`, Typen in `shortcuts.ts`) – Geschmack, kein toter Code.
- `run()` in `lib.rs` (~127 Zeilen Setup): könnte in `setup_app` ausgelagert werden; Nutzen gering.

## Prinzipien – wo bewusst abgewichen wird

- **Dependency Inversion:** nur an den Grenzen mit Tests (HTTP, Schlüsselbund, Jobs). Mehr Traits (etwa für mkvmerge) brächten Mocks, die das Projekt bewusst vermeidet (Tests gegen echte Dateien) – richtig so.
- **Fail Fast vs. Defensive Programming:** Unlesbare gespeicherte Einstellungen werden zum Standard, mit Warnung wo es den Nutzer betrifft – bewusst (D30–D34), weil ein Start nie an einer alten Einstellung scheitern soll.
- **Least Privilege:** Tauri-Capabilities nur `core:default` und `dialog:allow-open` `[VERIFIED capabilities/default.json]`; CSP prüft ta_08.

## Technische Schuldenliste (priorisiert)

| Prio | Befund | Art | Aufwand | Nutzen/Risiko |
|---|---|---|---|---|
| P0 | – (keine gefunden) | | | |
| P1 | – (keine gefunden) | | | |
| P2 | B1 Doppelter Untertitel-Ablauf → `external::import_all` | sinnvoll | klein | hoch / gering |
| P2 | B2 Job-Namen als erzeugte Konstante | sinnvoll | klein | hoch / gering |
| P2 | B3 Gemeinsamer Hook für Backend-Werte | sinnvoll | klein–mittel | mittel / gering |
| P2 | B4 `Library::file(path)` statt Snapshot-Kopie | sinnvoll | klein | mittel / gering |
| P3 | B5 `library.rs` in Untermodule | sinnvoll | mittel | mittel / gering (großer Diff) |
| P3 | B6 `App.tsx` aufteilen, Aktionen bündeln | sinnvoll | mittel | mittel / gering |
| P3 | B7 `apply_*` für Laufzeit-Einstellungen | optional | klein | gering / gering |
| P3 | B8 `edit_notice` → `notice` | optional | klein | gering / gering |
| P3 | B9 `own_tracks()`-Helfer | optional | sehr klein | gering / gering |

## Hoher Nutzen, geringes Risiko

B1, B2, B4 und B9 – je ein kleiner, lokaler Eingriff, durch vorhandene Tests abgesichert, ohne sichtbare Änderung für den Nutzer.

## Refactorings mit großer Reichweite

B5 (`library.rs` aufteilen) und B6 (`App.tsx` aufteilen) berühren viele Zeilen, aber kein Verhalten. B3 berührt fünf Hooks. Keiner davon ändert Datenmodell oder Schnittstellen zum Backend.

## Empfohlene Reihenfolge

1. **B2 + B1 + B4 + B9** in einem Plan (Backend-nah, klein, je mit Test).
2. **B3** (Frontend-Hooks) – danach ist jede weitere Einstellung billig.
3. **B6**, wenn die nächste Detail-Funktion kommt (z. B. Audit ta_01 Punkt 4 „Änderungen übertragen“), gemeinsam mit B8.
4. **B5**, wenn die nächste größere Änderung an der Bibliothek ansteht.
5. **B7** nur, wenn weitere Laufzeit-Einstellungen dazukommen.
