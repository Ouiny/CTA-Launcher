# Changelog

## Launcher 0.9.0 (in progress)

### Engine (CTA Larp fork, LarpCity 1.3.1)

- **AMD build only, from larp-amd 4.7.3: a benchmark.** A camera ride is recorded once while playing, then shown again by a scripted camera, at noon in clear weather, and its frames are timed. Off unless the game is started with `LARP_BENCH=1`; results go to `benchmark\results.csv` in the data folder.

### Launcher

- **Benchmark section** (with the CTA Larp fork AMD engine). Starts the game in benchmark mode; the quick menu (F2) then offers "Record a route" and "Run the benchmark". The runs are listed, the newest first, each compared with the one before.

## Launcher 0.8.0, with CTA Larp fork city-1.3.1-2

### Engine (CTA Larp fork, LarpCity 1.3.1)

- **Settings read again during play.** `settings.ini` is watched while the game runs: an option a launcher writes there takes effect the way the F10 menu changes it (`LARP_SETTINGS_WATCH=0` turns this off).
- **Frame generation.** Changing the number of generated pictures during play no longer loses the graphics card: the pictures a list on the present queue reads are kept until it has run.
- **Settings file kept up to date.** A `settings.ini` written by an earlier version gets this version's options and comments at start, each value kept; the file before stays as `settings.ini.old` (`LARP_SETTINGS_REFRESH=0` leaves it alone).
- **Photo mode.** With `LARP_PHOTO_DIR`, the frame after the game's screenshot request is kept as a PNG, without the engine's panel, and the game is told the screenshot was taken. A launcher asks for a photo itself by an event (`Local\CTA-Larp-Photo-<process id>`).
- **AMD build only, from larp-amd 4.7.3.** Sharper textures with an upscaler: the game's second texture level bias, where it puts its upscaler's, is now applied (`LARP_SECONDARY_BIAS=0` for before). The display stays on when playing with a controller alone (`LARP_KEEP_DISPLAY_ON=0`).

### Launcher

- **Live quick menu.** With the fork, the settings the engine can change during play are written at once; "Advanced options" lists every other option.
- **Frame generation.** 3x and 4x with the MVFG generator; greyed with FSR, which stops at 2x.
- **Confirmation windows** replace the double press before closing the game, deleting, restoring or updating the engine.
- **End of game summary**: length, frames per second in the open world, the graphics card's memory at its highest, achievements earned (System turns it off).
- **Unexpected stop.** The launcher says why in plain words and prepares an archive of the logs and settings (`logs\reports`).
- **Captures.** F4 during the game, at each achievement (off by default), and the photos of the game's photo mode; with the CTA Larp fork engine the engine takes them all, the game's picture alone, without its performance counter (another engine: a copy of the screen); a Captures section to see, open or delete them. Pictures are kept in `captures`, which the launcher never publishes. The Storage list shows the pictures and the prepared reports with their size, and deletes them when asked.
- **Achievement postcards.** A picture taken at an achievement gets a card drawn on it: the achievement's name, its picture when you have it, the date and the time. The big view of a picture has arrows to go through them all. The achievements can be started over (the former list is put aside).
- **No achievements with mods.** While a mod is active the game's achievements are off for the run; they come back once the mods are off, and the ones already unlocked stay.
- **Achievements.** The list's order, the nearest achievement on the Play screen, and the achievements file inside the save copies (a restore never takes one back).
- **Field of view.** The engine's four settings in Game and in the quick menu.
- **Engine.** The engine before an update is kept whole and can be put back; the saves are copied before each engine update.
- **Mods.** Each mod shows what its file says of itself: description, version, size and date.
- **Mouse.** The pointer stays free over the launcher's menus during a game.

## Launcher 0.7.0, with CTA Larp fork city-1.3.1-1

### Engine (CTA Larp fork, LarpCity 1.3.1)

- **LarpCity 1.3.1** merged into the three builds (NVIDIA, AMD, Intel Arc). The first start after the update translates the shaders again, once.
- **Achievements kept on the PC** (`LARP_ACHIEVEMENTS=1`, set by the launcher's Achievements section). The game only reports what it unlocks when told it is online; the engine tells it so while the network stays blocked, reads which achievement and how far from the request the game prepares, and writes it to `achievements.txt` beside the saves. No token is given and nothing leaves the PC.

### Launcher

- **Achievements.** A section with the option, the game's 55 achievements (ticked once unlocked, a bar while in progress, greyed while locked) and an animated card over the game at each unlock, in a window of its own that takes neither the keyboard nor the mouse. The launcher ships no achievement picture: it uses yours when you point it at a folder of them (`1.png` to `55.png`), cut square and kept in `larp\achievements`.
- **Saves.** A section to see the game's saves, copy them, and restore, delete, export or import a copy; a copy is made before each start (the last 5 kept by default).
- **Mods.** A section that lists the engine's mods, turns each on or off, opens their folder, and starts without any.
- **In game.** F1 shows the launcher and F2 the quick menu over the game; the game is held still while either is open (System turns this off). The mouse pointer is freed and shown over the menus. The quick menu shows the time played, the engine, frames per second and card memory from the last log lines, and has a settings page: what applies at once, and what is written when the game ends.
- **Recommended settings.** What the engine recommends for this PC (`larp recommend`), offered once on the home screen and marked in the lists.
- **Performance panel from the start** (Picture): off, one line, or the whole panel; F9 still toggles it in game.
- **Play screen and System.** Time played, processor, memory and graphics card with its memory on the Play screen; the PC's details and a storage list in System (the engine, each cache, what updates and backups left, with what can be removed).
- **Appearance.** Six colour themes, an opening animation (skippable, can be turned off), your own video behind the menus, and motion that can be reduced or turned off.
- **First start.** A guided tour of the launcher, shown once and replayed from System, then a first-setup window (the game's folder, the engine).
- **What only our fork offers** stays visible, greyed, with another engine.
- A Windows notification when a warm-up ends. Ultrawide output sizes offered (3440x1440, 5120x1440, 3840x1200). An attempt at fixing the pad not driving the launcher when it starts (the cause was not found).

### Known limits

- Achievements were tried on one PC (AMD card): one achievement unlocked and four in progress were recorded with the right names. That the game's number is the place in the list rests on those five. The NVIDIA and Intel Arc builds were compiled, not run: we have no such card.
- Telling the game it is online is a trial: turn the option off if the game behaves differently.
- The card over the game does not show over a game in exclusive full screen.
- The pause holds the game's process still. A long pause, or closing the launcher while the game is held, was not tried at length; System turns the pause off.
- The quick menu's engine settings apply at the next start of the game, not at once.
- The background video and the storage clean-up were tried on one PC.

## Launcher 0.6.0, with CTA Larp fork city-1.3.0-2

### Engine (CTA Larp fork, LarpCity 1.3.0)

- **Frame generation works (AMD build); it is broken in the original LarpCity.** There, with the card at 100%, the generated frame and the game's own frame were ready at the same moment and Windows dropped one of each pair. Presents now go through a queue of their own and each frame is shown once the card has really made the generated one. Measured with PresentMon on an RX 7800 XT at 100%, game at 36 to 40 fps: 40 to 53 frames displayed a second of 70 to 83 sent before, 66 to 85 of 68 to 87 after. `LARP_PRESENT_QUEUE=0` puts the old path back. Not in the NVIDIA build; in the Intel Arc build it is off unless `LARP_PRESENT_QUEUE=1`, and was never tried there.
- **Shader warm-up outside the game** (`larp warm`): only in this fork, the original LarpCity has none.
- **Controller.** While another window is in front (the launcher's menu over the game), the game no longer reads the pad. `LARP_PAD_BACKGROUND=1` gives the old behaviour.

### Launcher

- **One engine to choose.** System, Engine now shows CTA Larp fork (the build for your card is picked for you, over the LarpCity release it starts from, installed first) and the original LarpCity as a fallback. A warning is shown for Intel Arc, where our build was never tried.
- **Home button in game.** On the launcher's screen shown over a running game, the last line closes the game (asked twice) instead of offering to quit the launcher.
- **What's new.** A window on the Play screen shows this list at the first start of each version; it opens again from the Play screen's What's new line and from System. The current version is written under the name on the Play screen.
- **Picture settings.** Each value shows what it costs in frames per second and in card memory, as measured on an RX 7800 XT, and what "default" stands for.
- **Memory.** The card's and the PC's memory used by the last session, read from its log.
- **Downloads** are checked against the published SHA-256 and given up when they stall.
- **Card without ray tracing.** When the engine refuses to start on such a card (its exit code 78), the launcher says so instead of showing a bare code.
- **Messages in your language.** The launcher's error messages follow the chosen language (English and Spanish; they were French only).
- The page's tests are in the repository: `node launcher/tests-page/run.js`.
- The engine's finished version is found behind its test versions; our build only goes over the engine it was made from; the last sessions' logs are kept.

### Known limits

- The frame generation change was tried on one AMD card (RX 7800 XT) in one session of a few minutes. A resolution change in game and a long session were not tried.
- The NVIDIA and Intel Arc builds of the fork were compiled, not run: we have no such card.
