# Changelog

## Launcher 1.1.0 (beta)

**Beta.** The stable version stays 1.0.6. Offered by the launcher's update only when "Launcher beta versions" is on in the settings.

### Multiplayer

- **Tried with several players.** Creating a session from the launcher, joining it and playing together works, on our relay and on a group's own server. Known and not fixed: traffic and pedestrians are not the same for every player, and the host's game stopped twice (a guest boarding as a passenger; a guest's lethal hit on a pedestrian). The mod the launcher installs is unchanged since 1.0.6.
- **EngineHook takes the sessions' mod too**, like Larp, Vodka and VIctory Bogdy.
- **Your name for the sessions** is asked before the first one when Discord is off, and can be changed in the tab.

### Engines

- **EngineHook, a fifth engine.** Found on the PC or downloaded from its author's releases, with its options in Settings, its keys, its saves among the others' (and its own copies listed, put back or exported), its sizes in Storage, its preparation, the achievements, the game's photos, its data mods switched from the Mods page, and its own benchmark started from its card. Not tried: the download and the update themselves, putting one of its save copies back.
- **Each engine's release notes**, from its card: what was published since the version installed. Larp and Mandy publish notes; the others say they have none.
- **Each engine's own logo** on its card and on the engine chip, read on the PC from the icon of its installed program. None is shipped with the launcher; an engine without one keeps its name alone.

### Benchmark

- **VIrage 1.1.2**, its headless package downloaded from its author's release and checked file by file. Three tracks: downtown short (about 3 min), the full reference (about 25 min), a quick one. The short ones fly an unmeasured first lap. VIrage's own verifier is run on each result, and its reservations (PC busy, game settings not read) are shown beside the figures. Run for real on Vodka, VIctory Bogdy and Mandy. Not available with Larp or EngineHook.

### Launcher

- **One logo** (the numeral cut on the slant) in the top bar, the guide, the window and the exe's own icon.
- **Release notes redrawn** as cards by theme.
- **A shortcut** to the launcher on the Desktop and in the Start menu, made from the settings.
- **A test menu** of ours in the Mods page (vehicles, moving around), put on the engines when turned on. It reuses code of Mandy's trainer (GPL-3) and ViceHook (MIT): see `trainer/CREDITS.txt`.

## Launcher 1.0.6 (beta)

**Beta.** Multiplayer was still only tried by one player. The stable version stays 1.0.4.

- **Menyoo Online is installed from the Multiplayer tab.** The tab now shows as soon as Larp, Vodka or VIctory Bogdy is installed. Without the mod, a card installs it on the chosen engine: the launcher downloads its own build (a modified [Menyoo DX12](https://github.com/joeplenty/menyoo-dx12) 4.3.2 by joeplenty, MIT, from the 1.0.5 beta's page), checks the archive and the DLL against the SHA-256 it names, and records it so the Mods page can turn it off or remove it. With the author's own build there, creating is shown unavailable with an update button (his file is kept beside as `MenyooDX12.dll.before`); joining stays possible. The author's own archive is not downloaded: Windows Defender removed it as it landed on the PC it was tried on. Not tried: a real download from the card, an install on a PC without the mod.
- **"Launcher beta versions" in the settings** (off by default): the launcher's update then offers the pre-releases too. A launcher on 1.0.5 beta does not have it and is updated by hand once.
- **The first session created always starts from a copy of the solo save.** A new story's opening scenes with a session on stopped the game (Vodka, once). Tried after: a 145 s session on the copy, no crash, solo saves back identical.

## Launcher 1.0.5 (beta)

**Beta.** Multiplayer was only tried by one player: creating a session, seeing it listed, joining the group's server. Never with two players together. The stable version stays 1.0.4; this one is not offered by the launcher's own update.

- **Multiplayer tab** (shown once Menyoo Online is on Larp, Vodka or VIctory Bogdy): cards to create a session (story for 2 or 4, free roam) and one card per session of the group, as the group's own relay lists them, refreshed every 3 seconds. The group's server address is kept once (copied, then "save the group's server"). Creating a session from the launcher and being listed need the group's own build of Menyoo Online; joining by code or the group's server works with the official one.
- **Sessions have saves of their own.** A start that creates or joins a session runs on a separate set of saves per engine (one for sessions created, one for sessions joined): the solo saves are renamed aside and put back after the game, also after a crash or a killed launcher. The first session created starts from a copy of the solo save. Seen once on Vodka, crash included: the solo saves came back identical. A session opened from the mod's own menu in game is not covered.
- **The creator's mods that change the game are asked of the guests** (menus, Homestead, Modmee, No Honor, Vicky Love, Mandy Love; never DriveHUD, Spotify Radio or the loaders). The card says what is missing and nothing starts without it.
- **A group password**, typed once, kept encrypted outside the settings, sent when joining and set on the sessions created. Limits read in the mod's code: the relay itself cannot be protected, and a room's password does not stop a direct connection to a host whose address is known.
- **Discord**: invite a friend to the running session, ask to join a friend's. Not tried against Discord itself.
- **The player's session card** while the game runs (who is in, the code and its copy, plain words for the mod's errors), and a card for Mandy's own online.
- Over Mandy the launcher's keys are F9 and F11 (F1 and F4 are its menu and trainer); a game in an online session is not held behind the launcher. DriveHUD's releases are asked at its new address.

## Launcher 1.0.4

- **Vodka on a PC without Larp: the resolution can be set.** Vodka does not keep its resolution in its own settings: its launcher passes it at each start. Ours read it from Larp's settings, so with Vodka alone the option was not listed and nothing was passed: the game stayed at its default size (4K as Series X). The launcher now keeps these options itself when Larp is not there: resolution, ultrawide interface, game language, HDR paper white, weather fix. An imported Vodka brings the resolution its own launcher was set to. Already imported: choose the resolution once in the settings. Tested on made-up folders, not on a PC with Vodka alone.
- **Larp on a PC without Vodka: the window mode can be set.** The same gap the other way: Larp takes its window mode at its start and ours read it from Vodka's settings. Kept by the launcher when Vodka is not there. Mandy and VIctory Bogdy keep their resolution in their own settings and were not concerned.
- **Vodka's vendor files (DLSS, FSR, Streamline) that came with an import are no longer shown as missing.** They counted as there only when every file, licence texts included, was exactly the one of the list; the ones Vodka's own launcher puts come without those texts. The engine loaded them all the same.
- **Vodka's vendor files are offered.** The ones the PC's graphics card needs and Vodka's folder lacks are offered in one question naming them, their source and their size, after an install or an import, and once before a game on Vodka ("Play without" starts the game). They are then downloaded one after the other, each checked as before. Not tried on an NVIDIA PC.

## Launcher 1.0.3

- **In-game menu with mods: the mouse no longer stutters.** With a mod loader that listens to the mouse (VISE), opening the launcher's menu during a game froze the whole game, and Windows then waited on it at every mouse move: the pointer crawled until the game was closed. The game is now held still thread by thread, the ones that answer Windows left running. Tried in a game on Vodka (pointer smooth, game paused); not tried on the other engines.
- **Controls: the keyboard is drawn again with Vodka chosen.** A key bound to a control only Larp has stopped the whole drawing (since 1.0.0).
- **Controller test: the drawing is an Xbox pad or a DualSense**, following the pad that is plugged in (without a pad, the button signs chosen for the game). Sticks, triggers and buttons light up on it as before. Seen as a rendered picture, not in a game session.
- **Home: "To update" speaks of the chosen engine only**, not of another engine that has a newer version.
- **Mandy: the update to 2.2.4 goes through.** Its archive came with a folder the launcher did not know, and the whole archive was refused ("Archive illisible"). What it does not know is now left out, as Mandy's own launcher does. The programs of its second engine ("Native") are put in their place; choosing it from the launcher is not offered yet.
- **Mandy: the mods' files follow an update** (the loader, its plugins, its scripts), not only the `mods` folder.
- **Vodka: its source is closed** (its repository has been blocked since 22/12/2026). The launcher says so instead of "no version published". A Vodka already on the PC can still be imported; 0.8.1 is its last version.

## Launcher 1.0.2

- **Importing an engine: the shader cache is always copied.** The import decided whether to copy the cache from a size it had counted in a quarter of a second; on a disk slow to answer that count could read nothing, and the whole cache was left behind, so the engine compiled everything again. It now goes by what the folder holds. A second look at the same engine replaces the first instead of staying beside it.
- **The console comes with the import.** Series S or Series X is read from the engine's own launcher (Vodka, Mandy) and set in ours.
- **Imported Vodka shaders are shown as ready** instead of "to prepare", when both its shader folders came.
- **A log of each import**, `logs\launcher\import.log`: what was found, what was asked, what was brought, and the file counts on both sides.
- **Mods: a newer VISE is offered.** The update of a mod already brought the newer VISE with it, but nothing offered it while the mod itself had no newer version. A mod that uses VISE now offers its update when VISE is behind, names it beside the version, and says it once done. Your own VISE settings (`vise.ini`) are kept; a VISE you installed yourself is never touched. Tried with the real packages of VISE 1.1.0 and Modmee 0.43.4 in a trial folder, not in a game.

## Launcher 1.0.1

- **Importing Vodka or Larp: the shader cache comes whole.** The import copied the engine's shader cache only when it was under 1 GB, and skipped every folder the launcher already had (`shaders`, `pipelines`), so most of the time nothing came and the engine compiled everything again. It is now copied whatever its size, added to what the launcher already holds, none of the launcher's own files replaced. A large cache takes some minutes. Tested on made-up folders, not yet on a real import.

## Launcher 1.0.0

- **A new interface.** Six pages (Play, Engines, Mods, Settings, My game, Tools) in place of the former tabs, all of it usable with a controller: L1/R1 change page, L2/R2 change section (the engine on Play), Square opens the quick settings, Triangle the actions, Share the friends. One row style for every setting, six settings groups with a search, a mark on what was changed and what only some engines have. Menus close as they open, in reverse. Used on a real install with a controller.
- **Mandy, a fourth engine.** Mandy (leonida) is taken from where it already is on the PC, or from a folder you name; its settings, saves, achievements and captures are in the same pages as the other engines. Seen on a real install: the import, several runs, a 26-minute run with mods.
- **Recommended mods.** A list in Mods: each mod is downloaded from its author's own repository when you ask (nothing is carried in the launcher), checked, then put in for the engines you pick, all of an engine's files or none. The launcher notes each file it puts in and removes only those. Kerosene and VISE are not put on the same engine together; VISE comes without its menu. Mods of the experience kind keep the achievements, menus do not. Seen in a real run on Mandy: Homestead 0.2.0-rc.25, Modmee 0.42.0, No Honor 1.1.0 and VISE 0.9.7 downloaded, installed and loaded. The other mods and the other engines were only tested.
- **One switch per mod, and a start without mods.** Mods › Installed shows each mod with one switch; "Start without mods" is in the actions beside Play.
- **VIrage benchmark.** One engine alone or several compared, with the frame rate and the PC's readings during the run. Not offered with Larp for now. A whole compared run was only tested.
- **First start and engines already there.** The launcher looks in the known places for engines already installed and offers, engine by engine, to take them and their saves. The same search is in Engines.
- **One save shared between the engines** (off at first): after a game of ten minutes or more, the last save is copied to the other engines, a safety copy kept. Only tested.
- **Home backdrop of your choice**: our city, a picture or a video. The video was only tested.
- Spanish reviewed throughout.

## Launcher 0.9.10

- **Achievements with VIctory Bogdy.** Our achievements file goes in that engine's mods folder when achievements are on, as with Vodka: they are kept in the file the engines share, with the story's progress and the game's photos. The two mods the engine's package carries (ViceHook and the Bogdy Menu) do not count as mods of yours, so achievements stay on with them; any other mod in the folder turns them off. Tried in a real run with v3.0.0: the file loaded, one achievement unlocked and seven noted, a picture at the unlock and a game photo kept.
- **The menu over the game with VIctory Bogdy.** The launcher followed the script that starts the engine instead of the game itself, so the pause, the way back to the game and the pictures aimed at the wrong program. It now takes the engine's own process once the script has started it. Tried in a real run: the menu, the pause and the way back.

## Launcher 0.9.9

- **VIctory Bogdy, a third engine.** [VIctory Bogdy](https://git.victorybogdy.com/victory-bogdy/victory-bogdy) is a modified Vodka for AMD Radeon cards (NVIDIA is experimental there). The launcher takes the one its own launcher already installed on the PC, or a folder you name, or downloads it from that project's own releases, each part and the whole archive checked against the SHA-256 its catalogue gives. It starts the game and prepares the shaders through the engine's own scripts, which need PowerShell 7. Shaders already prepared with its own launcher are used again. Seen on a real install: the import of v3.0.0, several runs, the shaders reused. The download to its end and the shader preparation were only tested.
- **Its saves and settings.** Taken from its own launcher once, as copies (that launcher's files stay as they are). Its options come from the description the engine carries: 157 on v3.0.0, ranged in the settings pages, the 48 neither Larp nor Vodka has in French. They are its own list and are not shared with the two other engines. Seen on a real install: the saves and settings brought over, changes written to its file.
- **Saves between three engines.** With three engines installed, the Saves page shows a card for each and one choice under them: whose saves, into which engine or both others at once.
- **An Engines tab.** One card per engine with what it is, its version and its actions, in place of the lines that were in Settings. The launcher takes the colours, name and background of the chosen engine, with an effect when it changes; a fixed theme can still be picked in Settings (a theme picked before this version gives way once to the engine's colours).
- **Not there yet for VIctory Bogdy:** our achievements file and the menu over the game are not put in with this engine (done in 0.9.10), and the Storage and Mods pages do not know it.
- A page that had grown, with a large cover picture, was refused by the web view and the launcher closed at once: the picture's room in the page now follows the page's size.

## Launcher 0.9.8

- **Vodka's settings no longer wait for the game.** Vodka writes its settings file only at a game's start and only when there is none; afterwards only its own menu adds a line. So a Vodka just installed showed no settings before a first start, and a file from an older Vodka never got 0.8's new ones (HDR peak, brightness, black level and HUD brightness, performance alerts, the sticks' sensitivity and curve). The launcher now writes the file itself, or adds what is missing, with the options the installed Vodka names; the values already set stay. Seen on a real install: the file written whole (128 options) for a Vodka 0.8.1 just taken, before any start of the game; completing an older file was only tested.
- **A Vodka taken from files you already have now says its version.** The launcher read it only from its own install's note, so files taken from Vodka's own install showed no version, and the launcher offered to install Vodka while also offering to remove it. The version is now read from Vodka's own changelog beside its program. Seen on a real install with 0.7.7 and 0.8.1.
- **Vodka's update is said as one.** With an older Vodka installed, its line in System said only "Install v0.8.1"; it now names the version installed and the update, says "Up to date" otherwise, and the home screen proposes the update (or later). Tried on a real install: 0.7.7 updated to 0.8.1.

## Launcher 0.9.7

- **Settings both engines have are no longer marked as one engine's.** Vodka does not write some of its settings in its file (its launcher passes them at the start): the resolution, the ultrawide interface, the game's language, the weather fix and the HDR paper white are now passed to Vodka from the shared settings, and the window's mode from Vodka's file to Larp. Seen in a real run on Vodka 0.8.1: the resolution, the ultrawide interface turned off and the language; the others were not tried.
- **PS5 Pro profile for Vodka** (Settings, Performance): one button raises the 47 detail settings of Vodka 0.8's own PS5 Pro profile over Series X (reflections, shadows, lighting, water, vehicle textures, heavier ray tracing); the settings it replaces are kept and the same button puts them back. Needs 12 GB of video memory. Not tried in a real run.
- **Vodka 0.8's new settings in the settings page**, in French with the rest: the three HDR ones (peak brightness, brightness, black level), the performance alerts, the sensitivity and curve of both sticks.
- **With Larp 1.4, a run with mods no longer counts for the achievements.** That engine keeps them whatever it is told, so since it was installed a run with mods on (or with the achievements turned off) counted. The launcher now puts the achievements file back as it was when such a run ends. A run started outside the launcher is not covered. Not tried in a real run.

## Launcher 0.9.6

- **Achievements with Larp 1.4 as published are the engine's.** That engine keeps them itself, with or without mods; our file in its mods folder no longer writes them too and only keeps the progress (the story's percentage and the region). Tried in a real run of 27 minutes with v1.4-amd-rc.2.
- **The game's photos with Larp as published.** Its photo and studio modes ask the console for a picture, which that engine does not take: our file now does, as with Vodka, and the pictures arrive in the launcher's captures. With Larp 1.4 the file goes in beside the player's own mods, since it no longer touches the achievements. Tried in a real run with v1.4-amd-rc.2 and three other mods: one studio photo kept, the regions noted.
- The shader warm-up of 0.9.5 was run for real with v1.4-amd-rc.2: 89,702 pipelines in 21 minutes, the game closing by itself.

## Launcher 0.9.5

- **Shader warm-up with Larp as published (1.4).** The warm-up button is no longer greyed with that engine: the launcher starts the engine's own preload run (`LARP_PRELOAD=1`), in which the game opens, makes the pipelines its earlier runs listed and closes by itself. The launcher shows how many are prepared so far (the engine gives no total) and the engine's count at the end. It serves after an engine update, when every shader is made again; on a new install there is no list yet and nothing to prepare. Not tried in a real run.

## Launcher 0.9.4

- **Larp can be installed and updated again.** The launcher reads LarpCity's releases where that project publishes them now, takes the archive made for the graphics card, and refuses it unless its SHA-256 is the one in the release's `SHA256SUMS.txt`. The home screen and the first-start window offer it again; the test versions switch in System brings its release candidates.
- Our own CTA Larp fork is still not offered: the choice between it and the engine as published stays hidden.

## Launcher 0.9.3

- **Friends panel without anything to add by hand.** Discord's file for it (`discord_partner_sdk.dll`, with the notices of the open-source parts it is made of) now comes in the release archive, in a `discord` folder to keep beside the launcher. It is Discord's, under the Discord Social SDK Terms, and is not part of this repository. The launcher's own update puts it in place; a launcher updated from an earlier version fetches it from the release the first time the Discord account is linked.

## Launcher 0.9.2

- **I already have an engine's files** finds the engine by itself: a Vodka installed by its own installer (in the user's local application data) is offered by name and taken on a yes. Otherwise the normal Windows file window opens, to show `larp.exe` or `vodka.exe`, instead of the small folder tree.
- An engine whose program sits beside its other files, as Vodka's own install has it, is now recognised (only a `bin` folder was).

## Launcher 0.9.1

- **No engine yet.** The home screen and the first-start window no longer offer the download of the CTA Larp fork, which is not published at the moment and failed: they offer **Install Vodka** (from Vodka's own releases) and **I already have an engine's files**. The source, test versions and update lines of that fork are hidden in System meanwhile.
- **Achievements with a Larp engine that does not keep them itself** (LarpCity as published, taken from a folder): the same small file as for Vodka is put in its mods folder, unless mods are turned off for the run. It is not counted as one of the player's mods. Not tried in a real game with that engine.
- **Discord.** The message about the missing component now says what it is: the Friends panel needs Discord's `discord_partner_sdk.dll`, which does not come with the launcher; the Discord activity works without it.

## Launcher 0.9.0

The launcher only. The CTA Larp fork is not offered for download at the moment: the launcher works with an engine already on the PC, or with Vodka.

- **Vodka, a second engine.** Installed and updated from System (from Vodka's own releases), with the vendor files its release lists for the PC's card and the preparation of its shaders (quick or complete, with a progress bar). Removed from the same place, saves kept on request.
- **Which engine to start.** With both Larp and Vodka installed, the launcher asks before starting the game.
- **One set of settings and keys.** The settings both engines understand are one list, written for both; a setting or an action only one engine has carries its name in brackets. The Keys section is one list too: a key changed there is written to Larp's `controls.ini` and Vodka's `bindings.ini` follows (its former file kept as `bindings.ini.bak`).
- **Saves from one engine to the other**, from the Saves page, a copy of the destination's saves kept first.
- **Achievements and game photos with Vodka.** A small file put in Vodka's mods folder (only when no other mod is there) keeps the achievements the game reports, in the same file as Larp's, and the game's photo and studio mode pictures in Captures. Made for game 1.0.2.1.
- **"I already have an engine's files".** In the first-start window, on the home screen when no engine is there, and in System: the folder named is recognised as Larp or Vodka and its program files are copied, nothing downloaded; the engine in place is kept as `bin.bak_<date>`.
- **Discord, off by default.** What the launcher is doing (in the launcher, playing with which engine, how long), the story's percentage and the achievements' count; a Friends panel through Discord's Social SDK, whose files are not in this archive. No file path, user name or PC name is ever sent.
- **Look and sound.** A new opening, recorded sounds, a music file of the player's choice on the home screen, a key to close the launcher from the home screen, pages (Captures, Storage, Achievements, Mods, Saves) laid out again.
- **Engine test versions** can be asked for in System.

## Launcher 0.8.1, with CTA Larp fork city-1.3.1-3

### Engine (CTA Larp fork, LarpCity 1.3.1)

Only the AMD archive changes in content; the NVIDIA and Intel Arc archives are rebuilt from unchanged code. XeSS and the ultrawide interface are in the AMD build only for now.

- **Intel XeSS, AMD build.** XeSS as an upscaler (`upscaler = xess`) and as a frame generator (`frame_generator = xess`, 2x at most on an AMD card, taken when the game starts, none with `upscaler = off`). The engine loads Intel's `libxess.dll`, `libxess_fg.dll` and `libxell.dll` from the folder `xess` beside `larp.exe` (or `LARP_XESS_PATH`); without them it says so in its log and uses FSR. No file of Intel's is in our archives. The performance counter names it "XeSS 2x".
- **Ultrawide interface, AMD build** (`ultrawide_interface`). At 3440x1440, 5120x1440 or 3840x1200, the game's whole interface (HUD, radar, menus, the pause map) is laid out across the 21:9 screen instead of a 16:9 area in the middle; on Series S through VI-Ultrawide's patches built in (HUD scale 80% at least), on Series X through LarpCity's virtual HUD. Takes effect at the next start. Experimental.
- **AMD fixes.** Car windows drawn right on RX 6000 and 7000 cards; the game's file reads tried again when memory runs short; ray tracing safety fixes.

### Launcher

- **XeSS (Intel).** XeSS is offered as an upscaler and a frame generator when the installed engine supports it (read from its exe, so an older engine or the NVIDIA and Arc builds offer nothing they would ignore). A line "XeSS (Intel)" in Picture downloads Intel's XeSS SDK 3.0.2 from Intel's GitHub (77 MB) on request only, after a question naming the size, the source and Intel's licence; the archive is refused unless its SHA-256 is the published one and the libraries carry Intel's valid signature. Only the three libraries and Intel's `LICENSE.txt` are kept, in `larp\bin\xess`; the download shows its progress and can be stopped, and the same line removes XeSS. XeSS follows the engine through an update or a return to the engine before.
- **Ultrawide interface.** The engine's new option in Picture, with when it applies.
- **Mouse.** The pointer no longer stays frozen over the launcher after a trip to another screen: the launcher draws its own pointer (Appearance, Mouse pointer, gives Windows' one back), and Windows is asked to draw its arrow again when the launcher takes the front or the pointer comes back onto its screen.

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
