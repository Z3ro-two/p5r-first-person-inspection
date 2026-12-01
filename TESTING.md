# Testing

## Reproduce locally

Use the isolated game and Reloaded II profile with the dependencies enabled.
Read Reloaded II's game-process log under
`%APPDATA%/Reloaded-Mod-Loader-II/Logs`. Select the log ending in `~ P5R.txt`.
A launcher or crashpad log does not establish that the game loaded the mod.

```powershell
./scripts/Test-GameWindow.ps1 -GamePid 1234 -Key F5 -Screenshot before.png
./scripts/Test-GameWindow.ps1 -GamePid 1234 -MouseX 350 -MouseY -105 -Screenshot look.png
./scripts/Test-GameWindow.ps1 -GamePid 1234 -Key F5 -Screenshot restored.png
cargo +nightly test -p p5r-freecam --lib inspection::tests
```

Replace `1234` with the test game's PID. The script checks the game HWND and
its owner, sends scan-code input through SendInput, and captures the visible
window. The desktop needs to be interactive and overlays can appear in the
capture. ReShade's Print Screen is an alternative if it is already installed
in the test game.

## Confirmed on Steam build 15515071

| Test | Result |
| --- | --- |
| Original Freecam baseline | Managed and native assemblies built. F4 enabled and disabled Freecam in the title/field test runs. |
| Original NumPad prototype | User confirmed the mode manually. Prior scripted tests captured view changes and restored third person on repeated toggles and after minimizing. |
| Mouse inspection | F5, two-axis relative mouse input, restored third person and Tab cancellation verified in the Disposal Line safe room. See `.lab/input-mouse-look.png` and `.lab/input-restored.png`. |
| Stick response | Unit tests cover idle drift, a diagonal outside the radial dead zone, normalization and invalid sensitivity. Windows detected an Xbox Wireless Controller in XInput slot 0. |
| Reloaded II package | Extracted the release ZIP into the portable loader's Mods directory. The loader logged version 0.3.0's display name and started the Freecam task. F4 enabled and disabled original Freecam in the loaded field. |
| Configuration | The release loaded a UTF-8 BOM config with F6 at startup. A malformed edit left F6 active and the game responsive. Replacing it with valid JSON restored F5 without restarting. |
| Map and location transitions | Opening the map with M exited inspection. Fast travel moved from Disposal Line to Export Line. Space exited inspection before the companion dialogue and the door transition, which completed in third person. See `.lab/package-dialogue.png` and `.lab/package-transition.png`. |
| Main Reloaded II | The main launcher displayed the 0.3.0 mod row. Its checkbox was tested in both states and left enabled. The installed configurator reported View as the default. |
| Steam restart | Steam launched the installed game and loaded the mod. The first exit attempt hit a Fail Fast dialog. After the process ended and the dialog was dismissed, a new Steam launch loaded the mod again. F5, mouse look and return to the stock camera were tested in the new process. A clean exit without the dialog was not established. |

## Remaining coverage

The user manually confirmed first-person activation and restoration, F5,
mouse look and Xbox right-stick look. The user also tested the physical View toggle successfully and confirmed the button is free
in the target setup. Verify mixed input and
controller hot-plug separately. Test several battles and
scripted cut-scenes, especially those that reuse the field camera. The
automated run reached the Export Line patrol area but did not enter a battle.
The short door dialogue is the only scripted sequence verified this time. Test the
mouse in windowed and high-DPI configurations. The prototype was tested in
the current Steam build only. Earlier test launches had legacy signature
misses and one required a higher loader timeout in the test profile.

The test game can read the original slot. Use a disposable save when
available. Loading the original slot updated the game's SYSTEM.DAT in
earlier tests. The DATA.DAT hash matched the pre-test snapshot.

## Pre-release shutdown follow-up

The patched build loaded the camera task in the portable Reloaded II profile.
Closing the test game window reproduced Windows Fail Fast after the loader
logged ExitProcess. With the Freecam mod disabled, the same close command
removed the game window and left the process alive with another window
titled after the executable. That comparison did not identify an exception
code or faulting module. Clean shutdown remains unverified, so this release
is marked as a pre-release.
