---
id: T2964
title: Personal setup needs the connected displays and feedback from the volume and brightness keys
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T19:58Z
parent: T2946
---

## Goal

Before the desktop appears, Personal setup draws the panel on the main display and the background on every other display. The menu bar still handles volume and brightness keys behind it. Setup needs the resulting levels for the same indicator the lock screen uses (T497, T2946).

Press Volume Up at full volume. The level stays the same, but the person should still see the indicator. A change of brightness can also be automatic. Neither sound.output nor brightness.display says a key was pressed. The lock receives a separate event.

ShellSurface takes a display name. The lock gets the list from its own connection. A personal_setup piece cannot use the lock connection or the ordinary desktop feed. Please give Apps the current displays, which is main, later changes and the feedback for these keys, or point to existing Kit calls that provide them.

## Done when

- [ ] Setup can identify the main display, cover each connected display and move its panel when the main display goes away.
- [ ] Pressing Volume Up at full volume still gives setup the current level. A mute or brightness key gives the confirmed result, including a keyboard light where present.
- [ ] The first reading, automatic screen dimming and device changes never look like a key press. Only the menu bar changes the level.
- [ ] Kit documents the interface for Apps and checks it with a Personal setup surface, including adding and removing a display.

## Log

- 2026-12-31T14:32Z Accepted. The compositor gives the setup program the same two messages that the locked screen's program has: the displays with the main one first, and a level after a key for it. Nothing else of the desktop is told there, and the menu bar stays the only one that changes a level. T2946's agent builds it on kit/t2964-setup-line; the names for Apps come first in this log.
- 2026-12-31T14:32Z started
- 2026-12-31T14:32Z Started, on kit/t2964-setup-line above T2946's 0661fbcbe6.
- 2026-12-31T14:34Z Names, for Apps to start against (built now; on kit/t2964-setup-line):
  - The setup program declares `kit.drawsPersonalSetup` (with `hasWindow: false`), which also writes `personal_setup = yes` into its piece file.
  - From `@rouge-kit/shell-menubar/setupLine`:
  - `watchDisplays(listener: (displays: readonly string[]) => void): { now: readonly string[] | undefined; stop: () => void }`, the displays by name, the main one first.
  - `watchLevel(listener: (change: SystemChange) => void): () => void`, after a key for the volume, the brightness or the keyboard light.
  - `SystemChange` is the type of `@rouge-kit/shell-menubar/overlay`, which `OverlayPill` of `@rouge-kit/shell-menubar/overlayPill` takes.
- 2026-12-31T14:42Z Compositor half built and checked on arm64 (hosted): the step personal_setup with the new line part and lock_levels, pixman and gles, 220 passes, no failure; 831 unit tests. Next: the Kit side's tests and interface lists, then checks shown red.
  - T2946's whole desktop run 52981962843 at 1163dc45d0 ended green, both processors.
- 2026-12-31T15:12Z Checks shown red, each on its own (hosted arm64): screen changes not sent, main not first, key not noted, bar not asked, no gate, told after locking, told while leaving. Whole runs of desktop and kit started by hand at d9d1603e61, both processors.
- 2026-12-31T15:28Z Read whole by the coordinator, the lock screen's part included: its rules for a level's key only moved to a shared file, and setup's program hears nothing while the screen is locked over it.
  - Before it joins build 87: the new variable goes on the list of the names that the shipped compositor may hold (the one red of desktop run 52988294941), and a check that a program started by setup does not get its line.
- 2026-12-31T15:28Z Both follow-ups committed locally (personal setup's line variable kept by the compositor's plain check; the shell feed check covers it). Not pushed until kit run 52988299002 ends.
- 2026-12-31T15:54Z Head f2ab1a7043, pushed. Both follow-ups proven by one hosted job each: plain-check 14 passed, 0 failed (gh-52993901020); shell_feed all passed, and its two 'no variable' checks for setup turn red with the variable left in the environment (gh-52993908219).
  - Whole runs at d9d1603e61: desktop 52988294941 red only in that plain check; kit 52988299002 red in files.new-window (known fault of this base, repaired on 87) and launch-token.bare (arm64, failed once before on other branches and passed on a rerun; not rerun here).
- 2026-12-31T15:57Z Joined into build 87 locally (d133daafdd) from f2ab1a7043. Both additions are proven, one hosted job each, the second also red with the variable left in place.
  - Left: setup's own program on the real compositor (a probe stood in for it), and the behaviour checks on x86_64, which 87's next whole run brings.
- 2026-12-31T19:58Z On main with the desktop's 87th build (8c1d063d72), green on both processors.
  - Left: setup's own program on the real compositor; until now a probe stood in for it.
