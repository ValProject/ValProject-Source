# Building ValProject

## Prerequisites

- Windows x64.
- Rust MSVC toolchain from `rust-toolchain.toml`.
- Visual Studio C++ Build Tools and a Windows SDK with DXC and the resource compiler.
- Node.js 24 and npm.
- CMake 3.24 or newer for ValMod.
- Python 3 for the optional preset tools and test scripts.

## Engine

From the repository root:

```powershell
cargo build --release -p jaxe --features bench --locked
```

Output: `target/release/jaxe.exe`. The `bench` feature enables frame-time collection for the launcher benchmark. Shader replacements are compiled into `target/shader-replace`.

## Launcher

```powershell
cd launcher
npm ci
npm run tauri -- build --no-bundle
```

Output: `launcher/src-tauri/target/release/valproject-launcher.exe`.

## ValMod

```powershell
cmake -S valmod -B valmod/build -A x64 -DVISE_BUILD_PLUGINS=ON -DVISE_BUILD_HOSTS=ON
cmake --build valmod/build --config Release --target vise_menu_asi vise_menu_ui_tests valproject_policy_tests
```

CMake downloads the pinned ImGui dependency. Runtime and plugin identifiers retain the `vise` names expected by the native ABI.

## Runtime layout

The desktop application expects `runtime/valproject.ps1` next to it, with the remaining scripts from `release`. Rename `release/jaxe.ps1` to `runtime/valproject.ps1`, place the engine at `runtime/bin/ValProject.Engine.exe`, and put compiled shader replacements in `runtime/bin/shader-replace`.

Supply required DirectX Agility SDK, SDL and other runtime libraries separately. A source build does not download or bundle the game. Keep mutable settings, caches and saves outside the product directory, under `%LOCALAPPDATA%/ValProject`. Set `runtime/state-root.txt` to that absolute directory and `runtime/version.txt` to the release version.

The update script in `tools/deployer-version-validee.ps1` expects a complete product folder and a SHA-256 `manifest.json`. It is not a source-build installer.

## Optional presets

The optional generator uses local save archives and locally supplied format keys:

```powershell
python tools/generer-unlock-all.py --help
```

Pass `third_party/save-garage/engine` as `--engine`. Install its `requirements.txt` in a separate Python environment if needed. Preset archives are not included in this repository. Do not commit save data or key files.

## Tests

```powershell
cargo test -p jaxe-gpu --lib --release --features bench pipeline::
cd launcher
npm test
```

The launcher tests use an isolated browser preview. Native test helpers require an explicitly prepared private installation. No gameplay or GPU compatibility guarantee is implied by a successful source build.
