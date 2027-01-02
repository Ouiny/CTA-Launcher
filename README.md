# CTA Launcher

A launcher for the Larp, Vodka, VIctory Bogdy, Mandy and EngineHook engines, with a console-style interface for pad, keyboard and mouse. It sets the engine up, starts the game and stays one button away while you play. French, English and Spanish.

It works with five engines: Larp, as the LarpCity project publishes it for your graphics card, [Vodka](https://github.com/skuza-oss/vodka), and [VIctory Bogdy](https://git.victorybogdy.com/victory-bogdy/victory-bogdy) for AMD Radeon cards (it needs PowerShell 7), Mandy, taken from where it is already installed on the PC, and [EngineHook](https://git.gtahub.st/SavageCore/EngineHook), taken from the PC or downloaded from its releases. The launcher downloads the first three each from its own project and checks the SHA-256 that project publishes. Our own CTA Larp fork is not offered for download at the moment.

No game file and no game artwork is part of this project: you need your own copy of the game.

## Install

1. Download `Claude-Theft-Auto-Launcher.zip` from the [releases](https://github.com/Ouiny/CTA-Launcher/releases) and unpack it into a new, empty folder.
2. Start `Claude Theft Auto Launcher.exe`.
3. Give it an engine. **Install the engine** downloads Larp for your card. If you already have Larp, Vodka, VIctory Bogdy, Mandy or EngineHook on this PC, choose **I already have an engine's files**: the launcher finds it or asks for its exe, and copies its program files beside itself. Vodka is installed from **System**.
4. Choose **Pick the game's exe** and point it at your game.
5. Play.

Windows 10 or 11, with Microsoft's WebView2 runtime (part of Windows 11; on Windows 10 it comes with Edge).

The launcher checks at each start whether a newer launcher or engine exists, and installs it when you ask. A download is refused unless its SHA-256 is the one its publisher gives for it.

## What it does

### Play

- Starts the game through the engine and shows its state: time played, processor, memory, graphics card.
- F1 brings the launcher back over the game and F2 a quick menu, on a pad the home button; the game is held still meanwhile. The quick menu changes the settings the engine can take during play at once.
- After a game, a summary: length, frames per second in the open world, the card's memory at its highest, achievements earned.
- When the game stops unexpectedly, the launcher says why in plain words and prepares an archive of the logs and settings.

### Picture and performance

- Edits the engine's own settings file, the one its in-game F10 menu uses: resolution, upscaler, frame generation, ray-traced shadows, field of view, and the experimental settings. The settings the engine recommends for your PC are marked.
- **Intel XeSS** as an upscaler and as a frame generator. Its files are Intel's, so they are not shipped here: the launcher downloads Intel's XeSS SDK from Intel's GitHub when you ask (77 MB), checks it, and keeps only the three libraries and Intel's licence. The same line removes them.
- **Ultrawide interface.** On a 21:9 or 32:9 screen (3440x1440, 5120x1440, 3840x1200) the game's HUD, radar, menus and pause map are laid out across the whole screen.
- Warms up the shaders outside the game, with a progress bar, and offers it when the engine reports shaders to prepare.
- A performance counter from the start of the game: off, one line, or the whole panel.

### Your game

- **Saves.** Copies made before each start and on request; restore, export, import.
- **Captures.** F4 during the game, at each achievement if you want, and the photos of the game's photo mode, kept in a folder on your PC and shown in a gallery.
- **Achievements.** What the game unlocks is kept on the PC, listed, and announced by a card over the game. No achievement picture is part of this project; the launcher uses yours if you have them.
- **Mods.** Each mod with one switch; a start without any. A list of recommended mods, each downloaded from its author's own repository when you ask (none is carried in the launcher), installed per engine and removed file by file.
- **Keyboard.** A drawn keyboard and mouse: pick a key, choose what it does. One list for both engines.
- **Five engines.** With more than one installed, the launcher asks which one to start and takes its colours; Larp and Vodka share settings and keys, VIctory Bogdy, Mandy and EngineHook have their own settings; saves move from one engine to another from the Saves page.
- **Discord**, off by default: what you are doing, the story's percentage, your friends.

### The launcher itself

- Six colour themes, your own picture on the home screen, your own video behind the menus, motion that can be reduced.
- Its own mouse pointer, or Windows' one if you prefer (Appearance).
- A storage list: the engine, each cache, the save copies, the captures, with what can be removed.
- A guided tour at the first start, and **System, What's new** after each update.

## What was tried, and what was not

Everything here is played on one PC with an AMD card (RX 7800 XT, 3440x1440). The NVIDIA and Intel Arc builds of the engine compile and pass their tests, but we have no such card: they were never run. If the game does not start with them, **System, Engine** puts the original LarpCity back.

The XeSS and ultrawide choices appear only when the installed engine supports them: the fork's build 3 on AMD, build 4 on NVIDIA and Intel Arc.

What changed in each version: [CHANGELOG.md](CHANGELOG.md).

## Build

```
cd succes
cargo build --release
cd ../launcher
cargo build --release --locked
```

## Licence

GPL-3.0, see `LICENSE`.
