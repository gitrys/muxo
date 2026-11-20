Setze den genehmigten Refactoring-Plan schrittweise in der bestehenden Anwendung um.

Verwende als Grundlage ausschließlich:

* die bisherigen Audit-Ergebnisse
* den konsolidierten Master-Backlog
* den Refactoring-Plan aus Schritt 10
* den tatsächlich vorhandenen Code

Implementiere nicht eigenmächtig zusätzliche Refactorings außerhalb des Plans.

### Vorgehensweise

Arbeite inkrementell.

Setze jeweils nur einen logisch zusammenhängenden Refactoring-Schritt um.

Für jeden Schritt:

1. Beschreibe kurz, was geändert wird.
2. Identifiziere die betroffenen Dateien und Komponenten.
3. Implementiere die Änderung.
4. Prüfe, dass bestehendes Verhalten erhalten bleibt.
5. Führe vorhandene Tests aus.
6. Führe Typechecking aus, sofern vorhanden.
7. Führe Linting aus, sofern vorhanden.
8. Führe den Build aus, sofern vorhanden.
9. Prüfe auf offensichtliche Regressionen.
10. Dokumentiere das Ergebnis.

### Wichtige Regeln

Behalte bestehendes funktionierendes Verhalten bei.

Eine Änderung des Benutzerverhaltens ist nur erlaubt, wenn sie ausdrücklich im Master-Plan vorgesehen ist.

Vermeide:

* Big-Bang-Refactoring
* unnötige Dateien
* unnötige Abstraktionen
* neue Dependencies ohne konkreten Grund
* unnötige Design Patterns
* Änderungen außerhalb des aktuellen Scopes
* gleichzeitige Änderungen an unabhängigen Bereichen

Wenn während der Umsetzung ein weiteres Problem entdeckt wird:

* nicht automatisch beheben
* Problem dokumentieren
* beurteilen, ob es für den aktuellen Schritt kritisch ist
* andernfalls zum Backlog hinzufügen

Wenn ein geplanter Refactoring-Schritt sich als problematisch oder unnötig erweist, stoppe diesen Schritt und erkläre warum.

### Sicherheitsnetz

Falls für einen Bereich noch keine ausreichenden Tests existieren, erstelle zunächst die minimal notwendigen Tests, bevor du dort ein risikoreiches Refactoring durchführst.

Nach jedem größeren Schritt muss die Anwendung weiterhin:

* bauen
* starten
* testen lassen
* ihre bestehenden Kernfunktionen ausführen können

Arbeite Schritt für Schritt durch den priorisierten Refactoring-Plan.

Am Ende:

* Liste alle tatsächlich umgesetzten Refactorings auf.
* Liste übersprungene Refactorings auf.
* Liste neu entdeckte Probleme auf.
* Liste verbleibende technische Schulden auf.
* Gib an, ob der Refactoring-Plan vollständig umgesetzt wurde.

Verändere nicht eigenmächtig den Scope.