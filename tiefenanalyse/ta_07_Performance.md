Führe eine umfassende Performance-Tiefenanalyse der gesamten Anwendung durch.

Analysiere Frontend, Backend, Netzwerk, Datenzugriffe und Build-/Deployment-Struktur, soweit diese im Projekt vorhanden sind.

WICHTIG:

Identifiziere zunächst tatsächliche Performance-Probleme.

Empfehle keine Optimierungen nur aufgrund allgemeiner Best Practices.

Untersuche insbesondere:

### Frontend

* initiale Ladezeit
* Time to First Byte
* First Contentful Paint
* Largest Contentful Paint
* Interaction to Next Paint
* Cumulative Layout Shift
* JavaScript-Bundle
* CSS-Bundle
* Code Splitting
* Lazy Loading
* Tree Shaking
* unnötige Dependencies
* große Dependencies
* unnötig geladene Ressourcen
* Rendering
* Re-Renders
* Component Lifecycle
* State Management
* große Listen
* Virtualisierung
* DOM-Größe
* teure Berechnungen
* unnötige Berechnungen
* Memory Usage
* Event Listener
* Timer
* Animationen
* Bilder
* Fonts
* Caching

### React / UI-spezifisch

Falls React oder ein vergleichbares Framework verwendet wird:

Prüfe insbesondere:

* unnötige Re-Renders
* falsch gesetzte Keys
* übermäßig große Komponenten
* unnötige Context-Updates
* ineffizientes State Management
* unnötige useEffect-Nutzung
* Dependency Arrays
* teure Berechnungen
* fehlende oder unnötige Memoization
* Prop Drilling
* unnötige globale States

Verwende Memoization NICHT automatisch als Lösung.

Prüfe zuerst, ob tatsächlich ein messbarer Performance-Vorteil entsteht.

### Netzwerk

Untersuche:

* Anzahl Requests
* Request-Größe
* Response-Größe
* Waterfall
* parallele vs. serielle Requests
* unnötige Requests
* Duplicate Requests
* Polling
* WebSockets / SSE
* API-Latenz
* Caching
* Cache-Control
* Compression
* HTTP/2 bzw. HTTP/3
* Prefetching
* fehlendes Prefetching
* unnötige Datenübertragung

### Backend

Falls vorhanden:

* langsame Endpoints
* unnötige Datenbankabfragen
* N+1 Queries
* fehlende Indizes
* ineffiziente Queries
* unnötige Berechnungen
* Serialisierung
* große Responses
* Caching
* Connection Management
* parallele vs. serielle Verarbeitung

### Datenbank

Falls vorhanden:

* Query-Performance
* fehlende Indizes
* unnötige Joins
* N+1 Queries
* übermäßige Datenabfragen
* unnötiges Laden großer Datensätze
* Pagination
* Aggregationen
* Caching

### Build / Deployment

Prüfe:

* Build-Größe
* Bundle-Größe
* Dependency-Größe
* Build-Konfiguration
* Source Maps
* Compression
* Asset Optimierung
* Caching
* CDN, falls relevant

### Mobile

Analysiere zusätzlich:

* Performance auf schwächerer Hardware
* CPU-Auslastung
* Speicherverbrauch
* große JavaScript-Bundles
* große Bilder
* Netzwerkbedingungen
* langsame Verbindungen
* unnötige Hintergrundaktivität

### Optimierungsprinzip

Für jede vorgeschlagene Optimierung:

1. konkretes Problem
2. Messung / Indikator / technische Evidenz
3. Ursache
4. vorgeschlagene Lösung
5. erwarteter Performance-Gewinn
6. Implementierungsaufwand
7. Risiko
8. mögliche Nebenwirkungen

Unterscheide zwischen:

* nachgewiesenem Performance-Problem
* wahrscheinlichem Problem
* theoretischer Optimierung
* Best Practice ohne konkreten aktuellen Nutzen

Vermeide insbesondere:

* premature optimization
* unnötige Memoization
* unnötiges Caching
* zusätzliche Abstraktionen
* komplexe Optimierungen ohne messbaren Nutzen

Priorisiere anschließend alle gefundenen Probleme mit P0–P3.

Erstelle zusätzlich eine Liste der Optimierungen mit:

* hohem Nutzen / geringem Aufwand
* hohem Nutzen / hohem Aufwand
* geringem Nutzen / geringem Aufwand
* geringem Nutzen / hohem Aufwand

Nimm keine Codeänderungen vor. Dies ist ausschließlich eine Analyse.


speichere das finding in einer neuen datei unter dem ordner "audit" ab