# BuildRust

## Features
- **Engines & Power (MJ)**: Redstone, Steam, and Combustion engines with conductive pipes.
- **Pipes & Logistics**: Transport pipes with visible moving items, waterproof fluid pipes, pipe wire, and programmable gates.
- **Machines & Builders**: Quarry, Mining Well, Pump, Tank, Refinery, Lasers, Assembly Table, Filler, Builder, Architect Table, and Blueprint Library.

## Files & Multiplayer
- Server + client mod (`side = "both"`); gameplay mechanics run where the host installs the mod.
- The Blueprint Library reads and writes player blueprint JSON files only inside the active world's `<world>/buildrust/` folder (`index.json` and `<n>.json`). No network access, no subprocesses, and no `unsafe` code.

## Upstream License & Credits
- Original mod: [BuildCraft 3.2.0](https://github.com/BuildCraft/BuildCraft/tree/3.2.0) by SpaceToad and BuildCraft contributors.
- License: [Minecraft Mod Public License 1.0.1 (MMPL-1.0.1)](https://github.com/BuildCraft/BuildCraft/blob/3.2.0/buildcraft_resources/LICENSE.txt).

## Screenshots

![Quarry at work](screenshots/01_quarry_at_work.jpg)
![Quarry from above](screenshots/02_quarry_from_above.jpg)
![Sorting pipes](screenshots/03_sorting_pipes.jpg)
![Oil refinery](screenshots/04_oil_refinery.jpg)
![Tanks](screenshots/05_tanks.jpg)
![Engines](screenshots/06_engines.jpg)
![Machines](screenshots/07_machines.jpg)

## Installing

Install `buildrust` from the **Horizon Launcher** Mods browser or download the latest `.hmod` release from [Releases](https://github.com/JonathanLStoff/buildrust/releases/latest) and place it in `horizon-native-mods/`.

## Building from Source

This repository is mounted as a submodule at `mods/buildrust` inside [`JonathanLStoff/rekkit`](https://github.com/JonathanLStoff/rekkit) (which provides the shared `rekkit_core`, `rekkit_hooks`, and `horizon` workspace crates):

```bash
git clone --recurse-submodules https://github.com/JonathanLStoff/rekkit.git
cd rekkit
make hooks-cargo MOD=buildrust ARGS="test"
python scripts/package_hooks.py buildrust
```

## Contributors

- **Jonathan Stoff** ([@JonathanLStoff](https://github.com/JonathanLStoff))

Built as part of [`JonathanLStoff/rekkit`](https://github.com/JonathanLStoff/rekkit). See [CONTRIBUTORS.md](CONTRIBUTORS.md) for full credits.

## License

Distributed under `MMPL-1.0.1`. See [LICENSE](LICENSE).
