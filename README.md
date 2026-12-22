# SOLUM — Minecraft Launcher

SOLUM is a free, open-source Minecraft launcher project. This repository currently contains the **0.1 desktop foundation and UI prototype** built with Tauri 2, Rust, React and TypeScript.

## Current state

Implemented:
- Tauri 2 desktop application scaffold.
- React + TypeScript frontend.
- Rust backend with working Tauri commands (`get_app_info`, `get_runtime_status`).
- Home, Instances, Downloads and Settings screens.
- Dark/light theme preference, local display profile name and preliminary RAM preference.
- Windows and Linux bundle target configuration (NSIS/MSI, AppImage/DEB).

Not implemented yet:
- Instance settings in SQLite; Minecraft installation, version metadata and launching.
- Java runtime download.
- Microsoft or third-party authentication.
- Loader installers (Fabric, Forge, NeoForge, Quilt, OptiFine).
- Mod/content catalog and download engine.
- Persistent SQLite storage (current UI preferences use browser localStorage).

The UI deliberately labels these features as not connected yet. It does not pretend that Minecraft can already be installed or launched.

## Added after 0.1 (not yet verified by a build)
- Instances: create, list, move to trash (`instance.json` per folder). No game files are downloaded and launching is not implemented.
- Java detection (JAVA_HOME, PATH, common install folders).

## Requirements

- Node.js 20.19+ or 22.12+
- Rust stable toolchain
- Tauri 2 platform prerequisites for your OS

For Linux, install the Tauri prerequisites for your distribution (including WebKitGTK and the required GTK/build packages) before building.

## Development

```bash
npm install
npm run tauri dev
```

## Production build

```bash
npm run tauri build
```

The configured bundle targets are NSIS/MSI for Windows and AppImage/DEB for Linux. Build each platform on its own supported environment or use a properly configured CI runner.

## Project principles

- No ads, bundled offers, miners, or hidden installers.
- No license or authentication bypasses.
- Verify downloaded artifacts and preserve upstream licensing/terms.
- Keep frontend and system operations separated; expose narrow Tauri commands.
- Test real Minecraft functionality before marking a feature complete.
