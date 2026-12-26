# Herkunft und Lizenzen

## Dornwacht

Für die eigenen Beiträge zum Rust-Projekt gilt die [MIT-Lizenz](LICENSE). Sie umfasst nur Rechte, die der jeweilige Rechteinhaber einräumen kann. Fremde Inhalte behalten ihre eigenen Bedingungen.

Die Idee zu dieser Fassung entstand in einem Agentic-Coding-Seminar mit einem [Tower-Defense-Spiel in Python](https://github.com/Davanchama/agentic-kurs-sonntag) als Ausgangspunkt. Dornwacht wurde mit Unterstützung von GPT-6.3 Astra in Rust entwickelt. Das Spiel teilt grundlegende Mechaniken wie Wellen, Zielwahl und den Bau von Türmen mit der Seminarvorlage.

Die Veröffentlichung enthält weder den Python-Quelltext noch die drei ursprünglichen JSON-Dateien des Kurses. Der Waldpass hat eine neue Wegführung und neue Wellen. Die Werte der Türme und Gegner sind für diese Fassung neu abgestimmt. Alle Karten und Einheiten stehen in [campaign.json](config/campaign.json). Die MIT-Lizenz von Dornwacht erstreckt sich nicht auf die Seminarvorlage.

## Grafik und Ton

- Die Spiellandschaften, Figuren und Effekte entstehen in `src/art.rs`, `src/art/` und `src/sky.rs`. Das README-Banner zeigt die für dieses Format gerenderte Titelszene ohne Menü. Die beiden SVG-Vorlagen und die PNG-Symbole in `assets/` stammen aus dem Dornwacht-Projekt.
- Musik und Klangeffekte werden in `src/music.rs` und `src/sound.rs` synthetisiert. Es sind keine separaten Aufnahmen oder Samples enthalten.
- Die Zuordnung beschreibt die Projektdateien. Eine unabhängige Prüfung sämtlicher möglicher Vorlagen für Grafiken und Melodien liegt nicht vor.

## Schriften

- [Jersey 10](https://github.com/google/fonts/tree/main/ofl/jersey10), Version 1.001, Copyright 2023 The Soft Type Project Authors. Schrift und [OFL-Text](assets/jersey10-OFL.txt) stimmen per SHA-256 mit den Dateien bei Google Fonts zum Prüfzeitpunkt überein. Die [SIL OFL 1.1](https://openfontlicense.org/open-font-license-official-text/) erlaubt das Einbetten mit Copyright und Lizenztext. Beides mitgeben, die Schrift unter der OFL belassen und nicht separat verkaufen.
- [ProggyClean](https://github.com/bluescan/proggyfonts/blob/master/ProggyOriginal/ProggyClean.ttf), Tristan Grimmer. Macroquad 0.4.16 bindet sie als Standardschrift ein. Die Git-Blob-ID stimmt mit der verlinkten Datei überein. Der [MIT-Text](https://github.com/bluescan/proggyfonts/blob/master/LICENSE) mit Copyright steht in `THIRD-PARTY.txt`. Beide TTF-Dateien wurden im lokalen Programm nachgewiesen.

## Abhängigkeiten

Direkt verwendet werden Macroquad mit Audio, Serde mit Derive, serde_json und unter macOS objc-rs. [THIRD-PARTY.txt](THIRD-PARTY.txt) enthält die Deklarationen **aller 59 externen Paketversionen** aus `Cargo.lock`, einschließlich plattformspezifischer Pakete. Die Prüfsummen der Crate-Archive wurden mit dem Lockfile verglichen. 53 Paketversionen gehören laut Cargo zum macOS-ARM64-Baum einschließlich Build- und Makro-Abhängigkeiten. Das ist keine Liste ausschließlich gelinkter Komponenten. Die Crates selbst werden hier nicht mitgeliefert.

Für eine Binärweitergabe die eingesetzten Versionen und das jeweilige Ziel erneut abgleichen. Copyright- und Erlaubnistexte zu MIT erhalten, bei BSD-3-Clause auch Bedingungen und Haftungsausschluss beilegen. Apache-2.0 samt anwendbaren Hinweisen und gegebenenfalls NOTICE und Änderungsvermerken beachten. Auch Zlib, die Zusatztexte von `libm` und `fontdue` und Unicode-3.0 bei `unicode-ident` berücksichtigen. Siehe [Drittlizenzen](THIRD-PARTY.txt) und die [Apache-Bedingungen](https://www.apache.org/licenses/LICENSE-2.0#redistribution).

**Offene Punkte für Binärpakete**

- Für `quad-rand` und `quad-snd` fehlen in den Crates eigene Lizenzvolltexte. Die MIT-Standardtexte sind als solche gekennzeichnet. Die konkrete Zuordnung und Copyright-Zeilen bestätigen. Den nachgeschlagenen Lizenztext von `malloc_buf` mit der historischen Version 0.0.6 abgleichen. Die beiden DASP-Texte stammen aus den jeweiligen Quellrevisionen.
- Für macOS die Makepad-Verweise in den Apple-Modulen von `miniquad` prüfen. Für Windows die Importbibliotheken der beiden GNU-Pakete, für Android die NDK-Bindings und für Linux die tatsächlich eingebundenen Systembibliotheken separat abgleichen.
- Bei jeder Änderung von Toolchain, Features oder Lockfile die Texte aktualisieren. Das macOS-Skript legt MIT-Lizenz, OFL, Dritttexte, dieses Dokument und die Hinweise der Rust-Standardbibliothek unter `Contents/Resources/Licenses/` ab. Beim Verteilen einer einzelnen ausführbaren Datei müssen die einschlägigen Hinweise ebenfalls beiliegen. Die lokale Ad-hoc-Signatur ist keine Notarisierung.
