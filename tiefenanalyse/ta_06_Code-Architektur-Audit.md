Führe ein tiefgehendes Code- und Architektur-Audit der gesamten Anwendung durch.

Ziel ist nicht, möglichst viel Code zu verändern, sondern die Anwendung langfristig einfacher, stabiler, verständlicher, testbarer und wartbarer zu machen.

Prüfe insbesondere:

Codequalität
Lesbarkeit
Verständlichkeit
unnötige Komplexität
Code-Duplikation
übergroße Funktionen
übergroße Komponenten
übergroße Dateien
unklare Verantwortlichkeiten
inkonsistente Namensgebung
Magic Numbers / Magic Strings
unnötige Abstraktionen
Dead Code
ungenutzte Dependencies
unnötige Dependencies
technische Altlasten
Architektur
Separation of Concerns
Modularität
Coupling
Cohesion
Dependency Management
Datenfluss
State Management
API-Struktur
Komponentenstruktur
Fehlerbehandlung
Verantwortlichkeiten zwischen Frontend und Backend
Wiederverwendbarkeit
Programmierprinzipien

Prüfe die Anwendung gegen:

KISS
DRY
YAGNI
SOLID
Single Responsibility Principle
Separation of Concerns
Composition over Inheritance
Principle of Least Astonishment
Convention over Configuration
Dependency Inversion
Fail Fast
Defensive Programming
Principle of Least Privilege
Single Source of Truth
Clean Code
Clean Architecture

Wende diese Prinzipien jedoch nicht dogmatisch an.

Wenn ein Prinzip eine höhere Komplexität erzeugen würde, als es verhindert, soll dies ausdrücklich als Trade-off benannt werden.

Suche insbesondere nach "cleverem" Code, der technisch funktioniert, aber unnötig kompliziert ist.

Prüfe außerdem, ob die aktuelle Architektur für die tatsächliche Größe und Komplexität der Anwendung angemessen ist. Vermeide Overengineering.

Für jedes Problem:

aktueller Zustand
konkretes Problem
betroffenes Prinzip
warum die aktuelle Lösung problematisch ist
vorgeschlagene Lösung
erwarteter Vorteil
mögliche Nachteile / Trade-offs
Aufwand der Änderung

Unterscheide zwischen:

notwendigem Refactoring
sinnvollem Refactoring
optionalem Refactoring
rein subjektiver Stilpräferenz

Schlage keine Änderungen nur deshalb vor, weil eine andere Architektur theoretisch "schöner" wäre.

Am Ende:

erstelle eine technische Schuldenliste
priorisiere die Probleme P0–P3
identifiziere Refactorings mit hohem Nutzen und geringem Risiko
identifiziere Refactorings, die große Teile der Anwendung betreffen
erstelle eine sinnvolle Reihenfolge für die Umsetzung


speichere das finding in einer neuen datei unter dem ordner "audit" ab