Führe eine umfassende Analyse der Testing-Strategie und Testabdeckung der gesamten Anwendung durch.

Analysiere:

* vorhandene Tests
* Teststruktur
* Testqualität
* Testabdeckung
* kritische User Journeys
* Edge Cases
* Fehlerzustände
* APIs
* Datenverarbeitung
* Security-relevante Funktionen
* responsive UI
* Accessibility
* Regression-Risiken

Untersuche zunächst, welche Testing-Tools und Frameworks bereits verwendet werden.

Erfinde keine zusätzliche Testing-Technologie, wenn die vorhandene Lösung die Anforderungen bereits erfüllt.

### Unit Tests

Prüfe:

* Geschäftslogik
* Utility Functions
* komplexe Berechnungen
* Validierung
* State-Logik
* Edge Cases
* Fehlerfälle

Identifiziere fehlende Tests für kritische Logik.

### Integration Tests

Prüfe insbesondere:

* API
* Datenbank
* Authentifizierung
* Autorisierung
* wichtige Backend-/Frontend-Schnittstellen
* Fehlerbehandlung
* externe Services

### E2E Tests

Identifiziere die wichtigsten realen User Journeys.

Prüfe insbesondere:

* Login
* wichtigste Hauptfunktionen
* Erstellen
* Bearbeiten
* Löschen
* Suche
* Navigation
* Fehlerfälle
* Berechtigungen

### UI Tests

Prüfe:

* Interaktionen
* Formulare
* Dialoge
* Menüs
* Loading States
* Empty States
* Error States
* Responsive Verhalten

### Accessibility Tests

Prüfe, ob automatisierte Accessibility-Tests vorhanden sind und welche Probleme sie erkennen bzw. nicht erkennen können.

### Regression Testing

Identifiziere Bereiche, bei denen Änderungen besonders wahrscheinlich bestehende Funktionen beschädigen.

### Testqualität

Suche nach:

* fragilen Tests
* übermäßig gekoppelten Tests
* unnötigen Mocks
* Tests mit zu vielen Implementierungsdetails
* fehlenden Assertions
* duplizierten Tests
* schwer verständlichen Tests
* Tests, die zwar Code Coverage erhöhen, aber keinen echten Schutz bieten

Bewerte Coverage nicht nur anhand einer Prozentzahl.

Eine hohe Code Coverage bedeutet nicht automatisch eine gute Teststrategie.

Für jedes Problem dokumentiere:

1. Problem
2. betroffene Funktion
3. vorhandener Test
4. fehlender Test
5. Risiko einer Regression
6. vorgeschlagener Test
7. Aufwand
8. Priorität P0–P3

Erstelle anschließend eine priorisierte Testing-Roadmap.

Zeige insbesondere:

* welche Tests sofort benötigt werden
* welche Tests vor größeren Refactorings vorhanden sein sollten
* welche Tests nach dem Refactoring sinnvoll sind
* welche Tests optional sind

Nimm keine Codeänderungen vor. Dies ist ausschließlich eine Analyse.


speichere das finding in einer neuen datei unter dem ordner "audit" ab