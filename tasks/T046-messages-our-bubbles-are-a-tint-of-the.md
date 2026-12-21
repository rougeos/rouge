---
id: T046
title: Messages: our bubbles are a tint of the accent
status: done
owner: motion agent
area: apps
created: 2026-12-17
updated: 2026-12-17T05:23Z
parent: T022
---

## Goal

The owner (T022, 2026-12-16): "Check what is done in [the reference app]. We use a variant of the accent."

Read from the reference: the sender's own bubble is the accent at 30% in the light appearance and 60% in the dark one, with the primary text color, not white.

Ours in the Messages prototype follow that; the monochrome variant, its prop and the compare entry "Messages: our bubbles (compare)" are removed.

## Done when

- [ ] Our bubbles: bg-accent/30, dark:bg-accent/60, primary text; pictures in both appearances looked at; text contrast measured and written in the notes.
- [ ] The ours prop, the ink variant and the compare entry removed.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-17T01:45Z started
- 2026-12-17T01:45Z Started; will land as its own commit after T015's, on the same branch (both touch Messages.tsx).
- 2026-12-17T05:11Z Ready for review: commit fef1446 on branch t015-unified-layout (on top of T015's 5ecd353, as both touch Messages.tsx). Bubble mine: bg-accent/30 dark:bg-accent/60, text-primary;
  - the ours prop, the ink variant and 'Messages: our bubbles (compare)' removed. dark: with an opacity resolves (drawn dark fill 132,88,7, light 250,231,178).
  - Text contrast on the bubble, measured on drawn pixels: 14.6:1 light, 5.4:1 dark (in the entry's note).
  - Checks: tsc clean; checks.mjs passes on the 4 Messages entries at scales 1 and 2. Not run: the prototypes' behaviour suite.
- 2026-12-17T05:23Z done

## Result

Our message bubbles are a tint of the accent (30% in light, 60% in dark) with the primary text color; measured text contrast 14.6:1 and 5.4:1.

Checked by the coordinator on Linux (type check, unit tests, all pictures, 248 behaviour checks) and on main; the owner's canvas hot-reloaded it.
