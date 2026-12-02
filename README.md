# LiveSplit.MONOMOON

Auto Splitter for **MONOMOON**, built with Rust using the LiveSplit [Auto Splitting Runtime (`asr`)](https://github.com/LiveSplit/asr).

## Features

- **Auto Start**: Automatically starts the timer when gaining control in a New Game (enabled by default).
- **Auto Reset**: Optionally resets the timer when starting a New Game (disabled by default; returning to the main menu never resets the timer).
- **IGT Sync**: Syncs LiveSplit's Game Time with the game's built-in timer during live gameplay.
- **Configurable Splits**:
  - **Category Endings**: `Moon%` (enabled by default), `Crown%`, `Full Moon% / 100%`, `Any%`
  - **Core Tools**: Book, Map, Lyre, Conch, Compass, Map Markers
  - **Moon Pieces (Constellations)**: Fish, Rabbit, Wolf, Owl
  - **Dragons**: Sky, Water, Earth
  - **Fountains (Melodies)**: Coast, Den, Cavern, Cliffs
  - **Treasures (Book Chests)**: Lab, Wall, Sleepy, Rock
  - **Plants (Earth Runes)**: Catacombs, Swamp, Tundra / Hill, Forest

## Download

Download the latest `monomoon_autosplit.wasm` from [Releases](../../releases).

## Usage

### Manual Setup (Local `.wasm`)

1. Download `monomoon_autosplit.wasm`.
2. In LiveSplit, right-click the timer, then **Edit Layout...**. → **+** → **Control** → **Auto Splitting Runtime**.
4. Open the **Auto Splitting Runtime** setting, browse to `monomoon_autosplit.wasm`, and configure your desired splits.

## Build from Source

Requires the [Rust toolchain](https://www.rust-lang.org/tools/install) with the `wasm32-unknown-unknown` target:

```sh
rustup target add wasm32-unknown-unknown
cargo build --target wasm32-unknown-unknown --release
```

## License

Licensed under the [MIT License](LICENSE).
