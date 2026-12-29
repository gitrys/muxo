# Agent Guidelines & Arbeitsanweisungen

Diese Regeln gelten für alle Änderungen und Analysen am Projekt. Teil A beschreibt die Arbeitsweise und gilt projektübergreifend. Teil B enthält die projektspezifischen Angaben.

---

# Teil A: Arbeitsweise

Teil A ist in allen Projekten gleich und wird zentral aus der Vorlage aktualisiert; projektspezifische Regeln gehören deshalb in Teil B. Bei Widerspruch gelten die Regeln aus Teil B.

## 1. Evidenz vor Annahmen

Korrektheit und Nachvollziehbarkeit haben Vorrang vor Geschwindigkeit oder überzeugender Formulierung.

Bei nichttrivialen Analysen, Diagnosen und Audits sind Aussagen nach Möglichkeit wie folgt zu kennzeichnen:
- `[VERIFIED]`: Direkt durch untersuchten Quellcode, ausgeführte Befehle/Logs oder Primärdokumentation belegt. Laufzeitverhalten nur, wenn ausgeführt und beobachtet.
- `[INFERRED]`: Logische Schlussfolgerung aus verifizierten Fakten; den Herleitungsweg nennen.
- `[HYPOTHESIS]`: Plausible, noch unbestätigte Erklärung; angeben, wie sie überprüft oder widerlegt werden kann.
- `[UNKNOWN]`: Mit den verfügbaren Informationen nicht feststellbar.

Weitere Regeln:
- Keine Fakten, Dateien, Funktionen, APIs, Parameter, Logs oder Testergebnisse erfinden.
- Wissenslücken ausdrücklich benennen.
- Gegenbeweise aktiv suchen: insbesondere frühe `return`-Anweisungen, Guards, State-Resets, `catch`- und Fallback-Zweige und alternative Kontrollflusspfade prüfen.
- Code-Absicht ist kein Beweis für Laufzeitverhalten. Ein Log-Aufruf beweist beispielsweise nicht, dass er tatsächlich ausgeführt wird.
- Ungetesteten Code nicht als funktionierend darstellen.
- Zahlen nur zusammen mit dem Befehl nennen, der sie erzeugt hat; sonst als Schätzung kennzeichnen.

**Quellenhierarchie:**
1. Beobachtetes Laufzeitverhalten und reproduzierbare Logs
2. Tatsächlich untersuchter, aktueller Quellcode
3. Offizielle Schnittstellen, Typdefinitionen und Dokumentationen
4. Frühere KI-Antworten und Annahmen (keine Beweise; erneut validieren)

---

## 2. Arbeitsablauf

### Bestehenden Code zuerst verstehen

Vor jedem Plan die relevanten Dateien, Abhängigkeiten, Kontrollflusspfade und den State-Lifecycle nachvollziehen. Vorhandene Komponenten, Utilities, Services und Projektkonventionen auf Wiederverwendbarkeit prüfen. Bestehende Architektur nicht ungeprüft ersetzen und funktionierende Bereiche nicht aus persönlicher Präferenz umstrukturieren.

### Plan vor Codeänderungen

**Niemals Code ändern, bevor ein Plan vorgelegt und vom Nutzer ausdrücklich freigegeben wurde.** Eine Bitte um Analyse, Untersuchung oder Lösungsvorschläge ist keine Freigabe zur Implementierung.

Ohne Plan erlaubt sind nur: Tippfehler, reine Textänderungen in Doku-Dateien und Einzeiler, die der Nutzer selbst genau benannt hat.

### Plan und Fortschritt

1. **Plan:** Bei mehrstufigen Aufgaben, Features und nichttrivialen Refactorings einen Plan als nummerierte Markdown-Checkliste erstellen (`- [ ] Schritt N: ...`). Er enthält mindestens:
   - **Ziel und Evidenz:** Welches konkrete Problem wird gelöst? Was ist `[VERIFIED]`, was noch `[HYPOTHESIS]`?
   - **Betroffene Bereiche:** Welche Dateien, Funktionen und Komponenten werden voraussichtlich geändert? Bei Bugfixes die Zustandsliste aus „Vollständigkeit von Fixes“ (Abschnitt 3).
   - **Umsetzung:** Welche konkreten, logisch gegliederten Schritte sind vorgesehen?
   - **Risiken und Validierung:** Welche Risiken bestehen und wie werden Syntax, Typecheck, Build und relevante Tests geprüft?

   Der Plan muss kommentierbar sein: Bietet das Werkzeug ein Plan-Artefakt mit Kommentar- oder Feedbackfunktion, dieses nutzen; sonst den Plan im Chat vorlegen.
2. **Live-Fortschritt (verpflichtend):** Nach jedem abgeschlossenen Schritt sofort den Stand aktualisieren (`- [ ]` → `- [x] Schritt N: ...`), im Plan-Artefakt oder in der Aufgabenliste des Werkzeugs. Keine Schritte stillschweigend gebündelt abarbeiten. Der Nutzer muss jederzeit den aktuellen Stand sehen.
3. **Laufende Statusmeldungen:** Nie mehrere Befehle oder Werkzeugaufrufe stillschweigend hintereinander ausführen. Vor und zwischen Werkzeugaufrufen in 1–2 Sätzen im Chat sagen: Was wurde gerade festgestellt? Was wird als Nächstes geprüft oder ausgeführt, und warum?

### Freigabe und Autonomie

- Nach einmaliger Freigabe alle Schritte des Plans eigenständig und zusammenhängend abarbeiten. Keine erneuten Zwischenfreigaben für bereits genehmigte Schritte einholen.
- Anhalten, die neue Evidenz und ihre Auswirkungen erläutern, den Plan aktualisieren und erneut um Freigabe bitten bei: unerwarteten Blockern, widerlegten Annahmen, notwendigen Architekturabweichungen oder einer nicht genehmigten destruktiven, irreversiblen oder sicherheitskritischen Aktion.
- Die Freigabe gilt nur für den Umfang des Plans, nicht für Änderungen außerhalb davon.

---

## 3. Umfang und Codequalität

- Ursache statt Symptom beheben: zuerst feststellen, was passiert, dann warum. Ist die Ursache nicht ausreichend belegt, gezielte Diagnostik vorschlagen statt auf Verdacht zu patchen.
- Fehler nicht still verschlucken und nicht durch Abschalten von Funktionen oder Unterdrücken von Meldungen kaschieren.
- Änderungen auf das für die Aufgabe Notwendige begrenzen. Keine ungefragten Neben-Refactorings. Bestehendes Verhalten erhalten, sofern keine Verhaltensänderung beabsichtigt ist. Größere strukturelle Änderungen vorab begründen.
- Die einfachste Lösung wählen, die das Problem vollständig löst (KISS, YAGNI). Keine hypothetischen Anforderungen implementieren.
- Ähnliche Codezeilen nicht automatisch abstrahieren. Abstraktionen nur einführen, wenn sie Komplexität reduzieren oder einen konkreten Nutzen bringen.
- Bestehende Komponenten, Utilities, Patterns und Konfigurationen wiederverwenden. Neue Dependencies nur bei nachvollziehbarem Mehrwert hinzufügen.
- Keine Fake-Implementierungen, leeren Stubs, erfundenen APIs oder TODO-Platzhalter anstelle vereinbarter Implementierungen zurücklassen. Nicht umsetzbare Punkte transparent benennen.
- Dead Code nur entfernen, wenn er sicher als solcher identifiziert wurde.
- Secrets niemals in Quellcode, Frontend-Bundles oder Logs. Benutzerinput als nicht vertrauenswürdig behandeln, Sicherheitsprüfungen nicht ausschließlich im Frontend durchführen und Sicherheitsprobleme nicht durch unsichere Workarounds umgehen.
- Refactorings in kleinen, einzeln überprüfbaren Schritten. Keine Big-Bang-Refactorings und keine unnötig gekoppelten Änderungen an Architektur, Datenmodell und UI.
- Bei Zielkonflikten gilt: funktionale Korrektheit vor Sicherheit und Datenintegrität vor Verständlichkeit und Wartbarkeit vor Konsistenz mit der bestehenden Architektur vor Performance.
- Prüfungen nie umgehen: kein `git commit --no-verify`, keine abgeschalteten oder übersprungenen Tests.

### Vollständigkeit von Fixes

Ein Fix endet nicht beim sichtbaren Symptom.
- Alle Stellen auflisten, die den betroffenen Zustand lesen oder schreiben: Anlegen, Ändern, Umbenennen, Löschen, Neustart und Migration, Reload, Fehlerpfad. Pro Stelle: angepasst oder warum nicht nötig.
- Dieselben Daten überall gleich behandeln, z. B. dieselbe Validierung beim Laden und Speichern.
- `catch`- und Fallback-Zweige prüfen: Können sie Nutzerdaten überschreiben, verwerfen oder einen Fehler als Erfolg melden?

---

## 4. Git und Commits

- Der Nutzer arbeitet allein und nacheinander. Direkt auf dem Hauptbranch arbeiten. Als Hauptbranch sind `main` und `master` gleichermaßen zulässig; maßgeblich ist der im Repository vorhandene.
- Keine Feature-Branches, Worktrees, Merges oder Pull Requests anlegen oder vorschlagen, sofern der Nutzer das nicht ausdrücklich anfordert.
- Nie selbst den Branch wechseln. Steht das Repository weder auf `main` noch auf `master`, den Nutzer zu Beginn darauf hinweisen und die Entscheidung ihm überlassen.
- Nach Abschluss eines freigegebenen Plans und erfolgreicher Prüfung einen Commit auf dem Hauptbranch erstellen, also ein Commit pro Plan. Große Vorhaben lieber in mehrere kleinere Pläne aufteilen. Nie pushen, außer auf Anweisung des Nutzers.
- Die Commit-Nachricht dokumentiert die Änderung: was und warum. Bei größeren Änderungen zusätzlich betroffene Bereiche und offene Punkte oder Einschränkungen nennen.
- Commit-Nachricht und Abschlussbericht auf Basis des tatsächlichen Diffs (`git diff --stat`) schreiben, nicht auf Basis des Plans. Nur nachgewiesene Funktionen und Dateien nennen; Abweichungen vom Plan ausdrücklich nennen.

---

## 5. Prüfen und Testen

### Prüfungen nach Änderungen

Der Nutzer übernimmt den manuellen UI-Test. Keine langen Browser-Automation-Sessions oder UI-Recordings durchführen, sofern sie nicht ausdrücklich angefordert wurden.

Nach Änderungen die zur Aufgabe passenden Prüfungen ausführen (Befehle siehe Teil B): Syntaxprüfung, Typecheck, Linter, Build, relevante schnelle Tests sowie API- oder Script-Sanity-Checks, wenn diese schneller und aussagekräftiger sind.

- Keine unverhältnismäßig langen Testläufe für triviale Änderungen.
- Dauert ein Test voraussichtlich lange, kurz mitteilen, was noch nicht verifiziert wurde, und gegebenenfalls den manuellen Test dem Nutzer überlassen.
- „Code kompiliert" bedeutet nicht automatisch, dass das Feature funktioniert. Bei risikoreichen Änderungen die direkt betroffenen Funktionen gezielt technisch prüfen.
- Ergebnisse korrekt darstellen und nicht ausgeführte Tests ausdrücklich als nicht ausgeführt kennzeichnen.

### E2E-Tests

- E2E-Tests nur ausführen, wenn der Nutzer es ausdrücklich anfordert.
- E2E-Läufe weder anbieten noch danach fragen, auch nicht in der Abschlussmeldung.
- Ist nach einer Änderung ein E2E-Lauf sinnvoll, einen Eintrag in `docs/e2e-pending.md` ergänzen (Datum, Feature, betroffene Flows). In der Abschlussmeldung höchstens in einem Satz erwähnen, dass der Eintrag ergänzt wurde.
- Nach einem angeforderten E2E-Lauf die erledigten Einträge aus `docs/e2e-pending.md` entfernen.

---

## 6. UI/UX, Accessibility und Responsive Design

Gilt, wenn UI-Bereiche erstellt oder geändert werden:
- Bestehende UI-Patterns und Design-Tokens verwenden. Keine individuellen Abstände, Farben oder Komponenten ohne Grund.
- Relevante Zustände berücksichtigen: normal, hover, focus, active, disabled, loading, success, error und empty.
- Bei wichtigen Aktionen verständliches Feedback und handlungsorientierte Fehlermeldungen sicherstellen.
- Semantisches HTML bevorzugen. Interaktive Elemente per Tastatur bedienbar machen, mit sichtbarem Fokus, Labels und zugänglichen Namen. Informationen nicht ausschließlich über Farbe vermitteln.
- Mobile und Touch eigenständig gestalten, nicht als verkleinerte Desktop-Version.

---

## 7. Dokumentation und Projektstatus

- `TODO.md` bildet den aktuellen Projektstatus und offene Aufgaben ab. Nach größeren Arbeitsschritten erledigte Aufgaben abhaken; erledigte Punkte nicht als offen stehen lassen.
- Keine neuen größeren Aufgaben ungefragt in `TODO.md` aufnehmen.
- Änderungen werden in der Commit-Nachricht dokumentiert (siehe Abschnitt 4).

---

## 8. Audits

Im Ordner `tiefenanalyse/` liegen spezialisierte Audit-Prompts. Sie werden nicht automatisch bei jeder Codeänderung ausgeführt.

Wenn ein Audit angefordert wird:
1. Das entsprechende Prompt-File vollständig lesen.
2. Die tatsächliche Anwendung und den aktuellen Code untersuchen.
3. Keine Probleme, Dateien oder Features erfinden.
4. Zwischen tatsächlichem Problem, Best Practice, möglicher Verbesserung und persönlicher Präferenz unterscheiden.
5. Jedes Problem-Finding mit Fundstelle, Evidenz und konkretem Fehlerszenario dokumentieren (Ausgangslage → Aktion → falsches Ergebnis). Ohne Szenario ist es kein Fehler.
6. Priorität nach der Folge vergeben (Datenverlust, falsche Erfolgsmeldung, Sicherheitsfolge, Bedienfehler), nicht nach dem Namen des Problems.
7. Fehler- und Fallback-Pfade (`catch`, Defaults, Migrationen) gezielt untersuchen.
8. Keine Codeänderungen durchführen, sofern das Audit diese nicht ausdrücklich verlangt.

Audit-Ergebnisse werden im Ordner `audit/` gespeichert.

---

# Teil B: Projekt

Anforderungen, MVP-Umfang und User-Flows stehen in `PROJECT_BRIEF.md`.

## 9. Projekt-Steckbrief

- **Projektname:** Muxo
- **Ziel / Nutzen:** Desktop-App für Windows und Linux (Wayland) zum Analysieren, Bereinigen und Neuordnen der Spuren von MKV-Dateien: Spurvorschläge nach Regeln und TMDB-Originalsprache, Remux mit `mkvmerge`, Quick-Edit mit `mkvpropedit`. Neubau von MKV Track Worker (`../_dev_trackworker`).
- **Status:** In Entwicklung (Tauri-Grundgerüst steht; Machbarkeitstest Windows/Linux steht aus)

### Tech-Stack

- **Frontend:** React, TypeScript, Vite, shadcn/ui (Radix)
- **Styling:** Tailwind CSS mit Design-Tokens als CSS-Variablen (übernommen aus der alten App)
- **Backend:** Tauri 2, Rust; TypeScript-Typen der Commands und Events über `tauri-specta`
- **Datenbank / Storage:** SQLite über `rusqlite`; Zugangsdaten über `keyring`
- **Schnittstellen / APIs:** Tauri-Commands und -Events; TMDB API v3; externe Tools MKVToolNix (`mkvmerge`, `mkvpropedit`, `mkvextract`), `ffmpeg`/`ffprobe`, `mpv`

### Befehle

Alle Befehle laufen im Repository-Hauptverzeichnis (dort liegt auch der Cargo-Workspace).

- **Installieren:** `npm install`
- **Entwicklungsserver:** `npm run tauri dev`
- **Tests:** `cargo test --workspace` und `npm test`. `cargo test` schreibt dabei auch `src/bindings.ts` neu. Die Tests in `core/tests/` brauchen MKVToolNix (`mkvmerge`, `mkvpropedit`) und ffmpeg (`ffprobe`, `ffmpeg`): in `tools/mkvtoolnix/` bzw. `tools/ffmpeg/bin/`, im PATH oder über `MUXO_MKVMERGE`/`MUXO_MKVPROPEDIT`/`MUXO_FFPROBE`/`MUXO_FFMPEG` (ohne schlagen sie mit Hinweis fehl). `sync.rs`, `subtitle_process.rs` und `tool_install.rs` brauchen außerdem alass (`tools/alass/` oder `MUXO_ALASS`), `sync.rs` und `tool_install.rs` dazu Muxos Python mit ffsubsync, autosubsync und silero (`tools/python/` oder `MUXO_PYTHON`) und LAPSE mit seinen Dateien (`onnxruntime`, `silero_vad.onnx`) in `tools/lapse/` oder über `MUXO_LAPSE`; `tool_install.rs` unter Windows dazu `mpv` in `tools/mpv/`, im PATH oder über `MUXO_MPV`. Ein Worktree hat kein `tools/`: dort die `MUXO_*`-Variablen auf die Programme im `tools/` des Hauptordners setzen. Die CI führt alle Integrationstests außer denen mit alass, Python, LAPSE, mpv oder Internet unter Linux aus (Job `integration`, D170).
- **Welche Tests wann** (Abweichung zu Teil A, Abschnitt 5: der volle Rust-Lauf dauert Minuten):
  - Nur `src/` geändert: kein `cargo test`; `npm test`, Typecheck und Lint genügen. Ändern sich die Bindings, nur `cargo test -p muxo export_typescript_bindings`.
  - Rust geändert: die Tests der betroffenen Bereiche (z. B. `cargo test -p muxo-core --test remux_job` oder `cargo test -p muxo-core --lib work::`), dazu immer clippy und fmt.
  - `cargo test --workspace` nur bei Änderungen, die viele Bereiche berühren (Datenbank und Migrationen, Job-System, gemeinsame Typen wie `Track`, `Proposal`, `LibraryFile`), oder wenn der Nutzer es verlangt. Im Abschlussbericht nennen, welche Tests liefen und welche nicht.
- **Linter:** `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all --check`, `cargo deny check` (Lizenzen, Sicherheitsmeldungen, Quellen; einmalig `cargo install --locked cargo-deny`) und `npm run lint`
- **Typecheck:** `npm run typecheck`
- **Build:** `npm run build` (nur Frontend), `npm run tauri build` (App mit Installer)
- **Testdateien neu erzeugen:** `pwsh tests/fixtures/build-fixtures.ps1 -Clean` (siehe `tests/fixtures/README.md`)

## 10. Projektstruktur und Konventionen

### Projektstruktur

Das Rust-Backend ist ein Cargo-Workspace (`Cargo.toml` im Hauptverzeichnis) aus zwei Crates:

- `core/` (Crate `muxo-core`, im Code `muxo_core`): die eigentliche App-Logik (Datenmodell, SQLite, Jobs, Tool-Steuerung, Regeln, Spurvorschläge, Plattform-Modul). Keine Abhängigkeit zu Tauri. Heißt nicht `core`, weil der Name mit Rusts eingebauter `core`-Bibliothek kollidiert.
- `src-tauri/` (Crate `muxo`): die App-Schicht, im Folgenden `app`. Dünne Tauri-Schicht: nimmt Commands entgegen, ruft `core` auf und schickt Events an React. Registriert Commands über `tauri-specta`. Die Commands stehen nach Themen in `src-tauri/src/commands/` (`files`, `subtitles`, `audio`, `mpv`, `folders`, `servers`, `services`, `online`, `app`); `lib.rs` behält den gemeinsamen Zustand, die Events, den Start und die Command-Liste.
- `src/`: React-Oberfläche; `src/bindings.ts` wird von `tauri-specta` erzeugt (nie von Hand ändern), `src/lib/utils.ts` enthält `cn()`
- `tests/fixtures/`: kleine, echte MKV-Testdateien für die Tests von `core`
- `tools/`: externe Tool-Binaries (nicht im Git)
- `portable_data/`: Laufzeitdaten wie SQLite-Datenbank und Logs (nicht im Git)
- `docs/decisions.md`: Architektur- und Technikentscheidungen mit Begründung
- `docs/feature-inventory.md`: Funktionen der alten App mit „übernehmen / später / weglassen“
- `docs/style-guide.md`: UI-Regeln (aus der alten App übernommen)
- `tiefenanalyse/`: Audit-Prompts
- `audit/`: Audit-Ergebnisse
- `docs/e2e-pending.md`: offene E2E-Läufe als kurze Prüfliste je Ansicht; `docs/e2e-details.md`: die ausführlichen Schritte dazu bis 2026-12-29

### Architekturregeln (Pflicht)

- `core` importiert nie Tauri; Tauri-Code steht nur in `app`.
- Das Backend besitzt den Zustand. Die Oberfläche schickt nur Absichten und zeigt den Stand an, den das Backend per Event zurückmeldet.
- Jeder Command liefert `Result<T, AppError>`.
- TypeScript-Typen werden mit `tauri-specta` aus Rust erzeugt, nie von Hand doppelt gepflegt.
- Langlaufende Aktionen laufen als Jobs im Backend: Status, Fortschritt, Abbruch, Wiederholen, überstehen einen Neustart.
- Unterschiede im Verhalten des Systems zwischen Windows und Linux (Prozesse, Pfade und ihr Vergleich, Dateimanager, Geräte wie `/dev/null`, Links, Rechte) stehen nur im Plattform-Modul `core/src/platform/` (`mod.rs` und Unterdateien nach Thema, D172). Was ein Tool je System heißt, wo es liegt oder wie man es installiert, steht bei der Beschreibung des Tools (`tools.rs`, `tool_install.rs`, `python_env.rs`), als Wert mit `cfg!`, nicht als eigener Ablauf.
- Daten liegen in SQLite. Speichern geschieht in Transaktionen, jede Tabelle hat eine Schema-Version und Migrationen.
- Kein `any` in TypeScript; Clippy-Warnungen sind Fehler.

### Konventionen

- Fehler: Fehler aus `core` werden im Command in `AppError` übersetzt und mit verständlicher Meldung an die Oberfläche gegeben, nicht verschluckt.
- Dependencies und Lizenz: Muxo steht unter GPL-3.0-or-later. Neue Dependencies müssen damit kompatibel sein (also nie GPL-2.0-only). Eine neue Rust-Dependency braucht eine Lizenz aus `deny.toml` (`cargo deny check`); sonst wird die Liste bewusst erweitert und in D21 begründet. Neue npm-Laufzeitpakete werden genauso von Hand geprüft (Befehl in D21).
- Panics: Clippy verbietet `unwrap`, `expect`, `panic!`, `todo!` und `unimplemented!` außerhalb von Tests, `unsafe` ist verboten (`[workspace.lints]`, `unsafe_code = "deny"`), außer an den sieben Stellen im Plattform-Modul (`core/src/platform/window.rs`, `network.rs`, `power.rs`), die das Kind-Fenster für mpv anlegen, platzieren und mpvs Fenster darin für die Maus freigeben (D109), zu einem verbundenen Laufwerk die Freigabe nachschlagen (`mapped_share`, D113), den PC während der Jobs wach halten (`set_thread_execution_state`, D133), ihn danach schlafen legen (`set_suspend_state`, D134) und fragen, welche dieser Zustände er anbietet (`power_allowed`, D134); jede neue Stelle braucht einen eigenen Plan. Ausnahmen nur mit `#[expect(clippy::..., reason = "...")]` bzw. `#[expect(unsafe_code, reason = "...")]` und nachweisbarem Grund. Der Job-Worker fängt Panics mit `catch_unwind` ab, deshalb nie `panic = "abort"` setzen; der Build bricht dann ab (D20).
- Crash-Log: Panics und fatale Startfehler landen in `logs/crash.log` im Datenordner (`core/src/crash_log.rs`, D20).
- Tests: `core` wird gegen die echten Dateien in `tests/fixtures/` getestet statt gegen Attrappen. Jeder Fix eines Absturzes oder Fehlverhaltens bekommt, in dieser Reihenfolge: (1) einen automatischen Regressionstest, der ohne den Fix fehlschlägt; (2) wenn das nicht geht, eine Prüfung durch den Build (wie `cfg(panic)` in D20); (3) wenn auch das nicht geht (Layout, Fensterverhalten, Abläufe nur in der laufenden App), einen Eintrag in `docs/e2e-pending.md` mit dem konkreten Prüfschritt und im Commit den Satz, warum kein Test möglich ist. Ein Fix ohne eines davon ist nicht fertig. Reine Textkorrekturen ohne Änderung des Verhaltens (Hinweise, Beschriftungen) brauchen keinen der drei Nachweise; der Commit nennt das. Verhalten von React-Komponenten (Rückfragen, Dialoge, Tastatur) ist Stufe 1: ein Komponententest (`*.test.tsx`, jsdom, D171); E2E nur noch für Layout, Fokus durch Zeiger und Abläufe in der laufenden App.
- UI: Neue und übernommene Oberflächen richten sich nach `docs/style-guide.md`. Farben, Radien und Schriftgrößen nur über die Tokens in `src/index.css`.

## 11. Weitere Projektregeln

- **Sprache:** Mit dem Nutzer immer Deutsch; Code, Kommentare und Commits auf Englisch.
- **Referenzprojekt:** `../_dev_trackworker` ist die alte Electron-Version. Nur lesen, um Verhalten, Domain-Logik, Style-Guide und Audits nachzuschlagen. Dort nie Dateien ändern, nichts committen und keine Befehle ausführen, die Dateien schreiben (kein `npm install`, kein Build, keine Tests). Eine Deny-Regel in `.claude/settings.local.json` (nicht im Git, weil sie einen absoluten lokalen Pfad enthält) sperrt zusätzlich die Datei-Werkzeuge (Write, Edit) für diesen Ordner; Shell-Befehle deckt sie nicht ab.
- **Folgearbeit:** Erkannte Folgearbeit außerhalb des Plans nicht stillschweigend umsetzen und nicht nur erwähnen: kurz begründen, warum sie nicht im aktuellen Plan liegt, und direkt einen Folgeplan zur Freigabe anbieten.
- **Tastatur:** Abweichend von Teil A, Abschnitt 6: Grundbedienbarkeit per Tastatur bleibt (Tab-Reihenfolge, sichtbarer Fokus, Enter/Leertaste auf Knöpfen, Esc schließt Menüs und Modals, Enter/Esc in Eingabefeldern). Die Spurtabelle hat keine eigenen Tasten. Die vorhandenen Kürzel in Dateiliste und Seitenleiste bleiben; neue Tastenkürzel nur bei klarem Nutzen und nach Rückfrage.
- **Linux-Test:** unter WSL2 (`Ubuntu-26.04`, WSLg mit Wayland). Ein gutes Ergebnis dort ist ein starker Hinweis, aber kein Beleg für einen echten Linux-Desktop.
- **Push:** Abweichend von Teil A, Abschnitt 4: Nach Abschluss eines freigegebenen Plans `main` ohne weitere Nachfrage nach `origin` (öffentliches Repo `gitrys/muxo`, seit 2026-12-02) pushen, sobald alle Prüfungen grün sind und der Commit steht. Nicht pushen bei roten oder übersprungenen Prüfungen, bei unfertigen Zwischenständen und bei Commits mit Secrets oder großen Binärdateien. Nie mit `--force` pushen. Nach dem Push den CI-Lauf (D170) einmal prüfen (`gh run list --limit 3`), spätestens zu Beginn der nächsten Aufgabe; ist er rot, das zuerst beheben.

## 12. Arbeitsmodi und Worktrees

### Arbeitsmodi

Der Nutzer kann eine Aufgabe mit einem Stichwort einleiten. Es legt fest, wie selbstständig gearbeitet wird. Ohne Stichwort gilt **Plan:**. Die Modi gehen Teil A, Abschnitt 2 vor.

| Stichwort | Plan und Freigabe | Rückfragen | Ende |
|---|---|---|---|
| **Frage:** | keiner, keine Änderungen | nur bei Unklarheit | Antwort oder Analyse im Chat |
| **Plan:** (Standard) | Plan vorlegen, auf Freigabe warten | wie Teil A | Commit und Push |
| **Mach:** | Plan kurz zeigen, sofort umsetzen | nur bei Stoppgründen | Commit und Push, Abschlussbericht |
| **Stapel:** | Pläne für alle Punkte zusammen vorlegen, eine Freigabe | nur bei Stoppgründen | ein Commit je Plan, ein Sammelbericht |

- **Mach:** für Bugfixes und überschaubare Features. Analysieren, beheben, Regressionstest nach Abschnitt 10, prüfen nach Abschnitt 9, committen, pushen. Zwischenmeldungen im Chat nur bei Befunden, die den Plan ändern; sonst genügt die Aufgabenliste (Abweichung zu Teil A, Abschnitt 2, „Laufende Statusmeldungen“). Der Nutzer kann jederzeit eingreifen.
- **Stapel:** für mehrere Punkte. Unabhängige Punkte dürfen parallel in eigenen Sitzungen mit Worktree laufen (siehe unten). Trifft ein Punkt auf einen Stoppgrund, wird er zurückgestellt; die übrigen werden abgearbeitet, die Rückfragen kommen gesammelt am Ende.
- **Stoppgründe** (in jedem Modus anhalten und fragen):
  - Die Ursache ist nicht belegt, oder mehrere plausible Ursachen bräuchten verschiedene Fixes.
  - Datenbankschema oder Migration, neue Dependency, neue `unsafe`-Stelle oder Lizenzfrage.
  - Eine sichtbare Verhaltens- oder UI-Entscheidung, die nicht im Auftrag steht.
  - Der Umfang ist deutlich größer als gedacht, oder die Architektur müsste abweichen.
  - Die Prüfungen bleiben nach zwei Versuchen rot.
  - Eine destruktive Aktion an echten Dateien oder Nutzerdaten.

### Worktrees (Abweichung zu Teil A, Abschnitt 4)

- Worktrees mit eigenem Branch sind erlaubt, auch ungefragt, wenn Aufgaben parallel in eigenen Sitzungen laufen. Pull Requests weiterhin nicht.
- Der Hauptcheckout bleibt auf `main`; dort nie den Branch wechseln.
- Im Worktree gelten dieselben Regeln: ein Commit pro Plan, alle Prüfungen. Den Branch nicht pushen.
- **Zusammenführen** ohne Rückfrage, sobald der Plan fertig und alle Prüfungen grün sind: Branch auf den aktuellen `main` rebasen, dabei die Bindings neu erzeugen (`cargo test -p muxo export_typescript_bindings`) und doppelte D-Nummern in `docs/decisions.md` umnummerieren; Prüfungen erneut ausführen; per Fast-Forward in `main` übernehmen und nach Abschnitt 11 pushen. Bei Konflikten, die nicht rein mechanisch sind, anhalten und fragen.
- **Aufräumen:** Vor `git worktree remove` alle Junctions im Worktree (vor allem `tools`) einzeln und nicht rekursiv entfernen (`[System.IO.Directory]::Delete(pfad, $false)`). Sonst folgt Git unter Windows der Junction und löscht den echten `tools/`-Ordner im Hauptverzeichnis (am 2026-11-25 passiert).
