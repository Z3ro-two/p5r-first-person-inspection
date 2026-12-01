# Recent Changes

## 0.3.1

- Renamed the mod to P5R First-Person Inspection and updated the Reloaded II author and project link.
- Simplified the player guide and moved build instructions to the technical documentation.
- Kept the original Freecam credits and the existing mod ID. The known shutdown issue still applies.

## 0.3.0

- Hardened Freecam GUI teardown when its window is already closing.
- Removed redundant direct declarations for Ryo and SharedScans. OpenGFD still brings them in through Riri CRI ADX.

- Made Xbox View the default inspection toggle. R3 remains selectable.

- Added first-person field inspection alongside the original F4 Freecam.
- Replaced the prototype's NumPad look controls with a mouse and XInput right stick.
- Added Reloaded II settings for toggles, sensitivities and stick dead zone.
- Added camera and input restoration on exit, focus loss and supported menu openings.
- Prepared an installable package with the existing Freecam ID and without the upstream binary update registration.
- Updated build compatibility for the pinned OpenGFD revision and managed interop code.

## 0.2.0

- Added a GUI interface in a separate window to interface with the freecam.
Useful for viewing the freecam's current settings and includes extra functionality such as playback
scrubbing for the camera path
- Added the option to adjust the camera's FOV
- Added freecam support for the title screen
- Internal code refactoring

## 0.1.0

Initial Release
