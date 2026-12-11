# Audit ta05 – Design System

*2026-12-11 · nur gelesen, keine Codeänderungen · Stand `635a1fb` (v0.10.1)*

## Grundlage und Grenzen

- **Vorlage:** `tiefenanalyse/ta_05_Design_System.md`. Kein Vorgänger-Audit zu ta05.
- **Maßstab:** `docs/style-guide.md` (verbindlicher Style-Guide des Projekts), `src/index.css`, `src/themes/*.css`, `src/components/ui/*`, alle Komponenten unter `src/components/`.
- **Methode:** Code gelesen und mit `grep`/`perl` über `src/**/*.tsx|ts` (ohne Tests und `bindings.ts`) gezählt. Die Zählbefehle stehen bei den Zahlen oder sinngemäß im Abschnitt „Kennzahlen“; Mehrzeilen-JSX wurde mit `perl -0` erfasst, einzelne Treffer können trotzdem fehlen (Zahlen sind Untergrenzen). Kontrastwerte sind mit der WCAG-Formel aus den Token-Werten in `src/index.css` gerechnet (Python, Formel wie `src/themes/contrast.test.ts`).
- **Nicht ausgeführt:** kein `npm`, kein `cargo`, keine Tests, **App nicht gestartet**. Die Vorlage verlangt auch die sichtbare UI; die ließ sich in dieser Umgebung nicht prüfen (Tauri-App, kein Fenster). Aussagen über die Wirkung im Fenster sind deshalb `[INFERRED]` aus den Klassen; wo das Fenster nötig ist, steht ein Prüfschritt dabei.
- **Kennzeichnung:** `[VERIFIED]` Fundstelle gelesen bzw. Wert gerechnet, `[INFERRED]` daraus geschlossen, `[HYPOTHESIS]` unbestätigt (Prüfweg genannt), `[UNKNOWN]` nicht feststellbar.

## Gesamturteil

Muxo hat ein **explizites, gut gepflegtes Design System auf Token-Ebene**: Farben, Radien, Schatten und Schrift kommen zentral aus `src/index.css`, neun Farbschemata plus „Custom“ schalten nur Variablen um, und zwei Tests (`contrast.test.ts`, `registry.test.ts`) sichern Kontrast und Vollständigkeit. Die Disziplin bei den Tokens ist hoch: außerhalb von `ui/dialog.tsx` (die erlaubte Abdunklung `bg-black/50`) gibt es **keine einzige feste Tailwind-Farbe**, keine freie Schriftgröße (`text-[..]`) und keinen freien Radius (`rounded-[..]`) `[VERIFIED]`.

Die Schwäche liegt eine Ebene höher, bei den **Bausteinen**: Der Style-Guide beschreibt rund 40 Bausteine sehr genau, aber nur sieben davon gibt es als Komponente (`src/components/ui/`: button, dialog, dropdown-menu, context-menu, popover, menu-entries, resize-handle). Alles andere (Chips, Pills, Segment-Umschalter, Felder, Auswahlzeilen, Fehlerzeilen, Leerzustände) wird pro Datei als Klassen-String nachgebaut. Das ist heute noch weitgehend einheitlich, weil die Klassen sorgfältig abgeschrieben wurden, driftet aber bereits sichtbar (Fokusring, Auswahl, Segmente, Chips). Zusätzlich verweist der Style-Guide auf Dateien aus der alten App, die es in Muxo nicht gibt, und der angekündigte Wächter-Test für die Verbotsliste fehlt.

Das Problem ist also **zu wenig Abstraktion bei Bausteinen, nicht zu viel**. Überabstraktion wurde nicht gefunden: `Button` hat genau die shadcn-Varianten, `DialogContent` ist schlank, keine Komponente hat ausufernde Props.

Ein Befund betrifft die Barrierefreiheit direkt (D1, Fokusring unter 3:1); er überschneidet sich mit ta04.

## Übersicht

| Nr. | Befund | Priorität | Bezug zur nächsten Iteration |
|---|---|---|---|
| D1 | Zwei Fokusring-Systeme; das von `Button` liegt mit ~2,2–2,5:1 unter 3:1 | **P1** | alle neuen Knöpfe (#2, #3, #8, #9) |
| D2 | Chips und Pills ohne Komponente: drei Filter-Chip-Fassungen, ~15 Pill-Strings, HI als Warnfarbe | **P2** | **#4, #6, #7** |
| D3 | Auswahl- und Hover-Stil von Zeilen in jeder Liste anders; `selection-styles.ts` fehlt | **P2** | **#3**, #5, #7 |
| D4 | Segment-Umschalter siebenmal gebaut, zwei sehen anders aus | **P2** | #2, #7 |
| D5 | `Button` fehlt eine kompakte Größe: >60 Überschreibungen, fünf Knöpfe unter 24 px | **P2** | alle |
| D6 | Style-Guide verweist auf fehlende Dateien; Wächter-Test für Abschnitt 9 fehlt | **P2** | **#9** (Muster `settings-index.ts`) |
| D7 | Bulk-Matrix: Text auf `/20`-Tönung unter 4,5:1; Hover über `brightness` | **P2** | **#1** |
| D8 | Der Markierungspunkt bedeutet fünf verschiedene Dinge | P3 | **#8** |
| D9 | Dialoge: jede Stelle wiederholt Layout-Klassen, zehn Breiten | P3 | #2, #3 |
| D10 | Felder und Checkboxen: vier Feld-Konstanten, Checkbox in zwei Größen | P3 | #7, #9 |
| D11 | Fehlerzeile, Banner, Leerzustand ohne Komponente (≈60 / 15 / 11 Fassungen) | P3 | #5, #8 |
| D12 | `--chart-*` und `--waveform-added` nicht je Schema, nicht getestet; Dateiarten nutzen `chart` statt `category` | P3 | **#2** (Heatmap, Fluss-Diagramm) |
| D13 | Einzelne Abweichungen von der Skala (Schrift, Radius, `outline-none`, Schatten, Pixelwerte) | P3 | #1 |
| D14 | Spurtabelle: Spaltenraster und Mindestbreiten von Hand gerechnet, an drei Stellen | P3 | **#1** |
| T1 | Tabs doppelt gebaut (Haupt-Tabs, Untertitel-Editor) | Hinweis | #2 |

Priorität nach der Folge: P1 = Bedienfehler für Tastaturnutzer überall; P2 = sichtbare Inkonsistenz oder Lesbarkeit, die mit jedem neuen Feature wächst; P3 = Wartbarkeit, kleine Abweichungen.

---

## Befunde

### D1 – Zwei Fokusring-Systeme; der von `Button` erreicht keine 3:1 · P1

1. **Problem:** Es gibt zwei Fokusringe. Style-Guide Abschnitt 7 schreibt `focus-visible:ring-2 focus-visible:ring-ring` vor (62 Stellen). `ui/button.tsx` und 13 weitere Stellen nutzen den shadcn-Ring `focus-visible:ring-[3px] focus-visible:ring-ring/50`. Bei 50 % Deckkraft liegt der Ring gegen den Untergrund bei rund **2,2:1 (hell) und 2,4–2,5:1 (dunkel)** im Standard-Schema `[VERIFIED, gerechnet: ring 221 83% 50.5% auf weiß 5,68:1 voll, 2,24:1 halb; dunkel 217 70% 65% auf 220 6% 9% 6,13:1 voll, 2,46:1 halb]`. WCAG 1.4.11 verlangt 3:1 für Fokusanzeigen.
2. **Fundstelle:** `src/components/ui/button.tsx:9`; `track-table.tsx:96` (`FOCUS`), `:338`; `original-language-picker.tsx:11` (`CHIP`); `app-tabs.tsx:65`; `subtitles/subtitle-editor.tsx:238`; `settings/settings-form.tsx:179, 301, 370`; `settings/settings-view.tsx:198`; `settings/scheme-picker.tsx:79`; `saved-as-line.tsx:104`; `bulk-editor.tsx:297`. Gegenstück: `online-subtitles-tab.tsx:85`, `service-picker.tsx:8` (`FOCUS` mit `ring-2 ring-ring`), `ui/dialog.tsx` (Schließen-Knopf, `ring-2`).
3. **Betroffen:** alle ~280 `<Button>` (Zählung `perl -0` über `<Button\b`), Haupt-Tabs, Editor-Tabs, Segment-Umschalter in Settings, Filter-Chips im Sprachdialog.
4. **Ursache:** `button.tsx` ist aus shadcn übernommen und behält dessen Ring; neue Bausteine haben mal die eine, mal die andere Vorlage kopiert. `contrast.test.ts` prüft den Ring mit voller Deckkraft und sieht die 50 % nicht `[VERIFIED]` (Test liest nur `--ring`).
   - `[INFERRED]` Bei `variant="outline"` färbt `focus-visible:border-ring` zusätzlich den 1-px-Rand voll ein, dort ist der Fokus sichtbar. Bei `ghost` (≈ 120 Knöpfe) und `default` gibt es keinen Rand; dort bleibt nur der blasse Ring.
5. **Vorschlag:** Ein Fokusring für alles: `@utility focus-ring` in `src/index.css` (`outline-hidden` + `focus-visible:ring-2 ring-ring`, bei Bedarf `ring-inset`-Variante für Tabs und Zeilen), in `button.tsx` und den 13 Stellen einsetzen. `contrast.test.ts` braucht keinen Umbau, wenn der Ring wieder voll deckt.
6. **Nutzen:** Tastaturfokus überall erkennbar; eine Regel statt zwei.
7. **Aufwand:** S (eine Utility, ~15 Klassen ersetzen, Sichtprüfung). Schätzung.
8. **Trade-offs:** weicht vom shadcn-Original ab (Updates aus shadcn dann von Hand). Der 2-px-Ring wirkt härter als der weiche 3-px-Halo; Prüfung im Fenster nötig. Überschneidung mit ta04 (Accessibility).

### D2 – Chips und Pills ohne Komponente · P2

1. **Problem:** Der Style-Guide kennt Filter-Chip, Mehrfachauswahl-Chip (`ToggleChip`), Info-Chip, Status-Pill, Fit-Pill, Vorschlags-Pill und Missing-Pill. Es gibt keine davon als Komponente.
   - **Filter-Chip dreimal:** `file-list.tsx:363-366` (inline, `gap-1 px-2`, `ring-2`), `original-language-picker.tsx:11-13` (`CHIP`/`CHIP_ON`/`CHIP_OFF`, `gap-1.5 px-2.5`, `ring-[3px] ring-ring/50`), `tmdb-match.tsx:235` (nutzt `CHIP`). Gleiche Funktion, unterschiedliche Abstände und Fokusringe `[VERIFIED]`.
   - **Mehrfachauswahl-Chip:** Style-Guide 6 sagt „Immer die Komponente verwenden, nicht nachbauen“ und nennt `ui/toggle-chip.tsx`. Die Datei gibt es nicht; die einzige Fassung steht inline in `online-subtitles-tab.tsx:870-885` `[VERIFIED]`.
   - **Info-Chip zweimal:** `original-language-dialog.tsx:21` (exportiert `INFO_CHIP`) und `online-subtitles/subtitle-details.tsx:6` (eigene Kopie, ohne `gap-1 shrink-0 tabular-nums`).
   - **Pills:** rund 15 verschiedene Klassen-Strings mit `rounded-pill` für Status-Pills, mit `px-1.5`, `px-2 py-0.5` oder `px-2 py-px` (Zählung: `grep -rhoE "[\"'\`][^\"'\`]*rounded-pill[^\"'\`]*[\"'\`]"`).
   - **Bedeutungsfarbe als Kategorie:** `SET_FLAG_PILL` (`subtitle-results.tsx:17`) färbt das vom Dienst gesetzte „HI“ und „Forced“ in `warning`. Style-Guide 1.2 und 2.4: Gelb heißt „prüfen“, Bedeutungsfarben nie für Arten. HI ist eine Eigenschaft, keine Warnung. `[VERIFIED]` Die Vorschlags-Pill („Forced?“) ist ebenfalls `warning`, nur umrandet; der Unterschied „gesetzt“/„vermutet“ steckt damit allein in Füllung und Fragezeichen.
2. **Fundstelle:** wie oben; außerdem `track-table.tsx:551, 1271, 1278` (VI- und Codec-Pills).
3. **Betroffen:** Dateiliste, Trefferliste „Online subtitles“, Sprachdialog, TMDB-Abgleich, Spurtabelle.
4. **Ursache:** Bausteine aus der alten App als Klassen übernommen; Konstanten entstehen dort, wo sie zuerst gebraucht werden, und werden dann teils importiert, teils kopiert.
5. **Vorschlag:** `src/components/ui/chip.tsx` mit drei schlanken Komponenten: `Pill` (`tone: neutral | primary | success | warning | destructive`, `variant: filled | outlined`), `FilterChip` (eine aktive Option, `aria-pressed`, Zähler) und `ToggleChip` (mehrere aktiv, Häkchen). `InfoChip` als Variante von `Pill` oder eigener Export. Für Flags, die eine Art und keine Wertung sind (HI, Forced, SDH), `tone="neutral"` oder ein eigenes `--category-*`-Token nach Style-Guide 2.4; „vermutet“ dann über `outlined` + „?“.
6. **Nutzen:** #4 (Pills Full/Forced/SDH nur bei Abweichung), #6 (Spalte „Source“ bei mehreren Diensten) und #7 (eine Sprachspalte plus Schnellfilter) bauen alle auf genau diese Bausteine. Mit Komponente sind es drei Aufrufe statt drei neuer Klassen-Strings.
7. **Aufwand:** M (Komponente + ~25 Stellen umstellen + Komponententests). Schätzung.
8. **Trade-offs:** Umstellen ändert Abstände an einigen Stellen leicht (px-2 → px-2.5). HI/Forced in Neutral nimmt der Trefferliste Farbe; das ist eine sichtbare UI-Entscheidung des Nutzers (Stoppgrund nach AGENTS.md 12).

### D3 – Auswahl und Hover von Zeilen in jeder Liste anders · P2

1. **Problem:** Style-Guide 2.3: Auswahl, Hover, Tastatur-Cursor und „im Detailbereich gezeigt“ **nur** über `src/lib/selection-styles.ts`, „nie eigene Auswahlfarben“. Die Datei gibt es nicht `[VERIFIED]` (`find src -iname "*selection-styles*"` leer). Stattdessen:

   | Liste | ausgewählt | Hover | „gezeigt“-Marke |
   |---|---|---|---|
   | Dateiliste `file-list.tsx:431-432` | `bg-primary/10 hover:bg-primary/15` | – | `border-primary/50` |
   | Ordner-Seitenleiste `folder-entry-row.tsx:103` | `bg-primary/10 hover:bg-primary/15` | `hover:bg-accent` | – |
   | Untertitel-Liste `subtitles-view.tsx:721` | `bg-primary/10` | `hover:bg-muted/50` | – |
   | Queue „Online subtitles“ `online-subtitles-tab.tsx:676` | `border-primary/50 bg-primary/10 hover:bg-primary/15` | – | – |
   | Trefferliste `subtitle-results.tsx:25-26` | `bg-primary/10 hover:bg-primary/15` | – | Balken `before:w-[3px]` |
   | TMDB-Treffer `tmdb-match.tsx:385` | `bg-primary/10` | `hover:bg-accent` | Balken `shadow-[inset_2px_0_0_hsl(var(--primary))]` |
   | Gruppenkopf `group-section-header.tsx:93` | `border-primary/50 bg-primary/10` | – | – |

   Dazu fünf Hover-Flächen für Zeilen und Knöpfe außerhalb von `ui/`: `hover:bg-accent` (34), `bg-muted` (6), `bg-muted/50` (5), `bg-accent/60` (4), `bg-accent/50` (3) (Zählung `grep -rhoE "hover:bg-…"`).
2. **Fundstelle:** Tabelle oben.
3. **Betroffen:** alle Listen mit Auswahl.
4. **Ursache:** Die zentrale Datei aus der alten App wurde nicht übernommen; jede Liste hat das Muster der zuletzt gebauten kopiert. `subtitle-results.tsx:24` sagt das selbst („bis `selection-styles.ts` entsteht“, Style-Guide 6, Fit-Pill).
5. **Vorschlag:** `src/lib/selection-styles.ts` mit `ROW_HOVER`, `ROW_SELECTED`, `ROW_SHOWN` (ein Balken, eine Breite, eine Technik) und `ROW_CURSOR`; die sieben Listen darauf umstellen.
6. **Nutzen:** #3 (zwei Untertitel per Strg-Klick markieren, dann „Compare cues“) braucht eine sichtbare Mehrfachauswahl in der Untertitel-Liste; sie hat heute den schwächsten Stil (kein Hover-Wechsel, keine „gezeigt“-Marke). #5 und #7 ändern die Queue und die Trefferliste.
7. **Aufwand:** S–M. Schätzung.
8. **Trade-offs:** Tabellen (`<tr>`) und Grid-Zeilen brauchen für den Balken ggf. zwei Fassungen (`before:` braucht `relative`, `<tr>` kann das nicht in jedem Browser); im Fenster prüfen.

### D4 – Segment-Umschalter siebenmal gebaut · P2

1. **Problem:** Der Segment-Umschalter (Style-Guide 6: `rounded-lg bg-muted p-0.5`, aktives Segment `bg-card shadow-sm font-semibold`) steht in sieben Dateien, jeweils mit eigener Logik:
   - gleich aussehend: `settings/settings-form.tsx:270-305` (`role="radiogroup"` mit Pfeiltasten), `group-view.tsx:156`, `online-subtitles-tab.tsx:818` und `:1232`, `settings/appearance-settings.tsx:53` (Zoom-Stufen) – alle `aria-pressed` ohne Pfeiltasten;
   - leicht anders: `settings/servers-settings.tsx:472-485` (aktiv `bg-background` statt `bg-card`, `outline-none`, `px-1.5 py-0.5`);
   - deutlich anders: `bulk-editor.tsx:196-210` (Rahmen `rounded-md border`, aktiv `bg-accent`), `subtitles/manual-sync-panel.tsx:99-113` (verbundene `outline`-Buttons, aktiv `border-primary/50 bg-accent`), `original-language-dialog.tsx:182-200` (zwei Filter-Chips).
2. **Fundstelle:** wie oben.
3. **Betroffen:** Settings, Gruppenansicht, Online subtitles, Bulk-Editor, manueller Sync, Sprachdialog.
4. **Ursache:** keine Komponente; `Segmented` in `settings-form.tsx` ist die einzige vollständige Fassung, wird aber nur in Settings benutzt.
5. **Vorschlag:** `Segmented` aus `settings-form.tsx` nach `ui/segmented.tsx` heben (Optionen, Wert, optional Icon und Zähler), die sechs anderen darauf umstellen. Bulk-Editor und manueller Sync bekommen dadurch dieselbe Optik.
6. **Nutzen:** gleiche Bedienung (Pfeiltasten) und gleiche Optik; der Tab „Usage“ (#2) und die Sprach-Schnellfilter (#7) können ihn direkt nutzen.
7. **Aufwand:** M. Schätzung.
8. **Trade-offs:** `radiogroup` und `aria-pressed` sind beide zulässig; man muss sich für eine Semantik entscheiden (Vorschlag: `radiogroup`, wie in Settings). Bulk-Editor und manueller Sync ändern ihr Aussehen (sichtbare Entscheidung).

### D5 – `Button` ohne kompakte Größe; Klickflächen unter 24 px · P2

1. **Problem:** Von ~280 Buttons nutzen 125+ `size="sm"` (h-8), **kein einziger** die Standardgröße `default` (h-9), obwohl Style-Guide 6 sie für Formulare vorsieht. Über 60 Buttons überschreiben `sm` zu `h-7 px-2 text-xs` (Style-Guide nennt das selbst „kompakt“), Icon-Knöpfe werden zu `size-7`, `size-6`, `h-6`, `h-5` umgebogen (Zählung `perl -0` über `<Button\b`, Variante|Größe|Höhe):

   | Variante \| Größe | Überschreibung | Anzahl |
   |---|---|---|
   | ghost \| sm | `h-7 text-xs` | 33 |
   | outline \| sm | `h-7 text-xs` | 21 |
   | ghost \| icon | `size-7` | 9 |
   | ghost \| icon-sm | `h-6` | 8 |

   Fünf `Button` liegen unter der Mindestfläche 24 × 24 px (Style-Guide 8) `[VERIFIED]`: `folder-sidebar/favorite-list.tsx:75, 85` (`h-3.5 w-5`, 14 px hoch, Favorit hoch/runter), `remux-status.tsx:81` (`ICON_BUTTON`, `h-[18px] w-5`), `folder-sidebar/folder-sidebar.tsx:547` (`h-5 w-5`), `track-table.tsx:1289` (`h-5 w-5`, Umbenennen), `track-table.tsx:1095` (`size-5`). Dazu drei von Hand gebaute Icon-Knöpfe ohne `Button`, ebenfalls unter 24 px: `bulk-editor.tsx:428` (`h-5 w-5`), `group-section-header.tsx:103` (`h-6 w-5`), `subtitles/cue-panel.tsx:159` (`h-5 w-5`).
2. **Fundstelle:** wie oben; Varianten in `ui/button.tsx:13-28`.
3. **Betroffen:** fast alle Leisten, Banner, Toasts, Settings.
4. **Ursache:** Muxo ist dichter als die alte App; die Größenstufen von shadcn wurden nicht nach unten erweitert.
5. **Vorschlag:** in `button.tsx` `size: "xs"` (`h-7 gap-1 px-2 text-xs`) und `"icon-xs"` (`size-7`) ergänzen, ggf. `"icon-2xs"` (`size-6`, die Untergrenze). Die Überschreibungen ersetzen; die fünf zu kleinen Knöpfe auf mindestens `size-6` bringen oder bewusst als Ausnahme mit Begründung in Style-Guide 10 eintragen.
6. **Nutzen:** Aufrufe lesbarer, keine Klassen-Konflikte über `cn()`, Mindestfläche durch die Größenstufe gesichert.
7. **Aufwand:** S für die Varianten, M für das Umstellen (mechanisch). Schätzung.
8. **Trade-offs:** Die Favoriten-Pfeile und Remux-Icons sitzen eng; größere Flächen brauchen dort Platz (Layout im Fenster prüfen).

### D6 – Style-Guide beschreibt Dateien, die es nicht gibt; Wächter-Test fehlt · P2

1. **Problem:** Der Style-Guide ist inhaltlich sehr gut, nennt aber als Fundstelle oder Pflichtbaustein Dateien aus der alten App, die in Muxo fehlen `[VERIFIED, find src -iname]`: `src/lib/selection-styles.ts` (2.3), `ui/toggle-chip.tsx` (6), `ui/tooltip` und `ui/toast` (6, „Dialog, Menü, Tooltip, Toast: immer die Komponenten aus `src/components/ui/`“; Tooltips sind native `title`, 374 Stellen; Toasts stehen in `components/toaster.tsx`), `settings/settings-index.ts` mit Abdeckungstest (6, „Neue Einstellung → Eintrag im Suchverzeichnis“), die Galerie „Settings → Appearance → Preview“ (3, 6), `drop-target-frame.tsx`, `queue-status.tsx`, `track-type-icon.tsx`, `delete-button.tsx`.
   - Abschnitt 9 („Verboten“) kündigt einen Wächter-Test an, der „mit dem Frontend entsteht“. Das Frontend steht, der Test fehlt `[VERIFIED]` (nur `contrast.test.ts` und `registry.test.ts` lesen CSS). Die Regeln werden heute nur durch Sorgfalt eingehalten; D13 zeigt die ersten Ausreißer.
2. **Fundstelle:** `docs/style-guide.md` Kopf („Fundstellen und Tests … stammen aus der alten App“), 2.3, 3 (Punkt 6), 6, 9, 10.
3. **Betroffen:** jeder, der nach dem Guide baut (auch Claude-Sitzungen).
4. **Ursache:** Guide 1:1 übernommen, Fundstellen nicht nachgezogen, als die Bereiche in Muxo entstanden.
5. **Vorschlag:** (a) Guide durchgehen: jede Fundstelle auf die Muxo-Datei umstellen oder als „noch nicht in Muxo“ markieren wie in Abschnitt 3 schon geschehen. (b) Wächter-Test `src/test/style-guard.test.ts` (vitest, liest `src/**/*.tsx` per `import.meta.glob(..., { query: "?raw" })`): feste Tailwind-Farben, `text-[…]`, `rounded-[…]` außer Ausnahmeliste, nacktes `rounded`, `outline-none`, `hsl(`/`#hex` in Klassen, `rounded-full` mit fester Anzahl je Datei (Sperrklinke wie in 9.5 beschrieben).
6. **Nutzen:** Der Guide wird wieder verlässlich; die Disziplin bei Tokens bleibt ohne Handarbeit erhalten. #9 (Suche in den Settings) hat mit `settings-index.ts` + Abdeckungstest schon ein beschriebenes Muster.
7. **Aufwand:** S (Test) + S (Guide). Schätzung.
8. **Trade-offs:** Der Test findet beim ersten Lauf die Ausreißer aus D13; die müssen zuerst behoben oder als Ausnahme eingetragen werden.

### D7 – Bulk-Matrix: Text auf `/20`-Tönung unter 4,5:1 · P2

1. **Problem:** Die Zellen der Matrix tragen Text (`3/5`, `×`, Anzahl, `text-2xs` = 11 px) in der Bedeutungsfarbe auf ihrer **20-%**-Tönung: `STATE_CLASS` und `FLAG_STATE_CLASS` (`bulk-editor.tsx:343-363`). Style-Guide 2.2 erlaubt hinter farbigem Text höchstens `/15`, weil nur bis dahin 4,5:1 garantiert und getestet ist. Gerechnet im Standard-Schema, Untergrund weiß bzw. `card`: success 4,23:1, destructive 4,16:1, warning 4,22:1 (hell), destructive 4,17:1 (dunkel) `[VERIFIED, gerechnet]`; bei `/15` jeweils ≥ 4,54:1. Für die anderen Schemata nicht gerechnet `[UNKNOWN]`.
   - „Flag an“ ist `bg-primary/35 text-foreground`; Hover ist `hover:brightness-125` statt einer Token-Fläche (`bulk-editor.tsx:583, 779`), das wirkt je Schema unterschiedlich stark `[INFERRED]`.
   - Zellen haben feste Pixelmaße `h-[22px]`, `w-[22px]`/`w-[52px]` (`:581, 601, 622`); 22 px liegt unter der Mindestfläche 24 px.
2. **Fundstelle:** `src/components/bulk-editor.tsx:215-217, 343-363, 581-601, 622, 779`.
3. **Betroffen:** Bulk-Editor (Matrix und Legende).
4. **Ursache:** Die Matrix braucht kräftigere Flächen, damit die Zustände bei vielen kleinen Zellen unterscheidbar sind; die Kontrastregel wurde dabei nicht nachgerechnet.
5. **Vorschlag:** Text in den Zellen `text-foreground` auf `/20` (Kontrast dann unkritisch, die Farbe trägt die Fläche) oder Tönung auf `/15` mit kräftigerem Rand. Hover über `hover:bg-…/25`-Stufe statt `brightness`. Zellmaße auf `h-6` (24 px) und `w-6`/`w-13` aus der Skala.
6. **Nutzen:** Lesbarkeit der Zahlen; im Zuge von **#1 („Enabled“ fällt aus der Matrix)** wird die Matrix ohnehin angefasst.
7. **Aufwand:** S. Schätzung.
8. **Trade-offs:** 24-px-Zellen machen die Matrix bei vielen Folgen breiter (D136/D157); im Fenster prüfen.

### D8 – Der Markierungspunkt bedeutet fünf Dinge · P3

1. **Problem:** Derselbe kleine Punkt `rounded-full bg-primary` steht für: „von dir gesetzt“ (`track-table.tsx:1496, 1545, 1574`, `bulk-editor.tsx:221, 589, 789`), „vom Standard abweichend“ (`settings/settings-form.tsx:67`), „ungespeicherte Änderungen“ (`app-tabs.tsx:73`, `settings/settings-view.tsx:204`), „neu“ (`folder-sidebar/folder-entry-row.tsx:113`); in Gelb „Änderungen am Untertitel“ (`subtitles/subtitles-view.tsx:140`). Größe (`h-1.5` / `h-2` / `size-2`) und Lage (`top-0.5 right-0.5` / `-top-1 -right-1 border-2`) wechseln.
2. **Fundstelle:** wie oben.
3. **Betroffen:** Spurtabelle, Bulk-Editor, Settings, Tabs, Seitenleiste, Untertitel-Tab.
4. **Ursache:** gewachsenes Muster, jeweils lokal sinnvoll.
5. **Vorschlag:** eine `Dot`-Komponente mit benannter Bedeutung (`manual`, `changed`, `new`) und fester Größe; „ungespeichert“ entfällt mit **#8 (Regeln automatisch speichern)** ohnehin. Bedeutungen im Style-Guide (Abschnitt 6, „Geänderter Wert“) zusammenführen.
6. **Nutzen:** Ein Punkt heißt überall dasselbe.
7. **Aufwand:** S. Schätzung.
8. **Trade-offs:** keine nennenswerten; `sr-only`-Texte bleiben je Stelle.

### D9 – Dialoge wiederholen Layout-Klassen; zehn Breiten · P3

1. **Problem:** Alle 16 `DialogContent`-Aufrufe wiederholen `flex flex-col gap-3 px-5 pt-4 pb-4` und meist `max-h-[85vh] max-w-[calc(100vw-2rem)]`, obwohl `ui/dialog.tsx:25` schon `flex flex-col max-h-[calc(100vh-2rem)] max-w-[calc(100%-2rem)]` setzt. Breiten: 26, 30, 34, 44, 48, 52, 60, 72 rem (plus `h-[42rem]`, `h-[46rem]`) `[VERIFIED, perl -0 über <DialogContent]`. `gap-3` vs. `gap-4` je Dialog.
2. **Fundstelle:** `power-countdown.tsx`, `season-subtitles-dialog.tsx`, `apply-edits-dialog.tsx`, `sync-dialog.tsx`, `cues-dialog.tsx`, `restore-notice-dialog.tsx`, `compare-cues-dialog.tsx`, `file-list-menu.tsx` (2×), `server-menu.tsx`, `remux-command-dialog.tsx`, `subtitles/assign-subtitles-dialog.tsx`, `subtitles/remove-subtitles-dialog.tsx`, `subtitles/hi-preview-dialog.tsx`, `online-subtitles/season-best-dialog.tsx`, `original-language-dialog.tsx`.
3. **Betroffen:** alle Dialoge.
4. **Ursache:** `DialogContent` hat kein Padding und keine Größenstufen.
5. **Vorschlag:** `DialogContent` bekommt Standard-Padding/-Abstand und `size: sm (30rem) | md (44rem) | lg (52rem) | xl (72rem)`; Sonderbreiten nur mit Grund. Optional `DialogFooter` für die Knopfreihe.
6. **Nutzen:** #3 nutzt den vorhandenen Compare-Cues-Dialog; neue Dialoge (#2, #9) entstehen ohne Kopieren.
7. **Aufwand:** S–M. Schätzung.
8. **Trade-offs:** Einige Dialoge ändern ihre Breite um wenige rem.

### D10 – Felder und Checkboxen: vier Feld-Konstanten · P3

1. **Problem:** Eingabefelder: `FIELD` in `settings/settings-form.tsx:8` (`h-7 text-xs bg-background`), `SELECT` in `sync-dialog.tsx:10` (`h-8 text-sm`), eine zweite `FIELD` in `tmdb-match.tsx:25` (`h-8 text-sm`, nicht exportiert), `NUMBER_FIELD` in `online-subtitles-tab.tsx:86` (`bg-card`, `disabled:opacity-60`), dazu Inline-Felder (Suche `file-list.tsx:352`). Checkboxen: `CHECKBOX` in `tri-box.tsx:4` (`size-4`), daneben vier Inline-Fassungen `h-3.5 w-3.5 accent-primary` (Zählung `grep -A3 'type="checkbox"'`).
2. **Fundstelle:** wie oben.
3. **Betroffen:** Settings, Dialoge, Online subtitles, Dateiliste, Audio-Sync.
4. **Ursache:** Konstanten liegen bei ihrer ersten Verwendung statt in `ui/`.
5. **Vorschlag:** `src/components/ui/field.ts` mit `FIELD` in zwei Größen (`sm` h-7/xs für Settings und Leisten, `md` h-8/sm für Dialoge und Suchformulare), `CHECKBOX` dorthin verschieben. Keine neue React-Komponente nötig, Klassen-Konstanten reichen (KISS).
6. **Nutzen:** einheitliche Felder; #7 und #9 (Suchfeld in Settings) bekommen das Feld fertig.
7. **Aufwand:** S. Schätzung.
8. **Trade-offs:** `bg-card` vs. `bg-background` ist im Guide nicht eindeutig (2.1: „Suchfeld“ `bg-card`, Felder `bg-background`); einmal festlegen.

### D11 – Fehlerzeile, Banner, Leerzustand ohne Komponente · P3

1. **Problem:** ≈ 60 Fehlerzeilen `<p role="alert" …>` in 15 Klassen-Varianten (`text-xs`/`text-sm`/`text-2xs`, `items-center`/`items-start`, `gap-1.5`/`gap-2`), davon 8 ohne `flex` und damit nach Lage der Klassen ohne Icon `[INFERRED]` (Style-Guide 7: „Text `text-destructive` + Icon“). Banner sind einheitlich (`rounded-lg border border-… bg-…/10 px-3 py-2 text-sm`) bis auf eines mit `rounded-md` und wechselnde Außenabstände. Leerzustände in 11 Fassungen (`py-6` vs. `py-10`, mit/ohne `flex-col`), Guide-Muster in 7 davon (Zählungen `grep -rhoE '<p role="alert" className="…"'` bzw. `text-center … text-muted-foreground`).
2. **Fundstelle:** verteilt; größte Gruppen in `settings/*`, `online-subtitles/*`, `subtitles/*`.
3. **Betroffen:** alle Bereiche mit Fehlermeldungen und leeren Listen.
4. **Ursache:** keine Komponente; Muster per Kopie.
5. **Vorschlag:** `ui/feedback.tsx` mit `InlineError` (Icon immer, Größe `xs|sm`), `Banner` (`tone`, Titel, Text, Aktionen) und `EmptyState`.
6. **Nutzen:** einheitliches Fehler- und Leerdesign; #5 („nur fehlende Untertitel“) braucht einen guten Leerzustand („Alle Dateien haben ihre Untertitel“).
7. **Aufwand:** M (viele Stellen, mechanisch). Schätzung.
8. **Trade-offs:** viele kleine Änderungen in einem Commit; lieber je Bereich umstellen.

### D12 – `--chart-*` und `--waveform-added` gelten in jedem Schema gleich · P3

1. **Problem:** `--chart-1…5` und `--waveform-added` stehen nur im Standard-Schema (`src/index.css`); keines der neun Schemata setzt sie (`grep -c` je Datei: 0) und `registry.test.ts:21-27` führt sie nicht als Pflicht, `contrast.test.ts:75` prüft sie nicht `[VERIFIED]`. Folge `[INFERRED]`: Wellenform „hinzugefügt“ und die Dateiart-Kürzel der Seitenleiste haben in Nord, Catppuccin usw. die Standardfarben. In Catppuccin liegt `--waveform-added` (24 95% 42%) fast auf `--category-subtitle` (20.9 94% 40.6%) – ob die beiden je nebeneinander stehen, ist `[UNKNOWN]`.
   - Die Ordner-Seitenleiste färbt Dateiarten mit `chart-2/3/4` (`folder-entry-row.tsx:16-19`), die Spurtabelle Video/Untertitel mit `category-*` (`track-table.tsx:102-104`). Dieselbe Art, zwei Farbquellen.
2. **Fundstelle:** wie oben.
3. **Betroffen:** Audio-Sync (Wellenform), Ordner-Seitenleiste; künftig jede Grafik.
4. **Ursache:** `chart-*` kam aus der alten App (D37) als „optional“, `waveform-added` mit D143 nur ins Standard-Schema.
5. **Vorschlag:** Seitenleiste auf `category-video`/`category-subtitle` umstellen (Archiv: eigenes Token oder neutral). `--waveform-added` in die Pflichtliste und den Kontrasttest (≥ 3:1, Grafik) aufnehmen. `chart-*` als Datenvisualisierungs-Palette entweder je Schema setzen oder bewusst schema-unabhängig dokumentieren.
6. **Nutzen:** **#2 (Tab „Usage“ mit Heatmap und Fluss-Diagramm)** braucht eine Palette, die in allen Schemata lesbar ist; heute würde sie stillschweigend die Standardfarben nehmen.
7. **Aufwand:** S (Seitenleiste, Test) bis M (Werte für 9 × 2 Schemata). Schätzung.
8. **Trade-offs:** Neun Schemata × hell/dunkel neue Werte; Kontrast für Heatmap-Overlays hängt zusätzlich vom Untergrund ab.

### D13 – Einzelne Abweichungen von der Skala · P3

Jeweils `[VERIFIED]`, jeweils klein, zusammen der Grund für den Wächter-Test (D6):

| Fundstelle | Abweichung | Regel |
|---|---|---|
| `subtitles/visual-sync-mode.tsx:375` | `text-lg` (18 px) | Schriftskala 4.1 (kein 18 px) |
| `group-section-header.tsx:49` | Abschnittslabel `text-xs font-bold tracking-wide uppercase` | 4.2: `text-2xs font-semibold tracking-wider` |
| `folder-sidebar/folder-entry-row.tsx:123` | nacktes `rounded` | 5: immer `rounded-sm` |
| `audio-sync/audio-batch-list.tsx:335` | Fortschrittsbalken `rounded-full` | 9.5: Balken `rounded-pill` |
| `settings/servers-settings.tsx:484`, `audio-sync/offset-chart.tsx:143`, `audio-sync/audio-sync-tab.tsx:1308` | `outline-none` | 11.1: `outline-hidden` |
| `ui/button.tsx:16` | `outline`-Variante mit `shadow-sm` | 1.1: keine Schatten auf Buttons |
| `remux-status.tsx:293` | Fußleiste `h-[49px]` | 5: keine Pixelwerte |
| `tmdb-match.tsx:385` | `hsl(var(--primary))` in einer Klasse | 9.3 (über Token, aber am System vorbei, siehe D3) |
| `section`-Labels | gleicher String ~30× inline, 2× als `SECTION_LABEL`-Kopie (`subtitle-download.tsx:11`, `subtitle-details.tsx:5`); Tabellenkopf `HEAD` 3× identisch (`cues-dialog.tsx:8`, `compare-cues-dialog.tsx:18`, `hi-preview-dialog.tsx:10`) | 6: „wiederverwenden, nicht nachbauen“ |

Vorschlag: mit dem Wächter-Test beheben; `SECTION_LABEL` und `TABLE_HEAD` in eine gemeinsame Datei (z. B. `ui/typography.ts`). Aufwand S.

### D14 – Spurtabelle: Spaltenraster von Hand gerechnet · P3

1. **Problem:** `track-table.tsx:68-87` legt die Spalten zweimal fest (`COLUMNS_LETTERS`, `COLUMNS_WORDS`), die Mindestbreiten als von Hand addierte Summe (`min-w-[62.25rem]`, `min-w-[73.75rem]`) und die Flag-Raster separat (`repeat(6,1rem)`, sechs Wortbreiten). Der Style-Guide (6, „Flags als Wörter“, „Spalten der Spurtabelle“) wiederholt dieselben Zahlen.
2. **Fundstelle:** `src/components/track-table.tsx:68-87`; `docs/style-guide.md` Abschnitt 6.
3. **Betroffen:** Spurtabelle, Bulk-Editor-Legende, Style-Guide.
4. **Ursache:** Tailwind braucht statische Klassen; Summen lassen sich nicht ableiten, ohne auf `style` auszuweichen.
5. **Vorschlag:** Spaltenbreiten als Zahlen in einer Liste halten und Raster plus Mindestbreite per `style={{ gridTemplateColumns, minWidth }}` daraus bilden (eine Quelle), oder mindestens einen Test, der die Summe gegen die Liste prüft.
6. **Nutzen:** **#1 („Enabled“ entfällt)** ändert die Flag-Spalte: heute sind dafür sechs Zahlen an drei Stellen plus Guide anzupassen.
7. **Aufwand:** S. Schätzung.
8. **Trade-offs:** Inline-`style` statt Klassen ist eine kleine Abweichung von der Tailwind-Linie.

### T1 – Tabs doppelt gebaut · Hinweis

`app-tabs.tsx:45-85` und `subtitles/subtitle-editor.tsx:225-250` sind fast gleich (Tablist, Pfeiltasten, `border-b-2`, aktiv `border-primary text-primary`), unterscheiden sich in Höhe und Abstand. Bei zwei Fassungen lohnt eine gemeinsame Komponente noch nicht (YAGNI); erst wenn ein dritter Tab-Streifen entsteht. Der Tab „Usage“ (#2) kommt in die vorhandenen Haupt-Tabs und braucht keinen dritten.

---

## Was bleiben soll

- **Token-Architektur** (`src/index.css`, HSL ohne `hsl()`, `@theme inline`, `:where(:root)`), die neun Schemata und „Custom“ mit den beiden CSS-Tests. Das ist der stärkste Teil und sollte das Vorbild für die Bausteine sein.
- **Radius-System** (`--radius`, `--radius-pill`, `rounded-pill` als eigene Utility) und die Schatten-Tokens mit der `none`-Falle dokumentiert.
- **Schriftskala** mit `text-2xs` als Untergrenze: 467× `text-xs`, 176× `text-sm`, 137× `text-2xs`, 14× `text-base`, 5× `text-xl`, 1× `text-lg` (Zählung `grep -rhoE "\btext-(2xs|xs|sm|base|lg|xl)"`).
- **`Button` als Knopf** für ~280 Stellen. Die 69 rohen `<button>` sind bei Durchsicht aller Treffer (`perl -0` über `<button\b`, Rolle und Klassen) ganz überwiegend Bausteine mit eigener Rolle (Zeilen, Tabs, Chips, Segmente, Matrix-Zellen, Checkboxen, Links) `[VERIFIED]`; nur drei kleine Icon-Knöpfe sind von Hand nachgebaut (siehe D5).
- **`lib/blocked.ts`** (gesperrt mit Grund, Style-Guide 7) als gutes Beispiel für eine zentrale Zustandsregel.
- **Bewusst unterschiedlich bleiben:** Keep-Schalter (grün, `KeepSwitch`) und Settings-Schalter (Akzent, `Switch`) – unterschiedliche Bedeutung, D91. Sie können sich die Form teilen (`ui/switch.tsx` mit `tone`), sollen aber verschieden gefärbt bleiben. Ebenso Filter-Chip (eine Option, gefüllt) und ToggleChip (mehrere, Häkchen), wie der Guide begründet.

## Vorschlag: Struktur des Design Systems

Ohne neue Dependency, ohne neues Design, nur die vorhandenen Muster an einen Ort:

```
src/index.css                 Tokens (unverändert) + @utility focus-ring
src/themes/                   Schemata (+ waveform-added/chart-* nach D12)
src/lib/selection-styles.ts   ROW_HOVER, ROW_SELECTED, ROW_SHOWN, ROW_CURSOR      (D3)
src/components/ui/
  button.tsx                  + size xs, icon-xs, icon-2xs; Fokusring nach D1     (D1, D5)
  dialog.tsx                  + Standard-Padding, size sm|md|lg|xl                 (D9)
  chip.tsx                    Pill, FilterChip, ToggleChip, InfoChip               (D2)
  segmented.tsx               aus settings-form.tsx gehoben                        (D4)
  switch.tsx                  Form gemeinsam, tone success|primary                 (Bleiben)
  field.ts                    FIELD sm|md, CHECKBOX                                 (D10)
  feedback.tsx                InlineError, Banner, EmptyState, Dot                  (D8, D11)
  typography.ts               SECTION_LABEL, TABLE_HEAD                             (D13)
src/test/style-guard.test.ts  Verbotsliste aus Style-Guide 9                       (D6)
docs/style-guide.md           Fundstellen auf Muxo-Dateien                          (D6)
```

Bewusst **nicht** vorgeschlagen: eigene Tooltip-Komponente (native `title` reicht für eine Desktop-App und ist überall gleich), Spacing-Tokens (die Tailwind-Skala mit 2-px-Raster funktioniert, Abstände sind ohne freie Werte), ein Tabs-Baustein (T1), Storybook oder eine Galerie (die alte App hatte sie; für ein Ein-Personen-Projekt reicht der Wächter-Test).

## Reihenfolge und Bezug zur nächsten Iteration

| Schritt | Inhalt | vor welchem Punkt der Iteration |
|---|---|---|
| 1 | D1 Fokusring + D6 Wächter-Test (+ D13 als dessen erste Funde) | unabhängig, zuerst (klein, P1) |
| 2 | D2 `ui/chip.tsx` | **vor #4, #6, #7** |
| 3 | D3 `selection-styles.ts` | **vor #3** (Strg-Klick-Auswahl in der Untertitel-Liste) |
| 4 | D7 + D14 Matrix und Spurtabellen-Raster | **zusammen mit #1** |
| 5 | D12 Paletten-Tokens | **vor #2** (Heatmap, Fluss-Diagramm) |
| 6 | D8 Markierungspunkt | **mit #8** (der Punkt „ungespeichert“ entfällt) |
| 7 | D4, D5, D9, D10, D11 | nach Gelegenheit, je Bereich |

#10 (Desktop-Benachrichtigung) berührt das Design System nicht.

## Kennzahlen (Befehle)

- Feste Tailwind-Farben außerhalb `ui/`: 0 – `grep -rnoE "\b(text|bg|border|ring|…)-(slate|gray|…|white|black)(-[0-9]+)?(/[0-9]+)?\b" src` → nur `ui/dialog.tsx:21 bg-black/50`.
- Freie Schriftgrößen `text-[…]`: 0. Freie Radien `rounded-[…]`: 0. Freie Abstände `p-[…]`, `gap-[…]`, `m-[…]`: 0.
- Radien: `rounded-md` 102, `rounded-sm` 43, `rounded-pill` 38, `rounded-lg` 36, `rounded-full` 23, `rounded-xl` 2, nacktes `rounded` 1.
- Fokus: `ring-2 ring-ring` 62, `ring-[3px] ring-ring/50` 13 + `ui/button.tsx`.
- Buttons: ~280 `<Button>`, 69 rohe `<button>` (drei davon nachgebaute Icon-Knöpfe, D5).
- z-Index: `z-10` (6), `z-20` (1), `z-30` (1), `z-50` (8) – klein und schlüssig, kein Handlungsbedarf.
- Animation: `animate-spin` 45, `transition-colors` 12, `transition-transform` 9; Dauern nur in `lib/row-motion.ts` und einmal `duration-200` – schlüssig.
