---
id: T2964
title: Personal setup needs the connected displays and feedback from the volume and brightness keys
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T14:32Z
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
