<h1 align="center">Vortex Mod Manager - Game Mod Deployment Tool on Windows 10/11</h1>

<p align="center"><i>Vortex Mod Manager installs, orders, and deploys mods for dozens of supported games on Windows 10/11. This page documents requirements, configuration paths, deployment modes, shortcuts, CLI flags, and fixes for common Windows issues faced by modders and power users.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-f59e0b?style=flat&labelColor=24292e" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Vortex Mod Manager on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://santiagokumar1996.github.io/vortex-mod-manager/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#deployment-mode-comparison">Deployment Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Vortex Mod Manager is a game-agnostic mod installer and load-order manager. It writes mods into a staging folder and deploys them with links or copies, keeping the vanilla game directory recoverable at all times.

### What It Does

Vortex resolves file-level conflicts between mods through per-file rules, sorts plugin and mod load orders with built-in conflict and dependency checks, and pushes the resulting deployment into the game directory. Undeploy reverses every change without re-downloading the game.

### Who It Is For

Modders running multiple games from a single tool, admins who need reproducible mod profiles, and power users who want scriptable deployment via the `vortex.exe` CLI. Each managed game keeps an independent mod list, profile, and plugin load order.

### What Ships in the Build

The installer bundles the app, the mod staging tool, and a per-game extension set. Additional game support is added at runtime through the Extensions panel, so the base build stays small while still covering the games you actually launch.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit (build 1809) | Windows 11 23H2 or later |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz |
| RAM | 4 GB | 8 GB or more for large mod lists |
| GPU or display | 1280x720, DX11-class adapter | 1920x1080, DX12-class adapter |
| Storage | 1 GB for app data plus mod archive space | SSD with 20 GB+ free for staging and downloads |
| Accounts | Anonymous local use | Nexus Mods account for one-click downloads |

## Key Features

* **Conflict resolution**, maps every file clash between mods into a rule editor that lets you pick the winner per file.
* **Profile management**, stores separate mod lists and plugin orders per game and switches them without a reinstall.
* **Deployment modes**, links or hardlinks staged mods into the game directory and undeploys cleanly on demand.
* **Plugin load ordering**, sorts ESM/ESP/ESL plugins with LOOT metadata and surfaces dependency errors before launch.
* **Collection import**, installs a curated mod set with locked versions and a known-good load order.
* **Extension system**, installs or updates per-game support from within the app without a full rebuild.
* **Download manager**, queues archives from Nexus Mods, tracks versions, and re-prompts on updates.

## Configuration

| Path | Purpose |
|---|---|
| `%APPDATA%\Vortex` | Main application config, `settings.json`, `vortex.log` |
| `%APPDATA%\Vortex\plugins` | Downloaded and built game extension files |
| `%APPDATA%\Vortex\state` | Per-game state, profile metadata, plugin load orders |
| `%LOCALAPPDATA%\Vortex\logs` | Rolling log files used for troubleshooting |
| `%PROGRAMDATA%\Vortex` | Shared machine-level data, staged mod directories |
| `%USERPROFILE%\Downloads\Vortex` | Default landing zone for downloaded mod archives |

| Setting | Default | Notes |
|---|---|---|
| Deployment method | Hardlink | Switch to Copy for games on another drive or with antivirus locks |
| Auto-deploy on mod install | On | Disable to batch mod changes before deploying |
| Update channel | Stable | Opt into Beta for new game extensions and features |
| Log level | Info | Raise to Debug only when filing an issue |
| Telemetry | Off | Enable to share anonymous usage stats |
| Start with Windows | Off | Adds a tray entry for background update checks |
| Plugin sorting source | LOOT | Manual mode skips auto-sort for curated lists |

## Deployment Mode Comparison

| Mode | Disk overhead per mod | Deploy speed (large list) | Cross-drive support | When to pick |
|---|---|---|---|---|
| Hardlink | ~0 bytes | Fast, seconds | No | Default for staging and game on same volume |
| Symlink | ~0 bytes | Fast, seconds | Yes, with Developer Mode | Advanced setups on supported Windows builds |
| Copy | Full archive size | Slow, minutes | Yes | Antivirus or filesystem blocks links |
| Move | Minimal during operation | Moderate | Yes | Single-mod testing and rollback scenarios |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Open command palette | `Ctrl+K` |
| Quick search mods | `Ctrl+F` |
| Deploy current profile | `Ctrl+Shift+D` |
| Undeploy current profile | `Ctrl+Shift+U` |
| Toggle sidebar | `Ctrl+B` |
| Open settings | `Ctrl+,` |
| Launch game | `Ctrl+Enter` |
| Copy selected mod name | `Ctrl+C` |
| Toggle log panel | `Ctrl+L` |
| Quit to tray | `Alt+F4` |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--profile` | profile name | Select the profile used for the current session |
| `--game` | game id | Target a specific game without opening the picker |
| `--deploy` | none | Deploy the active profile and exit |
| `--undeploy` | none | Remove all deployed files for the active profile |
| `--download` | URL | Queue a mod archive from a Nexus or direct URL |
| `--install` | file path | Import a downloaded archive into staging |
| `--headless` | none | Run without UI, useful for scheduled jobs |
| `--log-level` | `info`, `debug`, `trace` | Override the configured log verbosity |

```bash
vortex.exe --game skyrimse --profile "Heavy Load" --deploy --log-level debug
```

| Exit Code | Meaning |
|---|---|
| 0 | Success, action completed |
| 1 | General failure, see `vortex.log` |
| 2 | Invalid arguments or unknown game id |
| 3 | Deployment blocked by locked file or missing volume |
| 4 | Network or download failure |

## Troubleshooting

### Deploy fails with "file in use"

Deployment aborts because a game or antivirus process holds a handle on a file Vortex is trying to link.

1. Close the target game and any launcher overlays (Steam, Epic, Discord).
2. Pause real-time scanning for the game directory in your antivirus or add a folder exclusion.
3. Re-run the deploy from the profile menu or `--deploy` flag.
4. If it repeats on a specific file, switch deployment mode to Copy for that game.

### Mods show as installed but do not appear in game

The archive imported but plugin files were not enabled, or the profile points to the wrong plugin list.

1. Open the Plugins tab and confirm the mod's `.esp`/`.esl` files are enabled.
2. Check the Load Order tab for a red dependency error and resolve it before launching.
3. Verify the profile in use matches the profile you deployed.
4. Deploy again from the toolbar to force a re-link.

### Game extension fails to install or update

The extension download stalls or throws a hash mismatch, usually after a version bump.

1. Open the Extensions panel, remove the affected game extension.
2. Clear `%APPDATA%\Vortex\plugins` of leftover files for that game.
3. Set Update channel to Stable and reinstall the extension.
4. Confirm your account is authenticated if the extension requires it.

### App starts headless or with a blank window

The UI launches but fails to render, often after a profile switch or a crash recovery.

1. Quit any running `vortex.exe` from Task Manager.
2. Delete `%APPDATA%\Vortex\state.json` only if instructed, otherwise back it up first.
3. Launch with `--log-level debug` and read `%LOCALAPPDATA%\Vortex\logs\vortex.log`.
4. Reinstall from the official installer if the corrupt state persists.

## FAQ

### Can I run two profiles of the same game at once?

No. One game directory maps to one deployed profile at a time, so switch profiles and deploy between sessions.

### Does Vortex work with games installed outside Steam?

Yes, if the game has an extension that supports non-Steam paths, add the game directory manually and Vortex deploys to that location.

### What happens to my mods if I uninstall Vortex?

The game directory returns to a vanilla state if you undeploy first. Undeployed mod archives remain in the staging folder until you delete it.

## Notes

Vortex is distributed by Nexus Mods. Game names, Nexus Mods, and third-party titles mentioned here are trademarks of their respective owners. Refer to the official Vortex documentation for changes between releases.