# BuildRust

Rust port for the Horizon engine derived from **[BuildCraft 3.2.0](https://github.com/BuildCraft/BuildCraft/tree/3.2.0)** (originally by SpaceToad and contributors), distributed under the **Minecraft Mod Public License (MMPL-1.0.1)** — full `LICENSE.txt` included in the package and repository.

Modified BuildCraft 3.2.0 textures are retained under the MMPL-1.0.1 license; all Minecraft/Mojang textures (including block-breaking crack sprites) have been removed.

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

![01_quarry_pipes_and_engines](screenshots/01_quarry_pipes_and_engines.png)

## Installing

Install `buildrust` from the **Horizon Launcher** Mods browser or download the latest `.hmod` release from [`JonathanLStoff/rekkit` releases](https://github.com/JonathanLStoff/rekkit/releases/tag/buildrust) and place it in `horizon-native-mods/`.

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
