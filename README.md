# P5R Freecam + First-Person Inspection

A [Reloaded II](https://github.com/Reloaded-Project/Reloaded-II) mod for Persona 5 Royal on Windows. Inspection puts the camera at the player's approximate eye height during field exploration. The original Freecam, paths and camera GUI remain available.

## Installation

Download the install ZIP from the [GitHub releases page](https://github.com/Z3ro-two/p5r-freecam/releases).

1. Close the game and start Reloaded II.
2. Install any missing dependencies. Allow Reloaded II to resolve missing dependencies. The direct dependencies are Persona Essentials, Reloaded.Hooks, Reloaded SigScan, OpenGFD for P5R and Riri Mod Runtime. OpenGFD also needs Riri CRI ADX and SharedScans. Riri CRI ADX needs Ryo. When installing manually, obtain these packages separately.
3. Drag `P5R-Freecam-Inspection-0.3.0.zip` onto Reloaded II, or extract its `p5rpc.freecam` folder into Reloaded II's Mods folder.
4. Enable **P5R Freecam + First-Person Inspection** in the Persona 5 Royal profile. Right-click it and select **Configure Mod**.

The package uses the original `p5rpc.freecam` ID so one mod owns the camera hooks. If you already have Freecam installed, back up its folder before replacing it. The configurator can disable inspection while leaving F4 Freecam available. Uncheck the package in the game profile to disable both modes on the next launch.

Tested with Steam build `15515071`, Reloaded II `1.31.0` and .NET 9.

On a clean Windows installation, install Persona 5 Royal through Steam and install
[Reloaded II](https://github.com/Reloaded-Project/Reloaded-II/releases). Follow its
runtime setup prompts, register `P5R.exe` and follow the steps above. Launch once
from Reloaded II. If you also want mods when launching from Steam, use Reloaded II's
ASI loader deployment for the game. Keep Windows x64 .NET 9 available. The ZIP does
not require the SDK, Rust or a compiler.

Before reinstalling Windows, back up your Persona save folder
(`%APPDATA%\SEGA\P5R\Steam`), Reloaded II's `Apps`, `Mods` and `User`
directories, its global configuration at
`%APPDATA%\Reloaded-Mod-Loader-II\ReloadedII.json`, and the release ZIP,
dependency archives and corresponding source.
Re-register the game if its install path changes. The mod settings are stored
in Reloaded II's user config folder for `p5rpc.freecam`.

## Keyboard/Controller Controls

In an explorable field, press `F5` or Xbox **View** to toggle inspection. Move the mouse or the right stick to look around. Press the toggle again or switch away from the game to restore the field camera. The default menu, map and interaction inputs also exit inspection.

In Configure Mod, choose F5–F8 or F10–F12 and set mouse sensitivity (default `0.003` rad/pixel), stick sensitivity (default `2.4` rad/s) and the radial dead zone (default `0.24`). View is the default controller toggle. Choose R3 or Disabled if View conflicts with a game or Steam Input binding. The game still receives the chosen button normally.

## Credits and license

This project is a fork of [Rirurin's P5R Freecam](https://github.com/rirurin/p5r-freecam). Rirurin wrote the original Freecam. [Z3ro-two](https://github.com/Z3ro-two) maintains this fork and its first-person inspection changes. Both modes ship together and use the same camera hooks and Reloaded II mod ID. The project is distributed under [GPL-3.0](LICENSE). Keep the license and upstream credits with redistributed copies and make the corresponding source available alongside binaries. Noto Sans is distributed under the [SIL Open Font License 1.1](OFL-NotoSans.txt).

Use `F4` to toggle freecam mode on and off.

When in freecam mode, the camera can be moved around using a controller. Left stick moves and right stick pans. To speed up or slow down camera movement, use the left and right triggers respectively.  Left/right shoulder moves the camera up and down. `-` and `+` control the speed that the game runs at.

To create a camera path, use `1` to add a camera node and `2` to start playback of the path. `8` and `9` decrease/increase the time that the path plays for.

## GUI Controls

![P5R Freecam GUI Window](assets/gui-example.png)

The GUI provides a more friendly way to setup camera paths. It displays the list of current camera nodes with options to teleport to it's location or to remove it, a menu option to add a new node and various playback controls and adjustments. Additionally, you can save camera paths to disk using the `.p5path` file extension and load existing paths from it.

## Known limitations

- Inspection is designed for field exploration. Scripted sequences that reuse the field camera may require leaving inspection manually.
- Windows reported Fail Fast on game shutdown in the tested configuration. See the [shutdown test notes](TESTING.md).
- Xbox View is also passed through to the game. Choose another binding in Reloaded II if your layout assigns an in-game action to it.

## Local test build

Use the .NET 9 SDK, Rust nightly with `rust-src` and the MSVC x64 target, and
an OpenGFD checkout at the revision declared in `p5r-freecam/Cargo.toml`.
Put its path in `env.local.yaml` using the key `opengfd-path`.
The release was built on Rust nightly `75a3786af` with the checked-in Cargo lockfile. Release builds use `CXXFLAGS=/DNDEBUG` to remove C++ assertion paths, Rust `--remap-path-prefix` to remove machine paths, and `DebugType=none` for the managed build.

Set `RELOADEDIIMODS` to a separate staging directory before running
`Build.ps1`. Copy the staged `p5rpc.freecam` directory into your test Reloaded II
installation alongside the dependencies declared in its `ModConfig.json`.

On an interactive Windows desktop, `scripts/Test-GameWindow.ps1` takes the game
PID and can send a key or relative mouse movement and capture the visible game
window. For example, `./scripts/Test-GameWindow.ps1 -GamePid 1234 -Key F5 -Screenshot inspection.png`.

See [TESTING.md](TESTING.md) for reproduction and coverage and [RESEARCH.md](RESEARCH.md) for engine notes.
