Führe eine umfassende Security-Tiefenanalyse der gesamten Anwendung durch.

Analysiere den tatsächlich vorhandenen Code, die Architektur, APIs, Authentifizierung, Autorisierung, Datenverarbeitung und Abhängigkeiten.

Ziel ist es, reale Sicherheitsrisiken zu identifizieren. Empfehle keine Änderungen ausschließlich aufgrund allgemeiner Security-Best-Practices, wenn kein relevanter Anwendungsfall besteht.

Prüfe insbesondere:

### Authentifizierung

* Login
* Sessions
* Session-Management
* Token
* JWT, falls vorhanden
* Refresh Tokens
* Passwort-Handling
* Passwort-Reset
* Account-Recovery
* Session Expiration
* Logout
* Remember-Me-Funktionen
* MFA, falls vorhanden

### Autorisierung

* Rollen
* Permissions
* Resource Ownership
* Zugriffskontrollen
* horizontale Privilege Escalation
* vertikale Privilege Escalation
* IDOR/BOLA
* serverseitige Durchsetzung von Berechtigungen

Prüfe ausdrücklich, ob Sicherheitsentscheidungen ausschließlich im Frontend getroffen werden.

### Eingaben und Daten

Prüfe auf:

* XSS
* SQL Injection
* NoSQL Injection
* Command Injection
* Path Traversal
* SSRF
* Template Injection
* unsichere Deserialisierung
* gefährliche Datei-Uploads
* unvalidierte Eingaben
* fehlende Server-seitige Validierung

### Web Security

Prüfe:

* CSRF
* CORS
* CSP
* Security Headers
* Cookie-Konfiguration
* Secure
* HttpOnly
* SameSite
* Clickjacking
* MIME Sniffing
* Open Redirects

### API Security

Prüfe:

* Authentication
* Authorization
* Rate Limiting
* Input Validation
* Output Filtering
* sensible Daten in Responses
* übermäßig detaillierte Fehlermeldungen
* API Enumeration
* Mass Assignment
* fehlende Zugriffskontrollen
* Pagination / Resource Exhaustion

### Secrets und sensible Daten

Suche nach:

* API Keys im Repository
* Passwörtern
* Tokens
* Secrets
* Private Keys
* Secrets im Frontend-Bundle
* Secrets in Logs
* Secrets in Error Messages
* sensiblen Daten in URLs
* sensiblen Daten in LocalStorage / SessionStorage

Prüfe außerdem `.env`-Dateien, Build-Konfiguration und Deployment-Konfiguration, soweit vorhanden.

### Dependencies

Prüfe:

* bekannte Schwachstellen
* veraltete Dependencies
* unnötige Dependencies
* verdächtige Packages
* transitive Dependencies
* Dependency Confusion Risiken
* Lockfiles

### Daten und Privacy

Prüfe:

* unnötige Datenspeicherung
* Logging sensibler Daten
* unnötige Datenübertragung
* Zugriff auf fremde Benutzer-Daten
* Client-seitige Speicherung sensibler Informationen

### Fehlerbehandlung

Prüfe, ob Fehler:

* interne Informationen offenlegen
* Stack Traces ausgeben
* Datenbankinformationen preisgeben
* Dateipfade offenlegen
* Versionsinformationen offenlegen

Für jedes gefundene Problem dokumentiere:

1. Security Problem
2. konkrete Fundstelle
3. Angriffsszenario
4. betroffene Komponente
5. Schweregrad
6. Wahrscheinlichkeit
7. Auswirkung
8. konkrete Gegenmaßnahme
9. mögliche Nebenwirkungen

Priorisiere:

P0 – kritisch
P1 – hoch
P2 – mittel
P3 – niedrig

Unterscheide zwischen:

* tatsächlich nachgewiesenem Problem
* plausibler Schwachstelle
* theoretischem Risiko
* allgemeiner Best Practice

Erstelle abschließend einen priorisierten Security-Backlog.

Nimm keine Codeänderungen vor. Dies ist ausschließlich eine Analyse.


speichere das finding in einer neuen datei unter dem ordner "audit" ab
    