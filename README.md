<h1 align="center">
  <img src="assets/dornwacht-banner.png" alt="Dornwacht" width="100%">
</h1>

<p align="center">
  <a href="#start">Start</a> ·
  <a href="#steuerung">Steuerung</a> ·
  <a href="#entwicklung">Build</a> ·
  <a href="#mitmachen">Mitmachen</a>
</p>

Im Rahmen eines Agentic-Coding-Seminars sollten wir eigentlich ein bestehendes Tower-Defense-Spiel mit DeepSeek verändern. Ich wollte einfach mal gucken, was GPT-6.3 Astra aus dieser Aufgabe macht. Dabei ist **Dornwacht** entstanden.

Bevor das Spiel bei mir nur rumliegt, dachte ich mir, ich veröffentliche es einfach. Vielleicht kann ja jemand etwas damit anfangen.

Die Rust-Version ist **vibecoded**. Manche Dinge hängen noch direkt von der Reihenfolge der Karten ab, zum Beispiel die Auswahl der Musik und der Landschaft.

## Start

Voraussetzung ist [Rust mit Cargo](https://rustup.rs/). Im Ordner mit `Cargo.toml` startet das Spiel mit diesem Befehl.

```sh
cargo run --release --locked
```

Beim ersten Start lädt Cargo fehlende Abhängigkeiten herunter. Das Spiel benötigt eine grafische Oberfläche und Audioausgabe.

<details>
<summary>Voraussetzungen für macOS und Ubuntu</summary>

**macOS** benötigt die Command Line Tools für Xcode.

**Ubuntu** benötigt laut Macroquad unter anderem folgende Pakete.

```sh
sudo apt install pkg-config libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev
```

</details>

### Die erste Runde am Waldpass

1. **Platzieren.** Im Hauptmenü öffnet **Spielen** den Waldpass. Die 156 Gold reichen für drei Pfeiltürme. An der ersten Kurve erreichen die Türme gleich zwei Wegabschnitte.
2. **Verteidigen.** Die <kbd>Leertaste</kbd> startet die erste Welle. Für den Eisdrachen lohnt es sich, auf eine Gruppe dicht beieinander laufender Gegner zu warten.
3. **Flugbahn zeichnen.** Mit <kbd>E</kbd> den Eisdrachen auswählen und mit gedrückter linker Maustaste eine Linie über die Gegner ziehen. Beim Loslassen fliegt der Drache los.

## Steuerung

| Eingabe | Aktion |
| --- | --- |
| <kbd>1</kbd> <kbd>2</kbd> <kbd>3</kbd> <kbd>4</kbd> | Pfeilturm, Kanone, Frostturm oder Blitzturm wählen |
| Linksklick | Auf einem freien Feld bauen oder einen Turm für Zielwahl, Ausbau und Verkauf auswählen |
| <kbd>U</kbd> | Ausgewählten Turm ausbauen |
| <kbd>Leertaste</kbd> | Welle starten, pausieren oder fortsetzen |
| <kbd>P</kbd> · <kbd>Tab</kbd> | Pause umschalten · Tempo wechseln |
| <kbd>Q</kbd> + Klick | Meteor auf eine Gruppe lenken. Lädt in 22 Sekunden Spielzeit nach. |
| <kbd>E</kbd> + Ziehen | Flugbahn des Eisdrachen zeichnen. Einmal pro Welle. |
| Rechtsklick · <kbd>Esc</kbd> | Auswahl aufheben · Abbrechen oder zurückgehen |
| <kbd>L</kbd> · <kbd>←</kbd> <kbd>→</kbd> · <kbd>Enter</kbd> | Kartenwahl öffnen, Karte wechseln und starten |
| <kbd>R</kbd> | Aktuelle Karte neu starten |
| <kbd>F</kbd> oder <kbd>F11</kbd> | Vollbild umschalten |
| <kbd>N</kbd> · <kbd>M</kbd> | Musik umschalten · Effekte umschalten |

<details>
<summary>Sterne und lokale Spielstände</summary>

Alle sechs Karten sind von Anfang an frei spielbar. Ein Sieg bringt einen Stern, mit mindestens der Hälfte der Startleben gibt es zwei, ohne Schaden an der Burg drei.

Das Spiel speichert die höchste Sternzahl pro Karte in `stars.json` und die Toneinstellungen in `audio.json`. Eine laufende Partie bleibt nur bis zum Beenden erhalten.

- **macOS** — `~/Library/Application Support/Dornwacht/`
- **Andere Systeme** — `~/.dornwacht/`

Bestehende Installationen nutzen dieselben Dateien.

</details>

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

Nach dem Experiment den ersten Wert wieder auf `1.0` setzen.

## Projektstruktur

| Bereich | Einstieg |
| --- | --- |
| Spielschleife, Eingabe und Speichern | [`main.rs`](src/main.rs) |
| Simulation, Zielwahl und Balancetests | [`game.rs`](src/game.rs) · [`game/`](src/game/) |
| Karten, Wellen, Türme und Gegner | [`config/`](config/) · [`campaign.json`](config/campaign.json) |
| Menüs, Spielfeld und Anzeigen | [`ui.rs`](src/ui.rs) · [`ui/`](src/ui/) |
| Landschaften, Figuren und Animationen | [`art.rs`](src/art.rs) · [`art/`](src/art/) · [`sky.rs`](src/sky.rs) |
| Musik und Effekte zur Laufzeit | [`music.rs`](src/music.rs) · [`sound.rs`](src/sound.rs) |
| Schrift, Symbole und Titelbild | [`assets/`](assets/) |

Das Titelbild dieser README stammt aus dem Spiel. [`sky.rs`](src/sky.rs) zeichnet die Landschaft, [`ui.rs`](src/ui.rs) setzt den Schriftzug darüber.

Die Simulation läuft mit 60 Schritten pro Sekunde. Alle sechs Karten, ihre Wellen und die Werte der Türme und Gegner stehen in `config/campaign.json`. Entfernungen zählen in Feldern, Zeiten in Sekunden. Eine Gegnergruppe wie `["runner", 3, 0.82]` schickt drei Läufer im Abstand von 0,82 Sekunden auf den Weg.

## Entwicklung

### Bauen und prüfen

```sh
cargo fmt --all -- --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo build --release --locked
```

Das Programm liegt anschließend unter `target/release/dornwacht` (unter Windows mit `.exe`).

**Lokal geprüft** mit Rust und Cargo 1.100.1 auf macOS mit Apple Silicon. Die Tests simulieren unter anderem Kämpfe auf allen sechs Karten. Fehlerhafte Spieldaten können das Spiel schon beim Start beenden. Eine vollständige manuelle Spielrunde und ein Hörtest stehen für diese Fassung noch aus.

<details>
<summary>Vergleichsbuild und macOS-App</summary>

[`./build-release.sh`](build-release.sh) vereinheitlicht eingebettete Pfade. Das [Prüfprotokoll](VERIFY.md) beschreibt den Bytevergleich zweier Builds aus frischen Verzeichnissen. Die angegebene Rust-Version dient dem Vergleich und ist keine getestete Mindestversion.

[`./build-macos.sh`](build-macos.sh) erzeugt mit Apple-Werkzeugen und den Lizenzdateien der Rust-Toolchain eine lokal signierte `Dornwacht.app`. Die Signatur ist für lokale Tests gedacht.

</details>

## Mitmachen

- **Fehler melden** — Welche Karte und Welle waren aktiv? Was ist nach welchen Schritten passiert? Hilfreich sind auch Betriebssystem und erwartetes Verhalten. Persönliche Angaben und lokale Pfade bitte aus Logs und Screenshots entfernen.
- **Balance verbessern** — Eine nachspielbare Turmfolge macht die Auswirkungen einer Änderung nachvollziehbar.
- **Änderungen beitragen** — Die Prüfungen oben ausführen und die betroffene Stelle im Spiel ausprobieren. Bei neuem Code, Grafiken oder Musik bitte Quelle, Urheberhinweis und Lizenz angeben.

## Lizenz

Für die eigenen Beiträge zu Dornwacht gilt die [MIT-Lizenz](LICENSE). Die verwendeten Schriften und Bibliotheken haben eigene Lizenzen.

[Herkunft und Rechte](SOURCES.md) · [Drittlizenzen](THIRD-PARTY.txt)
