<img src="launcher/src/assets/valproject.svg" alt="ValProject logo" width="72">

# ValProject

Windows game launcher built with Tauri, React and Rust, with profiles, isolated saves, benchmarks and ValMod integration.

by Squirr

## Features

- Hardware profiles and graphics settings.
- Separate story and modded saves, with two slots for each mode.
- Keyboard and mouse bindings, shader preparation and bounded pipeline warm-up.
- Multi-pass benchmarks with frame-time statistics.
- Automatic French, English, Russian, Portuguese, German and Spanish interfaces. Other system languages use English.
- ValMod in-game menu and portable update tooling.

The compatibility layer and some in-game features are experimental. A supported local game installation is required.

The prebuilt Windows executable is available in [ValProject-Launcher](https://github.com/ValProject/ValProject-Launcher). Place it beside an existing ValProject `runtime` directory. It does not include the runtime or the game.

## Build

See [BUILDING.md](BUILDING.md) for prerequisites, component builds and tests.

This repository contains source code and build assets. It does not include executables, third-party runtime DLLs, game files, preset save archives or encryption keys. Optional preset features require locally supplied assets.

## Layout

| Directory | Contents |
|---|---|
| `apps`, `crates` | Rust engine and compatibility layer |
| `launcher` | Tauri desktop application and React interface |
| `release` | Runtime scripts and configuration catalogs |
| `shaders` | Shader replacement sources |
| `valmod` | ValMod plugin, runtime, SDK and tests |
| `third_party/save-garage` | Save-codec dependencies used by the optional preset generator |
| `tools` | Build, update, preset and validation tools |

## License and credits

The Rust compatibility layer is derived from [jaxe](https://git.gtahub.st/MrEikka/jaxe) under GPL-3.0-or-later. ValMod is derived from [VISE](https://github.com/letilav0/VISE) under MIT. See [LICENSE](LICENSE), [NOTICE](NOTICE) and component license files.

Based on Save Garage by NotHGM (https://github.com/NotHGM/save-garage)

The included save tooling is a modified integration, not the official Save Garage application. It is not made, reviewed or supported by NotHGM.

Game names and logos belong to their respective owners. ValProject is not affiliated with Rockstar Games or Take-Two Interactive.
