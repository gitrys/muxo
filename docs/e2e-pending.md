# Offene E2E-Läufe

Kurze Prüfliste je Ansicht, zuerst das, was kein automatischer Test sieht: Layout, Zeiger, echte Dateien, Server und Dienste. Die Nummern in Klammern führen zu den ausführlichen Schritten in [`e2e-details.md`](e2e-details.md) (alle Einträge bis 2026-12-29) und zur Entscheidung in [`decisions.md`](decisions.md).

- Ein neuer Eintrag (AGENTS.md, Abschnitt 5) kommt unter seine Ansicht: `- [ ] **Datum – Titel (Dxx):** Schritte`. Er ändert einen vorhandenen Schritt, wenn der dasselbe prüft.
- Nach einem angeforderten Lauf die erledigten Punkte hier entfernen und ihre Einträge in `e2e-details.md` ebenso.

## Main: Dateiliste und Details

- [ ] Ordner mit rund 450 Dateien hinzufügen: Die Liste füllt sich laufend, bleibt bedienbar, nichts springt; Extras und Samples fehlen, Specials sind da. (D31, D35, D36, D38)
- [ ] Rechtsklick auf Datei, Mehrfachauswahl, Staffel, Serie und „Movies“: richtige Einträge und Zahlen; „Expand all“ und „Collapse all“; der Klappzustand übersteht einen Neustart. (D52, D160)
- [ ] Suche, Filter „Review“ und „TMDB uncertain“, Löschen und erneutes Hinzufügen: Auswahl und Zahlen stimmen. (D41, D84)
- [ ] Kopf der Details bei schmalem Fenster und 150 % Skalierung: Titel lesbar, Chips und Knöpfe überlappen nicht. (D49, D53, D206)
- [ ] TMDB: ohne Schlüssel der Hinweis, falscher Schlüssel die Meldung; „Original language“ öffnen, Treffer korrigieren, unsicheren Treffer mit „Confirm“ bestätigen. (D29, D48, D185)
- [ ] Rückgängig und Wiederholen über zwei Dateien: Muxo zeigt die betroffene Datei. (D63)

## Main: Spurtabelle

- [ ] Spuren behalten, entfernen und verschieben: Zeilen gleiten ohne Sprung, auch mit offenem „Why“. (D99)
- [ ] Zeilen sind gleich hoch; Flags als Buchstaben und als Wörter stehen sauber unter dem Kopf; „was …“ übernimmt per Klick den alten Wert. (D39, D42, D206)
- [ ] „Why“ aufklappen: Begründungen und Änderungen stimmen, der Link öffnet die Einstellung und markiert sie, „Back to …“ führt zurück. (D53, D54, D89)
- [ ] Mit Tab durch die Tabelle: alle Bedienelemente erreichbar, keine eigenen Tasten. (D47)
- [ ] Untertitelspur, „⋯“ und Rechtsklick: Export, „View cues…“, „Add as track without HI“; Bild-Untertitel sind mit Grund gesperrt. (D96, D97, D98)
- [ ] Untertitel neben dem Video, auch VobSub, werden Spuren mit Sprache und Flags; ein hinzugefügter Untertitel nimmt die Tonspur seiner Sprache. (D34, D85, D120, D191)
- [ ] „Apply to other files…“ auf eine Staffel: gleiche Spuren werden geändert, abweichende genannt. (D62)
- [ ] „Compare cues…“ für zwei mit Strg+Klick gewählte Untertitel, auch aus dem Subtitles-Tab. (D159, D209, D216)
- [ ] Bildrate, Region im Spurnamen, eingeschaltete Spuren, „Forced“ an Video und Ton geht aus, „Ask before removing“. (D118, D163, D179, D180, D182)

## Main: Staffel, Serie und Bulk-Editor

- [ ] Klick auf Staffel oder Serie zeigt den Bulk-Editor, der Umschalter die Folgen; Kopf bei 1400 px und 125 % ohne Überlappung. (D126, D128, D221)
- [ ] Matrix: Spalten dicht, Farben und Legende stimmen, zweistellige Folgen passen, entfernte Zeilen stehen unten und gleiten beim Umschalten. (D128, D136)
- [ ] Flags, Enabled und Sprache einer Zeile für alle Folgen ändern, auch der Videospur; danach eine Folge remuxen und prüfen. (D157)
- [ ] „Add as track without HI“ für alle Folgen; mehrere Untertitel auf einen Staffelkopf ziehen. (D60, D164)
- [ ] Fünf Dateien remuxen: danach „Nothing to remux“ mit Grund im Tooltip. (D222)

## Ordner-Seitenleiste

- [ ] Ein- und ausblenden, auf 220 px ziehen: nichts überlappt, lange Namen kürzen sauber, Favoriten passen sich an. (D37, D91)
- [ ] Zurück und Vor mit den Maustasten, auch nach einem Neustart. (D37)
- [ ] Videos und Untertitel in Liste, Datei und Staffel ziehen: Text am Zeiger, Rahmen am Ziel, richtiges Ergebnis. (D43, D44)
- [ ] Eine Datei im Explorer hineinkopieren: erscheint nach etwa einer halben Sekunde als neu; Remux-Stand als Symbol. (D55, D56, D57)
- [ ] Entf legt in den Papierkorb; auf einem Netzlaufwerk lehnt Muxo es mit Grund ab. (D58)
- [ ] ZIP, RAR und 7z öffnen wie ein Ordner; ohne 7-Zip steht der Grund da. (D59, D61)

## Subtitles

- [ ] Untertitel mit und ohne Video hereinziehen: Zuordnen, Gruppen nach Serie und Staffel, Mehrfachauswahl und Rechtsklick. (D74, D116, D117)
- [ ] „Remove HI“ mit Vorschau, danach „Restore original“ für einen und für mehrere. (D75, D93, D103)
- [ ] Sync mit LAPSE, alass, ffsubsync und autosubsync an einem verschobenen Untertitel; der Fortschritt läuft; ein unpassender wird abgelehnt und gelb gezeigt. (D68, D82, D102, D121, D123, D124)
- [ ] Editor › Timing (nur Windows): mpv sitzt genau in der Fläche beim Ziehen, Maximieren und Minimieren, seine Leiste reagiert auf die Maus. (D109)
- [ ] „Shift“ und „Visual sync“: Szenen, „Play … and back“, Anwenden, Wechsel zu einem anderen Film ohne fremdes Bild. (D104, D105, D106, D107, D186)
- [ ] mpv spielt die gewählte Tonspur und steht am eingestellten Platz neben Muxo. (D64, D100, D106)
- [ ] Tab-Wechsel und Blättern: Liste und Cues stehen sofort; der Sprung aus Main und zurück trifft die Spur. (D80, D108)

## Online subtitles

- [ ] Je Dienst (SubDL, OpenSubtitles, SubSource, Jimaku) ein echter Schlüssel: Suche, „Add to file“, Export, Anzeige der Downloads. (D71, D72, D187, D188, D189, D194, D195)
- [ ] „Search on“ mit mehreren Diensten: eine Liste, Quelle als Pille, Sprachfilter, Klapp-Zustand bleibt. (D73, D190, D199, D208)
- [ ] Ganze Staffel suchen, ein Paket verteilen, bester Einzeltreffer je Folge. (D169)
- [ ] „Only missing“ und „Show all“ in der Dateiliste. (D215)
- [ ] Jimaku-Archive mit 7-Zip; ohne 7-Zip gesperrt mit Grund. (D197, D198)

## Audio sync

- [ ] Zwei Dateien ziehen und messen: Wellen, Sprechstellen, Legende und Ergebnis. (D142, D143, D144)
- [ ] Play mit beiden Spuren: kein Echo, kein mpv-Fenster; Tasten 1/2/3, Komma und Punkt; Markieren, „Shift“ und Loop. (D145, D147, D154, D155)
- [ ] Die Leiste merkt sich ihre Einstellungen, bricht bei schmalem Fenster sauber um, „Add track“ bleibt sichtbar. (D148, D149)
- [ ] Echte Staffel: „Measure all“, Spurwahl für alle und je Folge, „Add tracks to N files“, „Stop“ ohne halbe Datei. (D150, D151, D152, D153, D156)
- [ ] PAL-Fassung gegen 23,976 fps: gestreckt anhören und schreiben. (D174)
- [ ] „Replace source“, auch auf einem Netzlaufwerk: Änderungen in Main bleiben, die Datei ist währenddessen gesperrt. (D141, D167)

## Settings

- [ ] Profil und Vorlagen ändern: speichert selbst, „Undo“ stellt zurück, Weitertippen verliert nichts, ungültige Werte werden genannt. (D207)
- [ ] Suchfeld und Navigation: Treffer stimmen, bei kleinem Fenster nur eine Scrollleiste. (D79, D207)
- [ ] Farbschemas hell und dunkel, „Custom“, Kästchen, Auswahllisten und Scrollbalken. (D32, D76, D77, D224)
- [ ] Profile: Slots ausgerichtet, abgeschaltete blass, Bedingungen, „Best only“, „Tracks no slot takes“ nur mit Keep und Remove. (D137, D139, D181, D183)
- [ ] Listen für Formate, Codec- und Kanalnamen, Sprachen und Dateinamen: ordnen, „Seen without a name“, Vorschau, Reset. (D26, D45, D46, D92, D127, D130, D158, D184)
- [ ] Untertitel-Einstellungen: Engine wählen, nur deren Optionen, Cut-out audio, Forced by cue count. (D87, D111, D119, D122, D140)
- [ ] Logging mit letzten Zeilen, „About“ mit TMDB-Logo und Kopieren. (D33, D95, D110)

## Tools

- [ ] MKVToolNix-Ordner wählen; ohne Werkzeug erscheinen Hinweis und Grund. (D30)
- [ ] Windows: alass, LAPSE und mpv per Knopf installieren und aktualisieren. (D67, D115, D121)
- [ ] Python für die Sync-Engines neu installieren, silero einschalten: beides läuft ohne Fehler durch, danach ein Sync mit ffsubsync und silero. Unter Windows seit den festen Versionen noch nicht gelaufen. (D69, D70, D252)

## Server und Energie

- [ ] Echter Server: anlegen, Punkt online/offline, wecken, per SSH schlafen legen; neuer Schlüssel zeigt vor dem Speichern den Fingerabdruck. (D50, D51, D86, D250)
- [ ] Server aus: Ausgabeordner, Öffnen, Abspielen, Hinzufügen, Export und Remux melden es nach höchstens etwa 2 s, das Fenster bleibt bedienbar. (D112, D113, D114, D161)
- [ ] Während der Jobs bleibt der PC wach; danach Countdown, Sleep und Shut down; nicht angebotene Aktionen sind grau mit Grund. (D133, D134)
- [ ] Server nach den Jobs schlafen legen, Ruhezeiten je Server, Rückfrage bei laufendem Job. (D162, D165)

## Remux, Quick-Edit und Jobs

- [ ] Eine Datei und eine Auswahl remuxen: Fortschritt überall gleich, Abbrechen, Wiederholen, „Done“ ein- und ausblenden, keine falsche Warnung der Nachprüfung. (D27, D83, D131)
- [ ] „Edit in place“ an einer Kopie: Name, Sprache, Flag; mit entfernter Spur gesperrt mit Grund. (D28)
- [ ] „Show mkvmerge command“ in PowerShell einfügen, auch bei Spurnamen mit Anführungszeichen. (D90)
- [ ] Fußleiste auf allen Reitern, Analyse läuft neben dem Remux weiter, Aktivitätszentrum bei 800 px. (D125, D132, D193)
- [ ] 300 Dateien analysieren: Fenster bleibt flüssig, Abbrechen wirkt sofort; ein abgelehntes Abbrechen meldet sich. (D168, D203)
- [ ] Muxo im Hintergrund: Taskleiste blinkt, Benachrichtigung kommt, Schalter wirken. (D210, D213)

## Start, Sicherung und Fenster

- [ ] Gebaute App starten: kein weißer Blitz, zweiter Start meldet das laufende Muxo, Hinweis auf eine neue Version. (D81, D166, D177)
- [ ] Sicherung mit und ohne Schlüssel speichern und einspielen, auch bei beschädigter Datenbank. (D192, D201, D214, D231)
- [ ] Gebaute App: Bilder, Dialoge, Menüs und Ziehen funktionieren trotz Content Security Policy. (D173)
- [ ] Zoom 70 bis 130 %, Zurück und Vor, Vordergrund-Pin, Rechtsklick auf leere Flächen ohne Menü. (D78, D80, D86, D94, D135)
- [ ] Tastatur: Fokusring überall sichtbar, gesperrte Knöpfe nennen ihren Grund, Dialoge schließen mit Esc. (D202, D205, D212)
- [ ] Dev-Build zeigt „Usage“, der gebaute nicht. (D211)
