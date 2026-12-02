# P5R First-Person Inspection

Look around Persona 5 Royal's explorable areas from Joker's eye level, then switch back to the regular camera. Mouse and Xbox controller support are included, along with the original Freecam, camera paths, and its separate GUI.

## Controls

| Action | Default |
| --- | --- |
| Toggle first-person inspection | F5 or Xbox View |
| Look around | Mouse or right stick |
| Toggle original Freecam | F4 |

Press the inspection toggle again to restore the normal camera. Switching away from the game also exits inspection. In Reloaded II, right-click the mod and select **Configure Mod** to change the bindings, look sensitivity, and stick dead zone, or disable inspection while keeping Freecam.

## Install

1. Install [Reloaded II](https://github.com/Reloaded-Project/Reloaded-II/releases) and .NET 9 x64 on Windows, then add Persona 5 Royal (`P5R.exe`) to Reloaded II.
2. Download `P5R-First-Person-Inspection-<version>.zip` from [Releases](https://github.com/Z3ro-two/p5r-first-person-inspection/releases). Drag it into Reloaded II or extract the `p5rpc.freecam` folder into its Mods directory.
3. Enable **P5R First-Person Inspection** in the Persona 5 Royal profile and launch the game. If you already use the original Freecam, replace its package with this fork. Both use the same mod ID.

The mod requires Persona Essentials, Reloaded.Hooks, Reloaded SigScan, OpenGFD for P5R, and Riri Mod Runtime. Let Reloaded II resolve missing dependencies, including OpenGFD's transitive dependencies.

## Known issues

- Windows can show a **Fail Fast** error when exiting the game. The cause is still under investigation.
- Some scripted scenes reuse the exploration camera. Toggle inspection off if a scene stays in first person.
- The game can also receive Xbox View. Select another toggle or disable the controller toggle if View conflicts with your layout.

## Credits and license

P5R First-Person Inspection is an independent project based on [P5R Freecam by Rirurin](https://github.com/rirurin/p5r-freecam), who developed the original Freecam and camera tools.

The first-person inspection functionality was developed under the direction of Z3ro-two using OpenAI Codex and ChatGPT.

The original Git history, authorship, and GPL-3.0 license are preserved.

The mod is licensed under [GPL-3.0](LICENSE). The bundled Noto Sans font uses the [SIL Open Font License 1.1](OFL-NotoSans.txt).

[Changelog](CHANGELOG.md) · [Technical notes and build instructions](RESEARCH.md) · [Testing](TESTING.md)
