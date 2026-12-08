# Release erstellen

Ablauf für ein Release von Muxo. Zuerst für 0.1.0 genutzt (2026-12-02).

## Versionsnummer

SemVer mit führender 0, solange Muxo jung ist:

- `0.x.0`: Release mit neuen Funktionen
- `0.x.y`: Release nur mit Fehlerkorrekturen
- `1.0.0`: wenn Muxo als fertig und stabil gilt

Gezählt wird nur bei einem Release, nicht bei jedem Commit.

## Ablauf

1. **Version an drei Stellen** ändern: `Cargo.toml` (`[workspace.package] version`), `package.json`, `src-tauri/tauri.conf.json`. Danach `cargo test -p muxo export_typescript_bindings`: erneuert `APP_VERSION` in `src/bindings.ts` und die Versionen in `Cargo.lock`. `src/app-version.test.ts` schlägt fehl, wenn die drei auseinanderlaufen.
2. **`CHANGELOG.md`:** den Abschnitt `[Unreleased]` in `[x.y.z] – JJJJ-MM-TT` umbenennen, einen neuen leeren `[Unreleased]` darüber, die Vergleichs-Links unten anpassen. Der Changelog bleibt von Hand geschrieben (Entscheidung des Nutzers, 2026-12-08): Er erklärt Neuerungen für Nutzer, `git-cliff` würde nur die Betreffzeilen der Commits auflisten.
3. **Alle Prüfungen**, auch der volle Rust-Lauf: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo deny check`, `cargo test --workspace`, `npm run typecheck`, `npm run lint`, `npm test`.
4. **Build:** `npm run tauri build -- --no-bundle`. Ergebnis: `target/release/muxo.exe`. Keine Installer: Muxo ist unter Windows portabel und schreibt `portable_data/` und `tools/` neben die exe; ein MSI nach `C:\Program Files` könnte dort nicht schreiben.
5. **ZIP:** `Muxo-x.y.z-windows-x64.zip` mit `muxo.exe`, `LICENSE`, `README.md`, `CHANGELOG.md`; dazu `Muxo-x.y.z-windows-x64.zip.sha256` (`sha256sum`-Format).
6. **Test durch den Nutzer:** ZIP in einen leeren Ordner entpacken, starten; `portable_data/` entsteht daneben, Tools lassen sich installieren, eine Datei analysieren und remuxen.
7. **Commit, Tag, Push:** Commit `chore: release x.y.z`, Tag `git tag -a vx.y.z -m "Muxo x.y.z"`, `git push origin main vx.y.z`.
8. **GitHub-Release als Entwurf:** `gh release create vx.y.z --draft --title "Muxo x.y.z" --notes-file <Notizen> <ZIP> <SHA256>`. Die Notizen sind der Abschnitt aus `CHANGELOG.md`. Der Nutzer prüft den Entwurf und veröffentlicht ihn (oder gibt dafür das Ja). Erst ein veröffentlichtes Release löst in älteren Muxos den Hinweis auf die neue Version aus (D177), ein Entwurf nicht.

## Noch nicht gelöst

- **Signatur:** die exe ist nicht signiert, Windows SmartScreen warnt beim ersten Start.
- **Linux-Release:** offen, bis Muxo auf einem echten Linux-Desktop getestet ist und die Tools, die Muxo selbst installiert, nicht mehr neben dem Programm liegen müssen.
- **Build in CI** (GitHub Actions) statt auf dem Rechner des Nutzers.
