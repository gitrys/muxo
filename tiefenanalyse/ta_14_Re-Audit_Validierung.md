Führe nach Abschluss aller Implementierungs-, Refactoring-, UI/UX- und Testarbeiten einen vollständigen unabhängigen Re-Audit der Anwendung durch.

Verwende dabei:

* die ursprünglichen Audit-Ergebnisse
* den konsolidierten Master-Backlog
* den Refactoring-Plan
* die tatsächlich durchgeführten Änderungen
* die Ergebnisse der Testphase

### 1. Ursprüngliche Probleme erneut prüfen

Prüfe jedes ursprünglich identifizierte Problem einzeln.

Ordne jedem Problem einen Status zu:

* BEHOBEN
* TEILWEISE BEHOBEN
* NICHT BEHOBEN
* NICHT MEHR RELEVANT
* FALSCH / NICHT BESTÄTIGT

Bewerte die Lösung anhand des tatsächlich aktuellen Zustands und nicht anhand der Beschreibung der vorgenommenen Änderung.

### 2. Frischer unabhängiger Audit

Analysiere die aktuelle Anwendung zusätzlich so, als würdest du sie zum ersten Mal sehen.

Suche aktiv nach Problemen, die in den ursprünglichen Audits übersehen wurden.

Prüfe insbesondere:

* UX-Flows
* Desktop UI/UX
* Mobile UI/UX
* Accessibility
* Design System
* Architektur
* Codequalität
* Performance
* Security
* Testing

### 3. Regressionen

Prüfe, ob durch die Änderungen neue Probleme entstanden sind.

Insbesondere:

* bestehende Funktionen
* User Journeys
* Edge Cases
* Fehlerzustände
* responsive Verhalten
* Touch-Bedienung
* Tastaturbedienung
* Accessibility
* Performance
* Security
* Datenintegrität
* API-Verhalten

### 4. Vergleich vorher / nachher

Vergleiche den Zustand der Anwendung vor den Änderungen mit dem aktuellen Zustand.

Identifiziere:

* tatsächlich verbesserte Bereiche
* unveränderte Bereiche
* verschlechterte Bereiche
* neue Probleme
* entfernte technische Schulden
* verbleibende technische Schulden

Behaupte keine Verbesserung, wenn sie nicht durch Code, Tests oder nachvollziehbare Analyse bestätigt werden kann.

### 5. Abschlussbericht

Erstelle abschließend:

1. behobene Probleme
2. teilweise behobene Probleme
3. offene Probleme
4. neu entstandene Probleme
5. neue, zuvor übersehene Probleme
6. Regressionen
7. verbleibende technische Schulden
8. verbleibende Accessibility-Probleme
9. verbleibende Security-Probleme
10. verbleibende Performance-Probleme
11. empfohlene nächste Schritte

Priorisiere die verbleibenden Probleme mit P0–P3.

Nimm während dieses Re-Audits keine Codeänderungen vor.

Der Re-Audit ist ausschließlich eine unabhängige Bewertung des aktuellen Zustands.
