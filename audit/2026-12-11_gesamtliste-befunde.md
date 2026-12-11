# Gesamtliste der Befunde vom 2026-12-11

*Zusammenfassung der fünf Audits vom 11.12. (Stand `635a1fb`, v0.10.1) und Abgleich mit der Wunschliste für die nächste Iteration. Keine Codeänderung.*

## Grundlage

| Kürzel | Audit | Datei |
|---|---|---|
| ta02 | Desktop-UI/UX (F1–F22) | `audit/2026-12-11_ta02_desktop-ui-ux.md` |
| ta04 | Accessibility (A1–A13) | `audit/2026-12-11_ta04_accessibility.md` |
| ta05 | Design System (D1–D14, T1) | `audit/2026-12-11_ta05_design-system.md` |
| ta07 | Performance (P1, P2-a/b, P3-a/b/c) | `audit/2026-12-11_ta07_performance.md` |
| ta08 | Security (N1–N5, H1) | `audit/2026-12-11_ta08_security.md` |

**Wunschliste** (W1–W10, nächste Iteration): W1 „Enabled“ entfernen · W2 Nutzungs-Tracking mit Tab „Usage“ · W3 „Compare cues“ per Kontextmenü · W4 Pillen Full/Forced/SDH nur bei Abweichung · W5 Online-Dateiliste nur fehlende Untertitel plus FPS · W6 Spalte „Source“ deutlicher · W7 eine Sprachspalte plus Schnellfilter · W8 Regeln automatisch speichern mit Undo · W9 Suche in den Settings (#19) · W10 Desktop-Benachrichtigung (#18).

**Wie die Liste entstand:**

- Alle Befunde aus den fünf Berichten übernommen. Wo zwei Audits denselben Mangel beschreiben, steht er einmal, mit beiden Quellen (z. B. Fokusring ta04 A1 = ta05 D1).
- **Priorität einheitlich nach der Folge** (AGENTS.md Abschnitt 8.6: Datenverlust vor falscher Erfolgsmeldung vor Sicherheitsfolge vor Bedienfehler), nicht nach der Priorität im einzelnen Audit. Die P-Stufen der Audits sind untereinander nicht vergleichbar (ta08 „P3“ ist ein anderer Maßstab als ta02 „P3“). Wo ich von der Einstufung im Audit abweiche, steht es dabei.
  - **P1:** realer Fehler, den der Nutzer heute trifft (Eingabeverlust, Bedienfehler per Tastatur, Hauptansicht unbrauchbar), oder großer Hebel bei kleinem Aufwand.
  - **P2:** sichtbare Schwäche oder Inkonsistenz, die mit jedem neuen Feature wächst; Sicherheitsfolge mit geringer Wahrscheinlichkeit.
  - **P3:** Verbesserung, Hypothese oder nur bei Bedarf.
  - **P4:** Hinweis, optional, erst nach Rückfrage.
- **Aufwand** ist eine Schätzung: **S** = kleiner Plan, wenige Stellen · **M** = ein Plan mit mehreren Dateien und Tests · **L** = mehrere Pläne. Wo das Audit selbst einen Aufwand nennt, ist er übernommen.
- `tiefenanalyse/ta_10` beschreibt den *nächsten* Schritt (Refactoring-Plan mit Kategorien A–D und zwölf Angaben je Refactoring), keine Befund-Liste. Diese Liste ist die Eingabe dafür. Ihre Kategorien sind in der Spalte „ta_10“ vorweggenommen: **A** muss, **B** sollte, **C** kann, **D** nicht anfassen.

## Kurzüberblick

- **36 zusammengeführte Befunde** (aus 63 Einzelbefunden der fünf Audits), dazu 5 Hinweise.
- **7 × P1**, **15 × P2**, **14 × P3**, Hinweise P4.
- **Kein P0**, kein Datenverlust an Mediendateien, keine kritische Sicherheitslücke. Alle vier Security-Befunde vom 06.12. sind behoben (ta08).
- **Acht der zehn Wünsche lösen einen Befund ganz oder teilweise mit** (Spalte „Wunsch“). Bei W1, W3, W4, W6, W7 sollte ein Design-System-Baustein *vorher* entstehen, sonst baut der Wunsch das Problem neu (G13, G14, G15).
- **Ein Widerspruch zwischen Audits:** ta04 A7 schlägt eine Tooltip-Komponente vor (neue Dependency), ta05 rät davon ab. Vorschlag: zuerst `blockedProps` überall (G5), das löst den Kern ohne Dependency; über Tooltips erst danach entscheiden.

---

## P1 – zuerst

| Nr. | Befund | Quellen | Aufwand | ta_10 | Wunsch |
|---|---|---|---|---|---|
| G1 | **Eingaben in Settings gehen ohne Warnung verloren.** File names und TMDB-Limits verwerfen den Entwurf beim Seiten- oder Reiterwechsel, ein offener Regel-Entwurf geht beim Schließen der App verloren. Dazu drei verschiedene Speichermodelle je Seite. | ta02 F3, F4; ta05 D8 (Punkt „ungespeichert“) | M–L (mit W8) | A | **W8 löst es** |
| G2 | **Fokusring zu blass.** `Button` und 13 weitere Stellen zeichnen den Ring mit 50 % Deckkraft, ~2,1–2,5:1 statt 3:1. Zwei Fokusstile in der App. Eine Klassenänderung plus gemeinsame Utility. | ta04 A1; ta05 D1 | S | A | – |
| G3 | **Fokus in Menüs kaum sichtbar.** Der aktive Eintrag in allen Kontext- und „⋯“-Menüs ist nur über `bg-accent` markiert (1,1:1). Enter kann einen anderen Eintrag treffen als gedacht, z. B. „Remove from list“. | ta04 A2 | S | A | – |
| G4 | **Fokus verschwindet nach Entf in der Dateiliste.** Die Zeile wird entfernt, der Fokus fällt auf `<body>`. Vermutlich gleich beim X im Detailkopf und beim Löschen eines Profils. | ta04 A3 | S | A | – |
| G5 | **Gesperrte Knöpfe verschweigen ihren Grund.** An ~15–39 Stellen steht der Grund im `title`, der wegen `disabled:pointer-events-none` nie erscheint und per Tastatur unerreichbar ist. Das Projekt hat mit `blockedProps` schon die Lösung, sie wird nur an ~6 Stellen genutzt. Dazu ein Wächter-Test. | ta02 F1; ta04 A7 | M | A | – |
| G6 | **Spurtabelle scrollt seitlich.** Mindestbreite 996 px (Flags als Wörter 1180 px) neben fester Dateiliste und Ordnerleiste. Bei 100 % Zoom reicht das schon im Startfenster mit offener Leiste nicht; der Nutzer arbeitet mit ~80 % Zoom. Spaltenraster ist an drei Stellen von Hand gerechnet. | ta02 F2; ta05 D14; ta04 A12 (Zoom) | M | A | **W1** hilft (spart 24–64 px), löst es nicht |
| G7 | **`JobsChanged` ungebündelt.** Während einer Analyse rendert jede Datei die ganze App mit allen vier eingehängten Tabs neu (1000 Dateien ≈ 1000 Renders, 48 MB JSON). Bündeln wie `WorkChanged` ist klein; die Renderzeit im Fenster ist noch nicht gemessen. | ta07 P1 | S (Teil a) | A | – |

## P2 – danach

| Nr. | Befund | Quellen | Aufwand | ta_10 | Wunsch |
|---|---|---|---|---|---|
| G8 | **Analyse baut je Datei einen Snapshot, der weggeworfen wird.** Unter dem Library-Lock, wächst quadratisch. Gemessen: +36 % Analysezeit bei 1000 Dateien, +16 % bei 500. Passt in einen Plan mit G7. | ta07 P2-a | S–M | A | – |
| G9 | **7-Zip ohne Mindestversion.** Jimaku-Archive von Dritten gehen automatisch an jedes gefundene 7-Zip; alte Versionen haben Lücken mit Codeausführung (CVE-2024-11477, CVE-2025-53816). Unter Linux evtl. das ungepflegte p7zip. *Im Audit P3; hier höher, weil die Folge Codeausführung ist und der Fix klein.* | ta08 N1 | S | A | – |
| G10 | **Gelb und Markierungen überall.** Fast jede Spurzeile hat eine gelbe Zweitzeile („was …“), obwohl Gelb „prüfen“ heißt; „Enabled“ ist überall an; Pillen Forced/Full wiederholen den Titel; HI/Forced in der Trefferliste in Warnfarbe. Echte Warnungen gehen unter. | ta02 F22; ta05 D2 (Farbteil) | S | B | **W1, W4** lösen den Teil „Enabled“ und Pillen |
| G11 | **Dateiliste zeigt den Seriennamen statt der Folge.** In Serien-Gruppen steht in jeder Zeile „S01E01 Banshee (2013) – S…“, der Folgentitel ist abgeschnitten. | ta02 F21 | S | B | – |
| G12 | **Ränder von Feldern und Flag-Kästchen kaum sichtbar** (1,2–1,9:1, nötig 3:1); vier verschiedene Feld-Konstanten, Checkboxen in zwei Größen. Quick Win: Flag-Kästchen aus → `border-muted-foreground`. | ta04 A4; ta05 D10 | S (Kästchen) / M (Token für 20 Fassungen) | B | – |
| G13 | **Auswahl- und Hover-Stil in jeder Liste anders**; `selection-styles.ts` aus dem Style-Guide fehlt. Grauer Text auf Auswahl-Tönung liegt knapp unter 4,5:1 (Hover in Tokyo Night 3,1:1). | ta05 D3; ta04 A6 | M | B | **vor W3** (Strg-Klick-Auswahl), W5, W7 |
| G14 | **Chips und Pills ohne Komponente.** Drei Filter-Chip-Fassungen, `ToggleChip` fehlt trotz Style-Guide, ~15 Pill-Strings. | ta05 D2; ta02 F14 | M | B | **vor W4, W6, W7** |
| G15 | **Trefferliste:** Sprache steht doppelt (Gruppe und Spalte), „Source“ sieht aus wie „Author“; bis zu 300 Tab-Stopps bei 100 Treffern. | ta02 F10 | M | B | **= W6, W7** |
| G16 | **Gedimmte, aber klickbare Bereiche zu blass:** entfernte Spuren (`opacity-70`, 2,7:1), ausgeschaltete Profil-Slots, Play-Symbole, Archive in der Seitenleiste. | ta04 A5 | M | B | – |
| G17 | **Info-Toasts mit Knopf verschwinden nach 6 s**, auch unter der Maus (WCAG 2.2.1). | ta02 F5 | S | B | ergänzt W10 |
| G18 | **Dialoge mit Eingaben schließen bei Klick daneben** (Zuordnung von Untertiteln, Passwort im Restore-Dialog, „Apply to other files…“). | ta02 F8 | S | B | – |
| G19 | **Settings: 22 Seiten ohne Suche**; das Muster `settings-index.ts` mit Abdeckungstest steht schon im Style-Guide. | ta02 F9; ta05 D6 (Teil) | M | B | **= W9** |
| G20 | **„Tools“ an zwei Orten** mit gleichem Namen und anderem Inhalt; der Kopf-Knopf nur auf Main. Settings-Gruppen teils unpassend. | ta02 F7 | M | B | mit W9 |
| G21 | **Klickflächen unter 24 px und keine kompakte Button-Größe.** >60 Überschreibungen `h-7 text-xs`, acht Knöpfe unter 24 px, Verschiebe-Pfeile der Spurtabelle 16 × 12 px ohne Fokusstil, Matrixzellen 22 px. | ta05 D5; ta04 A8; ta05 D7 (Zellmaß) | S (Varianten) + M (Umstellen) | B | – |
| G22 | **Style-Guide nennt Dateien, die es nicht gibt; Wächter-Test fehlt.** Erste Ausreißer schon da (`text-lg`, `outline-none`, `h-[49px]`, Schatten am Button, „Stop“ als `destructive`). | ta05 D6, D13; ta02 F18 | S | B | – |

## P3 – bei Gelegenheit oder mit dem passenden Wunsch

| Nr. | Befund | Quellen | Aufwand | ta_10 | Wunsch |
|---|---|---|---|---|---|
| G23 | **Einzeldatei-Aktionen nur per Rechtsklick** („Search subtitles online“, „Add subtitle…“); Gruppen haben ein „⋯“, Dateien nicht. | ta02 F6 | S | C | **W3** soll nicht dieselbe Lücke neu bauen; **W2** misst den Bedarf |
| G24 | **Bulk-Matrix:** farbiger Text auf `/20`-Tönung unter 4,5:1, Hover über `brightness`. | ta05 D7 | S | C | **mit W1** (Matrix wird ohnehin angefasst) |
| G25 | **Segment-Umschalter siebenmal gebaut**, zwei sehen anders aus, nur einer mit Pfeiltasten. Filter „Show“ in Main als Chips, in Online als Segmente. | ta05 D4; ta02 F14 | M | C | W2, W7 |
| G26 | **Palette für Grafiken nicht je Schema** (`--chart-*`, `--waveform-added`), ungetestet; Seitenleiste nutzt `chart` statt `category`. | ta05 D12 | S–M | C | **vor W2** (Heatmap, Fluss-Diagramm) |
| G27 | **Listenbreiten fest und verschieden** (320 / 288 px, kein Griff); Filter-Chips bei dreistelligen Zählern evtl. abgeschnitten (Hypothese). | ta02 F13 | S | C | **mit W5** (FPS macht die Zeile breiter) |
| G28 | **Fehlerbanner oben ohne Schließen**, weit weg vom Auslöser; Fehlerzeilen in 15, Leerzustände in 11 Fassungen. | ta02 F16; ta05 D11 | M | C | W5 braucht einen guten Leerzustand |
| G29 | **Ende langer Jobs nur im Fenster sichtbar.** | ta02 F20 | S | C | **= W10** |
| G30 | **Jimaku-Archiv: 7-Zip bis 20.000-mal gestartet**, kein Abbruch; Index wird je Untertitel neu gelesen. | ta08 N2 | S | C | – |
| G31 | **Backup-Import übernimmt Argon2-Parameter ungeprüft;** eine präparierte Sicherung blockiert den Import beliebig lange. | ta08 N3 | S | C | – |
| G32 | **Kleinere UI-Uneinheitlichkeiten:** zwei gefüllte Remux-Knöpfe mit verschiedenem Umfang (F11); gleiche Aktion mit verschiedener Rückfrage (F12); Dialoge mit zehn Breiten und kopiertem Layout (D9); der Punkt hat fünf Bedeutungen (D8, Rest nach W8). | ta02 F11, F12; ta05 D8, D9 | je S–M | C | W2 misst F11; W8 nimmt D8 einen Teil ab |
| G33 | **„Not analysed“-Text verweist auf einen gesperrten Knopf.** | ta02 F15 | S | C | – |
| G34 | **Erststart:** fehlender TMDB-Schlüssel nur im Sprachdialog erwähnt, das Kernversprechen fehlt still. | ta02 F19 | S | C | – |
| G35 | **Tastatur in Randbereichen:** Strecke im Audio-Sync nur per Maus markierbar (A9), Größengriffe dort nur per Ziehen (A10, Quick Win), Fokus evtl. unter klebenden Tabellenköpfen (A11, Hypothese), Fokus im mpv-Bild (A13, Hypothese), Serverpunkt nur über Farbe. Globale Kürzel für Reiter/Suche (F17) nur nach Rückfrage. | ta04 A9–A11, A13, Rand; ta02 F17 | je S | C | W2 kann F17 belegen |
| G36 | **Performance nur bei Bedarf:** voller Snapshot je Änderung von Hand (ab ~1000 Dateien spürbar, P2-b), zwei `fsync` je analysierter Datei (Hypothese Windows, P3-a), Dateiprüfung vor dem Fenster (P3-c). Erst nach der Messung aus ta07 angehen. | ta07 P2-b, P3-a, P3-c | M–L | C | – |

## P4 – Hinweise, optional

| Nr. | Hinweis | Quelle |
|---|---|---|
| H1 | Argon2id am unteren Rand, Passwort-Minimum 8 Zeichen, für eine Datei mit SSH-Schlüsseln. Nur nach Rückfrage, weil D201 die Werte bewusst gewählt hat. | ta08 N4 |
| H2 | Ein fremdes Backup bringt Werkzeugordner mit, aus denen Muxo Programme startet. Hinweis im Restore-Dialog reicht. | ta08 N5 |
| H3 | PowerShell 5.1 und `"` im Spurnamen: präparierte Namen könnten mkvmerge-Argumente einschleusen, wenn der Nutzer die Zeile trotz Warnung in 5.1 einfügt. | ta08 H1 |
| H4 | Bundle 1,15 MB: kein Code-Splitting, Vite-Warnung begründet anheben, Punkt in Issue #24 schließen. | ta07 P3-b |
| H5 | Tabs doppelt gebaut (Haupt-Tabs, Untertitel-Editor): erst beim dritten Tab-Streifen vereinheitlichen. | ta05 T1 |

## Bewusst nicht anfassen (ta_10 Kategorie D)

- **Code-Splitting und Lazy Loading der Tabs** (ta07): spart ~17 ms und widerspricht D71/D108/D142.
- **Virtualisierung der Dateiliste** ohne Messung (ta07).
- **Token-Architektur, Radius-System, Schriftskala, Farbschemata** (ta05): der stärkste Teil, Vorbild für die Bausteine.
- **Keep-Schalter und Settings-Schalter in verschiedenen Farben** (ta05, D91).
- **Eigene Tooltip-Komponente, Spacing-Tokens, Storybook** (ta05): nicht nötig; siehe Widerspruch zu ta04 A7 oben.
- **Dichte Schrift, Flags als Buchstaben, „Remux all“ ohne Rückfrage, Undo über alle Dateien** (ta02): bewusste Entscheidungen.

---

## Abgleich mit der Wunschliste

| Wunsch | Berührt | Empfehlung |
|---|---|---|
| W1 „Enabled“ entfernen | G6 (mit Raster D14), G10, G24 | Zusammen mit dem Spaltenraster aus einer Quelle (D14) und der Matrix (G24) bauen. |
| W2 Nutzungs-Tracking, Tab „Usage“ | G26; liefert Daten für G23, G32 (F11), G35 (F17) | Vorher G26 (Palette je Schema), sonst nimmt die Heatmap still die Standardfarben. Kein Befund deckt W2 selbst ab, es ist ein neues Feature. |
| W3 „Compare cues“ per Kontextmenü | G13, G23 | Vorher G13 (sichtbare Mehrfachauswahl in der Untertitel-Liste). Die Aktion auch im „⋯“ anbieten, nicht nur per Rechtsklick. |
| W4 Pillen nur bei Abweichung | G10, G14 | Vorher G14 (`Pill`-Komponente). Erledigt den Pillen-Teil von G10. |
| W5 Online-Dateiliste: fehlende Untertitel, FPS | G27, G28 | Liste verbreiterbar machen (G27); Leerzustand „alle haben Untertitel“ (G28). |
| W6 Spalte „Source“ | G15, G14 | Source als Pill oder Dienst-Icon, aus G14. |
| W7 Eine Sprachspalte plus Schnellfilter | G15, G14, G25 | Schnellfilter als `ToggleChip` aus G14. |
| W8 Regeln automatisch speichern | **G1**, G32 (D8) | Auf alle Settings-Seiten ausdehnen, dann ist G1 (P1) erledigt. Schlüssel der Dienste bleiben „Check & save“. |
| W9 Suche in den Settings | **G19**, G20, G22 | Mit `settings-index.ts` und Abdeckungstest nach Style-Guide; Tools-Seite (G20) gleich mit ordnen. |
| W10 Desktop-Benachrichtigung | **G29**, G17 | Nur bei unfokussiertem Fenster, abschaltbar; Toast „Remux finished“ bleibt stehen (G17). |

Kein Wunsch berührt diese Befunde: G2–G5, G7–G9, G11, G12, G16, G18, G21, G30, G31, G33, G34, G36. Diese brauchen eigene Pläne.

## Vorschlag für die Reihenfolge

Sicherheitsnetz und Quick Wins zuerst, dann Bausteine vor den Wünschen, die sie brauchen.

1. **Tastatur und Fokus (S, ein Plan):** G2, G3, G4, G17, Flag-Kästchen aus G12, G35 A10, G22 (Wächter-Test + kleine Ausreißer).
2. **Performance (S–M, ein Plan, Rust):** G7 Teil a + G8, danach die Messung im Fenster aus ta07.
3. **Fremde Dateien (S, ein Plan, Rust):** G9, G30, G31.
4. **Gesperrte Knöpfe (M):** G5 mit `blockedProps` und Wächter-Test.
5. **Main ruhiger, mit W1 und W4:** G14 (Bausteine) → G6, G10, G11, G24.
6. **Settings, mit W8 und W9:** G1, G19, G20, Rest von G32 (D8).
7. **Online subtitles, mit W5–W7:** G15, G25, G27, G28.
8. **W3 mit G13 und G23.**
9. **W2 mit G26,** danach mit den Daten über G23, G32 (F11), G35 (F17) entscheiden.
10. **W10 mit G29.**
11. **Rest:** G16, G18, G21, G33, G34, G36 nach Messung, Hinweise H1–H5.

Größere Vorhaben mit Risiko: G1/W8 (Umbau aller Settings-Seiten), G6 (Layout, nur im Fenster prüfbar), G12-Token und G13 (Farbwerte in 20 Fassungen), G36 Teil-Events (nur bei Bedarf).
