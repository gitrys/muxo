# Accessibility-Audit (ta_04) – 2026-12-11

Stand: `main` bei `635a1fb` (v0.10.1). Prompt: `tiefenanalyse/ta_04_Accessibility.md`. Reine Analyse, keine Codeänderung.

## Umfang und Gewichtung

- **Schwerpunkt auf Wunsch des Nutzers:** Tastaturbedienung, sichtbarer Fokus, Kontraste. Screenreader und Farbenblindheit nur am Rand (eigener Abschnitt am Ende).
- **Mobile / Touch / virtuelle Tastatur / Portrait:** nicht anwendbar. Muxo ist eine Desktop-App für Windows und Linux (`AGENTS.md` Abschnitt 9); es gibt keine mobile Fassung. Zoom ist unten unter A12 behandelt.
- **Methode:**
  - Code gelesen: `src/components/ui/*`, `track-table.tsx`, `file-list.tsx`, `settings-form.tsx`, `waveform-dock.tsx`, `resize-handle.tsx`, `toaster.tsx`, `row-motion.tsx`, `shortcuts.ts`, `index.css` und die zehn Schemas in `src/themes/`.
  - Kontraste habe ich mit einem eigenen Skript (`/tmp/a11y/contrast.py`, nicht im Repo) aus den Tokens aller 20 Fassungen (10 Schemas × hell/dunkel) gerechnet. Es nutzt dieselbe WCAG-Formel wie `src/themes/contrast.test.ts` und dieselbe Mischung für Tönungen und Deckkraft.
  - Fokus-Klassen habe ich mit einem Skript über alle `<button>`, `<input>`, `<select>`, `<textarea>` und `<a>` in `src/**/*.tsx` gesucht (`/tmp/a11y/tags.py`).
- **Nicht ausgeführt:** die App selbst, axe oder ein Screenreader. Alles zum Laufzeitverhalten ist darum `[INFERRED]` oder `[HYPOTHESIS]` und so markiert.

## Was schon gut ist (verifiziert im Code)

- **Dialoge:** Radix `Dialog` (`ui/dialog.tsx`) bringt Fokusfalle, Esc und Rückgabe des Fokus mit. Der Schließen-Knopf hat einen Namen (`sr-only` „Close“).
- **Roving Tabindex** (ein Tab-Stopp, Pfeiltasten innen):
  - Haupt-Tabs (`app-tabs.tsx:62`)
  - Dateiliste (`file-list.tsx:425`)
  - Editor-Reiter (`subtitle-editor.tsx:235`)
  - Segment-Umschalter und Schemawahl (`settings-form.tsx:296`, `scheme-picker.tsx:73`)
  - Dienstauswahl (`service-picker.tsx:66`)
- **Tastenkürzel:** eine gemeinsame Liste (`lib/shortcuts.ts`) mit Übersicht in Settings › Keyboard und `aria-keyshortcuts`. Shift+F10 und die Menütaste öffnen die Kontextmenüs (D52, D44).
- **Fokusrückgabe bei Inline-Feldern** der Spurtabelle (`data-edit-opener`, `track-table.tsx:282`) und nach dem Verschieben in Listen (`list-controls.tsx:13`).
- **Kontraste:** `contrast.test.ts` prüft alle Schemas für Text auf `background`/`card`/`popover`, Bedeutungsfarben, Fokusring (volle Farbe) und Kategorien. Es gibt ein Schema „High contrast“.
- **Reduced Motion:** `row-motion.tsx` fragt `systemReducesMotion()` ab, Übergänge stehen unter `motion-safe:`. Spinner sind nötige Zustandsanzeigen.
- **Zustände nicht nur über Farbe:** Remux-Status mit Symbol und Text, Keep-Schalter mit „Keep“/„Remove“, „set by you“ mit `sr-only`-Text.
- **Sprache:** `index.html` hat `lang="en"`. Die meisten Symbol-Knöpfe haben `aria-label` (261 Stellen).

---

## 1. Liste der Probleme

Format je Finding: WCAG-Kriterium (Level) · Art · Priorität, dann Fundstelle, Evidenz, Szenario (Ausgangslage → Aktion → Ergebnis), betroffene Nutzer und Lösung.

### A1 – Fokusring mit halber Deckkraft ist zu schwach · 1.4.11 (AA), 2.4.7 (AA) · Problem · **P1**

- **Fundstelle:**
  - `src/components/ui/button.tsx:9`: `focus-visible:ring-ring/50 focus-visible:ring-[3px]`. Gilt für alle `<Button>`, das sind 279 Verwendungen.
  - Derselbe Stil an weiteren Stellen:
    - `track-table.tsx:96` (`FOCUS`: Flags, Keep-Schalter, Sprachkürzel, „was …“)
    - `original-language-picker.tsx:11` (`CHIP`)
    - `app-tabs.tsx` (Haupt-Tabs)
    - `settings-form.tsx` (Schalter, Segmente)
    - `settings-view.tsx`, `scheme-picker.tsx`, `subtitle-editor.tsx`, `bulk-editor.tsx`, `saved-as-line.tsx`
  - An 62 anderen Stellen steht dagegen `focus-visible:ring-2 focus-visible:ring-ring` mit voller Farbe. In der App gibt es also zwei Fokusstile.
- **Evidenz `[VERIFIED]` (gerechnet):** Der Ring mit 50 % Deckkraft hat gegen `background` diesen Kontrast:
  - **2,09–2,46:1** in allen hellen Schemas und in Default dunkel
  - 2,69–3,54:1 in den übrigen dunklen Schemas
  - nur High contrast liegt bei ≥ 3,1:1

  Gefordert sind 3:1 für den Fokusindikator. `contrast.test.ts` prüft nur die volle `--ring`-Farbe (5,6–12:1), nicht die Form, die tatsächlich gezeichnet wird.
- **Szenario:** Schema Nord hell, Detailkopf einer Datei → Tab über „Re-analyse“ und „Remove from list“ (`ghost`/`outline`) → um den Knopf liegt nur ein blassblauer Saum (2,1:1). Wo der Fokus steht, sieht man kaum. Bei `outline`-Knöpfen färbt sich zusätzlich der 1-px-Rahmen (`focus-visible:border-ring`), das hilft etwas. `ghost`- und `default`-Knöpfe haben das nicht.
- **Betroffen:** alle, die mit Tab arbeiten, also gerade der Nutzer selbst.
- **Lösung (zentral):** in `button.tsx` und an den genannten Konstanten `ring-ring/50 ring-[3px]` durch `ring-2 ring-ring` ersetzen, so wie es die übrigen 62 Stellen schon tun. Am besten eine gemeinsame Konstante, z. B. `FOCUS_RING` in `src/lib/`. In `contrast.test.ts` ist der Ring schon mit 3:1 geprüft. Mit der vollen Farbe deckt dieser Test dann ab, was wirklich gezeichnet wird.
- **Neues Usability-Risiko:** gering. `focus-visible` erscheint nicht bei Mausklick. Der Ring wird 2 px statt 3 px breit, ist dafür aber deutlich kräftiger.

### A2 – Fokus in Menüs und Auswahllisten nur über `bg-accent` · 2.4.7 (AA), 1.4.11 (AA) · Problem · **P1**

- **Fundstelle:**
  - Menüeinträge: `ui/dropdown-menu.tsx:59, 89, 109` und `ui/context-menu.tsx:12` (`focus:bg-accent`). Das betrifft alle „⋯“- und Rechtsklick-Menüs.
  - Listen: `tmdb-match.tsx:384`, `original-language-picker.tsx:187` und `visual-sync-mode.tsx:552` (`focus-visible:bg-accent`, sonst `outline-hidden`).
- **Evidenz `[VERIFIED]` (gerechnet):** `accent` gegen `popover`:
  - **1,09:1** in Default hell
  - 1,08:1 in Solarized dunkel
  - höchstens 1,80:1, auch in High contrast (1,38 / 1,60)

  Der markierte Eintrag ist das einzige Fokussignal.
- **Szenario:** Fokus auf einer Datei → Shift+F10 → ↓ ↓ → in Default hell ist der aktive Eintrag kaum vom Rest zu unterscheiden. Enter löst womöglich einen anderen Eintrag aus als erwartet, z. B. „Remove from list“ statt „Show in folder“.
- **Betroffen:** Tastaturnutzer, Menschen mit geringer Kontrastwahrnehmung und alle an hellen, spiegelnden Bildschirmen.
- **Lösung (zentral, drei Dateien plus drei Listen):** den hervorgehobenen Eintrag deutlicher machen, z. B. `data-[highlighted]:bg-primary/15` zusammen mit einem inneren Ring (`ring-2 ring-inset ring-ring`) oder einem linken Balken wie bei `ROW_SHOWN_IN_DETAILS`. Die Listen bekommen `focus-visible:ring-2 ring-inset ring-ring`.
- **Neues Usability-Risiko:** Radix setzt `data-highlighted` auch beim Darüberfahren mit der Maus. Ein kräftiger Ring würde dann bei jedem Hover erscheinen. Deshalb die Tönung verstärken und den Ring nur bei `:focus-visible` zeigen, oder einen dezenten Balken nehmen.

### A3 – Fokusverlust nach „Entf“ in der Dateiliste · 2.4.3 (A) · Problem · **P1**

- **Fundstelle:** `file-list.tsx:241–251`. Der Fall `remove` ruft `onRemove(targets)` auf, setzt den Fokus aber nicht neu. Die einzige `.focus()`-Stelle in der Datei ist `file-list.tsx:231`, und die gehört zu den Pfeiltasten.
- **Evidenz:**
  - `[VERIFIED]` Code: Die fokussierte Zeile (`<button>`) wird mit der Datei entfernt, und kein Code setzt den Fokus danach.
  - `[INFERRED]` Laufzeit: Der Fokus fällt auf `<body>`, das nächste Tab beginnt oben bei den Haupt-Tabs.
- **Szenario:** zehn Dateien, Fokus auf der fünften → Entf (zweimal, wenn „Ask before removing“ an ist) → die Datei ist weg, der Fokus auch. ↓ tut nichts, und man muss sich mit Tab durch Kopf, Seitenleiste und Dateikopf zurück in die Liste arbeiten.
- **Gleiches Muster vermutlich `[HYPOTHESIS]`:** „Remove from list“ (X) im Detailkopf und Profil löschen in `profiles-editor.tsx`. Prüfen: Knopf mit Tastatur auslösen, dann `document.activeElement` ansehen.
- **Lösung:** nach dem Entfernen die Zeile fokussieren, die an der Stelle der entfernten nachrückt (sonst die vorige), z. B. über `rows.current` in einem Effekt nach dem Update. Regressionstest in `file-list`-Komponententests (jsdom kann `activeElement` prüfen).

### A4 – Ränder von Feldern und Kästchen kaum sichtbar · 1.4.11 (AA) · Problem · **P2**

- **Fundstelle:**
  - Flag-Kästchen der Spurtabelle im Aus-Zustand: `track-table.tsx:1487` (`border-input bg-background`). Das gilt auch für den runden Default-Knopf.
  - Alle Textfelder und Auswahllisten: `FIELD` in `settings-form.tsx:8` und `tmdb-match.tsx:25`, `SELECT` in `sync-dialog.tsx:10`. Sie haben `border` = `--border` und `bg-background`, meist auf `card`, das in Default hell dieselbe Farbe hat.
- **Evidenz `[VERIFIED]` (gerechnet):** `--border`/`--input` gegen `background`:
  - **1,23:1** in Default hell
  - 1,23–1,92:1 in allen Schemas außer High contrast (6–10:1)
- **Szenario:** Default hell, Spurtabelle, Untertitelspur ohne Flags → die Kästchen für Forced, HI und Commentary sind fast unsichtbar (weiß auf weiß mit sehr hellem Rand). Man sieht nicht, wo man klicken kann; Position und Spaltenkopf lassen es nur erraten. Bei Textfeldern in Settings ist der Effekt kleiner, weil Beschriftung und Anordnung die Felder erkennbar machen.
- **Lösung:**
  - Flag-Kästchen (Quick Win): aus-Zustand mit `border-muted-foreground`, das sind ≥ 4,5:1 laut Test.
  - Felder (aufwendiger): ein eigener Token `--input` mit ≥ 3:1 gegen `background`/`card` in allen 20 Fassungen. `FIELD` und `SELECT` nehmen dann `border-input`. `contrast.test.ts` bekommt das Paar `input` auf `background`/`card` ≥ 3:1.
- **Neues Usability-Risiko:** Kräftigere Ränder machen die Settings optisch schwerer. Darum nur Felder und Kästchen ändern, nicht `--border` allgemein, denn Karten und Trenner dürfen blass bleiben.

### A5 – Gedimmte, aber bedienbare Bereiche unter dem Textkontrast · 1.4.3 (AA), 1.4.11 (AA) · Problem · **P2**

- **Fundstellen und Evidenz `[VERIFIED]` (gerechnet für `muted-foreground` mit Deckkraft auf `card`):**

  | Stelle | Was | Kontrast |
  |---|---|---|
  | `track-table.tsx:909` | Entfernte Spuren `opacity-70`. Sie bleiben klickbar (D97), die Ausnahme für inaktive Elemente gilt also nicht. | 2,72:1 Default hell, 2,72–4,3:1 in den anderen Schemas |
  | `profiles-editor.tsx:139, 625` | Ausgeschalteter Slot `opacity-60` auf einer bedienbaren Auswahlliste | 2,30:1 Default hell |
  | `track-table.tsx:601` | Play-Symbol bei gesperrtem mpv `opacity-50`, aber klickbar („Show mpv in Tools“) | Symbol 1,97:1 Default hell |
  | `cue-panel.tsx:149, 159` | Play-Symbole `text-muted-foreground/60` | 2,30:1 Default hell (Grafik braucht 3:1) |
  | `folder-entry-row.tsx:106` | Archive und Fremddateien `opacity-60` | 2,30:1 |

- **Szenario:** Spurtabelle mit drei entfernten Untertitelspuren → Sprache und Name der entfernten Spuren sind blassgrau auf weiß. Wer prüfen will, *was* entfernt wird (der Kern der App), muss genau hinsehen.
- **Lösung:** Dimmen nicht über die Deckkraft des ganzen Blocks lösen, sondern über ein Merkmal, das lesbar bleibt: entfernte Spur mit `text-muted-foreground` (4,5:1 geprüft) plus Durchstreichung oder einer Gruppenüberschrift „Removed“ (gibt es schon). Icons mindestens `text-muted-foreground` ohne `/60`.
- **Neues Usability-Risiko:** Entfernte und behaltene Spuren unterscheiden sich dann weniger stark. Die Gruppe „Removed“ trennt sie aber schon räumlich.

### A6 – `muted-foreground` auf Auswahl- und Hover-Tönung unter 4,5:1 · 1.4.3 (AA) · Problem · **P2**

- **Fundstelle:**
  - Ausgewählte Zeilen `bg-primary/10`: Dateiliste `file-list.tsx:432`, Seitenleiste `folder-entry-row.tsx:103`, Online-Ergebnisse
  - Hover `bg-accent` mit `text-muted-foreground` darin: Größe, Statuszeile, Pfade
- **Evidenz `[VERIFIED]` (gerechnet):**
  - `muted-foreground` auf `primary/10` über `card`: **4,10:1** Default hell, 4,09 Tokyo Night dunkel, 4,12 Rosé Pine dunkel, 4,15 Everforest hell
  - auf `accent`: 4,34 Default hell, **3,07** Tokyo Night dunkel, 3,25 Rosé Pine dunkel, 3,39 Everforest dunkel

  `contrast.test.ts` prüft diese Paare nicht.
- **Szenario:** Mehrfachauswahl in der Dateiliste (Default hell) → Größe und „7 tracks“ in den ausgewählten Zeilen liegen knapp unter AA. Beim Hover in Tokyo Night dunkel deutlich darunter.
- **Lösung:** Paare `muted-foreground` auf `accent` und auf `primary/10` über `card` ins Kontrast-Test aufnehmen und die Tokens je Schema leicht nachziehen (meist reicht 2–4 % Helligkeit bei `muted-foreground` oder `accent`).
- **Hinweis:** Hover ist nur ein kurzer Zustand. Für die Auswahl ist das Problem darum wichtiger als für den Hover.

### A7 – Gründe und Zusatzinfos nur im `title`, für die Tastatur unerreichbar · Best Practice (zu 1.3.1/3.3.2) · **P2**

- **Fundstelle:** 39 gesperrte Bedienelemente nennen ihren Grund nur im `title` (Skript `/tmp/a11y/dis.py`). Beispiele:
  - `track-table.tsx:461/473` (Undo/Redo)
  - `track-table.tsx:1139`
  - `audio-batch-list.tsx:95/105/130`
  - `subtitle-download.tsx:125/141`
  - `hi-preview-dialog.tsx:149`
  - `opensubtitles-settings.tsx:208`

  Insgesamt gibt es 378 `title=` und keine Tooltip-Komponente.
- **Evidenz `[VERIFIED]`:** Gesperrte `<button disabled>` sind nicht fokussierbar. Ein `title` erscheint ohnehin nur beim Darüberfahren mit der Maus, nie bei Tastaturfokus. Ein Teil der Gründe steht zusätzlich sichtbar als Notiz (Style Guide: „wenn das Menü ihn nicht schon sagt“). Welche das sind, habe ich nicht einzeln geprüft `[UNKNOWN]`.
- **Szenario:** Tastaturnutzer im Audio-Sync-Tab → Tab springt an „Measure all“ vorbei, weil der Knopf gesperrt ist → warum, erfährt man nicht.
- **Lösung (aufwendig, zentral):** eine kleine Tooltip-Komponente (Radix Tooltip ist schon Teil der Radix-Familie, wäre aber eine neue Dependency, also ein Stoppgrund). Sie erscheint bei Hover *und* Fokus. Für Knöpfe mit Sperrgrund `aria-disabled` statt `disabled`, damit sie im Tab-Weg bleiben und der Grund lesbar wird.
- **Neues Usability-Risiko:** mehr Tab-Stopps. Deshalb nur dort einsetzen, wo der Grund nicht schon sichtbar dasteht.

### A8 – Verschiebe-Pfeile der Spurtabelle: winzig und ohne eigenen Fokusstil · 2.5.8 (AA), Konsistenz · **P3**

- **Fundstelle:** `track-table.tsx:1184–1194`, `h-3 w-4` (16 × 12 px). Die beiden Pfeile stehen direkt übereinander, der Knopf hat weder `FOCUS` noch `outline-hidden`.
- **Evidenz `[VERIFIED]` Code:**
  - 12 px Höhe ohne Abstand verletzt die 24-px-Regel von 2.5.8, auch mit der Ausnahme für Abstände.
  - Beim Fokus erscheint der Standardring von WebView2 `[INFERRED]`. Er ist sichtbar, sieht aber anders aus als der Rest der App.
- **Lösung:** größere Trefferfläche (z. B. `h-4 w-5` mit Abstand, oder ein unsichtbares Polster per `before:`) und `FOCUS` aus A1.

### A9 – Markieren einer Strecke im Audio-Sync nur mit der Maus · 2.1.1 (A) · Problem · **P3**

- **Fundstelle:** `waveform-dock.tsx:1152–1186`. Eine Strecke markiert man durch Ziehen oder durch Klick auf eine Untertitelzeile im Canvas. „Loop“ (Taste L, `waveform-dock.tsx:830–836`) ist ohne Markierung gesperrt.
- **Evidenz `[VERIFIED]`:** Die Tastenliste `AUDIO_SYNC_SHORTCUTS` (`shortcuts.ts:132–146`) hat keine Taste zum Markieren. Der Canvas ist nicht fokussierbar.
- **Szenario:** nur Tastatur → Loop nie verfügbar.
- **Lösung:** zwei Tasten oder Knöpfe „Mark start here“ und „Mark end here“ an der Abspiellinie. Das ist eine neue Taste, also nach Abschnitt 11 erst nach Rückfrage. Für einen Maus-und-Tastatur-Nutzer ist das Problem gering.

### A10 – Größe der Bereiche im Audio-Sync nur per Ziehen · 2.5.7 (AA), 2.1.1 (A) · **P3**

- **Fundstelle:** `ui/resize-handle.tsx:22, 89`. `keyboard` ist nur bei der Ordner-Seitenleiste an, die Griffe im Audio-Sync sind nicht fokussierbar. Ein Doppelklick setzt nur zurück.
- **Lösung:** `keyboard` auch dort einschalten. Die Komponente kann es schon (Pfeiltasten, Home). Quick Win, sofern die zusätzlichen Tab-Stopps nicht stören.

### A11 – Fokus unter klebenden Tabellenköpfen · 2.4.11 (AA) · `[HYPOTHESIS]` · **P3**

- **Fundstelle:** `sticky top-0` in:
  - `track-table.tsx:368`
  - `subtitles-view.tsx:1078`
  - `audio-batch-list.tsx:161`
  - `subtitle-results.tsx:29`
  - `cues-dialog.tsx`, `compare-cues-dialog.tsx`, `hi-preview-dialog.tsx`

  Keine dieser Scrollflächen hat `scroll-padding-top`.
- **Hypothese:** Mit Shift+Tab nach oben bleibt die fokussierte Zeile teilweise unter dem 32 px hohen Kopf, weil Chromium beim Fokus-Scrollen „nearest“ nimmt und Sticky-Elemente nicht abzieht.
- **Prüfen:** lange Spurtabelle, nach unten scrollen, mit Shift+Tab hochlaufen.
- **Lösung:** `scroll-pt-8` am jeweiligen Scroll-Container.

### A12 – Zoom der App auf 130 % begrenzt · 1.4.4 (AA) · Hinweis · **P3**

- **Evidenz:** `docs/e2e-pending.md:66` (D78) nennt 70–130 % `[VERIFIED]` in der Doku, im Code nicht nachgerechnet. 1.4.4 verlangt 200 %.
- **Einordnung `[INFERRED]`:** Bei einer Desktop-App gilt auch die Anzeigeskalierung des Systems (Windows 150–200 %), und die wirkt auf WebView2 zusätzlich. Ein echtes Problem ist das nur, wenn das Layout bei System-200 % plus App-Zoom bricht. Das ist ungeprüft `[UNKNOWN]`.
- **Lösung:** keine Codeänderung nötig. Optional einen manuellen Test bei 200 % Systemskalierung in `docs/e2e-pending.md` aufnehmen.

### A13 – Mauszeiger im mpv-Bild nimmt die Tastatur mit · 2.1.2 (A) · `[HYPOTHESIS]` · **P3**

- **Evidenz:** `docs/decisions.md:2413` sagt `[VERIFIED in der Doku]`: „Hat das Bild den Fokus, ginge `.` an mpv“. Nach einem Klick ins eingebettete mpv-Fenster liegt der Fokus also in einem fremden Fenster.
- **Einordnung `[INFERRED]`:** Ob Tab oder Esc von dort zurückführen, ist offen. Nur per Maus erreichbar, für Nur-Tastatur-Nutzer also keine Falle.
- **Prüfen:** ins Bild klicken, dann Tab drücken.

---

## Am Rand: Screenreader und Farbe

- **Nur Farbe (1.4.1, A):** Der Serverpunkt im Kopf (`server-menu.tsx`, grün/orange/grau) trägt den Zustand sichtbar nur über die Farbe. Text gibt es nur im `title` und `sr-only` `[VERIFIED laut Style Guide 248]`. Für Farbenblinde ist grün/orange schwer zu trennen. P3, mögliche Lösung: Form oder Symbol je Zustand. Sonst trägt die App Zustände konsequent mit Symbol und Text.
- **Live-Regionen:** 88 × `role="alert"` und 42 × `role="status"`. Viele Fehlermeldungen sind beim ersten Rendern schon `alert`, ein Screenreader liest sie dann sofort vor. Das ist eher zu viel als zu wenig. Nur relevant mit Screenreader, P3, keine Aktion vorgeschlagen.
- **Tabellen:** Spurtabelle und Ergebnisse sind Raster aus `div` mit `role="table/row/cell"`. Das ist korrekt gesetzt, aber `<table>` wäre einfacher. Persönliche Präferenz, keine Aktion.
- **Canvas der Wellenformen:** `role="img"` mit sprechendem `aria-label` (`waveform-dock.tsx:1211`). Gut.

## 2. Priorisierung

| Prio | Finding | Art |
|---|---|---|
| P1 | A1 Fokusring 50 % zu schwach (Button und 9 weitere Dateien) | Problem, AA |
| P1 | A2 Fokus in Menüs und Listen nur über `bg-accent` (1,1:1) | Problem, AA |
| P1 | A3 Fokusverlust nach Entf in der Dateiliste | Problem, A |
| P2 | A4 Flag-Kästchen und Feldränder 1,2–1,9:1 | Problem, AA |
| P2 | A5 Gedimmte, bedienbare Bereiche (entfernte Spuren 2,7:1) | Problem, AA |
| P2 | A6 `muted-foreground` auf Auswahl und Hover 3,1–4,3:1 | Problem, AA |
| P2 | A7 Gründe nur im `title` | Best Practice |
| P3 | A8 Verschiebe-Pfeile 16 × 12 px, eigener Fokusstil fehlt | Problem, AA / Konsistenz |
| P3 | A9 Markieren im Audio-Sync nur mit der Maus | Problem, A (für diesen Nutzer gering) |
| P3 | A10 Größengriffe im Audio-Sync nur per Ziehen | Problem, AA |
| P3 | A11 Fokus unter Sticky-Köpfen | Hypothese |
| P3 | A12 Zoom 130 % | Hinweis |
| P3 | A13 Fokus im mpv-Bild | Hypothese |
| P3 | Serverpunkt nur Farbe | Problem, A (Rand) |

## 3. Quick Wins

1. **A1:** `ring-ring/50 ring-[3px]` → `ring-2 ring-ring` in `button.tsx` und den neun weiteren Dateien. Reine Klassenänderung.
2. **A2:** Menüeinträge in `dropdown-menu.tsx`/`context-menu.tsx` deutlicher hervorheben, die drei Listen mit innerem Fokusring.
3. **A4 (Teil):** Flag-Kästchen aus → `border-muted-foreground`.
4. **A3:** Fokus nach Entf auf die nachrückende Zeile, mit Komponententest.
5. **A10:** `keyboard` an den Audio-Sync-Griffen einschalten.
6. **A11:** `scroll-pt-8` an den Containern mit Sticky-Kopf (nach Bestätigung der Hypothese).

## 4. Technisch aufwendigere Änderungen

- **A4 (Felder) und A6:** Tokens in 20 Fassungen nachziehen, `contrast.test.ts` um die Paare `input`/`background`, `muted-foreground`/`accent` und `muted-foreground`/`primary-10` erweitern.
- **A5:** neues Konzept für „entfernt/aus“ ohne Deckkraft über den ganzen Block (Spurtabelle, Profile, Seitenleiste).
- **A7:** Tooltip-Komponente (neue Dependency, Stoppgrund) und `aria-disabled` an gezielten Stellen.
- **A9:** Tasten oder Knöpfe zum Markieren (neue Tasten, nur nach Rückfrage).

## 5. Zentrale Stellen, die mehrere Probleme auf einmal lösen

| Stelle | Löst |
|---|---|
| `src/components/ui/button.tsx` (eine Zeile) | A1 für 279 Knöpfe |
| Gemeinsame Konstante `FOCUS_RING` in `src/lib/` statt der vier lokalen `FOCUS`/`CHIP`-Varianten | A1 dauerhaft, A8 (Pfeile bekommen ihn mit) |
| `ui/dropdown-menu.tsx` + `ui/context-menu.tsx` | A2 für alle Menüs der App |
| `src/themes/contrast.test.ts` | Sichert A1, A4, A6 gegen Rückfälle, in allen Schemas |
| `FIELD` (`settings-form.tsx`) + `SELECT` (`sync-dialog.tsx`) + Token `--input` | A4 für alle Formulare |

## Offene Punkte / nicht geprüft

- Laufzeitverhalten (Fokus nach Entfernen, Sticky-Köpfe, mpv-Fokus) nur aus dem Code geschlossen. Die App lief nicht.
- Kein axe-Lauf, kein Screenreader-Test.
- Linux (WebKitGTK): Fokus-Standardring und Shift+F10 nicht betrachtet.
- Die Komponenten unter `settings/` habe ich nur stichprobenhaft gelesen. Die Fokus-Klassen aller Formularelemente sind per Skript erfasst, die Tab-Reihenfolge der Seiten nicht.
