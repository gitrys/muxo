Führe eine umfassende und kritische Accessibility-Tiefenanalyse der gesamten Anwendung durch.

Analysiere die tatsächlich vorhandene Anwendung und den vorhandenen Code. Bewerte sowohl die Desktop- als auch die mobile Nutzung.

Orientiere dich insbesondere an den aktuellen WCAG-Standards, insbesondere WCAG 2.2.

Untersuche mindestens:

### Wahrnehmbarkeit

* Farbkontraste
* Textkontraste
* Kontrast von UI-Komponenten
* Informationen, die ausschließlich über Farbe vermittelt werden
* Icons und grafische Bedienelemente
* alternative Texte für Bilder
* dekorative vs. informative Bilder
* visuelle Zustände
* Focus-Indikatoren
* Fehlermeldungen
* Statusmeldungen
* skalierbare Schriftgrößen

### Bedienbarkeit

* vollständige Tastaturbedienung
* logische Tab-Reihenfolge
* sichtbarer Keyboard-Fokus
* Focus Trap bei Dialogen/Modals
* Skip Links
* Tastaturfallen
* Touch-Ziele
* ausreichende Abstände zwischen interaktiven Elementen
* Hover-, Focus- und Active-Zustände
* Drag & Drop und alternative Bedienmöglichkeiten
* zeitabhängige Interaktionen
* Animationen und Bewegungen
* Reduced-Motion-Unterstützung

### Verständlichkeit

* verständliche Beschriftungen
* Formulare
* Fehlermeldungen
* Hilfetexte
* konsistente Navigation
* verständliche Interaktionszustände
* sinnvolle Defaults
* klare Rückmeldungen nach Aktionen

### Robustheit

* semantisches HTML
* korrekte Verwendung von ARIA
* unnötige oder fehlerhafte ARIA-Attribute
* Rollen, States und Properties
* Screenreader-Verhalten
* Accessible Names
* Accessible Descriptions
* dynamisch aktualisierte Inhalte
* Live Regions
* Dialoge
* Menüs
* Tabs
* Accordion-Komponenten
* Tabellen
* Form Controls

Prüfe insbesondere, ob native HTML-Elemente verwendet werden können, anstatt komplexe ARIA-Konstruktionen zu verwenden.

### Responsive / Mobile Accessibility

Prüfe Accessibility zusätzlich bei:

* kleinen Displays
* hoher Textvergrößerung
* Zoom
* Portrait / Landscape
* Touch-Bedienung
* virtueller Tastatur
* Dynamic Type bzw. vergleichbaren Systemeinstellungen

### Standards

Prüfe die Anwendung gegen relevante WCAG-2.2-Erfolgskriterien.

Kennzeichne bei jedem Problem möglichst:

* WCAG-Kriterium
* Level A / AA / AAA
* konkrete Fundstelle
* tatsächliches Problem
* betroffene Benutzer
* Schweregrad
* konkrete Lösung

Unterscheide strikt zwischen:

* tatsächlichem Accessibility-Problem
* Best Practice
* optionaler Verbesserung
* persönlicher Präferenz

Prüfe außerdem, ob vorgeschlagene Accessibility-Lösungen selbst neue Usability-Probleme erzeugen könnten.

Erstelle abschließend:

1. vollständige Liste der Accessibility-Probleme
2. P0–P3-Priorisierung
3. Quick Wins
4. technisch aufwendige Änderungen
5. Komponenten, bei denen eine zentrale Lösung mehrere Probleme gleichzeitig beheben könnte

Nimm keine Codeänderungen vor. Dies ist ausschließlich eine Analyse.


speichere das finding in einer neuen datei unter dem ordner "audit" ab