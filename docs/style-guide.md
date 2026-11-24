# Style Guide – Muxo

Verbindlich für jede neue oder überarbeitete Oberfläche. Übernommen aus MKV Track Worker (`../_dev_trackworker/docs/style-guide.md`, Stand 2026-11-17) und an Muxo und Tailwind 4 angepasst.

**Referenz ist der Main-Tab**: Alle Regeln hier sind aus seinen tatsächlich verwendeten Klassen abgeleitet. Bis Muxo einen eigenen Main-Tab hat, ist das der Main-Tab der alten App. Was hier nicht steht, dort nachsehen und dann hier ergänzen – nicht neu erfinden.

**Fundstellen und Tests:** Dateien in Klammern (`main-queue.tsx`, `selection-styles.ts` …) und genannte Tests (`tests/…`) stammen aus der alten App. In Muxo entstehen sie mit dem jeweiligen Bereich; bis dahin gelten die Regeln ohne automatische Prüfung. Der Wächter-Test für Abschnitt 9 wird mit dem Frontend angelegt.

---

## 1. Grundsätze

1. **Flach und ruhig.** Keine Schatten auf Buttons, Feldern, Karten. Schatten nur bei Schwebendem (Dialog, Menü, Toast, Tooltip) und beim aktiven Segment eines Umschalters.
2. **Farbe nur mit Bedeutung.** Grau ist der Normalfall. Farbe heißt immer etwas: Blau = Akzent/Auswahl/Fortschritt, Grün = fertig/ok, Gelb = prüfen/Warnung, Rot = Fehler/entfernen.
3. **Bedeutung nie nur über Farbe.** Immer zusätzlich Icon, Wort oder Form (Status-Icon + Text, Punkt + Zahl).
4. **Alle Farben über Tokens.** Hell/Dunkel (und jedes künftige Schema) schaltet allein die CSS-Variablen um – Komponenten wissen nichts vom Theme.
5. **Gleiche Aktion, gleiche Gestalt.** Ein Baustein aus Abschnitt 6 wird wiederverwendet, nicht nachgebaut.

---

## 2. Farben

Definiert in `src/index.css` (`:root` = hell, `.dark` = dunkel), als Tailwind-Klassen verfügbar über den `@theme`-Block in derselben Datei (Tailwind 4, keine `tailwind.config.js`). Jede Klasse geht auch mit Deckkraft (`bg-primary/15`) und Zuständen (`hover:`).

### 2.1 Flächen und Text

| Token | Klasse(n) | Wofür |
|---|---|---|
| `background` / `foreground` | `bg-background`, `text-foreground` | Seitengrund, Haupttext; Grund von Listen und Eingabefeldern |
| `card` | `bg-card` | Kopf-/Fußleisten, Run-Dock, klebende Tabellenköpfe, Suchfeld |
| `popover` | `bg-popover` | Menüs, Dropdowns, Tooltips |
| `muted` / `muted-foreground` | `bg-muted`, `text-muted-foreground` | Chips, Balkengrund, Segment-Umschalter; Nebentext, Icons, Labels |
| `accent` | `bg-accent` | Hover von Buttons und Menüeinträgen |
| `secondary` | `bg-secondary` | Button-Variante `secondary` |
| `border` / `input` | `border` (Standardfarbe), `border-input` | Alle Rahmen und Trennlinien (1 px) |
| `ring` | `ring-ring` | Fokusring |

### 2.2 Bedeutungsfarben

| Bedeutung | Token | Text / Icon | Fläche | Rahmen |
|---|---|---|---|---|
| Akzent, Auswahl, Fortschritt, „läuft“ | `primary` | `text-primary` | `bg-primary/5` … `/15` | `border-primary/50` |
| Fertig, ok, behalten | `success` | `text-success` | `bg-success/15` | `border-success/30` |
| Prüfen, Warnung, unsicher | `warning` | `text-warning` | `bg-warning/10` … `/15` | `border-warning` |
| Fehler, entfernen, stoppen | `destructive` | `text-destructive` | `bg-destructive/10` | `border-destructive` |

Volle Flächen (`bg-primary` + `text-primary-foreground`) nur für die eine Hauptaktion eines Bereichs und für Fortschrittsbalken.

Jede Bedeutungsfarbe dient **zugleich als Text und als Fläche**. Ihre Werte sind so gewählt, dass Text in dieser Farbe auf `card` und auf der eigenen Tönung bis `/15` mindestens 4,5:1 erreicht, und dass `-foreground` auf der vollen Fläche ebenso lesbar ist (`tests/theme-contrast.test.ts`). Deshalb: Tönungen hinter farbigem Text höchstens `/15`; kräftigere Tönungen (`/20`, `/25`) nur als Hover-Zustand. Der Zustand „scharf“ (zweiter Klick entfernt) ist rot: `text-destructive` auf `bg-destructive/10` bzw. `/15`, nicht Orange oder Gelb – Gelb heißt „prüfen“.

### 2.3 Dauerhafte Muster aus dem Main-Tab

- **Ausgewählte Zeile / Hover / Tastatur-Cursor / „im Detailbereich gezeigt“:** nur über `src/lib/selection-styles.ts` (`ROW_SELECTED`, `ROW_HOVER`, `ROW_CURSOR_KEYBOARD`, `ROW_SHOWN_IN_DETAILS`). Nie eigene Auswahlfarben.
- **Drop-Ziel:** `border-2 border-dashed border-primary` (`src/components/main/drop-target-frame.tsx`), Fläche optional `bg-primary/10`.
- **Abdunklung hinter Dialogen:** `bg-black/50` bzw. `/60` – einzige erlaubte Nicht-Token-Farbe.

### 2.4 Kategorie-Farben

Kategorie-Farben unterscheiden **Arten** voneinander und haben keine Wertung wie ok/Fehler. Sie werden nie für Status verwendet, und Bedeutungsfarben nie für Kategorien.

| Token | Klassen | Wofür |
|---|---|---|
| `category-video` | `text-category-video`, `bg-category-video/15` | Spurtyp Video (Icon in der Spurtabelle) |
| `category-audio` | `text-category-audio`, `bg-category-audio/15` | Spurtyp Audio |
| `category-subtitle` | `text-category-subtitle`, `bg-category-subtitle/15` | Spurtyp Untertitel |

Muster: Icon in der Kategoriefarbe auf ihrer 15-%-Tönung (`track-type-icon.tsx`); Kontrast ≥ 3:1 (Grafik). Weitere Kategorien (z. B. Regeltypen der Settings) bekommen eigene `--category-*`-Tokens nach demselben Muster.

---

## 3. Ein neues Farbschema anlegen

> **Muxo:** Dieser Abschnitt gilt erst mit Theme-Galerie und eigenem Farbschema (Feature-Inventar 11.2, „Später“). Bis dahin gibt es nur das Standard-Schema in `src/index.css`. Abweichungen bis dahin: Die `dark:`-Variante greift unter jeder `.dark`-Klasse, ohne die `light`-Ausnahme aus Punkt 7. Schrift und Schatten stehen fest im `@theme`-Block statt als überschreibbare Tokens (Punkt 8). `--chart-1` bis `--chart-5` gibt es seit der Ordner-Seitenleiste (D37), mit den Werten der alten App. Pfade wie `src/themes/`, `shared/startup-appearance.ts`, `electron/…` und `tailwind.config.js` beschreiben die alte App, die genannten Pläne (`plan-*.md`) liegen in `../_dev_trackworker/docs/plans/`. In Tailwind 4 wird die Dark-Variante aus Punkt 7 mit `@custom-variant dark (…)` in `src/index.css` gesetzt.

Ein Schema ist **eine CSS-Datei mit zwei Variablenblöcken** (hell und dunkel) plus je ein Eintrag in zwei Listen (Schemata, Startfarben). Keine Komponente wird angefasst.

1. Datei `src/themes/<id>.css` anlegen (Vorbild: `src/themes/warm.css`) mit genau zwei Blöcken: `.theme-<id> { … }` (hell) und `.theme-<id>.dark { … }` (dunkel). Jeder Block setzt **alle** Variablen: `--background`, `--foreground`, `--card`, `--card-foreground`, `--popover`, `--popover-foreground`, `--primary`, `--primary-foreground`, `--secondary`, `--secondary-foreground`, `--muted`, `--muted-foreground`, `--accent`, `--accent-foreground`, `--destructive`, `--destructive-foreground`, `--success`, `--success-foreground`, `--warning`, `--warning-foreground`, `--border`, `--input`, `--ring`, `--category-video`, `--category-audio`, `--category-subtitle` (`--radius`, `--chart-*` und die Form-Tokens aus Punkt 8 optional). Fehlt eine, schiene dort das Standard-Schema durch – `tests/themes-registry.test.ts` meldet das mit Namen.
2. Werte als HSL **ohne** `hsl()` schreiben (`220 6% 9%`), wie die vorhandenen.
3. In `src/themes/index.ts` die Datei importieren (`import "./<id>.css"`) und einen Eintrag `{ id, label, description }` in `THEMES` ergänzen. Ab dann steht das Schema in Settings → Appearance → Color scheme (mit Farbvorschau), wird als `gui.theme` gespeichert und vom Mond-Knopf zwischen hell und dunkel umgeschaltet.
   **Startfarbe:** in `shared/startup-appearance.ts` (`STARTUP_BACKGROUNDS`) `<id>: { light, dark }` mit `--background` beider Blöcke als Hex eintragen. Damit startet die App gleich im Schema (Fensterfarbe und Klassen vor dem ersten Bild, siehe `index.html`). `tests/startup-appearance.test.ts` vergleicht mit der CSS-Datei und nennt bei Abweichung die richtigen Werte.
4. Kontrast einhalten (WCAG AA). `tests/theme-contrast.test.ts` liest **jede** Datei in `src/themes/` von selbst und prüft beide Fassungen: Text (`foreground`, `muted-foreground`) auf `background`/`card`/`popover` ≥ 4,5:1; `muted-foreground` auf `muted` ≥ 3:1; jedes `-foreground` auf seiner vollen Fläche ≥ 4,5:1; `primary`/`destructive`/`success`/`warning` als Text auf `card` und auf eigener 15-%-Tönung ≥ 4,5:1; Fokusring ≥ 3:1; Kategorien ≥ 3:1.
5. Wie es funktioniert: `src/hooks/use-settings.ts` setzt `dark` (hell/dunkel) und `theme-<id>` auf `<html>`; beim Start setzt das Inline-Skript in `index.html` dieselben Klassen schon vorher (Werte von `electron/main.ts`). Das Untertitel-Vorschaufenster (`subtitle-preview.html`, Werte von `electron/subtitles/subtitle-preview-session.ts`) übernimmt Schema und Hell/Dunkel beim Öffnen über dasselbe Skript; ein späterer Wechsel gilt ab der nächsten Vorschau. Ein neues Fenster braucht dasselbe Skript und `import './themes'` in seinem Einstieg (`tests/startup-appearance.test.ts` prüft beide Fenster). Das Standard-Schema steht in `src/index.css` (`:where(:root), .theme-default` / `.dark`) und braucht keine Klasse. Ein dunkles Schema muss `dark` behalten, weil einige Basis-Bausteine (`ui/switch`, `ui/input`, `ui/checkbox`, Menüs) `dark:`-Varianten haben. Eine unbekannte `gui.theme`-ID zeigt das Standard-Schema (Warnung im Log).
6. Prüfen: zuerst in **Settings → Appearance → Preview** (Galerie, `settings/proposed/theme-gallery.tsx`): alle Bausteine in jedem Schema, hell oder dunkel, ohne die App umzustellen. Danach Main-, Subtitles- und Settings-Tab in beiden Fassungen ansehen; Status-Icons, Auswahl, Banner und Fokusring müssen klar erkennbar sein.
7. **Reservierte Klasse `light`:** `tailwind.config.js` setzt `darkMode: ["variant", "&:is(.dark *):not(:is(.light, .light *))"]`. In einem Bereich mit `light` greifen `dark:`-Varianten nicht (so zeigt die Galerie die helle Fassung in der dunklen App mit echten Farben). `light` daher nur für solche Vorschau-Bereiche verwenden.
8. **Form-Tokens (optional): Schrift und Schatten.** `--font-sans` (Grundschrift), `--font-mono` (Pfade, Codes, Zahlenspalten), `--shadow-sm`, `--shadow`, `--shadow-md`, `--shadow-lg`, `--shadow-xl`. Tailwinds `font-sans`/`font-mono`/`shadow-*` lesen sie (`tailwind.config.js`); der Standard in `src/index.css` entspricht Tailwinds Werten. Ein Schema setzt sie **nur im hellen Block** `.theme-<id>`, sie gelten dann für beide Fassungen (im Dunkel-Block wechselte sonst die Schrift mit Hell/Dunkel; `tests/themes-registry.test.ts` prüft das). Flache Designs setzen die Schatten z. B. auf `none`, weichere auf größere Unschärfe mit geringer Deckkraft.
   **Eigene Schriftart:** Datei (woff2) unter `src/assets/fonts/`, `@font-face` in der Schema-Datei, Name an den Anfang von `--font-sans` stellen und die Systemschriften als Rückfall dahinter lassen. Nur frei lizenzierte Schriften (z. B. SIL OFL), die Lizenzdatei daneben legen. **Nie aus dem Netz laden** (Google Fonts o. Ä.): Die App ist portabel und läuft offline. Bei einer neuen Grundschrift die Größen in der Galerie prüfen; manche Schriften laufen bei gleicher Größe deutlich breiter.
   Dichte (Höhen und Abstände) ist kein Token, siehe `docs/plans/plan-appearance-tokens.md`, Etappe C.

### 3.1 Begriffe

**Achtung:** In dieser App (shadcn/ui) heißt die **Akzentfarbe `primary`**. Das Token `accent` ist nur das dezente Grau beim Überfahren.

| Begriff | Token(s) | Bedeutung |
|---|---|---|
| Akzent-/Markenfarbe | `primary`, `primary-foreground` | Auswahl, Hauptknopf, Fortschritt, Links – das „Gesicht“ des Designs |
| Hintergrund / Text | `background`, `foreground` | Grundfläche, Haupttext |
| Ebenen (Surfaces) | `card`, `popover` | Leisten, Karten, Menüs – leicht vom Grund abgesetzt |
| Gedämpft | `muted`, `muted-foreground` | Chips, Balkengrund; Nebentext, Icons |
| Hover-Fläche | `accent` | siehe Warnung oben |
| Bedeutungsfarben (semantisch) | `success`, `warning`, `destructive` | ok / prüfen / Fehler – bleiben in jedem Schema grün-, gelb-, rotartig |
| Kategorie-Farben | `category-*` | unterscheiden Arten, ohne Wertung |
| Linien | `border`, `input` | Rahmen, Trenner, Feldränder |
| Fokusring | `ring` | Rahmen bei Tastaturbedienung |
| Eckenrundung | `radius` | eckig ↔ rund |
| Pillenrundung | `radius-pill` | Chips, Pillen, Balken, Schalter: rund (`9999px`, Standard in `:root`) ↔ wie die Ecken (`var(--radius)`); optional, Abschnitt 5 |
| Schrift | `font-sans`, `font-mono` | Grundschrift, Schrift für Pfade/Codes (optional, Punkt 8) |
| Schatten | `shadow-sm` … `shadow-xl` | Tiefe von Karten, Menüs, Dialogen – flach ↔ plastisch (optional, Punkt 8) |

Weitere Beschreibungswörter für ein Design: **Farbtemperatur** der Grautöne (warm/neutral/kühl), **Kontrast** zwischen den Ebenen (weich/deutlich), **Sättigung** (gedeckt/kräftig), **Elevation** (Ebenen über Rahmen oder Schatten trennen), **Dichte** (kompakt/luftig – heute nicht über Tokens steuerbar).

### 3.2 Prompt-Vorlage für ein neues Farbschema

```text
Erstelle ein neues Farbschema für Muxo.

Lies zuerst docs/style-guide.md (Abschnitte 2 und 3), src/index.css und src/themes/warm.css.

Stimmung: [z. B. „ruhig, nordisch“ / „warm, wie altes Papier und Holz“]
Grundhelligkeit: [dunkel / hell / beides]
Akzentfarbe (primary): [z. B. „gedecktes Petrol, etwa #2A9D8F“ oder „du wählst passend zur Stimmung“]
Grautöne: [warm / neutral / kühl], Kontrast zwischen den Ebenen: [weich / mittel / deutlich]
Sättigung insgesamt: [gedeckt / mittel / kräftig]
Kategorie-Farben (Video/Audio/Untertitel): [passend zur Stimmung / Vorgabe]
Eckenrundung (radius): [eckig 0.25rem / wie jetzt 0.5rem / rund 0.75rem]
Schatten (optional): [wie jetzt / flach, keine Schatten / weich und tief]
Schrift (optional): [Systemschrift wie jetzt / Vorschlag einer frei lizenzierten Schrift, z. B. „Inter“]
Vorbild (optional): [z. B. „Nord-Theme“, Screenshot]

Regeln:
- Lege nur src/themes/<id>.css an (hell + dunkel, Vorbild src/themes/warm.css) und trage
  das Schema in src/themes/index.ts ein (Import + THEMES) sowie die Startfarben in
  shared/startup-appearance.ts (STARTUP_BACKGROUNDS); keine Komponenten ändern.
- Setze alle Variablen aus style-guide.md Abschnitt 3, HSL ohne hsl().
- success/warning/destructive müssen als grün/gelb/rot erkennbar bleiben.
- Schrift und Schatten nur im hellen Block setzen (Abschnitt 3, Punkt 8); eine Schrift nur als
  mitgelieferte Datei mit freier Lizenz, nie aus dem Netz.
- Lass tests/theme-contrast.test.ts, tests/themes-registry.test.ts und tests/startup-appearance.test.ts
  laufen; alle müssen grün sein.

Liefere zuerst nur die Farbwerte mit kurzer Begründung und Kontrasttabelle, noch nichts einbauen.
```

### 3.3 Schema „Custom“ (`plan-custom-scheme.md`)

Kein eigenes Schema mit eigener Datei, sondern eine Mischung: die Farben eines vorhandenen Schemas (Farbbasis) plus eigene Form-Tokens. Gespeichert in `gui.theme = "custom"` und `gui.custom_theme = { base, font, radius, pills }`; die Werte bleiben beim Wechsel auf ein anderes Schema erhalten.

- **Eine Auflösung für alles:** `resolveAppearance` in `shared/startup-appearance.ts` macht aus `gui` das Schema (bei Custom die Farbbasis) und die Attribute. Main-Prozess (Startfarbe, Start-URL), beide Fenster-Seiten und der Renderer nutzen sie. Unbekannte Werte zeigen den Standard, nie einen Fehler.
- **Am `<html>`:** Klasse der Farbbasis (`theme-nord` …) plus `data-font`, `data-radius`, `data-pills`. Ohne Attribut gilt der Wert des Schemas. Die IDs stehen in `CUSTOM_*_IDS`, die Regeln dazu in `src/index.css` (`:root[data-…]`, außerhalb jedes Layers, schlägt die Schema-Klasse absichtlich). `tests/custom-scheme.test.ts` prüft: eine Regel je ID, keine sonst.
- **Vorschauen schützen:** Elemente in `body` mit eigener `theme-<id>`-Klasse (Kachel-Streifen, Galerie) bekommen über `:where(body [class*="theme-"])` die Standardwerte für Schrift, `--radius` und `--radius-pill` zurück; ihr Schema überschreibt sie. Daher keine anderen Klassen mit „theme-“ im Namen vergeben.
- **Neue Option** (z. B. eine Schrift): ID in `CUSTOM_*_IDS`, Regel in `src/index.css`, Eintrag in `CUSTOM_*_OPTIONS` (`src/themes/index.ts`). Schriften nur, wenn sie mit Windows kommen; sonst als mitgelieferte Datei mit freier Lizenz (siehe 3.2).

---

## 4. Schrift

Systemschrift (Windows 11: Segoe UI Variable; Linux: Schrift des Desktops), keine eigene Schriftart.

### 4.1 Skala – nur diese Größen

| Klasse | Größe | Wofür (Beispiel im Main-Tab) |
|---|---|---|
| `text-xl font-bold tracking-tight` | 20 px | Titel des Detailbereichs (Filmname) |
| `text-base` | 16 px | Nebentitel (Jahr neben dem Titel), Bereichstitel |
| `text-sm` | 14 px | **Standard:** Fließtext, Buttons, Eingaben, Banner, Listeneinträge |
| `text-xs` | 12 px | Nebentext unter Titeln, Filter-Chips, Fußzeilen, kleine Buttons |
| `text-2xs` | 11 px | Abschnittslabels, Pills/Chips, Tabellenkopf, Pfade in `font-mono` |

**Untergrenze 11 px.** Nichts darunter – auch nicht für Hinweise, Badges oder Tabellenköpfe. Keine Zwischenwerte (`text-[11.5px]`, `text-[13px]` …).

### 4.2 Gewicht, Form, Zahlen

- `font-normal` Standard · `font-medium` für Chips, Status-Wörter, Buttons · `font-semibold` für Zeilentitel und Abschnittslabels · `font-bold` nur für Titel.
- **Großbuchstaben** (`uppercase tracking-wider`) nur für Abschnittslabels und Tabellenköpfe, immer mit `text-2xs font-semibold text-muted-foreground`.
- `font-mono` nur für Pfade, Dateinamen, Sprachcodes, technische Werte.
- `tabular-nums` für alle Zahlen, die sich ändern oder untereinander stehen (Zähler, Größen, Prozent).
- Lange Texte in Zeilen: `truncate` + `title` mit dem vollen Text.

---

## 5. Abstände, Rahmen, Radien

- **Raster in 2-px-Schritten** aus der Tailwind-Skala (`gap-1.5`, `px-2.5`, `py-2` …). Keine Pixelwerte in eckigen Klammern für Abstände.
- Typische Werte: Leisten `px-3`–`px-5`, `py-2`–`py-3`; Zeilen `py-1.5`–`py-2`; Abstand zwischen Chips/Buttons `gap-1.5`–`gap-2`.
- **Rahmen immer 1 px** (`border`, `border-b`, `border-t`, `border-r`), Farbe automatisch `border`. Ausnahme: Drop-Ziel `border-2 border-dashed`.
- **Radien:** `rounded-md` für Buttons, Felder, Zeilen; `rounded-lg` für Banner, Karten und Segment-Umschalter; `rounded-xl` für Dialograhmen; `rounded-sm` für kleine Innenteile wie Sprachkürzel, Tasten-Labels, Symbolkästchen; `rounded-pill` für Chips, Pills, Badges, Fortschrittsbalken und Schalter; `rounded-full` **nur** für Formen, die immer rund bleiben müssen: Status-Punkte, Radio-Knöpfe, Scrollbalken (Liste in Abschnitt 10).
- `rounded-pill` liest `--radius-pill` (Standard `9999px` = rund). Ein Schema kann es auf `var(--radius)` setzen, dann werden Chips und Pillen so eckig wie die Ecken; Punkte und Radio-Knöpfe bleiben rund.
- **Alle Stufen außer `rounded-pill` und `rounded-full` folgen `--radius` des Schemas** (`@theme` in `src/index.css`) und werden nie negativ, `--radius: 0` ist also ganz eckig:

  | Klasse | Wert | bei 0.5rem (Default) |
  |---|---|---|
  | `rounded-sm` | `--radius − 4px`, mind. 0 | 4 px |
  | `rounded-md` | `--radius − 2px`, mind. 0 | 6 px |
  | `rounded-lg` | `--radius` | 8 px |
  | `rounded-xl` | `--radius × 1,5` | 12 px |

  Innenteile bekommen eine kleinere Stufe als ihr Behälter (Kürzel `rounded-sm` in einer `rounded-md`-Pille). Keine festen Radien (Abschnitt 9).
- **Kein nacktes `rounded`:** In Tailwind 4 hat es einen festen Wert (0.25rem) und folgt `--radius` nicht. Bei 0.5rem sieht es gleich aus wie `rounded-sm`, weicht aber ab, sobald ein Schema den Radius ändert. Immer `rounded-sm` schreiben.
- Trenner zwischen Gruppen: `w-px bg-border` (senkrecht) bzw. `border-t` (waagrecht).

---

## 6. Bausteine

Klassen sind die aus dem Main-Tab; Fundstelle in Klammern. Alle Bausteine stehen lebend in der Galerie (Settings → Appearance → Preview); ein neuer Baustein kommt auch dorthin. Wo der Main-Tab heute noch einen Zwischenwert nutzt (z. B. `text-[11.5px]`, `text-[15px]`), steht hier schon der Zielwert der Skala (siehe Abschnitt 10).

**Bereichskopf** (`main-queue.tsx`): `flex flex-col gap-2.5 border-b px-3 pb-2.5 pt-3`; Titel `text-base font-bold leading-tight`, darunter Zählung `text-xs text-muted-foreground`.

**Detailkopf** (`video-inspector.tsx`): `flex gap-4 border-b px-5 pb-3.5 pt-4`; Titel `truncate text-xl font-bold tracking-tight`, Nebentitel `text-base text-muted-foreground`, Chipreihe `flex flex-wrap items-center gap-1.5`, Pfad `select-text truncate font-mono text-2xs text-muted-foreground`.

**Abschnittslabel** (Queue-Gruppen): Icon `h-3.5 w-3.5 text-muted-foreground` + `text-2xs font-semibold uppercase tracking-wider text-muted-foreground`, Zähler daneben `text-2xs text-muted-foreground`.

**Buttons** (`ui/button.tsx`): immer die Komponente `Button`, nie ein eigenes `<button>` mit Button-Optik.
- Varianten: `default` (eine Hauptaktion pro Bereich), `outline` (Standard-Nebenaktion), `ghost` (Leisten, Icons, „Clear“), `destructive` (endgültiges Löschen), `secondary`, `link`.
- Größen: `sm` (h-8) in Köpfen und Leisten, `default` (h-9) in Formularen, `lg`/`h-10` nur im Run-Dock. Kompakt in Bannern/Fußzeilen: `size="sm" className="h-7 px-2 text-xs"`.
- Icon-Buttons: `size="icon-sm"` oder `h-8 w-8 p-0`, Icon `h-4 w-4`, **immer** `aria-label` oder `title`.
- Stopp/Abbruch im Run-Dock: `outline` mit `border-destructive bg-destructive/10 text-destructive hover:bg-destructive/20`.
- Zweistufiges Entfernen (erst „scharf“, dann ausführen): Zeile `bg-destructive/10` mit Text „Press again to remove“ in `font-medium text-destructive` (`main-queue.tsx`); Löschknopf scharf `bg-destructive/15 text-destructive hover:bg-destructive/25` (`delete-button.tsx`).

**Filter-Chips / Umschalter** (`main-queue.tsx`): `inline-flex h-7 items-center gap-1.5 rounded-pill border px-2.5 text-xs`; aktiv `border-foreground bg-foreground font-semibold text-background`, inaktiv `border-border hover:bg-muted`; `aria-pressed`; Zähler `tabular-nums opacity-70`.

**Mehrfachauswahl-Chip** (`ui/toggle-chip.tsx`, `ToggleChip`; Sprachen im Tab „Online subtitles“): für Chips, von denen **mehrere** gleichzeitig an sein können. Der Filter-Chip oben ist für genau eine aktive Option gedacht; mehrere weiße Pillen nebeneinander wirken zu schwer. `inline-flex h-7 items-center gap-1 rounded-pill border pl-2 pr-2.5 text-xs` + Fokusring, `aria-pressed`; an `border-primary bg-primary/10 font-semibold text-foreground` **plus Häkchen**, aus `border-border bg-card text-muted-foreground hover:bg-accent`. Das Häkchen behält im Aus-Zustand seinen Platz (`opacity-0`), damit beim Umschalten nichts springt. Immer die Komponente verwenden, nicht nachbauen.

**Info-Chip** (`video-inspector.tsx`, `Chip`): `inline-flex h-6 items-center rounded-pill bg-muted px-2.5 text-2xs font-medium text-foreground/80`; klickbar: `border bg-card hover:bg-accent` + Fokusring.

**Pill / Status-Badge** (Spurzeile, Run-Dock): `rounded-pill px-1.5 text-2xs font-medium` mit Bedeutungsfarbe, z. B. `bg-success/15 text-success`, `bg-warning/15 text-warning`, `border border-primary/50 text-primary`.

**Fit-Pill** (`online-subtitles-tab/subtitle-results.tsx`, `FIT_PILL`): „Same release“ in der Trefferliste, wenn ein Untertitel zum gewählten Video passt: `inline-flex items-center rounded-pill border border-success/50 px-1.5 text-2xs font-medium text-success` (umrandet statt gefüllt, damit sie neben der gefüllten HI-Pill nicht als Warnung gelesen wird). Ausgewählte Ergebniszeile wie in Listen: `ROW_SELECTED` + `ROW_SHOWN_IN_DETAILS` (Zeile `relative`).

**Vorschlags-Pill** (`GUESSED_FLAG_PILL`, Spalte „Flags“ der Trefferliste): ein Kennzeichen, das die App nur **vermutet** (aus Uploader-Notiz oder Release-Name, z. B. „Forced?“), ist umrandet `rounded-pill border border-warning/50 px-1.5 text-2xs font-medium text-warning`, mit Fragezeichen im Text und Tooltip zur Herkunft; ein vom Anbieter **gesetztes** Kennzeichen („HI“) ist gefüllt wie die Status-Pill. So ist der Unterschied nicht nur über die Farbe erkennbar.

**Missing-Pill** (Queue im Tab „Online subtitles“): eine Warn-Pill für alle fehlenden bevorzugten Sprachen, z. B. „Missing: EN · DE only forced“ (Tooltip mit Sprachnamen), statt einer Pill pro Sprache.

**Flags als Wörter** (D42, Einstellung „Words“, `FlagWord`): eine Spalte „Flags“ (`20rem`) mit sechs festen Plätzen, je so breit wie ihr Wort, `grid-cols-[3.25rem_3rem_2.5rem_3rem_3.5rem_3.5rem] gap-1` (Default, Forced, SDH, Comm., Original, Enabled), je ein Knopf `h-6 rounded-md border px-1 text-2xs font-medium`, an `border-primary/45 bg-primary/10 text-primary`, aus `border-border text-muted-foreground`, „set by you“ als Punkt `h-2 w-2` oben rechts mit `sr-only`-Text; passt ein Flag nicht zur Spurart, bleibt sein Platz leer. **Flag-Spalten** (Muxo, `track-table.tsx`, `FlagCell`; Spurtabelle, Einstellung „Letters“): eine Spalte „Flags“ (`8.5rem`) mit eigenem Raster `grid-cols-[repeat(6,1rem)] gap-x-2 justify-items-center`, also 24 px von Kästchen zu Kästchen (der Spaltenabstand der Tabelle liegt nicht dazwischen); der Kopf im selben Raster mit den Buchstaben D, F, HI, C, O, E (voller Name im `title`, für Screenreader „Flags“, D39); ein Flag, das nicht zur Spurart passt, als „–“ mit `sr-only` „<Flag>: not applicable“. Forced, HI, Commentary, Original, Enabled: Checkbox als `button` mit `role="checkbox"`, `aria-checked`, `aria-label` „<Flag>, track N“; Kästchen `h-4 w-4 rounded-sm border` + Fokusring, an `border-primary bg-primary text-primary-foreground` mit Häkchen, aus `border-input bg-background`. Default: runder Auswahlknopf (`rounded-full`, wie ein Radio-Knopf), an `border-primary` mit Punkt `h-2 w-2 rounded-full bg-primary`, `aria-pressed` (nicht `role="radio"`, weil er sich auch abwählen lässt); je Art ist höchstens einer an. Einzige Marke: der Punkt wie „Geänderter Wert“, wenn der Nutzer den Wert gesetzt hat, auf der oberen rechten Ecke des Kästchens (`absolute -top-1 -right-1 h-2 w-2 border-2 border-card`, wie bei den Flag-Wörtern, damit die Spalte schmal bleibt; `sr-only` „(set by you)“). Die Legende (an, Default je Art, von dir, „VI“, die Flag-Buchstaben, „noch einmal klicken = zurück zum Vorschlag“; ohne Tasten, D47) steht hinter dem Knopf „Legend“ (`ghost`, `h-7 px-2 text-xs`, Symbol `Info`) neben „Revert all changes“, als Popover (`ui/popover.tsx`, `w-96 text-xs`, Abschnitte mit Abschnittslabel) (D39). Passt ein Flag nicht zur Spurart, steht „–“. Entfernte Spuren zeigen die Werte der Datei, gesperrt (`disabled:opacity-50`). Den Unterschied zur Datei zeigt nicht die Zelle, sondern die Spalte „Changes“ (siehe dort): erst Pill-Schalter, dann Häkchen mit „+“/„−“ daneben waren im Fenstertest 3c-2a nicht lesbar.

**Spalten der Spurtabelle** (Muxo, `track-table.tsx`): #, Action, ID, Type, Lang, Title, Flags, Why; Breiten `3rem 6.5rem 2rem 9rem 8.75rem minmax(14rem,1fr)` + Flags `9.5rem` (die Kästchen `8.5rem`, dahinter 1 rem Luft vor „Why“; Wörter `21rem`) + `4rem`, Abstand `gap-x-2`. Die Tabelle hat eine feste Mindestbreite aus diesen Spalten (`min-w-[62.25rem]`, mit Wörtern `73.75rem`), nicht `min-w-max`: die Titelspalte nimmt den Rest, so stehen die Spalten bei jeder Datei an derselben Stelle. Lange Titel werden in der Mitte gekürzt (Anfang `truncate`, die letzten 14 Zeichen bleiben, ganzer Titel im `title`). Unter der Art in „Type“ eine zweite Zeile `truncate text-2xs text-muted-foreground` mit dem Codec nach den Codec-Namen der Regeln („AC3“; mkvmerges Name im `title`, wenn er abweicht), bei Audio „· 5.1“ (Kanal-Namen der Regeln, sonst „N ch“; die Zahl im `title`), bei Untertiteln „· 1,234 cues“ bzw. „1 cue“ (geschätzt „~“, unbekannt „?“, Erklärung im `title`); eigene Spalten für Codec, Kanäle und Cues gibt es nicht (Issue #1). **Jede Spurzeile ist gleich hoch** (`h-12`, 48 px; Wunsch des Nutzers, D42-Nachtrag): keine Zelle hat mehr als zwei Zeilen. Das Sprachkürzel in „Lang“ ist `font-mono text-xs font-semibold uppercase` (12 px, eine Stufe über den übrigen Kürzel-Badges, ohne die Zeile höher zu machen).

**Keep-Schalter** (Muxo, `KeepSwitch`; Spalte „Action“): `role="switch"` mit `aria-checked` und `aria-label` „Keep track N“; Bahn `h-4 w-7 rounded-pill`, an `bg-success`, aus `bg-muted-foreground/40`, Knopf `h-3 w-3 rounded-pill bg-background`; daneben der Zustand als Text („Keep“/„Remove“) und, wenn vom Nutzer gesetzt, der Punkt wie oben.

**Eingabe in der Tabelle** (Muxo, `track-table.tsx`, `TextEdit`; Sprache und Name einer Spur, auch einer entfernten, weil die Sprache entscheidet, ob sie bleibt): ein Klick auf das Sprachkürzel bzw. den Stift (`Pencil` `size-3`, `ghost`, `h-5 w-5`, `aria-label` „Rename track N“; sichtbar nur in der aktiven Zeile, beim Darüberfahren und bei Fokus, sonst `opacity-0` an seinem Platz, D39) ersetzt den Wert durch ein Feld `h-6 rounded-md border bg-background px-1.5 text-xs` (Sprache `font-mono`), Fokusrahmen innen (`focus-visible:ring-2 ring-inset`), mit Fokus. Enter speichert, Esc oder Verlassen bricht ab (im `title` und `aria-label` genannt). **Die Zeile behält ihre Höhe:** das Feld ist so hoch wie der „Why“-Knopf, die Meldung des Backends schwebt darunter (`absolute top-full z-20 rounded-md border bg-popover px-2 py-1 text-2xs text-destructive shadow-md`, `role="alert"`, Feld mit `aria-invalid`, bleibt offen), und ein geänderter Wert trägt den Punkt (von dir). Bei der Sprache steht „was …“ **in derselben Zeile** rechts daneben (`text-2xs text-muted-foreground`). Beim Titel steht es seit D42 auf Wunsch des Nutzers wie in der alten App **darunter**: `was “…”` als Knopf in `text-2xs text-warning`, unterstrichen beim Darüberfahren, ein Klick übernimmt den Titel aus der Datei; ohne Titel in der Datei „no title in the file“ ohne Klick. Die Zeile wird dadurch nicht höher: jede Spurzeile ist zweizeilig und gleich hoch (`h-12`, D42-Nachtrag, Issue #1; früher, Fenstertest 3c-2b-1, stand „was …“ deshalb in derselben Zeile).

**„Changes“ im Why-Bereich** (Muxo, Spurtabelle): seit dem Nachtrag zu D53 keine eigene Spalte mehr (die Tabelle ist 16,5rem schmaler, Wunsch des Nutzers). Die aufgeklappte Zeile ist ein Raster aus zwei Spalten (`grid-cols-[minmax(12rem,max-content)_1fr] gap-x-6`), Überschriften wie in der Legende (`text-2xs font-semibold uppercase tracking-wider text-muted-foreground`): links „Changes“, rechts „Why“, **je Wert eine Zeile**, die Begründung neben ihrem Wert (`changeRows` in `src/lib/track-changes.ts`, Reihenfolge Kept/Removed, Moved, Kind, Lang, Name, Flags; eine Zeile, wenn sich der Wert ändert oder eine Begründung hat). Was der Remux anders schreibt, steht `font-medium` (für Screenreader „(changed)“), Werte, die bleiben, `text-muted-foreground`; ohne Begründung „–“. Die Begründung zu Kept/Removed ohne das Präfix „Kept: “/„Removed: “; „Moved“ hat keine Begründung vom Backend: „Set by you“ oder „Order of the rules: kind, slot, channels, format“. **Link zur Einstellung** (D54, `SourceLink`): hinter einer Begründung, die aus einer Einstellung kommt, ein Symbol-Knopf `ghost` `size-5` mit `Link2` `size-3` in `text-muted-foreground hover:text-foreground`, `aria-label` und `title` „Open setting: Seite › Abschnitt“ (z. B. „Subtitle kinds › Keywords in the title“, „Profiles › English original“); er öffnet Settings auf der Seite und scrollt den Abschnitt nach oben, für die Originalsprache den Dialog „Original language“ der Datei. „Set by you“, Werte aus der Datei und feste Regeln haben keinen Link. **Markierung am Ziel** (`LINKED_FRAME`, `markLinked` in `src/lib/linked.ts`): der angesprungene Abschnitt trägt 2 s lang `data-linked` und damit `ring-2 ring-primary` (Abschnitt mit `rounded-lg ring-offset-4 ring-offset-background`, Spurzeile `ring-inset`), ein- und ausgeblendet mit `motion-safe:transition-shadow duration-700`. **Zurück**: nach einem Link steht über dem Kopf der Einstellungsseite „← Back to ‹Titel der Datei›“ (`ghost` `sm`, `ArrowLeft`); er und die Maustaste Zurück auf der Settings-Fläche führen zur Datei auf Main, die Spurzeile aufgeklappt (bei entfernten Spuren auch deren Gruppe), mittig gescrollt und ebenso kurz umrandet. Der Knopf bleibt beim Seitenwechsel in Settings; wer Settings über einen Tab verlässt, hat keinen Rückweg mehr. „Reset this track“ ganz rechts. Der Why-Knopf nennt die Änderungen im `title`, eine je Zeile, ohne Änderung „No changes“. Die Einträge: „Removed“, „Moved 2 → 1“ (Position unter den behaltenen Spuren), „Lang EN → DE“, „Name “a” → “b”“, „Default on“. „Lang“ zeigt den IETF-Tag der Datei (ohne Tag den umgerechneten alten Code, ohne Sprache „UND“), außer der Nutzer hat ihn geändert. Ersetzt drei Ansichten („Proposal“, „Changes only“, „Original file“) aus dem ersten Entwurf: der Nutzer will alle Informationen auf einen Blick (Fenstertest 3c-2b-1).

**Tastatur in der Spurtabelle** (Muxo, `track-table.tsx`, D47): keine eigenen Tasten. Die Zeilen sind keine Tab-Stopps; Tab erreicht alle Bedienelemente aller Zeilen in ihrer Reihenfolge (Verschieben-Pfeile, Schalter, Sprachkürzel, Stift, „was …“, Flags, „Why“), Enter/Leertaste lösen sie aus. In einem Feld speichert Enter, Esc bricht ab; danach kommt der Fokus auf den Knopf zurück, der das Feld geöffnet hat (`data-edit-opener`), Wegklicken lässt ihn, wo er ist. Pfeile und Stift sind beim Darüberfahren und bei Fokus in der Zeile sichtbar (`group-focus-within`). **Reihenfolge von Hand:** zwei kleine Pfeile (`ChevronUp`/`ChevronDown`, `h-3 w-4`) in der Positionsspalte, sichtbar bei Hover oder Fokus in der Zeile (`group-hover`, `group-focus-within`), gesperrt am Rand der Spurart; eine von Hand verschobene Spur trägt den Punkt neben ihrer Position.

**Haupt-Tabs** (Muxo, `app-tabs.tsx`, wie die alte App): die Kopfzeile ist die Tab-Leiste – links „Muxo“ und Version, dann die Tabs (`role="tablist"`, je Tab `border-b-2 px-4 text-sm font-medium`, aktiv `border-primary text-primary`, sonst `border-transparent text-muted-foreground hover:text-foreground`; ← / → wechseln, nur der aktive Tab ist Tab-Stopp), rechts die Knöpfe des aktiven Tabs und auf jedem Tab der Server-Knopf (D50, `server-menu.tsx`, `ghost` `sm`: Punkt `h-2 w-2 rounded-full` – `bg-success` alle online, `bg-warning` gemischt, sonst `bg-muted-foreground/60`, beim Prüfen `/40` –, bei einem Server dessen Name `max-w-40 truncate`, sonst „Servers“, Zustand als `title` und `sr-only`-Text; Menü `w-72` mit je Server einer Kopfzeile aus Punkt, Name und Zustand `text-xs`, „Send Wake on LAN“ (`Power`, gesperrt, solange online), „Suspend“ (`Moon`, aktiv nur eingerichtet und online, sonst gesperrt, ohne Einrichtung mit „not set up“ `text-2xs`; nach einer Ablehnung rechts „permission missing“ `text-2xs text-destructive`, bleibt aber klickbar, damit der nächste Versuch neu prüft; feuert sofort, nur bei laufendem Remux/Quick-Edit ein Dialog `w-[26rem] px-5 pt-4 pb-4` mit „Suspend NAS?“, Text frei vom Schließen-X (`pr-8`), „Cancel“ `outline` mit Fokus und „Suspend anyway“ `destructive`; Ergebnis als Toast, Ablehnung als Warn-Toast), Trenner, „Server settings…“; ohne Server ein Knopf „Servers“ mit Symbol, der Settings › Servers öffnet) und ganz rechts der Hell/Dunkel-Knopf (D49, `theme-toggle.tsx`, `ghost` `icon-sm`; im dunklen Modus `Sun`, im hellen `Moon`, `aria-label` und `title` „Switch to light mode“ bzw. „Switch to dark mode“; gesperrt, bis die Einstellung gelesen ist). „Main“: Dateiliste, Spurtabelle, Tools, Fußzeile; andere Tabs nutzen die volle Breite ohne Dateiliste (ausgeblendet, nicht entfernt). Ungespeicherte Änderungen eines Tabs zeigt ein Punkt hinter seinem Namen.

**Regel-Editor** (Muxo, `settings/settings-view.tsx`, `profiles-editor.tsx`): Einstellungen im Hauptbereich des Settings-Tabs (volle Breite, ohne Dateiliste), links eine Navigation (`w-52`, Kopf `text-base font-bold`, Hinweis „Saved rules apply to every file in the list.“, Gruppe „Rules“), rechts Kopf und Inhalt wie unter „Settings-Navigation“. **Abweichend von der alten App wird ausdrücklich gespeichert** (D26): unten eine Leiste `sticky bottom-0 border-t bg-card` mit Status („Unsaved changes“ / „All changes saved“), „Discard“ (`ghost`) und „Save rules“ (`default`), Fehler des Backends als Meldung darüber; der Tab „Settings“ trägt bei ungespeicherten Änderungen den Punkt `h-1.5 w-1.5 rounded-full bg-primary` mit `sr-only`-Text. „Reset to defaults“ fragt in derselben Zeile nach („Replace all rules with the defaults?“, „Reset“ `destructive`, „Cancel“). Je Profil eine `SettingsSection`: im Kopf Nummer, Name als Feld, Pill „Fallback“ ohne Sprachen, Punkt „Changed from default“ bei Abweichung vom Standardprofil, rechts „Reset“ (nur dann; setzt nur dieses Profil zurück) und ↑ / ↓ / Löschen (`ghost`, `size-7`, mit `aria-label`); darin Zeilen für Originalsprachen (Chips `h-7 rounded-md border bg-background` mit ×, Feld zum Hinzufügen), Audio- und Untertitel-Plätze als nummerierte Liste (Sprache: Auswahl „Original language“ / „Language code“ plus Codefeld, Art, Default-Checkbox, ↑ / ↓ / Löschen). Nach dem Verschieben bleibt der Fokus auf dem Pfeil des verschobenen Eintrags. Felder `h-7 rounded-md border bg-background px-2 text-xs` (`FIELD`).

**Regel-Editor, Seiten und Bausteine** (Muxo, 3d-2): Navigation mit je einem Eintrag pro Seite (`text-sm`, gewählt `bg-accent font-semibold`, sonst `text-muted-foreground hover:bg-accent`, `aria-current="page"`), Punkt hinter dem Namen bei ungespeicherten Änderungen auf der Seite. **Chip-Liste** (`chip-list.tsx`): Chips `h-7 rounded-md border bg-background text-xs` mit ×, daneben Feld (`FIELD w-36`) und „Add“; Kommas trennen mehrere Einträge, auch beim Einfügen; Doppelte werden übersprungen; leer ein kurzer grauer Satz („No keywords“). **Zahlenfeld** in Settings (`NumberField`): `type="text" inputMode="numeric"`, nur Ziffern, `w-16 text-right tabular-nums`, Einheit („%“, „cues“) daneben als Text. **Geordnete Liste** (Sprachkorrektur, Plätze): Nummer `w-5 text-right text-xs tabular-nums`, ↑ / ↓ / Löschen wie im Profil. **Zuordnungstabelle** (`PairTable`; Subtitle formats, Codec- und Kanalnamen): `role="table"`, Kopf wie Abschnittslabel, je Zeile zwei Felder mit Pfeil dazwischen und Löschen; ist die Reihenfolge ein Rang (`ranked`, Subtitle formats, D45), steht vorn die Nummer `w-5 text-right text-xs tabular-nums` und statt Löschen ↑ / ↓ / Löschen wie in der geordneten Liste; ein Format in mehreren Zeilen nennt darunter ein Hinweis mit `Info`-Symbol in `text-xs text-muted-foreground`; rechts daneben (darunter, wenn der Platz fehlt) der Kasten „Seen without a name“ (D46, `seen-without-name.tsx`, `w-72`): Abschnittslabel, je Eintrag Wert, „in N files“ `text-xs text-muted-foreground tabular-nums` und „+“ (`ghost`, `size-7`), leer „Every … has a row.“ bzw. „Nothing seen yet …“, darunter „Forget…“ (`ghost`, `h-7 px-2 text-xs`) mit Rückfrage in derselben Zeile, darunter „Add …“. **Reset je Abschnitt**: `SettingsSection onReset` zeigt Punkt und „Reset“ im Kopf, solange der Abschnitt vom Standard abweicht (auch bei Listen, D26). **Segment-Umschalter** in Settings (`SegmentedControl`, `settings-form.tsx`): wie oben unter „Segment-Umschalter“, als Radiogruppe mit ← / →, nur die gewählte Option ist Tab-Stopp (Video-Regel: „File name“, „Template“, „Keep“). **Zuordnungstabelle** als `PairTable` (`pair-table.tsx`) für Format-, Codec- und Kanalnamen; die erste Spalte ist Text oder ein `NumberField`. **Vorschau** („Track names“): Abschnitt „Preview“ oben auf der Seite, vorgeladen für die gespeicherten Regeln und beim Tippen mit den alten Zeilen, bis die neuen da sind (D54: nichts darunter springt), je Zeile Beschreibung der Beispielspur (`w-80 text-xs text-muted-foreground`), Pfeil, Name (`font-medium`, `select-text`) oder „no name“ (`italic text-muted-foreground`); die Liste trägt `role="status"`. **Testfeld** („Try a title“): Feld über die Breite (`max-w-sm`), darunter das Ergebnis mit `role="status"` (Art `font-semibold`, Begründung `text-muted-foreground`), Fehler `role="alert"` in `text-destructive`.

**Remux** (Muxo, `remux-status.tsx`, D27): **Leiste unten** im Main-Tab wie die Fußleiste (`border-t px-3 py-2 text-xs text-muted-foreground`): links, was gerade läuft (D38, siehe unten), dann „Output folder:“ mit Pfad (`truncate`, ganzer Pfad im `title`, sonst „not chosen“ kursiv) und „Change…“ (`ghost`, `h-7`), rechts der Hauptknopf „Remux N selected“ / „Remux N ready“ (`default`, gesperrt als „Nothing to remux“). **Fortschritt** in der Leiste unten (D38), je Arbeit ein Abschnitt: Spinner `text-primary`, Name `font-medium text-foreground` („Remuxing 2 of 5 files“, „Analysis“, „TMDB lookup“), Meldung des Jobs (`truncate`, ganzer Text im `title`), Balken `w-16 h-1.5`, „Cancel“ bzw. „Cancel all“ (`ghost`, `h-7 px-2 text-xs`); ohne laufende Arbeit leer. Keine Banner über dem Inhalt für Fortschritt. **Dateiliste:** je Datei rechts in der ersten Zeile die Größe (`w-16 text-right text-xs text-muted-foreground tabular-nums`, Platz auch vor der Analyse reserviert, D53); in der zweiten Zeile nach dem Häkchen nur „7 tracks“ und die Warnungen (`shrink-0`), keine Änderungsübersicht (Wunsch des Nutzers, D53 Nachtrag); bei analysierten Dateien ersetzt der Remux-Zustand die Spuranzahl, immer mit Symbol und Text: „Waiting to remux“ (Uhr), „Remuxing 45 %“ (Spinner), „Remux failed“ (`text-destructive`), „Done“ (`text-success`, „· with warnings“ in `text-warning`). **Details:** Knopf „Remux“ / „Remux again“ (`default`) vor „Edit in place“ und dem Symbol-Knopf „Re-analyse“; darunter der Hinweis zum Remux (wartet/läuft mit Cancel und „Changes to the tracks are locked until it ends.“, Fehler mit Retry, Done mit Ziel, Zeit, Warnungen und „Show in folder“). **Gesperrte Spurtabelle:** `inert` und `opacity-60`, der Grund steht im Hinweis darüber, nicht nur in der Farbe. **Kopf der Dateiliste** (D41, `border-b p-2`, `gap-1.5`, drei feste Zeilen): „Add files“ und „Add folder“ (`outline`, `sm`, je `flex-1`), das Suchfeld, die Schnellfilter All / Review / Ready / In place als Filter-Chips (`h-7 rounded-pill border px-2 text-xs`, an `border-foreground bg-foreground font-semibold text-background`, aus `border-border hover:bg-muted`, `aria-pressed`, Zahl `tabular-nums opacity-70`) in einer Zeile ohne Umbruch; vor „Review“ ein `TriangleAlert` `h-3 w-3 text-warning`, unsichtbar (`opacity-0`) ohne Fälle, damit nichts wandert. **Fußzeile der Dateiliste** (D38, immer da, `h-11 border-t px-3 text-xs text-muted-foreground`): links der Stand („420 files · 1.2 TB · 2 selected · 3 done hidden“, bei Suche oder Schnellfilter „12 of 420 files · 48.3 GB“ mit der Größe der gezeigten Dateien; die Größe stammt aus der letzten Analyse; `truncate`, ganzer Text im `title`), rechts bei Bedarf „Show done“/„Hide done“ (`aria-pressed`) und „Clear done“ als `ghost`-Knöpfe `h-7 px-2 text-xs`; sind alle Dateien erledigt und ausgeblendet, Leerzustand „All files are done and hidden.“ **Spuren ohne Sprache:** in der Dateizeile hinter „N tracks“ `TriangleAlert` + „language unknown“ in `text-warning`, jeweils mit `title` als Erklärung; die Warnung über der Spurtabelle nennt die Spuren. **„Open“** (`ghost`, Ordnersymbol) vor „Change…“, gesperrt ohne Ausgabeordner. **Quick-Edit** (D28): Knopf „Edit in place“ (`outline`, Stiftsymbol) nach „Remux“ in den Details, in der Auswahl „Edit N in place“; ist Quick-Edit nicht möglich, ist er gesperrt und nennt den Grund im `title` und im `aria-label`. Ein Klick fragt in derselben Zeile nach („Write 3 changed tracks into the original file?“, „Edit in place“ `default` mit `autoFocus`, „Cancel“ `ghost`), wie „Reset to defaults“. Zustände wie beim Remux, mit eigenen Texten: „Waiting to edit in place“, „Editing in place…“ (ohne Prozent), „Edit in place failed“, „Done · edited in place“; solange mkvpropedit schreibt, gibt es kein „Cancel“, der Hinweis sagt warum. **TMDB** (D29): Settings-Gruppe „Services“ mit der Seite „TMDB“ (Status mit Symbol und Text, verdecktes Feld `type="password"` mit „Save“, das beim Prüfen „Checking…“ zeigt, „Remove key“ `ghost`, darunter ein Abschnitt „What Muxo sends“); Service-Seiten haben keine Speicherleiste der Regeln. Ohne Key ein Hinweis-Toast mit „Add a key“ (D38), der Fortschritt des Jobs in der Leiste unten und bei einem Fehler ein Warn-Hinweis mit „Retry“. **Kopf der Details** (D49, `file-details.tsx`, wie `video-inspector.tsx` der alten App): `border-b px-4 pt-3.5 pb-3`, `flex-col gap-2`; Zeile 1 links (`min-w-0 flex-1`) mit dem Titel aus dem Dateinamen (`h2 text-xl font-bold tracking-tight truncate`, Dateiname im `title`), dem Jahr (`text-base text-muted-foreground tabular-nums`) und dem Status wie in der Dateiliste, aber ohne Warnungen (`FileStatusLine quiet` bzw. Remux-Zustand; die Warnungen stehen ausführlich neben dem Sprach-Chip und über der Tabelle), rechts in derselben Zeile die Knöpfe; Zeile 2 die Info-Chips (`flex-wrap gap-1.5`): „Original language: EN ▾“, Videoformat (`title` „Video format“), „1 audio · 2 subtitles“ (nur behaltene Spuren) und die Größe aus der letzten Analyse, danach die Herkunft der Originalsprache (`text-xs`); Zeile 3 der Pfad (`font-mono text-2xs text-muted-foreground truncate select-text`, ganzer Pfad im `title`). Die Knöpfe der Datei (nur in Zeile 1, damit Chips und Pfad die volle Breite haben): „Remux“ und „Edit in place“ mit Text, „Re-analyse“ (`RefreshCw`) und „Remove from list“ (`X`) als Symbol-Knöpfe `outline` `icon-sm` mit `aria-label` und `title`; „Add subtitle…“ und „Show in folder“ nur im Kontextmenü der Liste (D52) (`shrink-0 gap-1.5`); bei schmalem Fenster kürzt sich zuerst der Titel. **Originalsprache** (D40, `original-language-dialog.tsx`): klickbarer Info-Chip „Original language: EN ▾“ (`INFO_CHIP` mit `border bg-card hover:bg-accent` und Fokusring, Code `font-semibold uppercase`, `ChevronDown`); die Herkunft `text-muted-foreground`, `truncate`, ganzer Text im `title`; unsicherer TMDB-Treffer `text-warning` mit `TriangleAlert` und `sr-only`-Text. Bei Mehrfachauswahl der Chip „Original language of N files: … ▾“. **Dialog** (D48, `ui/dialog.tsx`, `rounded-xl`, Hintergrund `bg-black/50`; für eine Datei von Anfang an `h-[42rem] w-[60rem]`, begrenzt auf das Fenster, damit nichts wächst; für mehrere Dateien `w-[40rem]`): Kopf `border-b px-5 pt-4 pb-3` mit „Original language“ (`text-base font-bold`), Datei-Chip (`Film`, Name `truncate`, Pfad im `title`) bzw. „N files“ (`Files`), bei Folgen die Chips „This file / Whole series“, und dem Chip „Now: EN English · Herkunft“ (`h-6 rounded-pill border text-xs`, Herkunft `truncate`) mit „Undo“ (`text-primary`), solange von Hand gesetzt; darunter ein Satz `text-sm text-muted-foreground`. Links: „Pick directly“ mit je einer Pille pro Originalsprache der Profile (Code-Badge und englischer Name; die geltende `border-primary/60 bg-primary/10 text-primary` mit Häkchen) und „Other language“ (Popover `w-72` mit Suchfeld und Liste aus Code-Badge und Name, `max-h-64`); Trenner „or find the movie/series on TMDB“; Suche (Lupe im Feld, „Year“ `w-20`, „Search“ `default`); Filter-Chips All/Movies/Series mit Anzahl und rechts „Sort“ (Best match/Newest/Title, `select` `h-7`); Tabelle `rounded-md border` mit Kopf `h-8 bg-muted/40` (Title, Year, Type, Language, Match) und Zeilen als Knöpfe (Poster `h-12 w-8`, Titel mit „TMDB id“ `font-mono text-2xs` darunter, Jahr, Typ-Pill `rounded-pill bg-muted text-2xs uppercase`, Code-Badge und Name, Balken mit Prozent wie bisher), markiert `bg-primary/10` mit Primärstrich links; die Tabelle scrollt in sich; darunter die Zeile „TMDB: … · chosen by you“ mit „Look up again“ und „Not on TMDB“ (`ghost`, `h-7 px-2 text-xs`); ohne Key ein gestrichelter Kasten mit „Add a key“. Rechts ab `lg` die Vorschau `w-64 border-l px-4` (immer da, ohne Treffer ein Platzhalter `aspect-[2/3] bg-muted` mit `ImageOff`): Poster, Titel `text-sm font-semibold`, „Jahr · Typ · TMDB id“, „Original language“ mit Chip, „Use English (en)“ (`default`) und „Or click a row – it is used right away.“ Fuß `border-t px-5 py-3` nur mit „Cancel“ (`outline`); keine Tastenhinweise (D47). Fehler als `role="alert"` mit `CircleAlert` in `text-destructive`, bei der Suche mit „Copy“. **Settings › Tools** (D30, `tools-settings.tsx`): je Paket eine Einstellungsgruppe mit den Zeilen „Folder“ (Pfad `truncate` mit ganzem Pfad im `title`, sonst „Automatic search“ kursiv; „Choose folder…“ `outline` mit Ordnersymbol, beim Prüfen „Checking…“; „Use automatic search“ `ghost`, nur bei gewähltem Ordner; Fehler darunter als `role="alert"`) und „Status“ („Ready“ in `text-success` bzw. „Not complete“ in `text-destructive`, Hinweis des Pakets, dieselbe Programmtabelle wie in der Tools-Ansicht mit der Quelle „chosen folder“). Die Tools-Ansicht im Main-Tab nennt den gewählten Ordner und hat „Settings › Tools“ (`ghost`, `h-7 px-2 text-xs`). **Cache and limits** auf Settings › TMDB: Zahlenfelder mit Einheit und „Reset“ je Zeile, darunter Status („Unsaved changes“, „Saving…“, „Saved“), „Discard“ (`ghost`) und „Save“ (`default`). **Settings › Exclusions** (D31, `exclusions-settings.tsx`): Gruppe „Files“ in der Navigation; oben ein Erklärtext mit den Platzhaltern (`code` für `*` und `?`), dann je Liste eine Einstellungsgruppe („Folders“, „File names“) mit Hinweis und Chip-Liste, gespeichert bei jeder Änderung, „Reset“ in der Gruppenzeile, solange die Liste vom Standard abweicht; leere Liste „Nothing is left out.“ **Settings › Appearance** (D32): Gruppe „App“; Einstellungsgruppe „Look“ mit „Theme“ (Segment-Umschalter System/Light/Dark) „Removed tracks“ (Expanded/Collapsed) und „Flags“ (Letters/Words, D42), jeweils „Reset“, solange vom Standard abweichend; Gruppe „Window“ nur mit Erklärtext. **Gruppe „Removed N“** in der Spurtabelle: Knopf mit `ChevronDown`/`ChevronRight` und `aria-expanded`, zugeklappt mit „· hidden“. **Settings › Keyboard** (`keyboard-settings.tsx`): je Bereich eine Einstellungsgruppe mit einer Liste (`dl`), Tasten als `kbd` (`rounded-sm border bg-muted px-1.5 py-0.5 font-mono text-xs`), zwischen Tasten „+“, zwischen Alternativen „or“. **Toasts** (D33, `toaster.tsx`): unten rechts über der Leiste (`fixed right-4 bottom-14`, Breite `w-96`), je Toast `rounded-lg border bg-card px-3 py-2 text-sm shadow-lg` mit `Info` (`text-primary`) bzw. `TriangleAlert` (`text-warning`), Text `select-text`, bei Warnungen „Copy“, immer „Dismiss“ (X); `aria-live="polite"`, je Toast `role="status"`. **Hinweise** (D38, `showNotice`/`useNotice`) sehen aus wie Toasts, haben aber kein Zeitlimit, werden nicht verdrängt und schließen sich selbst, wenn ihr Grund weg ist („Missing tools“, „No TMDB key“, „Analysis stopped“, „TMDB lookup stopped“). **„Copy“** (`copy-button.tsx`): `ghost`, `h-7 px-2 text-xs`, Symbol `Copy`, danach 2 s „Copied“ mit `Check` bzw. „Copy failed“; steht am Ende jeder Fehlermeldung (nach „Retry“, falls vorhanden). **Settings › Servers** (D50, `servers-settings.tsx`, Gruppe „Services“): Einstellungsgruppe „Servers“ mit „Add server“ (`ghost`, `Plus`) im Kopf; je Server eine Zeile mit Punkt, Name `text-sm font-medium`, darunter „Adresse · port N · MAC“ `text-xs text-muted-foreground select-text`, Zustand `text-xs`, „Edit“ und „Remove“ als `ghost`-Symbolknöpfe `icon-sm` mit Namen im `aria-label`; „Remove“ fragt in der Zeile nach („Remove NAS?“, „Remove“ `destructive` mit `autoFocus`, „Cancel“). Bearbeiten und Hinzufügen als Formular in der Zeile: Raster `grid-cols-[repeat(auto-fill,minmax(14rem,1fr))]`, je Feld Label `text-xs font-medium`, `FIELD`, Hinweis `text-2xs`; MAC `font-mono`; Ports als zwei `NumberField`; Enter speichert, Esc bricht ab; Fehler des Backends als `role="alert"` darunter. Leer: „No servers yet. …“. Formular dazu (D51): „SSH user“ (leer = kein Suspend), „SSH password“ (`type="password"`, Hinweis „Only to set up suspend: used once, Muxo does not keep it.“ bzw. bei eingerichtetem Server „Suspend is set up. Leave empty to keep it.“), „SSH“ mit Port und Segment-Umschalter polkit/sudo. „Save“ speichert und richtet mit eingegebenem Passwort gleich Suspend ein (Knopf „Setting up suspend…“); scheitert die Einrichtung, bleibt das Formular offen mit „Saved, but suspend is not set up: …“, bei Erfolg Toast „Suspend is set up for NAS.“; ändert man Adresse, Benutzer, SSH-Port oder polkit/sudo an einem eingerichteten Server, steht vor dem Speichern ein Satz `text-xs text-warning`. **Suspend je Server** (D51, `server-ssh.tsx`, unter der Zeile, `pl-5`): Zeile `text-xs` mit `KeyRound`, „Suspend“ `font-medium`, „user@adresse:port · via polkit“ `select-text`; rechts, sobald eingerichtet, „Test“ und „Reset“ (`ghost`, „Reset“ fragt in der Zeile nach: „Forget Muxo's key for NAS?“). Darunter zwei Zustände, je Symbol, Name `font-medium` in der Zustandsfarbe und Text `text-muted-foreground` (nie nur Farbe): „Login“ (`Check` `text-success` „Muxo's key is on the server.“ bzw. `CircleDashed` „not set up – edit the server and enter the SSH password.“) und, sobald eingerichtet, „Suspend permission“ (`CircleDashed` „not checked yet – only a suspend from Muxo can check it …“, `Check` `text-success` „checked …“, `X` `text-destructive` „missing – the server refused. Add the polkit rule …“). Ohne SSH-Benutzer ein Satz `text-xs text-muted-foreground`. Während „Test“ Spinner mit Text (`role="status"`), Ergebnis als Zeile mit `CircleCheck` `text-success` bzw. `CircleAlert` `text-destructive`. **Anleitung** (`server-guide.tsx`, immer sichtbar): Unter dem Kasten „Servers“ und dem Satz zur Online-Prüfung, in voller Breite der Seite. Sie gilt für den gewählten Server (Standard der erste); gewählt wird über die Namensfläche der Zeile (`button` mit `aria-pressed`, `rounded-md hover:bg-accent`, gewählt `bg-accent`, markiert erst ab zwei Servern). Kasten `rounded-lg border bg-card px-4 py-4`, Titel „Suspend by SSH – setup guide“ `text-sm font-semibold`, „For NAS“ `text-xs`, zwei Sätze zu polkit (empfohlen) und sudo mit hervorgehobenen Begriffen `font-medium text-foreground`, „This server uses polkit; change it with Edit.“; ohne SSH-Benutzer ein Hinweis `rounded-md bg-muted px-2.5 py-2 text-xs` mit `Info` `text-primary` („Enter the SSH user of this server (Edit) to fill in the commands.“, ohne Server „Add a server first …“) und `<user>` in den Befehlen; drei Teile (Titel `text-xs font-semibold`, erledigt mit `Check` und „done“ `text-success`): „1. In Muxo“ (erledigt, sobald der Login steht), „2. On the server, once“ (Regel für polkit bzw. sudoers, dann „Try it“ mit `systemctl suspend`; je Titel `text-xs font-medium`, Text `text-muted-foreground`), „3. Then“ („Click Suspend in the header once …“, erledigt, sobald die Erlaubnis bestätigt ist). Befehle als `pre` `rounded-md bg-muted px-2 py-1.5 font-mono text-2xs` mit waagerechtem Scrollen und „Copy“ daneben. Darunter, durch `border-t` getrennt, zugeklappt (`details`/`summary` mit `ChevronRight`, gedreht wenn offen): „Server without password login“ („Show the line“, dann die Zeile und „Check“) und „Remove Muxo's key from the server“. **Dropdown-Menü** (`ui/dropdown-menu.tsx`): Einträge wie im Kontextmenü (`px-2 py-1.5 text-sm`, Fokus `bg-accent`, gesperrt `opacity-50`), Trenner `-mx-1 my-1 h-px bg-border`. **Settings › Logging**: „Level“ als Segment-Umschalter mit „Reset“, „Folder“ mit Pfad und „Open log folder“ (`outline`, Ordnersymbol). **Externe Untertitel** (D34): „Add subtitle…“ im Kontextmenü der Dateiliste (D52; früher als Knopf in den Details), gesperrt während eines Remux, außerdem per Ziehen aus der Seitenleiste (D43); in der Spurtabelle in der Spalte „Action“ statt des Schalters wie in der alten App ein Mülleimer (`AddedMark`: `ghost` `h-6 w-8`, `Trash2` `size-3.5`, `text-destructive hover:bg-destructive/10`, `aria-label` „Remove the added subtitle ‹Datei›“), daneben „Added“ (Dateiname im `title`) bzw. `TriangleAlert` + „Missing“ in `text-xs text-warning`, wenn Muxos Kopie fehlt (Grund im `title`). Eine hinzugefügte Datei bleibt immer, nur der Mülleimer nimmt sie weg (D34-Nachtrag). Settings › Files heißt „Adding files“; oben die Gruppe „Subtitles“ mit dem Schalter „Add subtitles next to the video“ (Standard an, „Reset“ wenn aus). **Prüffälle** (D35): in der Dateizeile neben „language unknown“ ggf. „TMDB uncertain“ (`TriangleAlert`, `text-warning`, Erklärung im `title`); die Fälle zählt der Schnellfilter „Review“ der Dateiliste (D41; die Leiste unten nennt sie nicht mehr); leere gefilterte Liste „No file needs review.“ mit „Show all files“ (`outline`). **Toast mit Aktion:** `ghost`-Knopf `h-7 px-2 text-xs` vor „Copy“ und „Dismiss“, schließt den Toast nach dem Klick (z. B. „Open folder“ am Ende einer Remux-Charge). **Ordner-Seitenleiste** (D37, `folder-sidebar/`, aus der alten App): links neben der Dateiliste `border-r bg-card`, Breite 220–560 px (Standard 280) mit Griff am rechten Rand (`cursor-col-resize`, Linie `bg-primary` beim Ziehen, Pfeiltasten, Doppelklick = Standard); Kopf `border-b py-2 pr-3 pl-1.5` mit „Hide folders“ ganz links (`PanelLeftClose`, `ghost` `size-8`, genau an der Stelle von „Show folders“ der eingeklappten Leiste), dann „Folders“ (`text-sm font-semibold`) und `ghost`-Symbolknöpfen `size-7` (Filter-Menü, „neueste zuerst“, Bearbeiten; eingeschaltet `secondary`); Favoriten als Kacheln in einem Raster `grid-cols-[repeat(auto-fill,minmax(7.5rem,1fr))] gap-1` (zwei bei Standardbreite, eine bei der kleinsten), je `rounded-md border border-transparent px-2 py-1 text-sm` mit Ordnersymbol, Name `truncate`, ganzer Pfad im `title`, aktiv `bg-accent font-medium`, nicht erreichbar mit `Unplug` in `text-destructive` und `sr-only`-Text; als letzte Kachel „Add folder“ (`FolderPlus`, `border-dashed text-muted-foreground`, beim Darüberfahren `border-solid bg-accent/60`); Bearbeiten einspaltig; Pfad `font-mono text-2xs` mit „›“, Teile zum Anklicken, „Hoch“ links; Namensfilter `h-7 text-xs`; Einträge `rounded-md px-1.5 py-1 text-xs` als Optionen einer `listbox`, ausgewählt `bg-primary/10`, Tastaturzeile `border-primary/50` wie in der Dateiliste, Kennung der Art `w-8 font-mono text-2xs` mit Tönung aus `--chart-*` (Untertitel `chart-2`, Video `chart-3`, Archiv `chart-4`, Sonstiges `muted`), lange Namen in der Mitte gekürzt (die letzten 16 Zeichen bleiben), Größe rechts `tabular-nums`, Archive und Sonstiges `opacity-60`; Fußzeile `border-t px-3 py-1.5 text-2xs` mit Anzahl, „Refresh“ und „Show in folder“; Zustände „No favorite folders yet“ (mit „Add folder“), „Folder not reachable“ (mit „Try again“ und „Copy“), „Folder is empty“, „No matching files“; eingeklappt eine Leiste `w-11` mit „Show folders“ und Kürzeln der Favoriten (`text-2xs font-semibold`). **Ziehen in die App** (D43): ziehbare Einträge (Ordner, Video, Untertitel) mit `cursor-grab`; beim Ziehen neben dem Zeiger der Name bzw. „3 subtitles“ (`rounded-md border bg-popover px-3 py-1.5 text-xs shadow-md`, `max-w-[24rem] truncate`), Cursor `grabbing` über einem Ziel, sonst `not-allowed`; das Ziel bekommt einen gestrichelten Rahmen `outline-2 outline-dashed -outline-offset-2 outline-primary` (`DROP_FRAME`): die Dateizeile bzw. die Details, wenn Untertitel dorthin gehen, sonst die Dateiliste. **Untertitel-Einträge** (D44): nach dem Namen höchstens drei Chips `rounded-sm border px-1 text-2xs leading-4 text-muted-foreground` (`EN`, `forced`, `HI`, `comm.`), der Rest im `title`; passt der Untertitel zur offenen Datei, davor der Chip „fits“ `border-primary/50 text-primary` mit Erklärung im `title` und `aria-label`. **Status** (D55, `STATUS_MARK` in `folder-entry-row.tsx`) vor der Größe als Symbol `h-3.5 w-3.5`, je Zustand ein anderes Symbol (nicht nur die Farbe): Video in der Liste `ListChecks` `text-muted-foreground`, erledigt `CheckCheck` `text-success` („Remuxed“ bzw. „Edited in place“), Untertitel schon hinzugefügt `Check` `text-primary` („Already added to ‹Titel›“, wie in der alten App); der Text steht im `title` und im `aria-label` der Zeile. **Neu seit dem letzten Besuch** (D56, wie in der alten App): Punkt `h-1.5 w-1.5 rounded-full bg-primary` ganz vorn in der Zeile, ohne Markierung `bg-transparent` an seinem Platz (die Namen bleiben bündig); „New since your last visit“ im `title` und `aria-label`. **Fußzeile** (D57): „N entries“, bei einem nicht beobachteten Ordner „· manual refresh“ dahinter, im `title` „Changes here are not picked up automatically · use Refresh“ bzw. „Updates by itself when files change here“. **Kontextmenü** (`ui/context-menu.tsx`, wie das Dropdown-Menü: `rounded-md border bg-popover p-1 shadow-md`, Einträge `px-2 py-1.5 text-sm`, Fokus `bg-accent`, gesperrt `opacity-50`, Kürzel rechts `text-xs text-muted-foreground`, Untermenü mit `ChevronRight`, `max-h-80` scrollend, Vorschlag als Chip „Suggested“ `border-primary/50 text-2xs text-primary`). **Kontextmenü der Dateiliste** (D52, `file-list-menu.tsx`): ein Menü um den ganzen Listenbereich, gefunden über `data-path` (Zeile) bzw. `data-group` (Kopfzeile von Filme/Serie/Staffel); Rechtsklick auf eine Zeile außerhalb der Auswahl wählt sie allein aus; `min-w-60`; bei einer Datei „Add subtitle…“ (`Captions`), „Show in folder“ (`FolderOpen`), Trenner; dann „Original language…“ (`Globe`), „Revert all changes“ (`RotateCcw`), Trenner, „Remux“ (`Shuffle`), „Edit in place“ (`FilePen`, gesperrt mit Grund als `sr-only`-Text), „Re-analyse“ (`RefreshCw`), Trenner, „Remove from list“ (`Trash2`, `text-destructive`); Anzahl als „ (3)“ hinter dem Eintrag, wenn er für mehrere Dateien gilt. Dialoge öffnen erst, wenn kein Menü mehr im DOM ist (`afterMenuCloses`). „Edit in place“ fragt in einem Dialog `w-[30rem]` nach („Edit in place?“, Dateinamen bis 8 und „and N more“, „Cancel“ `outline` mit Fokus, „Write to file“ `default`). **„Add this folder“** als `ghost`-Symbolknopf `h-6 w-6` (`ListPlus`) in der Fußzeile vor „Refresh“.

**Status-Icon + Wort** (`queue-status.tsx`): Icon `h-4 w-4 shrink-0` in Bedeutungsfarbe, Wort daneben; Laufen = `Loader2 animate-spin`. Immer zentral über `QueueStatusIcon`/`QueueStatusText`, nicht nachbauen.

**Banner** (`video-inspector.tsx`): `flex items-center gap-2.5 rounded-lg border px-3 py-2 text-sm`, Icon `h-4 w-4 shrink-0`, Titel `font-semibold`, Text `text-muted-foreground`, Aktionen rechts als kompakte Buttons.
- Neutral/Fortschritt: `bg-muted/40`, Icon `text-primary`. Warnung: `border-warning bg-warning/10`, Icon `text-warning`. Fehler: `border-destructive bg-destructive/10`, Icon `text-destructive`.
- Banner, die beim Auswählen erscheinen, dürfen den Inhalt darunter **nicht verschieben** (Platz reservieren oder in eine Fußleiste legen).

**Fortschrittsbalken:** Grund `overflow-hidden rounded-pill bg-muted`, Füllung `h-full rounded-pill bg-primary transition-all`; Höhe `h-2` (Hauptbalken), `h-1.5` (Banner), `h-1` (in Zeilen).

**Listenzeile** (Queue): Container `relative rounded-md border border-transparent transition-colors` + Zustände aus `selection-styles.ts`; Inhalt `grid … gap-x-2.5 py-2 pl-1.5 pr-2.5`; Titel `truncate font-semibold`, Unterzeile `text-xs text-muted-foreground`, Zahlen rechts `text-xs tabular-nums text-muted-foreground`.

**Tabelle** (Spurtabelle): klebender Kopf `sticky top-0 z-10 h-8 border-b bg-card px-4 text-2xs font-semibold uppercase tracking-wider text-muted-foreground`; Zeilen-Hover `ROW_HOVER`; entfernte Zeilen `opacity-70`; unsichere Zeilen `bg-warning/10`. Zeilen als Grid (kein `<table>`), mit `role="table"`/`row`/`cell` für Screenreader. Sprachen als Kürzel-Badge `inline-flex min-w-6 justify-center rounded-sm bg-muted px-1 font-mono text-2xs font-semibold uppercase` (`LanguageCodeBadge`). Spalten, die für alle Zeilen leer wären, weglassen. Gruppen-Zwischenzeile: `border-b bg-muted/40 px-4 py-1.5` mit Abschnittslabel und Zähler (Trefferliste `online-subtitles-tab/subtitle-results.tsx`).

**Zahlenfeld** (Leisten und Suchformulare außerhalb von Settings, z. B. Jahr im Tab „Online subtitles“): kein `type="number"`, dessen Browser-Drehknöpfe in Leisten fremd wirken (Settings-Karten nutzen sie noch, Bestand): `type="text" inputMode="numeric"`, Nicht-Ziffern beim Tippen entfernen, `maxLength` passend zur Stellenzahl, `tabular-nums`.

**Suchfeld** (Queue): `flex h-8 items-center gap-2 rounded-md border bg-card px-2.5 text-muted-foreground focus-within:ring-2 focus-within:ring-ring`, Eingabe `bg-transparent text-sm text-foreground outline-hidden placeholder:text-muted-foreground`, Label `sr-only`.

**Segment-Umschalter** (Ansichten im Detailbereich): Gruppe `inline-flex rounded-lg bg-muted p-0.5` mit `role="group"` + `aria-label`; Segment `h-7 rounded-md px-3 text-xs` + Fokusring, `aria-pressed`; aktiv `bg-card font-semibold text-foreground shadow-sm` (der eine erlaubte Schatten auf einem flachen Element: hebt das gewählte Segment ab), inaktiv `text-muted-foreground hover:text-foreground`. In Settings als `SegmentedControl` (`settings-form.tsx`, Radiogruppe mit Pfeiltasten). Nur für **wenige, kurze** Optionen (etwa bis vier), die bei 150 % Zoom neben die Beschriftung passen. Wächst die Liste, eine umbrechende Auswahl nehmen.

**Auswahl mit Vorschau** (`PreviewTilePicker`, `settings/proposed/scheme-picker.tsx`; Farbschema in Settings und Galerie als `SchemePicker`, Farbbasis und Ecken des Schemas „Custom“): Für Auswahlen mit mehr Optionen als ein `SegmentedControl` fasst oder wenn eine Vorschau die Wahl erklärt (Farbstreifen, Ecke mit dem jeweiligen Radius). Kacheln `inline-flex h-8 items-center gap-2 rounded-md border pl-2 pr-2.5 text-xs` mit Vorschau links, Name und Häkchen rechts; Gruppe `flex flex-wrap gap-2`, bricht bei jedem Zoom und jeder Anzahl um. Gewählt `border-primary bg-primary/10 font-semibold text-foreground` **plus Häkchen** (nicht nur Farbe), sonst `bg-card text-muted-foreground hover:bg-accent`. Radiogruppe mit Pfeiltasten wie `SegmentedControl` (gemeinsam: `useRadioGroupKeys`). In einer `SettingRow` immer `stacked`.

**Fußleiste** (Queue): `flex items-center gap-2 border-t px-3 py-2 text-xs text-muted-foreground`, Aktionen als kompakte `ghost`-Buttons.

**Einstellungsgruppe** (`settings/proposed/settings-form.tsx`, `SettingsSection`): Abschnittslabel `text-2xs font-semibold uppercase tracking-wider text-muted-foreground` über einer Karte `divide-y divide-border rounded-lg border bg-card px-4`. Inhalte in der Karte sind Zeilen; eigene Bereiche darin (Chip-Listen, Tabellen) sehen aus wie ein Feld (`rounded-md border bg-background`) oder wie ein dezentes Panel (`rounded-md bg-muted/40`), nie wie eine zweite Karte.

**Einstellungszeile** (`SettingRow`): `flex items-center justify-between gap-6 py-3`; Name `text-sm font-medium`, Hinweis `text-xs text-muted-foreground`, Bedienelement rechts. `stacked` für breite Bedienelemente darunter. Eigene Zeilen ohne `SettingRow` halten dieselben Größen ein und tragen `data-setting="<Name>"` wie `SettingRow`.

**Geänderter Wert** (`SettingRow configPath`): weicht der Wert vom Standard (`getDefaultSettingsConfig()`) ab, steht hinter dem Namen ein Punkt `h-1.5 w-1.5 rounded-full bg-primary` (mit `title` und `sr-only`-Text „Changed from default“) und vor dem Bedienelement ein `ghost`-Knopf „Reset“ (`h-7 px-2 text-xs`, `aria-label` „Reset <Name> to default“). Nur für einfache Werte, nie für Listen, Tabellen oder Zugangsdaten. Jeder Pfad braucht einen Standard; `tests/renderer/settings-reset-paths.test.tsx` prüft das. In Muxo (`settings-form.tsx`) haben Punkt und „Reset“ ihren Platz immer, wo ein Wert zurückgesetzt werden kann: solange er dem Standard entspricht, unsichtbar (`invisible`, `aria-hidden`, nicht per Tab erreichbar; der Aufrufer gibt `onReset={null}`), damit beim Ändern kein Hinweistext neu umbricht und keine Zeile höher wird; ohne Standard fehlen beide (`onReset` weggelassen).

**Neue Einstellung → Eintrag im Suchverzeichnis:** Jede `SettingsSection`, jede `SettingRow` und jede eigene Zeile mit `data-setting` braucht einen Eintrag in `src/components/settings/settings-index.ts` (Name gleich, dazu Suchwörter, die man stattdessen tippen würde). `tests/renderer/settings-index-coverage.test.tsx` rendert jeden Bereich und meldet fehlende oder übrig gebliebene Einträge mit Namen.

**Settings-Navigation** (`settings/proposed-settings-tab.tsx`): wie die Queue – Kopf `text-base font-bold` + Hinweis „Changes are saved automatically“, Suchfeld wie in der Queue, Gruppenlabels wie Abschnittslabels, Einträge `text-sm` mit `ROW_SELECTED`/`ROW_HOVER`/`ROW_SHOWN_IN_DETAILS`. Rechts der Kopf wie der Detailkopf (Gruppe `text-xs`, Titel `text-xl font-bold`, Beschreibung `text-sm`); Inhalt einspaltig bis `max-w-[52rem]`, nur breite Tabellen nebeneinander. Status-Hinweis neben einem Eintrag: Pill `rounded-pill px-1.5 text-2xs font-medium`, `bg-warning/15 text-warning` (prüfen, Update) bzw. `bg-destructive/10 text-destructive` (fehlt, offline), mit `title` als Erklärung und einem `sr-only`-Trenner vor dem Text; Regeln in `src/components/system-status-model.ts` (dieselben wie die Statusleiste).

**Leerzustand:** `flex flex-col items-center gap-2 px-4 py-10 text-center text-sm text-muted-foreground`, ein kurzer Satz, warum nichts da ist, und wenn möglich, was zu tun ist (z. B. „No files match.“, „All files are done and hidden.“).

**Kurzanzeige** (`zoom-indicator.tsx`, `SHORT_DISPLAY_PILL`; Zoom per Strg + Mausrad): gefüllte Pille in der Akzentfarbe `inline-flex h-8 items-center rounded-pill bg-primary px-4 text-sm font-semibold tabular-nums text-primary-foreground shadow-md`, schwebt mittig über der Tab-Leiste (Leiste `relative`, Anzeige `absolute inset-y-0 left-1/2 -translate-x-1/2`), `pointer-events-none`, verschiebt nichts, blendet nach ca. 1,5 s mit `transition-opacity` aus; `role="status"`. Für flüchtige Rückmeldungen, die **nicht** in den Benachrichtigungsverlauf gehören (Toasts werden dort gespeichert). Nicht `bg-popover`: auf dunklen Schemata ging sie im Inhalt unter. Zusatz wie „(max)“ in `font-normal opacity-80`.

**Dialog, Menü, Tooltip, Toast:** immer die Komponenten aus `src/components/ui/` (`dialog`, `context-menu`, `dropdown-menu`, `popover`, `tooltip`, `toast`). Gefährliche Menüeinträge `text-destructive focus:text-destructive`, Icon `mr-2 h-4 w-4`.

---

## 7. Zustände

| Zustand | Umsetzung |
|---|---|
| hover | `hover:bg-accent` (Buttons, Menü), `hover:bg-muted` (Chips), `ROW_HOVER` (Zeilen), `hover:text-foreground` (dezente Icons) |
| focus | `focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring` – nur `focus-visible`, nie bei Mausklick |
| active / gewählt | `aria-pressed` bzw. `aria-checked` setzen; Optik wie Filter-Chip aktiv oder `ROW_SELECTED` |
| disabled | `disabled:opacity-50` (Buttons) bzw. `disabled:opacity-60 disabled:cursor-not-allowed`; Grund im `title` nennen |
| loading | `Loader2 animate-spin text-primary` neben dem Text; der Bereich bleibt stehen, kein Springen |
| empty | Leerzustand aus Abschnitt 6 |
| error | Text `text-destructive` + Icon, oder Fehler-Banner mit Handlungsvorschlag |
| success | `text-success` + Häkchen-Icon, kurz und unaufdringlich |

---

## 8. Größen und Bedienung

- Empfohlenes Mindestfenster (Standard) **1400 × 800**: Ab hier müssen alle UI-Zoomstufen der Settings benutzbar bleiben (nichts abgeschnitten, nichts überlappt). Der Nutzer darf bis 800 × 600 verkleinern; darunter muss die App bedienbar bleiben, seitliches Scrollen ist erlaubt.
- Kleinste Schrift **11 px**, kleinste Klickfläche **24 × 24 px** (`h-6 w-6`), üblich 32 px (`h-8`).
- Alles per Tastatur erreichbar, sichtbarer Fokus, Icons ohne Text mit `aria-label`/`title`, Labels für Felder (notfalls `sr-only`).
- Kopiergeeignete Texte (Pfade, Dateinamen) mit `select-text`; der Rest ist wie in Desktop-Programmen nicht markierbar.

---

## 9. Verboten (Wächter-Test entsteht mit dem Frontend)

1. **Feste Tailwind-Farben** wie `text-orange-600`, `bg-slate-800`, `border-green-500/20` → Token aus Abschnitt 2.
2. **Freie Schriftgrößen** wie `text-[10px]`, `text-[11.5px]` → Skala aus Abschnitt 4 (`text-2xs` statt `text-[11px]`).
3. **Farbwerte im Code** (`#1e1e2e`, `hsl(…)`, `rgb(…)` in Klassen) → Token.
4. **Feste Radien** wie `rounded-[3px]`, `rounded-t-[6px]`, `rounded-2xl` → Stufe aus Abschnitt 5 (folgt `--radius`). Erlaubt bleibt `rounded-[inherit]`.
5. **`rounded-full` für Chips, Pillen, Balken oder Schalter** → `rounded-pill`. `rounded-full` nur für die Formen in Abschnitt 10 (Sperrklinke: jede Datei hat eine feste Anzahl).

Außerdem (nicht automatisch geprüft): keine `isDarkMode ? … : …`-Weichen für Farben, keine `dark:`-Varianten für Bedeutungsfarben, keine Schatten auf flachen Elementen, keine eigenen Auswahlfarben.

---

## 10. Ausnahmen

Jede Datei hält die Farb- und Schriftregeln ein. Ausnahmen gibt es nur für die festen Radien und die immer runden Formen aus den Tabellen unten. Der Wächter-Test führt sie später in einer Ausgangsliste; ein Eintrag dort ist nur für eine hier begründete Ausnahme erlaubt, nie, um einen neuen Verstoß durchzulassen.

Feste Radien:

| Was | Wo | Warum |
|---|---|---|
| `rounded-[3px]`/`[4px]` | Checkboxen | bleiben als Kästchen erkennbar; bei runden Schemata sähen sie sonst wie Radio-Knöpfe aus |
| `rounded-[2px]` | Schließen-„×“ im Dialog, Pfeil am Tooltip (`ui/*`) | Bibliothekscode, winzig |

Immer runde Formen (`rounded-full`):

| Was | Warum |
|---|---|
| Status-Punkte | ein eckiger Punkt wirkt wie ein Pixelfehler |
| Radio-Knopf und sein Innenpunkt | eckig wäre er von einer Checkbox nicht zu unterscheiden |
| Scrollbalken, Auswahl-Strich | 3–8 px breit, die Form ist nicht erkennbar |

Bewusste Ausnahmen (vom Wächter-Test nicht erfasst):

| Wo | Was | Warum |
|---|---|---|
| `ui/*` (shadcn) | Klassen wie `ring-[3px]` | Bibliothekscode; nicht nachahmen |
| Dialog-Abdunklung | `bg-black/50`, `/60` | einzige Nicht-Token-Farbe (Abschnitt 2.3) |

---

## 11. Pflege

- Neue Bausteine erst im Main-Tab-Stil bauen, dann hier in Abschnitt 6 mit Fundstelle eintragen.
- Ändert sich ein Token oder eine Regel, diesen Guide im selben Commit anpassen.

### 11.1 Alte Komponenten übernehmen (Tailwind 3 → 4)

Die alte App nutzt Tailwind 3. Der `@theme`-Block in `src/index.css` definiert `rounded-sm` … `rounded-xl`, `rounded-pill`, `shadow-sm` und `text-2xs` mit den alten Werten, diese Klassen bleiben also gleich. Beim Übernehmen einer Komponente trotzdem prüfen:

| Alt (Tailwind 3) | Neu (Tailwind 4) | Grund |
|---|---|---|
| `rounded` (nackt) | `rounded-sm` | nacktes `rounded` folgt `--radius` nicht (Abschnitt 5) |
| `outline-none` | `outline-hidden` | `outline-hidden` entspricht dem alten `outline-none` und bleibt im Kontrastmodus sichtbar; `outline-none` entfernt die Kontur in v4 ganz |
| `ring` (ohne Breite) | `ring-3` | Standardbreite ist in v4 1px statt 3px |

Diese Liste ist nicht vollständig. Weitere Unterschiede stehen im offiziellen Upgrade-Guide von Tailwind 4; was beim Übernehmen auffällt, hier ergänzen.
