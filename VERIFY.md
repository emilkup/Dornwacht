# Lokale Prüfung

Für die Vergleichsläufe wurden macOS 27.3 auf Apple Silicon, das macOS-SDK 27.3, Rust und Cargo 1.100.1 sowie die unveränderte `Cargo.lock` verwendet. Für die Qualitätsprüfungen sind die Rust-Komponenten `rustfmt` und `clippy` erforderlich. Die installierten Versionen lassen sich mit `rustc -Vv`, `cargo -V` und `xcrun --show-sdk-version` prüfen. Gleiche Crate-Versionen allein garantieren keine identischen Binärdateien auf unterschiedlichen Systemen.

## Ergebnis vom 26. Dezember 2026

- In zwei frischen Verzeichnissen, eines mit Leerzeichen, liefen je 24 Tests erfolgreich. Formatprüfung, Clippy mit Warnungen als Fehler und die Bash-Syntaxprüfung beider Skripte waren erfolgreich.
- Beide Offline-Builds griffen auf den vorhandenen Cargo-Cache zurück. Die ausführbaren Dateien waren bytegleich. SHA-256 `847ce2fb2861a3c5143184304976a49f0314ff5d12bf2cc82328e79139b1914d`.
- Die App bestand die Prüfung von Signatur und Info.plist. Lizenzdateien im Paket und beide eingebetteten Schriften wurden kontrolliert. Beim Start mit temporärem Benutzerordner und deaktivierter Musik und Effekten erschien ein Fenster. Der Prozess blieb bis zum Beenden durch den Test aktiv.
- Die Dateiliste, relative Markdown-Links und typische Muster für Schlüssel und persönliche Pfade wurden geprüft. Es gab dabei keine Treffer für private Pfade oder Zugangsdaten. Das ist keine Garantie für die Abwesenheit sämtlicher sensibler Inhalte.
- Das Experiment mit drei Türmen ergab mit zehnfacher Gesundheit 8 statt 15 Leben nach der ersten Welle. Nach dem Zurücksetzen bestand der Test wieder.

Offen bleiben eine manuelle Spielrunde, ein Hörtest und andere Betriebssysteme. Auch ein Erstbuild ohne gefüllten Paketcache war nicht Teil des Vergleichs.

## Wiederholen

Die Befehle laufen in Bash aus dem Quellordner. Die erste Zeile lädt bei Bedarf nur Abhängigkeiten für das lokale Ziel. Bei bereits gefülltem Cache entfällt dieser Schritt. Ab dann wird offline gebaut. Es werden ausschließlich die benötigten Projektdateien kopiert. Der temporäre Ordner bleibt für die Kontrolle erhalten.

```bash
cargo fetch --locked --target aarch64-apple-darwin
(
  set -eu
  unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_TARGET_DIR DORNWACHT_POSES
  export CARGO_NET_OFFLINE=true
  work="$(mktemp -d)"
  echo "$work"
  for name in a b; do
    mkdir "$work/$name"
    cp -R src config assets Cargo.toml Cargo.lock build-release.sh build-macos.sh \
      README.md SOURCES.md VERIFY.md LICENSE THIRD-PARTY.txt .gitignore "$work/$name/"
    (
      cd "$work/$name"
      cargo fmt --all -- --check
      cargo test --frozen
      cargo clippy --frozen --all-targets -- -D warnings
      ./build-release.sh
    )
  done
  shasum -a 256 "$work"/{a,b}/target/release/dornwacht
  cmp "$work/a/target/release/dornwacht" "$work/b/target/release/dornwacht"
  cd "$work/a"
  ./build-macos.sh
  codesign --verify --strict Dornwacht.app
  plutil -lint Dornwacht.app/Contents/Info.plist
)
```

Der Bytevergleich gilt für die beiden ausführbaren Programme vor dem Verpacken. Er sagt nichts über signierte Pakete oder andere Betriebssysteme aus.

## Ein Experiment mit drei Türmen

Wie viel hält die Burg aus, wenn die Gegner zehnmal so viele Lebenspunkte haben?

Im [ersten Balancetest](src/game/balance.rs) stehen drei Pfeiltürme bei `(2, 1)`, `(3, 1)` und `(3, 3)`. Die Koordinaten beginnen links oben bei null. Nach dem Start kommen keine weiteren Türme dazu.

```sh
cargo test --locked the_opening_is_forgiving
```

Für den zweiten Durchlauf den Waldpass in [campaign.json](config/campaign.json) öffnen. In der ersten Welle den Wert `health` von `1.0` auf `10.0` setzen und den Test erneut starten. Cargo bindet die Spieldaten beim Kompilieren neu ein.

<details>
<summary>Ergebnis nach der ersten Welle</summary>

Mit den ursprünglichen Werten behält die Burg **alle 15 Leben**. Bei zehnfachen Lebenspunkten der Gegner bleiben ihr **8 Leben**. Der Test schlägt fehl, weil er eine unbeschädigte Burg erwartet.

</details>

Nach dem Experiment den Wert für `health` wieder auf `1.0` setzen.

## Vor einer Freigabe im Fenster ausprobieren

- Hauptmenü, Kartenwahl und erste Welle starten. Türme auswählen, aufwerten, Ziel ändern und verkaufen.
- Beide Zauber verwenden und abbrechen. Tempo, Pause und Vollbild wechseln. Auf einer zweiten Karte neu beginnen.
- Musik und Effekte einzeln umschalten, das Spiel schließen und die Einstellungen beim nächsten Start prüfen. Für diesen Test ein eigenes Benutzerprofil verwenden, wenn vorhandene Sterne und Toneinstellungen unangetastet bleiben sollen.
- Bei Weitergabe die [Lizenzhinweise](SOURCES.md) beachten und den genauen Ausgabestand nochmals auf persönliche Daten, Pfade und mitgelieferte Hinweise prüfen.
