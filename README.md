# TerraCognita

A custom engine that generates one complete, mathematically coherent planet and lets you view it at any scale, from a stone at your feet to the whole globe.

**Status: Phase 1, in progress.** A whole planet generated from a seed. Fly from orbit down to the ground, walk on it, and stand on a beach with waves and tides. Time passes: days, seasons, a broken moon on real orbits, eclipses. Next: the first style experiment.

## Run it

1. Download `TerraCognita-windows.zip` from the [latest build](../../releases/tag/latest).
2. Right-click it and choose **Extract All**.
3. Start `terracognita.exe`. Controls are in `How to run.txt` and in the panel.

Windows may warn that the program is unknown, because it is not signed with a paid certificate.

## Build it yourself

Install [Rust](https://rustup.rs) 1.95 or newer. On Windows, also accept the Visual Studio C++ tools it offers.

| Command | Result |
|---|---|
| `cargo run --release` | Builds and starts the program |
| `cargo test --release` | Runs the automated tests |
| `cargo run --release -- --benchmark` | Compares Direct3D 12 and Vulkan |
| `cargo run --release -- --speed-test` | Checks that ground detail keeps up with travelling |
| `cargo run --release -- --screenshots pictures` | Saves pictures without opening a window |

## Documents

| Document | What it holds |
|---|---|
| [docs/architecture.md](docs/architecture.md) | Decisions and their reasons |
| [docs/world-theory.md](docs/world-theory.md) | How a world is made, and what it may cost |
| [CHANGELOG.md](CHANGELOG.md) | What changes in each version, written down before it is built |
| [docs/roadmap.md](docs/roadmap.md) | Phases, progress and known problems |
| [docs/research/](docs/research/) | Notes on geology, oceans and other habitable worlds |
| [docs/flora.md](docs/flora.md) | How plants will be placed and shaped |
| [docs/art-direction.md](docs/art-direction.md) | The intended look, and how it is tested |

## Layout

| Folder | Contents |
|---|---|
| `crates/coords` | Positions at planetary scale |
| `crates/worldgen` | Seeds, noise, the planet's surface |
| `crates/streaming` | Decides which ground is needed, and has it made |
| `crates/render` | Everything that talks to the graphics card |
| `crates/app` | Window, input, settings, debug panel, benchmark |
| `config` | Default settings |
