# Audit ta02 – Desktop-UI/UX

*2026-12-11 · nur gelesen, keine Codeänderungen · Stand `635a1fb` (v0.10.1) · Nachtrag mit Blick ins laufende Fenster: Abschnitt 2a*

## Grundlage und Grenzen

- **Vorlage:** `tiefenanalyse/ta_02_Desktop-UI-UX.md`. **Vorgänger mit UI-Bezug:** `audit/2026-12-06_ta01_ux-flows-frontend.md` (B1–B6) und `audit/ui-integration-2026-12.md` (Zusammenspiel der Reiter). Was dort steht und inzwischen umgesetzt ist, wird hier nicht wiederholt.
- **Methode:** Code gelesen (Read, Grep, awk über `src/`), dazu `src-tauri/tauri.conf.json`, `src-tauri/src/lib.rs` (Fensterereignisse), `docs/style-guide.md`, Ausschnitte aus `docs/decisions.md`.
- **Nicht ausgeführt:** keine App gestartet, kein `npm`, kein `cargo`, keine Tests. Die Tauri-App läuft in dieser Umgebung nicht; ein Lauf im Browser ohne Backend zeigt nichts Aussagekräftiges. **Alle Aussagen über Aussehen und Verhalten im Fenster sind aus Klassen und Kontrollfluss abgeleitet** (`[INFERRED]`), außer wo ausdrücklich `[VERIFIED]` steht (dann im Code nachgesehen, mit Fundstelle).
- **Gründlich gelesen:** `App.tsx` (Gerüst, Banner, Reiter, Fußleiste), `app-tabs.tsx`, `file-list.tsx` (Kopf, Filter, Zeilen, Leerzustände), `file-details.tsx` (Kopf, Zustände), `track-table.tsx` (Werkzeugleiste, Abspiel- und Entfernknöpfe), `remux-status.tsx` (Fußleiste, Edit in place), `settings-view.tsx`, `file-names-settings.tsx`, `tmdb-settings.tsx`, `opensubtitles-settings.tsx` (Login), `toaster.tsx`, `lib/toasts.ts`, `lib/blocked.ts`, `ui/button.tsx`, `ui/dialog.tsx`, `subtitle-results.tsx`, Teile von `online-subtitles-tab.tsx`, `subtitles-view.tsx`, `tmdb-match.tsx`, `lib/shortcuts.ts`, `settings/keyboard-settings.tsx`.
- **Nur überflogen oder nicht gelesen:** Innenleben von Audio sync (`audio-sync-tab.tsx`, `waveform-dock.tsx`), Visual/Manual Sync, Bulk-Editor, Gruppenansicht, Ordner-Seitenleiste, Activity Center, Servermenü, die meisten Settings-Seiten. Befunde dort sind deshalb nicht ausgeschlossen.
- **Kennzeichnung:** `[VERIFIED]` im Code gesehen · `[INFERRED]` daraus geschlossen (Weg genannt) · `[HYPOTHESIS]` unbestätigt (Prüfweg genannt). **Art:** *objektiv* (Fehler oder messbarer Nachteil), *Best Practice* (verbreitete Konvention, deren Fehlen Nachteile bringt), *Präferenz* (Geschmack, Entscheidung des Nutzers).

## Gesamturteil

Die Oberfläche ist für eine App dieser Tiefe ungewöhnlich sorgfältig: Layouts springen nicht (D38), Leer-, Lade- und Fehlerzustände sind fast überall da, Rückfragen stehen meist direkt am Knopf, Undo/Redo ist sichtbar, Navigation über Links hat einen Rückweg (D80). Die Schwächen liegen weniger im einzelnen Bauteil als in **Querschnittsthemen**:

1. **Gesperrte Knöpfe verschweigen ihren Grund** an rund 15 Stellen, obwohl das Projekt dafür ein eigenes Muster hat (`blockedProps`). Das ist der klarste objektive Befund.
2. **Platz:** Die Spurtabelle braucht mindestens 996 px. Neben Seitenleiste und fester Dateiliste reicht das in gängigen Fenstergrößen nicht, und dann scrollt die Kernansicht seitlich.
3. **Speichern in den Settings folgt drei Modellen.** Zwei davon verlieren Eingaben ohne Warnung (Seitenwechsel, App schließen).
4. **Erkennbarkeit:** Einzeldatei-Aktionen gibt es nur per Rechtsklick, und „Tools“ steht an zwei Orten. Infos mit Knopf verschwinden nach 6 s, auch wenn die Maus darauf liegt.

Datenverlust an Mediendateien wurde nicht gefunden. Der Eingabeverlust in F3 betrifft Einstellungen.

## Übersicht

| Nr. | Befund | Art | Priorität | Bezug zur nächsten Iteration |
|---|---|---|---|---|
| F1 | Gesperrte Knöpfe zeigen ihren Grund nicht (Tooltip auf `disabled`) | objektiv | **P1** | – |
| F2 | Spurtabelle scrollt seitlich in gängigen Fenstergrößen | objektiv | **P1** | #1 („Enabled“ weg spart Platz) |
| F3 | Entwürfe in Settings gehen ohne Warnung verloren | objektiv | **P1** | #8 (Auto-Save löst es) |
| F4 | Drei Speichermodelle in Settings | Best Practice | P2 | #8 |
| F5 | Info-Toasts mit Knopf verschwinden nach 6 s, kein Pausieren | objektiv (WCAG 2.2.1) | P2 | #10 (ergänzt sich) |
| F6 | Einzeldatei-Aktionen nur per Rechtsklick | Best Practice | P2 | #3 (neue Kontextmenü-Aktion), #2 (Messung) |
| F7 | „Tools“ an zwei Orten, einer nur auf Main sichtbar | objektiv (IA) | P2 | #9 |
| F8 | Dialoge schließen bei Klick daneben, auch mit Eingaben | Best Practice | P2 | – |
| F9 | 22 Settings-Seiten ohne Suche, Gruppierung teils unpassend | Best Practice | P2 | #9 |
| F10 | Trefferliste: Sprache doppelt, „Source“ sieht aus wie „Author“ | objektiv (Redundanz) | P2 | #6, #7 |
| F11 | Zwei gefüllte Remux-Knöpfe mit verschiedenem Umfang | Best Practice | P3 | #2 (Messung) |
| F12 | Gleiche Aktion, verschiedene Rückfrage-Muster | Best Practice | P3 | – |
| F13 | Listenbreiten fest und verschieden (320 / 288 px) | Best Practice | P3 | #5 |
| F14 | Filter „Show“: Chips in Main, Segment-Umschalter in Online | Präferenz/Konsistenz | P3 | #7 |
| F15 | „Not analysed“-Text verweist auf einen gesperrten Knopf | objektiv | P3 | – |
| F16 | Fehlerbanner oben ohne Schließen, weit weg vom Auslöser | Best Practice | P3 | – |
| F17 | Keine globalen Tastenkürzel für Reiter, Suche, Hinzufügen | Best Practice | P3 (Rückfrage nötig) | – |
| F18 | „Stop“ im Subtitles-Tab in `destructive` statt Abbruch-Stil | objektiv (Style-Guide) | P3 | – |
| F19 | Erststart: TMDB-Schlüssel nur im Sprachdialog beworben | Best Practice | P3 | – |
| F20 | Ende langer Jobs nur im Fenster sichtbar | Best Practice | P3 | #10 |
| F21 | Dateiliste wiederholt den Seriennamen, die Folge ist abgeschnitten | objektiv | P2 | – |
| F22 | Gelbe Zweitzeile in fast jeder Spurzeile, „Enabled“ überall an | objektiv (Farbbedeutung) | P2 | #1, #4 |

Die Punkte #4 (Pillen Full/Forced/SDH) und #5 (fehlende Untertitel, FPS) der Iterationsliste berühren F10 und F13 nur am Rand. Für sie gibt es hier keinen eigenen Befund.

---

## 1. Was gut gelöst ist

- **Nichts springt (D38).** Feste Plätze für Zähler, Status und Knöpfe, z. B. `w-16` für die Größe in der Dateiliste, `w-28` für „N changes by you“, das unsichtbare Warn-Icon im Filter „Review“ `[VERIFIED file-list.tsx:369-375, track-table.tsx:453]`. Viele Desktop-Apps übersehen das.
- **Rückfrage am Knopf statt Modal.** „Edit in place“ wird zu „Write N changed tracks into the original file? [Edit in place] [Cancel]“ mit Fokus auf der Bestätigung `[VERIFIED remux-status.tsx:706-727]`. „Press Delete again to remove …“ steht direkt in der Zeile `[VERIFIED file-list.tsx:437-440]`.
- **Undo/Redo sichtbar und beschriftet.** Die Knöpfe nennen die Aktion („Undo: …“) und das Kürzel, `aria-keyshortcuts` ist gesetzt `[VERIFIED track-table.tsx:459-485]`.
- **Leer- und Ladezustände mit nächstem Schritt.** „No files yet. Add files or a folder, or drop them onto the window.“, „No file matches this filter“ mit „Show all files“, „All files are done and hidden.“ `[VERIFIED file-list.tsx:384-490]`. Ähnlich in Subtitles, Online subtitles und Audio sync.
- **Tastatur in Listen.** Reiter mit ←/→ und genau einem Tab-Stopp, Dateiliste mit Roving-Tabindex und `aria-keyshortcuts` `[VERIFIED app-tabs.tsx:39-48, file-list.tsx:396, 421-423]`. Eine Seite *Settings › Keyboard* listet alle Kürzel aus derselben Quelle, die sie auslöst `[VERIFIED keyboard-settings.tsx, shortcuts.ts]`.
- **Rückweg nach Links (D80)** und **Reiter bleiben gemountet**: Suche, Messung und Scrollstand überstehen den Wechsel `[VERIFIED App.tsx:793-860]`.
- **Fehler bleiben, wo sie passieren, und sind kopierbar** (`CopyButton` an jedem Fehlerbanner, D33).
- **Zoom (D78)** mit Anzeige und Ctrl+0. Das gleicht die dichte Schrift (viel `text-2xs` = 11 px) für Nutzer mit schlechteren Augen aus.
- **Fußleiste auf allen Arbeitsreitern** mit Job, Batch, „Then: …“ und gleichbleibender Höhe `[VERIFIED remux-status.tsx:243-296]`.

---

## 2. Befunde

### F1 – Gesperrte Knöpfe zeigen ihren Grund nicht · objektiv · P1

- **Problem:** An rund 15 Stellen hat ein Knopf `disabled={…}` und im `title` den Grund, z. B. „mpv was not found“, „Save the API key first“ oder warum ein Untertitel gerade nicht entfernt werden kann. `Button` setzt aber `disabled:pointer-events-none` `[VERIFIED ui/button.tsx:9]`. Damit erscheint der Tooltip nie, und per Tastatur ist der Knopf nicht erreichbar. Das Projekt kennt das Problem: `lib/blocked.ts` sagt wörtlich „`disabled` would not do: `Button` has `disabled:pointer-events-none`, and the tooltip never showed“ und bietet `blockedProps` an. Das wird aber nur an ~6 Stellen genutzt.
- **Fundstellen `[VERIFIED]`** (awk über alle `<Button>` mit `disabled={` und `title={`): `track-table.tsx:611` (Abspielen), `:1139` (hinzugefügten Untertitel entfernen), `online-subtitles/subtitle-results.tsx:268, 280` (Export/Add je Treffer), `online-subtitles/subtitle-download.tsx:125, 141`, `subtitles/hi-preview-dialog.tsx:149`, `subtitles/manual-sync-panel.tsx:351`, `subtitles/visual-sync-mode.tsx:362, 398, 404, 433`, `audio-sync/waveform-dock.tsx:807`, `audio-sync/audio-batch-list.tsx:95, 105`, `settings/opensubtitles-settings.tsx:208`, `on-top-toggle.tsx:25`.
- **Warum problematisch:** Ein grauer Knopf ohne Erklärung ist die häufigste Ursache für „geht nicht, warum?“. Hier ist die Erklärung sogar geschrieben, kommt aber nicht an. Das widerspricht dem eigenen Style-Guide (§7, D28-Nachtrag).
- **Betroffen:** alle, die auf einen gesperrten Knopf zeigen. Besonders Erstnutzer (mpv fehlt, Schlüssel fehlt) und Tastaturnutzer.
- **Verbesserung:** Überall `blockedProps(why, label, idle, variant)` statt `disabled`, solange es einen Grund gibt. `disabled` nur, wenn es keinen gibt.
- **Implementierung:** Pro Stelle ein Austausch wie in `remux-status.tsx:686-700`. Zur Absicherung (Stufe 2 nach Abschnitt 10) ein Test, der `src/**/*.tsx` nach `<Button` mit `disabled=` *und* `title=` durchsucht und fehlschlägt (wie die Wächter-Tests des Style-Guides). Ein Komponententest je Bereich prüft, dass der gesperrte Knopf fokussierbar ist und den Grund im Namen trägt.

### F2 – Spurtabelle scrollt seitlich in gängigen Fenstergrößen · objektiv · P1

- **Problem:** Die Spurtabelle hat eine feste Mindestbreite von `62.25rem` = 996 px, mit Flag-Wörtern `73.75rem` = 1180 px `[VERIFIED track-table.tsx:77-78]`. Links davon stehen fest die Dateiliste (`w-80` = 320 px, ohne Griff zum Verbreitern, `[VERIFIED App.tsx:795]`) und die Ordnerleiste (eingeklappt 44 px, offen Standard 280 px, `SIDEBAR_WIDTHS` `[VERIFIED bindings.ts:917, folder-rail.tsx:20]`). Das Fenster darf bis 800 px schmal werden, Startgröße 1400 px `[VERIFIED tauri.conf.json:16-19]`.
- **Rechnung `[INFERRED]`** (Platz für `main` = Fensterbreite − Leiste − 320):

  | Fenster (CSS-px) | Ordnerleiste | Platz | reicht für „Letters“ (996)? | „Words“ (1180)? |
  |---|---|---|---|---|
  | 1400 (Start) | eingeklappt | 1036 | ja | **nein** |
  | 1400 (Start) | offen, 280 | 800 | **nein** | **nein** |
  | 1280 (1920 px bei 150 % Skalierung, maximiert) | eingeklappt | 916 | **nein** | **nein** |
  | 800 (Minimum) | eingeklappt | 436 | **nein** | **nein** |

  Ein Zoom über 100 % (D78) verschiebt alles weiter in Richtung „nein“.
- **Warum problematisch:** Das ist die Hauptansicht der App. Seitliches Scrollen versteckt Flags oder „Why“, und der Detailkopf scrollt mit (`main` ist `overflow-auto`). Der Nutzer sieht nicht, dass rechts noch Spalten sind.
- **Betroffen:** Laptops mit 125–150 % Skalierung, alle mit offener Ordnerleiste, alle mit Flag-Stil „Words“.
- **Verbesserung (eine oder mehrere):**
  1. Dateiliste verbreiterbar *und* schmaler machbar (`ResizeHandle` gibt es schon, Seitenleiste und Audio sync nutzen ihn), z. B. 240–480 px.
  2. Die Ordnerleiste klappt sich automatisch ein, wenn der Platz für die Tabelle fehlt (Container-Query auf `main`).
  3. Unter einer Breite die Spalten „ID“ und „Why“ einklappen (Why als Icon mit Tooltip), Flags immer als Buchstaben.
  4. `minWidth` des Fensters ehrlich setzen. 800 px ist mit diesem Layout nicht bedienbar.
- **Bezug #1:** Fällt „Enabled“ weg, spart „Letters“ 1,5 rem (24 px) und „Words“ 4 rem (64 px). Das hilft, löst F2 aber nicht.
- **Prüfweg:** Im Fenster bei 1280 × 720 und 150 % ansehen. Eintrag in `docs/e2e-pending.md`, weil Layout nicht per Komponententest prüfbar ist.

### F3 – Entwürfe in Settings gehen ohne Warnung verloren · objektiv · P1

- **Problem:**
  - *Settings › File names* und *Settings › TMDB › Cache and limits* halten ihren Entwurf in `useState` der Seitenkomponente `[VERIFIED file-names-settings.tsx:46-47, tmdb-settings.tsx:149-151]`. `SettingsView` rendert nur die gewählte Seite und wird beim Reiterwechsel ganz abgebaut (`tab === "settings" ? <SettingsView …/> : …` `[VERIFIED App.tsx:1002-1016]`). Ein Wechsel der Seite oder des Reiters verwirft den Entwurf still. Anders als bei den Regeln gibt es keinen Punkt in der Navigation.
  - Die **Regeln** überstehen den Reiterwechsel (Entwurf in `use-rules`, Punkt am Reiter). Beim **Schließen der App** fragt aber niemand: `CloseRequested` speichert nur das Fenster und räumt mpv, Ton und Watcher auf `[VERIFIED src-tauri/src/lib.rs:1159-1182]`, im Frontend gibt es kein `onCloseRequested` (Grep ohne Treffer).
- **Szenario:** Vorlage für Episodennamen angepasst, zur Kontrolle in Main geschaut, zurück: die Änderung ist weg. Oder: drei Profile umgebaut, Fenster geschlossen, alles weg.
- **Betroffen:** alle, die Einstellungen ausprobieren, besonders bei den Regeln mit vielen Feldern.
- **Verbesserung:** Mit #8 (Auto-Save mit Undo) einheitlich lösen. Dann gibt es keinen ungespeicherten Zustand mehr. Bis dahin: Entwürfe aus File names und TMDB-Limits in einen Hook oberhalb von `SettingsView` heben (wie `use-rules`) und beim Schließen mit offenem Regel-Entwurf fragen („Save / Discard / Cancel“ über `getCurrentWindow().onCloseRequested`).
- **Regressionstest:** Komponententest: Feld ändern, Seite wechseln, zurück, der Wert steht noch.

### F4 – Drei Speichermodelle in Settings · Best Practice · P2

- **Problem `[VERIFIED]`:** (a) Regeln: gemeinsamer Entwurf, Leiste „Unsaved changes / Discard / Save rules“, Punkte in Navigation und Reiter (`settings-view.tsx:439-466`). (b) File names, TMDB-Limits: eigener „Save“ mit „Unsaved changes / Saved“ je Abschnitt, ohne Punkt in der Navigation. (c) Schlüssel der Dienste: „Save“ prüft und speichert sofort. (d) Alles andere speichert beim Ändern.
- **Warum:** Der Nutzer muss je Seite herausfinden, ob ein „Save“ nötig ist. Zusammen mit F3 führt das zu Datenverlust in Einstellungen.
- **Verbesserung:** #8 auf alle Seiten ausdehnen: Sofort speichern mit Undo-Toast. Wo das Backend teuer neu rechnet (Regeln, D26), wird verzögert gespeichert und der Fortschritt in der Fußleiste gezeigt. Schlüssel bleiben die Ausnahme mit „Check & save“, weil ein Netzaufruf dahinter steht.

### F5 – Info-Toasts mit Knopf verschwinden nach 6 s · objektiv · P2

- **Problem:** Infos verschwinden nach `INFO_MS = 6000` ms, auch wenn sie einen Knopf haben („Open folder“, „Show in Main“ …). Hover oder Fokus halten den Zeitgeber nicht an `[VERIFIED lib/toasts.ts:18, 50; toaster.tsx ohne onMouseEnter/onFocus]`.
- **Warum:** Wer den Knopf gerade ansteuert, verliert ihn unter der Maus. Das verstößt gegen WCAG 2.2.1 (Timing Adjustable). 53 Aufrufe von `showToast` gibt es (Grep), einige davon mit Aktion.
- **Verbesserung:** Zeitgeber bei `mouseenter`/`focusin` anhalten, bei `mouseleave`/`focusout` neu starten. Infos mit Aktion bekommen mindestens 10 s.
- **Regressionstest:** `toaster.test.tsx` mit Fake-Timern: Hover, 7 s warten, der Toast steht noch.

### F6 – Einzeldatei-Aktionen nur per Rechtsklick · Best Practice · P2

- **Problem:** „Add subtitle…“, „Search subtitles online“ und „Show in folder“ für eine Datei stehen nur im Kontextmenü der Dateiliste `[VERIFIED file-list-menu.tsx:115-117]`. Der Detailkopf hat bewusst nur Symbole und kein „⋯“ (Kommentar `file-details.tsx:328-329`, D49-Nachtrag, D52). Staffel- und Serienköpfe haben dagegen ein „⋯“ (D52-Nachtrag, UI-Audit P10).
- **Warum:** Rechtsklick ist auf dem Desktop üblich, aber keine *entdeckbare* Funktion. Erstnutzer finden „Search subtitles online“ für eine Datei nur über den Reiter. Dass es an Gruppen ein „⋯“ gibt und an Dateien nicht, ist uneinheitlich.
- **Verbesserung:** Ein „⋯“ im Detailkopf neben „Re-analyse“, aus derselben `MenuEntry`-Liste (D94). Das kostet einen Knopf.
- **Bezug #3:** „Compare cues“ als neue Aktion im Kontextmenü sollte genauso im „⋯“ der Spurzeile stehen, nicht nur per Strg-Klick und Rechtsklick. Sonst entsteht dieselbe Lücke neu.
- **Bezug #2:** Das Nutzungs-Tracking kann zeigen, wie oft diese Einträge heute gefunden werden.

### F7 – „Tools“ an zwei Orten · objektiv (Informationsarchitektur) · P2

- **Problem `[VERIFIED]`:** Der Kopf zeigt einen Knopf „Tools“ nur auf Main (`App.tsx:666-680`). Er schaltet Main auf eine Ansicht mit Status, Installieren und Update. *Settings › Services › Tools* ist eine zweite Seite: „Where Muxo takes MKVToolNix and ffmpeg from“ (`settings-view.tsx:125-131`). Auf anderen Reitern ist der Knopf weg. Fehlt ein Tool, zeigt ihn nur der Hinweis an.
- **Warum:** Zwei Orte mit demselben Namen und verschiedenem Inhalt. Wer in Settings „Tools“ öffnet, findet kein „Install“. Außerdem sind Tools und Servers keine „Services“.
- **Verbesserung:** Eine Seite *Settings › Tools* mit Status, Installieren, Update und Pfaden. Der Kopf behält nur das Status-Icon als Abkürzung dorthin, auf allen Reitern. Gruppen etwa „Files · Online services · System (Tools, Servers, Power) · App“.

### F8 – Dialoge schließen bei Klick daneben, auch mit Eingaben · Best Practice · P2

- **Problem:** `ui/dialog.tsx` nutzt Radix mit Standardverhalten. Kein Dialog setzt `onInteractOutside` oder `onPointerDownOutside` (Grep über `src/` ohne Treffer `[VERIFIED]`). Ein Klick auf die Abdunklung schließt also auch Dialoge mit Eingaben: den Wiederherstellungs-Hinweis mit Passwortfeld (D201), die Zuordnung von Untertiteln zu Folgen, Staffel-Untertitel, „Apply to other files…“ mit Auswahl, den Sprachdialog mit Suche.
- **Warum:** Ein versehentlicher Klick daneben verwirft die Zuordnung ohne Rückfrage.
- **Verbesserung:** In `DialogContent` eine Option `dismissable={false}` (verhindert `onInteractOutside`) für Dialoge mit Eingaben. Esc und „Cancel“ bleiben.
- **Regressionstest:** Komponententest für `AssignSubtitlesDialog`: Zeiger auf Overlay, Dialog bleibt offen.

### F9 – 22 Settings-Seiten ohne Suche · Best Practice · P2

- **Problem `[VERIFIED]`:** 5 Regelseiten und 17 weitere Seiten (`RULE_PAGES`, `OTHER_PAGES`), Navigation `w-52` ohne Suchfeld. Viele Begriffe stecken in Seitenbeschreibungen („HI“ unter *Subtitle files*, „Wake on LAN“ unter *Servers*).
- **Verbesserung (= #9):** Suchfeld über der Navigation. Es durchsucht Titel, Beschreibung und die `SettingsSection`-Titel und springt per vorhandenem Anker-Mechanismus (`anchor`, `keepAtTop`) zur Fundstelle. Treffer in der Navigation hervorheben, nicht ausblenden.

### F10 – Trefferliste: Sprache doppelt, Source unauffällig · objektiv (Redundanz) · P2

- **Problem `[VERIFIED subtitle-results.tsx]`:** Treffer sind nach Sprache gruppiert (Gruppenkopf mit Name und Zahl, `:385-395`), und jede Zeile hat trotzdem eine Spalte „Lang“ mit Kürzel (`:206-208`). Die Spalte „Source“ (`:255-259`) steht direkt neben „Author“, beide `text-xs text-muted-foreground`. Bei mehreren Diensten sind sie optisch nicht zu trennen.
- **Verbesserung:** (#7) „Lang“ weglassen, wenn nach Sprache gruppiert wird, dafür Sprach-Schnellfilter (`ToggleChip`, Style-Guide „Mehrfachauswahl-Chip“). (#6) Source als kleine Pill oder als Dienst-Icon mit Namen im `title`, vor „Release“ statt hinter „Fit“. Optional ein Filter nach Dienst.
- **Nebenbefund:** Jede Trefferzeile hat bis zu drei Tab-Stopps (Release, Export, Add). Die Dateiliste nutzt dagegen Roving-Tabindex. Bei 100 Treffern sind das 300 Tab-Stopps vor dem Detailbereich `[INFERRED]`. → P3, mit F14 angehen.

### F11 – Zwei gefüllte Remux-Knöpfe mit verschiedenem Umfang · Best Practice · P3

- **Problem `[VERIFIED]`:** Bei offener Datei stehen gleichzeitig „Remux“ (nur diese Datei, Detailkopf, `file-details.tsx:312-320`) und „Remux all N ready“ / „Remux N ready“ (Fußleiste, `remux-status.tsx:348-351`, `remux-jobs.ts:57-71`) da. Beide sind `variant="default"`.
- **Warum:** Zwei Hauptaktionen mit ähnlichem Text, ein Fehlklick remuxt die ganze Liste (schreibt nur neue Dateien, ist also nicht gefährlich, aber lang).
- **Verbesserung:** Detailkopf „Remux this file“ als `outline`, die Fußleiste bleibt die Hauptaktion. Oder umgekehrt. Mit #2 messen, welcher genutzt wird.

### F12 – Gleiche Aktion, verschiedene Rückfrage-Muster · Best Practice · P3

- **Problem `[VERIFIED]`:** „Edit in place“ fragt im Detailkopf inline (`remux-status.tsx:706`), aus dem Dateimenü im Modal „Edit N files in place?“ (`file-list-menu.tsx:242`). „Remove from list“ läuft mit Entf zweimal inline (`file-list.tsx:437`), mit dem X im Kopf und aus dem Menü über einen Dialog (`RemoveFilesDialog`).
- **Verbesserung:** Ein Muster je Aktion. Inline für eine Datei, Dialog erst ab mehreren Dateien, und das überall gleich.

### F13 – Listenbreiten fest und verschieden · Best Practice · P3

- **Problem `[VERIFIED]`:** Dateiliste Main `w-80` (320 px), Dateiliste Online subtitles `w-72` (288 px), beide ohne `ResizeHandle`. Die Ordnerleiste und Audio sync haben einen. Die Filter-Chips in Main stehen in einer Zeile mit `flex-nowrap overflow-hidden` (`file-list.tsx:365`).
- **[HYPOTHESIS]:** Bei dreistelligen Zählern („All 312 · Review 45 · Ready 210 · In place 88“) wird der letzte Chip abgeschnitten, ohne dass man es merkt. Prüfen mit einer Liste über 100 Dateien.
- **Verbesserung:** Beide Listen über denselben `ResizeHandle` verbreiterbar, Breite gemerkt wie bei der Seitenleiste. Bei #5 (FPS in der Online-Dateiliste) wird die Zeile breiter, dann ist das umso nötiger.

### F14 – Filter „Show“ in zwei Gestalten · Präferenz/Konsistenz · P3

- **Problem `[VERIFIED]`:** In Main ist „Show“ (genau eine Option) als Filter-Chips gebaut (`file-list.tsx:365-388`), in Online subtitles als Segment-Umschalter (`online-subtitles-tab.tsx:1232-1250`). Der Style-Guide sieht für „genau eine aktiv“ die Filter-Chips vor.
- **Verbesserung:** Eine Gestalt wählen und einen gemeinsamen Baustein bauen. Das ist eher Thema von ta05 (Design-System).

### F15 – „Not analysed“ verweist auf einen gesperrten Knopf · objektiv · P3

- **Problem `[VERIFIED]`:** Bei `pending` ohne laufende Analyse sagt der Detailbereich „{name} is not analysed yet. Retry the analysis above, or restart Muxo.“ (`file-details.tsx:535-536`). „Re-analyse“ oben ist aber genau bei `pending` gesperrt (`file-details.tsx:353`). Das Wiederholen geht über den Hinweis „Analysis stopped“ (`analysisStoppedNotice`, `App.tsx:545`).
- **[HYPOTHESIS]** zur Erreichbarkeit: Der Zustand tritt nach einer abgebrochenen oder gestoppten Analyse auf. Prüfen: Analyse eines großen Ordners abbrechen, eine wartende Datei öffnen.
- **Verbesserung:** Im Text einen Knopf „Retry analysis“ anbieten, der denselben Job wiederholt, oder den Satz auf den Hinweis verweisen lassen. Komponententest: Text und Knopf passen zusammen.

### F16 – Fehlerbanner oben ohne Schließen · Best Practice · P3

- **Problem `[VERIFIED App.tsx:692-777]`:** Bis zu sechs Banner (Library-Warnung, Regelhinweis, Drop-Fehler, Jobs nicht verfügbar, Remux-Fehler, Library-Fehler) stehen über dem ganzen Inhalt. Keiner hat „Schließen“. Der Library-Fehler verschwindet erst bei der nächsten Library-Aktion (`setError(null)` am Anfang jeder Aktion, `use-library.ts`). Er gilt für viele Aktionen (Spur verschieben, Export, mpv …) und steht damit weit weg vom Auslöser, z. B. „Moving the track failed“ über der Dateiliste statt an der Tabelle.
- **Verbesserung:** Ein X an jedem Banner, das nur ausblendet. Fehler einer Spuraktion an der Spurtabelle zeigen (wie D33 es für Fehler vorsieht: „where they happen“).

### F17 – Keine globalen Tastenkürzel · Best Practice · P3 (Rückfrage nötig)

- **Stand `[VERIFIED shortcuts.ts]`:** Kürzel gibt es für Zoom, Zurück/Vor, die Dateiliste, Undo/Redo, Audio sync und die Ordnerleiste. Es gibt keine für Reiterwechsel (z. B. Ctrl+1…5), „Search files“ (Ctrl+F), „Add files“ (Ctrl+O) oder Settings (Ctrl+,).
- **Warum:** Erfahrene Nutzer wechseln oft zwischen Main, Subtitles und Online. Das kostet heute einen Mausweg zum Kopf.
- **Hinweis:** Nach Teil B, Abschnitt 11, gibt es neue Kürzel nur nach Rückfrage. Hier steht deshalb ein Vorschlag, keine Empfehlung zur Umsetzung. #2 (Mauswege) kann den Nutzen belegen.

### F18 – „Stop“ im Subtitles-Tab als `destructive` · objektiv (Style-Guide) · P3

- **Problem `[VERIFIED subtitles-view.tsx:1003]`:** Der Stopp-Knopf des Untertitel-Batch ist `variant="destructive"` (volle rote Fläche). Der Style-Guide (§6, Buttons) sieht `destructive` für endgültiges Löschen vor, Stopp/Abbruch als `outline` mit `border-destructive bg-destructive/10 text-destructive`.
- **Verbesserung:** Variante tauschen, Text bleibt. Reine Optik, kein Test nötig.

### F19 – Erststart: TMDB-Schlüssel nur im Sprachdialog beworben · Best Practice · P3

- **Problem `[VERIFIED tmdb-match.tsx:189-197]`:** Der Hinweis „Muxo finds the original language on TMDB with your own free API key. [Add a key]“ steht nur im Dialog „Original language“. Es gibt keinen Willkommenszustand oder Hinweis beim ersten Start (Grep nach „welcome“, „onboard“ ohne Treffer). Für fehlende Tools gibt es dagegen einen Hinweis (`App.tsx:553-560`).
- **[INFERRED]:** Ohne Schlüssel greifen die Profile nur nach dem Original-Flag der Datei, und das Kernversprechen „Spurvorschläge nach TMDB-Originalsprache“ fehlt, ohne dass es gesagt wird.
- **Verbesserung:** Im Leerzustand der Dateiliste beim ersten Start zwei Zeilen: „Tools: ok / missing“ und „TMDB key: not set, [Add]“. Später ausblenden.

### F20 – Ende langer Jobs nur im Fenster sichtbar · Best Practice · P3

- **Stand `[VERIFIED]`:** Kein Aufruf einer Desktop-Benachrichtigung in `src/` (Grep `Notification` ohne Treffer). Das Ende zeigt sich in Fußleiste, Activity Center und Toast (6 s, siehe F5).
- **Verbesserung (= #10):** Benachrichtigung beim Ende eines Batches, nur wenn das Fenster nicht fokussiert ist, abschaltbar. Zusammen mit F5: Der Toast „Remux finished“ bleibt stehen, bis man ihn sieht.

---

## 2a. Nachtrag: Blick ins laufende Fenster (2026-12-11, 13:00)

Nach dem Bericht konnte ich das laufende Dev-Fenster auf dem PC des Nutzers ansehen. Ich habe nur Screenshots gemacht und nichts geklickt, weil das Fenster gerade vorn lag. Die Ausgangslage war Windows mit 100 % Skalierung, ein Fenster von etwa 1518 × 784 px, die Ordnerleiste offen, Flags als Wörter und eine Staffel mit 122 Dateien.

- **F2 im Fenster:** In diesem Zustand passt die Tabelle ohne seitliches Scrollen. Die Dateiliste misst aber nur etwa 250 statt 320 px und die Ordnerleiste etwa 265 px. Das passt zu einem App-Zoom von rund 80 % (D78) `[INFERRED aus den gemessenen Breiten; Zoomwert nicht abgelesen]`. Der Nutzer arbeitet also verkleinert, und das Layout passt nur so. Das stützt F2: Bei 100 % Zoom ergäben sich dieselben Engpässe wie in der Tabelle oben. Die schmalen Fälle (800–1280 px) konnte ich nicht nachstellen, weil das Fenster dafür verkleinert werden müsste. Der Prüfschritt bleibt daher offen.
- **F13 im Fenster:** Die vier Filter-Chips passen bei „All 122 · Review 0 · Ready 122 · In place 11“, aber „In place“ steht schon am rechten Rand `[VERIFIED Screenshot]`. Ein dreistelliger Zähler dort ist der Fall aus der Hypothese. Er bleibt ungeprüft.

### F21 – Dateiliste wiederholt den Seriennamen, die Folge ist abgeschnitten · objektiv · P2

- **Beobachtung `[VERIFIED Screenshot]`:** Unter „BANSHEE (2013) › Season 01“ zeigt jede Zeile „S01E01 Banshee (2013) - S…“. Der Seriename steht also schon im Gruppenkopf, und der Folgentitel ist nicht mehr zu sehen. Alle zehn Zeilen sehen bis auf den Code gleich aus.
- **Fundstelle:** `file-list.tsx:438` zeigt auch in gruppierten Zeilen `file.name`.
- **Warum:** Wer eine bestimmte Folge sucht, muss den Tooltip lesen oder öffnen. Der Platz, den F2 ohnehin knapp macht, geht an doppelte Information.
- **Verbesserung:** In Serien-Gruppen den Folgentitel aus `file.title`/TMDB zeigen, sonst den Dateinamen ohne den Serienteil (gemeinsames Präfix der Gruppe abschneiden). Der volle Name bleibt im `title`. Mit einem Komponententest prüfen.

### F22 – Gelbe Zweitzeile fast überall, „Enabled“ überall an · objektiv (Farbbedeutung) · P2

- **Beobachtung `[VERIFIED Screenshot]`:** In der Spurtabelle hat jede der sieben Zeilen unter dem Titel eine gelbe Zweitzeile („no title in the file“, „was "forced"“, „was "full"“). Gelb bedeutet laut Style-Guide §1 „prüfen/Warnung“. Hier steht es für eine normale Umbenennung. „Enabled“ ist in allen sieben Zeilen hervorgehoben. Die Pillen „Forced“/„Full“ hinter „Forced English“/„Full English“ wiederholen nur den Titel.
- **Warum:** Wenn alles markiert ist, fällt nichts mehr auf. Eine echte Warnung (Spur ohne Sprache) ist zwischen den gelben Zeilen schwer zu finden.
- **Verbesserung:** „was …“ und „no title in the file“ in `text-muted-foreground`, Gelb nur für echte Prüffälle. #1 entfernt die immer gleiche „Enabled“-Spalte, und #4 zeigt die Pillen nur bei Abweichung. Beides deckt den zweiten Teil dieses Befunds ab.

---

## 3. Bewusst nicht als Befund gewertet

- **Dichte Schrift (viel 11 px)**: Entscheidung des Style-Guides, durch Zoom ausgeglichen. → Präferenz.
- **Flags als Buchstaben D/F/HI/C/O/E**: Mit Legende, `title` und Alternative „Words“. → Präferenz.
- **„Remux all N ready“ ohne Rückfrage**: Schreibt nur neue Dateien in den Ausgabeordner und fragt nach dem Ordner, wenn keiner gewählt ist (`use-remux.ts:95`). → in Ordnung.
- **Undo über alle Dateien (D63)**: Die Beschriftung nennt die Aktion. → in Ordnung.

## 4. Priorisierte Liste

- **P0:** keine.
- **P1:** F1 gesperrte Knöpfe ohne Grund · F2 Spurtabelle zu breit · F3 Entwürfe gehen verloren.
- **P2:** F21 Seriename in der Dateiliste · F22 Gelb und Enabled überall · F4 Speichermodelle · F5 Toast-Zeitgeber · F6 „⋯“ im Detailkopf · F7 Tools an einem Ort · F8 Dialoge nicht per Klick daneben schließen · F9 Settings-Suche · F10 Trefferliste Sprache/Source.
- **P3:** F11 Remux-Knöpfe · F12 Rückfrage-Muster · F13 Listenbreiten · F14 Filter-Gestalt · F15 Not-analysed-Text · F16 Banner schließen · F17 Kürzel (Rückfrage) · F18 Stop-Variante · F19 Erststart · F20 Desktop-Benachrichtigung.

## 5. Roadmap

1. **Schnelle, sichere Korrekturen (ein Plan):** F1 (blockedProps überall + Wächter-Test), F5 (Toast pausieren), F18 (Variante), F15 (Text/Knopf). Kleine Diffs, alle mit Komponententest, kein Layoutrisiko.
2. **Settings in einem Zug mit #8 und #9:** F3 + F4 über Auto-Save mit Undo, F9 Suche, F7 Tools zusammenlegen und Gruppen neu ordnen. Das ist ein Umbau der Seite. Danach entfällt die Rückfrage beim Schließen.
3. **Platz und Ruhe in Main:** F2 zusammen mit #1 („Enabled“ weg), #4 und F22 (Gelb nur für Prüffälle), F21 (Folgentitel statt Seriename). Dateiliste verbreiterbar (F13 gleich mit), Ordnerleiste klappt bei Platzmangel ein, Spalten unter einer Breite verdichten. Im Fenster bei 1280 px/150 % prüfen (Eintrag `docs/e2e-pending.md`).
4. **Online subtitles mit #5–#7:** F10 (Lang-Spalte, Source-Pill, Sprachfilter), F14 und der Tab-Stopp-Nebenbefund.
5. **Erkennbarkeit, gestützt auf #2:** Zuerst Nutzungsdaten sammeln, dann F6 („⋯“ im Detailkopf, auch für #3), F11 (Remux-Knöpfe), F17 (Kürzel nach Rückfrage).
6. **Rest:** F8 (Dialoge), F12 (Rückfragen vereinheitlichen), F16 (Banner), F19 (Erststart), F20 mit #10.
