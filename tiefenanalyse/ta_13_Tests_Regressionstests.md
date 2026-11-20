Führe nach den Refactoring- und UI/UX-Änderungen eine umfassende Test- und Regressionsprüfung durch.

Verwende:

* ursprüngliche Testing-Audit-Ergebnisse
* Master-Backlog
* durchgeführte Änderungen aus Schritt 11
* durchgeführte Änderungen aus Schritt 12

### Prüfe

* Unit Tests
* Integration Tests
* E2E Tests
* UI Tests
* API Tests
* Accessibility Tests
* Security-relevante Tests
* Responsive Verhalten

### Regressionen

Prüfe insbesondere:

* bestehende Kernfunktionen
* wichtige User Journeys
* Formulare
* Navigation
* Authentifizierung
* Berechtigungen
* Datenverarbeitung
* API-Kommunikation
* Fehlerzustände
* Loading States
* Empty States
* Desktop
* Mobile
* Keyboard
* Touch

### Edge Cases

Teste außerdem:

* leere Daten
* sehr große Datenmengen
* ungültige Eingaben
* fehlende Daten
* Netzwerkfehler
* langsame Netzwerkverbindungen
* Session-Ablauf
* fehlende Berechtigungen
* ungewöhnliche Bildschirmgrößen

Bewerte die Testabdeckung nicht nur anhand einer Prozentzahl.

Identifiziere Tests, die:

* fehlen
* fehlschlagen
* veraltet sind
* unnötig fragil sind
* keine ausreichende Aussagekraft besitzen

Behebe notwendige Testprobleme und ergänze fehlende Tests.

Wenn ein Test aufgrund einer bewusst geänderten Funktion angepasst werden muss, dokumentiere dies ausdrücklich.

Am Ende erstelle einen Testbericht:

* bestandene Tests
* fehlgeschlagene Tests
* behobene Regressionen
* verbleibende Fehler
* verbleibende Testlücken
* Bereiche mit erhöhtem Risiko
