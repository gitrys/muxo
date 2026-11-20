Erstelle auf Basis aller bisherigen Audits einen umfassenden, aber pragmatischen Refactoring-Plan für die Anwendung.

Berücksichtige insbesondere die Ergebnisse aus:

* UX-Flows
* Desktop UI/UX
* Mobile UI/UX
* Accessibility
* Design System
* Code / Architektur
* Performance
* Security
* Testing

Ziel des Refactorings ist nicht, möglichst viel Code zu verändern.

Ziel ist:

* weniger Komplexität
* bessere Wartbarkeit
* bessere Lesbarkeit
* klarere Verantwortlichkeiten
* weniger Duplikation
* bessere Testbarkeit
* geringere Fehlerwahrscheinlichkeit
* bessere Erweiterbarkeit
* bessere Performance, sofern tatsächlich erforderlich
* bessere Security, sofern erforderlich

### Prinzipien

Prüfe insbesondere gegen:

* KISS
* DRY
* YAGNI
* SOLID
* Single Responsibility
* Separation of Concerns
* Composition over Inheritance
* Single Source of Truth
* High Cohesion
* Low Coupling
* Dependency Inversion
* Principle of Least Astonishment
* Fail Fast
* Least Privilege

Wende diese Prinzipien nicht dogmatisch an.

Ein Refactoring soll die Anwendung nicht komplizierter machen, nur um ein theoretisches Architekturprinzip einzuhalten.

### Identifiziere

* Code-Duplikation
* übergroße Komponenten
* übergroße Funktionen
* zu viele Verantwortlichkeiten
* unnötige Abstraktionen
* falsche Abstraktionen
* stark gekoppelte Komponenten
* zirkuläre Abhängigkeiten
* schwer testbaren Code
* inkonsistente Patterns
* technische Schulden
* Dead Code
* unnötige Dependencies
* veraltete Patterns
* unnötige State-Komplexität
* unnötige API-Komplexität
* unnötige Datenflüsse
* Stellen mit hohem Änderungsrisiko

### Besonders wichtig

Unterscheide zwischen:

**A – Muss refaktoriert werden**

Das bestehende Design verursacht reale Probleme.

**B – Sollte refaktoriert werden**

Deutlicher langfristiger Nutzen.

**C – Kann refaktoriert werden**

Verbesserung, aber kein dringendes Problem.

**D – Nicht anfassen**

Funktionierender Code ohne ausreichenden Nutzen für eine Änderung.

### Für jedes Refactoring

Dokumentiere:

1. Refactoring-ID
2. betroffene Dateien / Komponenten
3. aktueller Zustand
4. Problem
5. Zielzustand
6. konkrete Änderung
7. erwarteter Nutzen
8. Aufwand
9. Risiko
10. Abhängigkeiten
11. benötigte Tests
12. Möglichkeit zum schrittweisen Rollback

### Reihenfolge

Erstelle anschließend eine sichere Reihenfolge.

Bevorzugt:

1. Tests / Sicherheitsnetz schaffen
2. kritische technische Probleme beheben
3. fundamentale Architekturprobleme beheben
4. kleinere strukturelle Refactorings
5. Komponenten vereinheitlichen
6. UI-/Design-System-Refactorings
7. Performance-Optimierungen
8. Cleanup

Vermeide große "Big Bang"-Refactorings.

Wenn ein großes Refactoring notwendig ist, zerlege es in kleine, unabhängig überprüfbare Schritte.

### WICHTIG

Bestehendes funktionierendes Verhalten darf durch ein Refactoring nicht unbeabsichtigt verändert werden.

Wenn sich Verhalten ändern soll, muss dies ausdrücklich als Feature-/UX-Änderung gekennzeichnet werden.

Verändere nicht gleichzeitig Architektur, UI, Business Logic und Datenmodell, wenn dies nicht notwendig ist.

Erstelle am Ende:

* priorisierten Refactoring-Backlog
* Abhängigkeiten
* empfohlene Reihenfolge
* Quick Wins
* größere Refactorings
* Refactorings mit hohem Risiko
* Bereiche, die bewusst nicht verändert werden sollten

Noch keinen Code verändern.

Dies ist zunächst ausschließlich die Analyse und Planung des Refactorings.


speichere das finding in einer neuen datei unter dem ordner "audit" ab
    