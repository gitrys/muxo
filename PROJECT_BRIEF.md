# Project Brief / Kickoff

Punkte mit **[OFFEN]** sind noch nicht entschieden. Sie werden vor dem betroffenen Bereich geklärt, nicht auf Verdacht umgesetzt.

## 1. Projektidee

### Was soll gebaut werden?

Muxo ist eine Desktop-App für Windows und Linux zum Analysieren, Bereinigen und Neuordnen der Spuren von MKV-Dateien (Video, Audio, Untertitel). Sie schlägt nach festen Regeln vor, welche Spuren bleiben, in welcher Reihenfolge und mit welchen Flags. Danach schreibt sie die Datei per Remux neu (`mkvmerge`) oder ändert nur den Dateikopf (`mkvpropedit`).

Muxo ist der Neubau von MKV Track Worker (`../_dev_trackworker`, Electron, nur Windows) auf Basis von Tauri 2 mit einem Rust-Backend.

### Welches konkrete Problem löst es?

Heruntergeladene oder gerippte MKV-Dateien enthalten oft viele überflüssige Spuren (fremde Sprachen, doppelte Untertitel, Kommentarspuren) und falsche oder fehlende Flags (Default, Forced, HI, Sprache). Das von Hand zu bereinigen, Datei für Datei mit der MKVToolNix-GUI, ist mühsam und fehleranfällig. Muxo erledigt das für ganze Ordner auf einmal: Vorschlag nach Regeln, kurze Prüfung, dann Remux im Hintergrund.

Gründe für den Neubau statt der Weiterentwicklung:
- Linux-Unterstützung (Wayland)
- Das Backend besitzt den Zustand. In der alten App schickt die Oberfläche Snapshots, was die Ursache mehrerer Audit-Befunde war.
- Daten in SQLite statt in verstreuten JSON-Dateien
- Weniger externe Abhängigkeiten (kein Python, kein 7-Zip, kein MediaInfo)

Begründungen im Einzelnen: `docs/decisions.md`.

### Wer nutzt die Anwendung?

Ein einzelner Nutzer (der Entwickler selbst) auf dem eigenen Rechner, für die eigene Mediensammlung. Kein Mehrbenutzerbetrieb, keine Anmeldung.

## 2. MVP Scope

Vorgehen: Die Oberfläche wird Bereich für Bereich aus der alten App übernommen, immer zusammen mit ihrer Funktion. Keine Knöpfe ohne Funktion.

### Muss im MVP funktionieren

1. **Ordner und Dateien einlesen:** per Dialog oder Drag & Drop; Ordner rekursiv nach Videodateien durchsuchen (MKV und die weiteren Formate der alten App, die `mkvmerge` lesen kann; Remux schreibt immer MKV, Quick-Edit nur bei MKV, D17). Die Liste übersteht einen Neustart.
2. **Spuren analysieren:** je Datei mit `mkvmerge -J` und `ffprobe`; Ergebnis als Spurtabelle (Typ, Sprache, Name, Codec, Flags).
3. **Spurvorschläge nach Regeln:** welche Spuren bleiben, ihre Reihenfolge, Default/Forced/HI-Flags und Namen, gesteuert über einstellbare Regeln (Sprachen, Reihenfolge, Forced/HI-Logik). Die Sprachprofile legt der Nutzer frei fest, statt fester Spalten EN/DE/andere: beliebig viele Sprachen (z. B. „FR, ES, ZH, andere Originalsprache“ oder „nur ZH“), jeweils mit eigener Reihenfolge der Audio- und Untertitelarten. Der Nutzer kann jeden Vorschlag je Spur überschreiben.
4. **Remux:** mit `mkvmerge` in einen Ausgabeordner, als Job im Backend (Status, Fortschritt, Abbruch, Wiederholen; ein Neustart der App geht nicht verloren).
5. **Quick-Edit:** mit `mkvpropedit` direkt in der Originaldatei, nur wenn keine Spur entfernt, hinzugefügt oder verschoben wird. Vorher Rückfrage („ändert die Originaldatei“), danach Datei neu einlesen.
6. **TMDB-Originalsprache:** Titel bzw. Serie aus dem Dateinamen erkennen, bei TMDB abgleichen und die Originalsprache für die Spurvorschläge übernehmen. Ergebnisse werden zwischengespeichert. Der Nutzer kann den Treffer und die Sprache je Datei/Serie korrigieren. Ohne API-Key oder Netz arbeitet die App ohne Originalsprache weiter und zeigt das an.
7. **Einstellungen:** Regeln, Ausgabeordner, Tool-Pfade und TMDB-API-Key; Einstellungen in SQLite, der Key im System-Schlüsselbund.
8. **Externe Untertitel:** SRT-Dateien beim Remux zu einer Datei hinzufügen, mit Sprache und Flags je Datei; auf Wunsch automatisch die SRT-Dateien neben dem Video beim Einlesen.
9. **Tools:** Muxo findet MKVToolNix (`mkvmerge`, `mkvpropedit`) und ffmpeg (`ffprobe`, `ffmpeg`), zeigt Version und Fundort und erklärt, was fehlt. Unter Windows lädt Muxo fehlende Tools selbst herunter und installiert sie (als Job, mit Prüfsumme, Sicherung und Zurückrollen); unter Linux zeigt Muxo den passenden Installationsbefehl der Paketverwaltung (D15).

Welche Funktion der alten App wohin gehört, steht im Einzelnen in `docs/feature-inventory.md`.

### Soll später kommen

1. Untertitel-Extraktion und -Synchronisation (Engines wählbar wie in der alten App: alass, ffsubsync, autosubsync), HI-Entfernung aus SRT, Untertitel den Folgen einer Staffel zuordnen
2. Online-Untertitel (z. B. SubDL)
3. Vorschau mit `mpv` (als eigenes Fenster, nicht eingebettet)
4. Tool-Updates (neuere oder ältere Version wählen, Changelog, Verlauf, Sicherungen verwalten) und mpv im Tool-System; Download und Installation selbst gehören zum MVP (Muss 9)
5. Wake-on-LAN und SSH-Suspend für den Medienserver
6. Ordner-Seitenleiste (Dateibrowser, Favoriten, Ordner beobachten, Archive entpacken)
7. Undo/Redo von Spuränderungen
8. Probelauf (nur den `mkvmerge`-Befehl erzeugen)
9. Theme-Galerie, eigenes Farbschema, UI-Zoom
10. Meldungsverlauf, Desktop-Benachrichtigungen, Protokoll der Nutzeraktionen

### Explizit NICHT Bestandteil des MVP

- Import von Daten aus der alten App (`portable_data/`): Neustart mit leerem Datenbestand. Es gibt keine Pflicht, das alte Datenformat zu erhalten.
- X11 als Zielplattform unter Linux: nur Wayland
- Eingebettete Vorschau im App-Fenster
- Alles, was im Feature-Inventar als „Weglassen“ eingestuft ist

Keine Funktion aus diesem Abschnitt ungefragt implementieren.


## 3. Kern-User-Flows

### Flow 1: Ordner einlesen und analysieren

Start:
Der Nutzer zieht einen Ordner oder einzelne MKV-Dateien in das Fenster oder wählt sie per Dialog aus.

Ziel:
Alle Dateien stehen in der Dateiliste. Jede ist analysiert, per TMDB ihrem Titel zugeordnet und zeigt ihre Spurtabelle mit den Vorschlägen nach den aktuellen Regeln und der Originalsprache. Fehlerhafte Dateien sind mit verständlicher Fehlermeldung markiert und blockieren die anderen nicht.

### Flow 2: Vorschläge prüfen und anpassen

Start:
Der Nutzer wählt eine Datei (oder mehrere) in der Liste aus.

Ziel:
Er sieht je Spur, was mit ihr passiert (behalten/entfernen, Position, Flags, Name, Sprache) und was sich gegenüber der Datei ändert. Einzelne Werte kann er überschreiben. Das Backend speichert die Änderungen sofort.

### Flow 3: Remux

Start:
Der Nutzer startet den Remux für die ausgewählten oder alle bereiten Dateien.

Ziel:
Jede Datei läuft als Job mit sichtbarem Fortschritt und lässt sich abbrechen oder wiederholen. Danach liegt die neue Datei im Ausgabeordner und die Datei ist als erledigt markiert. Fehler zeigen die Meldung von `mkvmerge`.

### Flow 4: Quick-Edit

Start:
Bei einer Datei wurden nur Namen, Sprachen oder Flags geändert (keine Spur entfernt, hinzugefügt oder verschoben).

Ziel:
Nach Rückfrage schreibt `mkvpropedit` die Änderungen direkt in die Originaldatei (Sekunden statt Minuten). Die Datei wird neu eingelesen und als „Done · edited in place“ markiert.

### Flow 5: Regeln einrichten

Start:
Der Nutzer öffnet die Einstellungen.

Ziel:
Er legt bevorzugte Audio- und Untertitelsprachen, ihre Reihenfolge und die Forced/HI-Logik fest. Nach dem Speichern werden die Vorschläge der geladenen Dateien neu berechnet, manuelle Änderungen bleiben erhalten.


## 4. UI / UX

- **Plattform:** Desktop (Windows 11, Linux mit Wayland)
- **Priorität:** Desktop-first; keine Mobile-Version
- **Stil:** wie die alte App; `docs/style-guide.md` und die Design-Tokens werden übernommen (Punkt 8 der Einrichtung)
- **Farben:** Design-Tokens aus der alten `src/index.css`, Dark und Light
- **Besondere Anforderungen:**
  - Große Tabellen (Spurtabelle mit 200+ Zeilen, lange Dateilisten) bleiben flüssig.
  - Grundbedienbarkeit per Tastatur (Tab, sichtbarer Fokus, Enter/Esc); eigene Tastenkürzel nur bei klarem Nutzen (`AGENTS.md`, Abschnitt 11)
  - Langlaufende Aktionen zeigen Fortschritt und blockieren die Oberfläche nicht.

Keine Designentscheidung nur aufgrund persönlicher Präferenz ändern, wenn kein konkreter UX-Grund besteht.


## 5. Technische Rahmenbedingungen

Details zum Stack und zu den Architekturregeln: `AGENTS.md`, Teil B.

- **Frontend:** React in der Tauri-WebView (WebView2 unter Windows, WebKitGTK unter Linux)
- **Backend:** Rust; App-Logik in `core/` ohne Tauri-Abhängigkeit, dünne Tauri-Schicht in `app/`
- **Storage:** SQLite im Datenordner der App; JSON nur für Export/Import
- **APIs:** TMDB API v3 im MVP; später Untertitel-Dienste
- **Authentication:** keine Anmeldung in der App; API-Keys und Zugangsdaten über `keyring`
- **Deployment:** portable Desktop-App für Windows; für Linux **[OFFEN]** (z. B. AppImage)

### Technische Einschränkungen

- Externe Tools bleiben MKVToolNix (`mkvmerge`, `mkvpropedit`, `mkvextract`), `ffmpeg`/`ffprobe` und `mpv`. Sie werden nicht nachgebaut.
- Linux nur mit Wayland. WebKitGTK kann dort Darstellungsprobleme haben (Gegenmittel z. B. `WEBKIT_DISABLE_DMABUF_RENDERER=1`); das prüft der Machbarkeitstest.
- Ob Tauri bleibt, entscheidet der Machbarkeitstest (Dateiliste und Spurtabelle unter Windows und Linux). Ausweichlösung ist Avalonia, deshalb darf `core/` nicht von Tauri abhängen.


## 6. Nichtfunktionale Anforderungen

### Performance

- Eine Spurtabelle mit 200+ Zeilen scrollt und reagiert ohne spürbare Verzögerung, unter Windows und unter Linux.
- Analyse und Remux laufen im Backend, die Oberfläche bleibt dabei bedienbar.

### Security

- Externe Tools werden ohne Shell aufgerufen (Argumente als Liste), mit Zeitlimit.
- Dateipfade aus der Oberfläche gelten als nicht vertrauenswürdig und werden im Backend geprüft.
- Zugangsdaten nur im System-Schlüsselbund (`keyring`), nie in SQLite, Logs oder dem Frontend-Bundle.

### Accessibility

Semantisches HTML, Grundbedienbarkeit per Tastatur, sichtbarer Fokus und zugängliche Namen (`AGENTS.md`, Abschnitte 6 und 11). Zustände wie „entfernt“ oder „Forced“ werden nicht nur über Farbe gezeigt.

### Responsive

Keine Mobile-Version. Die App ist ab einer Fenstergröße von 1400 × 800 voll benutzbar und bleibt darunter (bis 800 × 600) bedienbar; seitliches Scrollen ist dort erlaubt.

### Privacy

Keine Telemetrie. Im MVP spricht die App nur mit TMDB und sendet dabei nur Titel/Jahr aus dem Dateinamen bzw. TMDB-IDs, keine Pfade.


## 7. Definition of Done

Ein Feature gilt als fertig, wenn:

- [ ] Funktion vollständig implementiert
- [ ] keine offensichtlichen Fehler
- [ ] relevante Fehlerfälle behandelt
- [ ] Typecheck/Lint/Build erfolgreich
- [ ] bestehende Funktionen weiterhin funktionieren
- [ ] UI auf den vorgesehenen Bildschirmgrößen funktioniert
- [ ] Accessibility-Anforderungen berücksichtigt
- [ ] keine unnötigen Dependencies oder Abstraktionen eingeführt
- [ ] TODO.md aktualisiert


## 8. Tech-Stack und Befehle

Werden in `AGENTS.md`, Teil B gepflegt, damit sie nur an einer Stelle stehen.


## 9. Kickoff

Lies zuerst:

- `AGENTS.md`
- `PROJECT_BRIEF.md`

Verstehe zunächst Anforderungen, Scope und technische Rahmenbedingungen.

Erstelle anschließend einen kurzen Implementierungsplan für das MVP.

Implementiere nicht automatisch zusätzliche Features außerhalb des definierten MVP-Scope.

Wenn eine wichtige technische oder fachliche Entscheidung nicht eindeutig aus dem Brief hervorgeht, frage nach, bevor du eine weitreichende Entscheidung triffst.
