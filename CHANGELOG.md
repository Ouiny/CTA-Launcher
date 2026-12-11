# Changelog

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
