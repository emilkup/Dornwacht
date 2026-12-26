<h1 align="center">
  <img src="assets/dornwacht-banner.png" alt="Dornwacht" width="100%">
</h1>

In an agentic coding workshop, we were supposed to use DeepSeek to modify an existing tower defense game. I was curious to see what GPT-6.3 Astra would do with the same assignment. That's how **Dornwacht** came about.

I figured I'd put it on GitHub before it started gathering dust on my hard drive. Maybe someone will find it useful.

I **vibecoded** this Rust version. Across six maps, players defend their castles with arrow towers, cannons, frost towers and lightning towers. Once per wave, they can draw an ice dragon's flight path with the mouse.

<p align="center">
  <a href="assets/waldpass.png"><img src="assets/waldpass.png" width="49%" alt="Waldpass – the ice dragon freezes enemies just before the first bend"></a>
  <a href="assets/glutgrat.png"><img src="assets/glutgrat.png" width="49%" alt="Glutgrat – golems march between lava flows in the final wave"></a>
</p>

## Play

With [Rust and Cargo](https://rustup.rs/) installed, run the following command from the project directory.

```sh
cargo run --release --locked
```

<details>
<summary>Requirements for macOS and Ubuntu</summary>

macOS requires the Command Line Tools for Xcode. On Ubuntu, Macroquad recommends the following packages.

```sh
sudo apt install pkg-config libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev
```

</details>

**The game is in German.** Select **Spielen** (Play) to start on **Waldpass**. The starting budget of 156 gold buys three arrow towers. Placing them near the first bend lets them cover both stretches of road.

| Action | Controls |
| --- | --- |
| Build a tower | Press <kbd>1</kbd>–<kbd>4</kbd> to choose a tower, then click an empty tile |
| Manage a tower | Click a tower to change its targeting mode, sell it or upgrade it with <kbd>U</kbd> |
| Start or pause a wave | <kbd>Space</kbd> · <kbd>Tab</kbd> changes game speed |
| Cast a meteor | Press <kbd>Q</kbd>, then click the target |
| Summon the ice dragon | Press <kbd>E</kbd>, then drag to draw its flight path |
| Switch maps or restart | <kbd>L</kbd> opens the map selection · <kbd>R</kbd> restarts the current map |
| Toggle fullscreen, music or sound effects | <kbd>F</kbd> · <kbd>N</kbd> · <kbd>M</kbd> |

Stars and audio settings are saved locally. Closing the game ends the current run.

## Code and ideas

The game draws its pixel art [directly in Rust](src/art.rs) with [Macroquad](https://macroquad.rs/). All six maps, enemies and towers are defined in [campaign.json](config/campaign.json). The [simulation](src/game.rs) runs at 60 ticks per second. The [three-tower experiment](VERIFY.md#ein-experiment-mit-drei-türmen) shows how changing a single value affects the first wave.

So far, builds and tests have only run on macOS with Apple Silicon. [Bug reports and ideas](https://github.com/emilkup/Dornwacht/issues) are welcome. For gameplay issues, please include the map and wave number.

[Build and test notes (German)](VERIFY.md) · [MIT license](LICENSE) · [Credits and third-party licenses (German)](SOURCES.md)
