# CTA Launcher

A launcher for the [Larp](https://github.com/iceboerg00/larp-amd) engine, with a console-style interface for pad, keyboard and mouse. French, English and Spanish.

No game file and no game artwork is part of this project: you need your own copy of the game.

## Install

1. Download `Claude-Theft-Auto-Launcher.zip` from the [releases](https://github.com/Ouiny/CTA-Launcher/releases) and unpack it into a new, empty folder.
2. Start `Claude Theft Auto Launcher.exe`.
3. On the home screen, choose **Install the engine**: the launcher downloads the engine beside itself (about 130 MB). It takes the CTA Larp fork in the build made for your graphics card (NVIDIA, AMD or Intel Arc) and first installs the LarpCity release it starts from, so there is nothing to install beforehand.
4. Choose **Pick the game's exe** and point it at your game.
5. Play.

Windows 10 or 11, with Microsoft's WebView2 runtime (part of Windows 11; on Windows 10 it comes with Edge).

## What it does

- Starts the game through Larp and shows its state; a pad's home button brings the launcher or a quick menu back over the game.
- Edits Larp's own settings file (the one the in-game F10 menu uses): picture, performance, ray-traced shadows, and the experimental settings.
- Keeps the engine up to date, from official Larp or from [our fork](https://github.com/Ouiny/CTA-Engine), which adds a shader warm-up that runs with no game running.
- Warms up the shaders with a progress bar, and offers it when the engine reports shaders to prepare.
- Your own picture on the home screen (System, Home picture).
- Keyboard section: Larp's `bindings.ini` shown and changed by pressing the key.
- Checks at each start whether a newer launcher exists and installs it on request.
- Drawn keyboard and mouse in the Keyboard section: pick a key, choose what it does.
- One engine to choose, the CTA Larp fork, taken in the build for the graphics card; the original LarpCity stays available as a fallback. The Intel Arc build was never tried on an Arc card.
- Saves: copies of the game's saves, made before each start and on request, restored, exported and imported.
- Mods: the engine's mods listed and turned on or off.
- Achievements (with our fork): what the game unlocks is kept on the PC, listed, and announced by a card over the game. No achievement picture is part of this project; the launcher uses yours.
- In game: F1 for the launcher, F2 for the quick menu, the game paused meanwhile.
- Intel XeSS (AMD build of our fork for now): its files are downloaded from Intel on request, never shipped here. The game's interface across a 21:9 screen (same build).
- Colour themes, your own background video, a guided tour at the first start.
- What changed in each version: [CHANGELOG.md](CHANGELOG.md), and **System, What's new** in the launcher.

## Build

```
cd launcher
cargo build --release --locked
```

## Licence

GPL-3.0, see `LICENSE`.
