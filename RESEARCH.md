# Engine research

## Windows and Reloaded II

Development uses Persona 5 Royal Steam build 15515071 (App ID 1687950) and
Reloaded II 1.31.0. The installed game launched through Steam and loaded its
existing ASI bootstrapper, ReShade and Luma. The test game uses a separate
executable and portable Reloaded II with a junction to the original CPK assets.
It still resolves the user's Steam saves. Earlier slot loads changed SYSTEM.DAT
while DATA.DAT kept its original hash.

The managed Freecam loader and native camera code share a package. A single
package retains ownership of the original hooks and GUI. The upstream update
registration is omitted so it cannot direct Reloaded II to replace this build
with the upstream binary.

## Camera

- The original signature for `TITLE_RES_PROC_LOOP` creates the Freecam task.
  Inspection creates a separate GFD update task at priority 0.
- `field camera CTRL` contains the target node and the camera-lock flag
  already used by Freecam. Inspection uses the node's world translation and
  an offset of 160 engine units. It checks the identities of the field camera,
  target node and scene camera each frame.
- Writing the scene view without the field lock changed object culling while
  the rendered view stayed in third person. A late task alone gave the same
  result. A late write combined with the field-camera lock produced the expected view.
- The `battle` task blocks inspection. Camera changes, pre-existing field
  locks and loss of focus also constrain activation. There is no general
  cut-scene detector for scripted sequences that reuse the field camera.
- On the tested Steam build the original platform-global signature was missing.
  Focus on the observed `P5R` window class is the keyboard fallback.
  Several legacy field and event signatures also failed to match.
- OpenGFD main moved to glam 0.32 while the 0.2.0 tag lacked the graphics
  interface used here. Revision `281bd83fdd0a4272c9f94d9d02d56f3f70724a5d`
  provides the interface with compatible glam types. Generated C# also
  required matching pointer representations and System.IO.Hashing.

## Input

Mouse displacement is sampled relative to the center of the game client and
scaled per pixel. This preserves Windows pointer scaling and acceleration.
The cursor returns to its starting position on a normal exit while the game
still has focus. No new Raw Input registration is needed.

XInput provides the right-stick axes and button masks. The stick uses a radial
dead zone and a quadratic response with a time-scaled angular velocity.
Disconnected slots are probed periodically. Mouse and stick input coexist.
[XInput programming guidance](https://learn.microsoft.com/en-us/windows/win32/xinput/getting-started-with-xinput)

View maps to XInput BACK. The user verified that View is free in the target
setup, so it is the default. Other layouts or contexts may bind it to Thieves
Guild or network activity. R3 and Disabled are alternatives. The game still
receives the chosen button. A physical View press was not reproduced in the automated tests.
[XInput button definitions](https://learn.microsoft.com/en-us/windows/win32/api/xinput/ns-xinput-xinput_gamepad) · [Reported P5R View behavior](https://www.reddit.com/r/Persona5/comments/1dp6rks/)

## Shutdown investigation and dependency audit

Freecam's GUI used fallible Win32 destruction and could panic if the window
had already been destroyed. The fork treats destruction as best-effort,
stops rendering once close is requested, and releases its renderer and GUI
contexts in dependency order. A patched run still showed a process-level
Fail Fast after Reloaded II's ExitProcess log message. That message alone
does not identify the faulting module. See TESTING.md for the comparison.

This is a fork of Rirurin's Freecam. Its C# entry point initializes a native
Rust DLL. Inspection and Freecam share the camera task and field-camera lock.
One package retains the original p5rpc.freecam ID so the two camera modes
cannot install separate copies of the same hooks or compete for restoration.

The direct Reloaded II manifest retains Persona Essentials, Reloaded Hooks,
SigScan, OpenGFD and Riri Mod Runtime. OpenGFD uses SharedScans directly and brings in Ryo through Riri CRI ADX. The C# build
ships its NuGet runtime assemblies including System.IO.Hashing, as used by
the generated bindings. The separate OpenGFD checkout is a build input.

## Building from source

Use the .NET 9 SDK, Rust nightly with `rust-src` and the MSVC x64 target, and
an OpenGFD checkout at the revision declared in `p5r-freecam/Cargo.toml`.
Put its path in `env.local.yaml` using the key `opengfd-path`.
The release was built on Rust nightly `75a3786af` with the checked-in Cargo lockfile. Release builds use `CXXFLAGS=/DNDEBUG` to remove C++ assertion paths, Rust `--remap-path-prefix` to remove machine paths, and `DebugType=none` for the managed build.

Set `RELOADEDIIMODS` to a separate staging directory before running
`Build.ps1`. Copy the staged `p5rpc.freecam` directory into your test Reloaded II
installation alongside the dependencies declared in its `ModConfig.json`.
