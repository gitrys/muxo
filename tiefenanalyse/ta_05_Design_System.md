Führe eine umfassende Tiefenanalyse des bestehenden Design Systems der Anwendung durch.

Analysiere zunächst, ob ein explizites oder implizites Design System vorhanden ist.

Untersuche sowohl den Code als auch die tatsächlich sichtbare UI.

### Design Tokens

Prüfe:

* Farben
* Farbrollen
* Hintergrundfarben
* Textfarben
* Border-Farben
* Statusfarben
* Abstände
* Spacing-System
* Größen
* Border Radius
* Schatten
* Typografie
* Schriftgrößen
* Schriftgewichte
* Zeilenhöhen
* Breakpoints
* Z-Index-System
* Animationen
* Transition-Dauern

Suche nach inkonsistenten Werten und insbesondere nach zahlreichen nahezu identischen Werten.

Beispiel:

12px / 13px / 14px / 15px / 16px

Prüfe, ob daraus ein konsistentes System entstehen sollte oder ob die unterschiedlichen Werte einen legitimen Zweck haben.

### Komponenten

Analysiere wiederkehrende UI-Komponenten:

* Buttons
* Inputs
* Selects
* Checkboxen
* Radios
* Toggles
* Cards
* Dialoge
* Modals
* Dropdowns
* Menüs
* Tabs
* Navigation
* Tooltips
* Badges
* Alerts
* Tables
* Lists
* Pagination
* Loading States
* Empty States
* Error States

Prüfe:

* visuelle Konsistenz
* Verhalten
* API / Props
* Varianten
* States
* Accessibility
* Responsive Verhalten
* Wiederverwendbarkeit

Identifiziere Komponenten, die offensichtlich dieselbe Funktion erfüllen, aber unterschiedlich implementiert oder gestaltet sind.

### Duplikation

Suche nach:

* duplizierten Komponenten
* leicht unterschiedlichen Varianten derselben Komponente
* duplizierten CSS-Regeln
* duplizierten Design-Tokens
* hartcodierten Farben
* hartcodierten Abständen
* inkonsistenten Breakpoints
* inkonsistenten Border-Radii
* inkonsistenten Typografie-Regeln

### Konsistenz

Prüfe, ob gleiche Aktionen und Zustände überall gleich dargestellt und bedient werden.

Beispielsweise:

* gleiche Aktion → gleicher Button-Stil
* Fehler → konsistentes Fehlerdesign
* Erfolg → konsistentes Erfolgsfeedback
* Navigation → konsistentes Verhalten
* Formulare → konsistente Struktur

### Architektur des Design Systems

Prüfe:

* ob Design Tokens zentral definiert sind
* ob Komponenten wiederverwendbar sind
* ob Komponenten zu viele Varianten besitzen
* ob Komponenten zu wenig Varianten besitzen
* ob Komponenten unnötig komplex sind
* ob das System leicht erweiterbar ist
* ob lokale Sonderlösungen das System umgehen

Prüfe insbesondere auf zwei gegensätzliche Probleme:

1. zu wenig Abstraktion → überall Duplikation
2. zu viel Abstraktion → unflexible oder komplizierte Komponenten

### Ziel

Entwirf NICHT automatisch ein komplett neues Design.

Ziel ist zunächst, das bestehende System zu verstehen und gezielt zu verbessern.

Identifiziere:

* was beibehalten werden sollte
* was vereinheitlicht werden sollte
* was entfernt werden kann
* was zentralisiert werden sollte
* welche Komponenten zusammengeführt werden können
* welche Komponenten bewusst unterschiedlich bleiben sollten

Für jedes Problem dokumentiere:

1. Problem
2. konkrete Fundstelle
3. betroffene Komponenten
4. Ursache
5. Verbesserungsvorschlag
6. erwarteter Nutzen
7. Aufwand
8. mögliche Trade-offs

Priorisiere mit P0–P3.

Erstelle abschließend einen Vorschlag für eine konsistente Design-System-Struktur, ohne unnötiges Overengineering.

Nimm keine Codeänderungen vor. Dies ist ausschließlich eine Analyse.


speichere das finding in einer neuen datei unter dem ordner "audit" ab