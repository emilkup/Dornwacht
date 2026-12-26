<h1 align="center">
  <img src="assets/dornwacht-banner.png" alt="Dornwacht" width="100%">
</h1>

Im Rahmen eines Agentic-Coding-Seminars sollten wir eigentlich ein bestehendes Tower-Defense-Spiel mit DeepSeek verändern. Ich wollte einfach mal gucken, was GPT-6.3 Astra aus dieser Aufgabe macht. Dabei ist **Dornwacht** entstanden.

Bevor das Spiel bei mir nur rumliegt, dachte ich mir, ich veröffentliche es einfach. Vielleicht kann ja jemand etwas damit anfangen.

Die Rust-Version ist **vibecoded**. Auf sechs Karten stehen Pfeiltürme, Kanonen, Frost- und Blitztürme zur Wahl. Einmal pro Welle lässt sich mit der Maus die Flugbahn eines Eisdrachen zeichnen.

<p align="center">
  <a href="assets/waldpass.png"><img src="assets/waldpass.png" width="49%" alt="Waldpass – der Eisdrache friert Gegner vor der ersten Kurve ein"></a>
  <a href="assets/glutgrat.png"><img src="assets/glutgrat.png" width="49%" alt="Glutgrat – die letzte Welle mit Golems zwischen den Lavaströmen"></a>
</p>

## Spielen

Nach der Installation von [Rust und Cargo](https://rustup.rs/) reicht im Projektordner ein Befehl.

```sh
cargo run --release --locked
```

<details>
<summary>Voraussetzungen für macOS und Ubuntu</summary>

Unter macOS werden die Command Line Tools für Xcode benötigt. Für Ubuntu empfiehlt Macroquad diese Pakete.

```sh
sudo apt install pkg-config libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev
```

</details>

Am **Waldpass** reichen die 156 Gold für drei Pfeiltürme. An der ersten Kurve decken sie gleich zwei Wegabschnitte ab.

| Aktion | Steuerung |
| --- | --- |
| Turm bauen | <kbd>1</kbd> bis <kbd>4</kbd> wählen, dann auf ein freies Feld klicken |
| Turm ändern | Turm anklicken, dann mit <kbd>U</kbd> ausbauen, das Ziel wechseln oder verkaufen |
| Welle starten oder pausieren | <kbd>Leertaste</kbd> · <kbd>Tab</kbd> wechselt das Tempo |
| Meteor und Eisdrache | <kbd>Q</kbd> und klicken · <kbd>E</kbd> und Flugbahn ziehen |
| Karte wechseln oder neu starten | <kbd>L</kbd> für die Kartenwahl · <kbd>R</kbd> für einen Neustart |
| Vollbild, Musik und Effekte | <kbd>F</kbd> · <kbd>N</kbd> · <kbd>M</kbd> |

Sterne und Toneinstellungen bleiben lokal gespeichert. Laufende Partien enden beim Schließen des Spiels.

## Code und Ideen

Die Pixelgrafik entsteht [direkt in Rust](src/art.rs) mit [Macroquad](https://macroquad.rs/). Alle Karten, Gegner und Türme stehen in [campaign.json](config/campaign.json). Die [Spielsimulation](src/game.rs) läuft mit 60 Schritten pro Sekunde. Das [Experiment mit drei Türmen](VERIFY.md#ein-experiment-mit-drei-türmen) zeigt, wie ein einzelner Wert die erste Welle verändert.

Build und Tests liefen bisher auf macOS mit Apple Silicon. [Fehler und Ideen](https://github.com/emilkup/Dornwacht/issues) sind willkommen, am besten mit Karte und Welle.

[Build und Tests](VERIFY.md) · [MIT-Lizenz](LICENSE) · [Quellen und Drittlizenzen](SOURCES.md)
