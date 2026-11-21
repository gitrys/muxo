# Aufgabenliste (TODO)

## Einrichtung

- [x] 1. Name festgelegt: Muxo
- [x] 2. Toolchain unter Windows: Rust (MSVC), Visual Studio Build Tools, Node
- [x] 3. Linux-Testumgebung: WSL2 mit Ubuntu 26.04 und WSLg
- [x] 4. `PROJECT_BRIEF.md` ausgefüllt
- [x] 5. `AGENTS.md` Teil B ausgefüllt
- [x] 6. `docs/decisions.md` angelegt
- [x] 7. Feature-Inventar der alten App (`docs/feature-inventory.md`)
- [x] 8. Style-Guide, Design-Tokens und `components.json` übernommen
- [x] 9. `.gitignore` ergänzt; privates GitHub-Repo `gitrys/muxo`
- [x] 10. Testdateien in `tests/fixtures/`
- [x] 11. Tauri-Grundgerüst mit `core/` und `src-tauri/`, Commands über `tauri-specta`; Fenster unter Windows geprüft
- [ ] 12. Machbarkeitstest: Dateiliste und Spurtabelle (`mkvmerge -J`, 200+ Zeilen) unter Windows und Linux (WSL, Wayland), danach kurz auf einem echten Linux-Desktop; Entscheidung Tauri oder Avalonia (D3)

## MVP (`PROJECT_BRIEF.md`, Abschnitt 2)

- [ ] 1. Ordner und Dateien einlesen
- [ ] 2. Spuren analysieren (`mkvmerge -J` und `ffprobe`)
- [ ] 3. Spurvorschläge nach Regeln, mit frei festlegbaren Sprachprofilen (D12)
- [ ] 4. Remux als Job im Backend
- [ ] 5. Quick-Edit mit `mkvpropedit`
- [ ] 6. TMDB-Originalsprache
- [ ] 7. Einstellungen
- [ ] 8. Externe Untertitel

## Nach dem MVP

- [ ] ta_01 UX-Flows prüfen
- [ ] ta_06 Code-Architektur-Audit
- [ ] ta_07 Performance-Check
- [ ] Changelog ab dem ersten nutzbaren Build: aus den Commit-Nachrichten erzeugen (z. B. `git-cliff`), nicht von Hand pflegen
