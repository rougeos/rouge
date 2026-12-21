---
id: T043
title: Icons: the three redrawn filled twins replace the first versions
status: done
owner: scrolling agent
area: kit
created: 2026-12-17
updated: 2026-12-17T01:49Z
parent: T031
---

## Goal

The owner chose (T031, 2026-12-16): "All three redraws: calendar, share and copy".

The redrawn filled calendar, share and copy shown in the canvas entry "Icon twins: the weak three redrawn (compare)" replace the first versions in the icon set that ships; the compare entry is retired.

## Done when

- [x] The three filled icons in kit/packages/icons are the redraws; the set's checks and pictures updated.
- [x] The compare entry removed; the icon notes say which drawing is in use.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-17T01:32Z started
- 2026-12-17T01:35Z Committed on branch t043-redraws: the three constructions in twins.mjs are the redraws (built with build.mjs: only those three outputs changed), the set regenerated, the compare entry removed, notes updated.
  - Icon tests 4/4, typecheck clean, the twins entries snapshot at scale 2 (looked at).
- 2026-12-17T01:35Z checked: The three filled icons in kit/packages/icons are the redraws; the set's checks and pictures updated.
- 2026-12-17T01:35Z checked: The compare entry removed; the icon notes say which drawing is in use.
- 2026-12-17T01:49Z done

## Result

The redrawn filled calendar, share and copy are in the icon set; the compare entry is retired.

Checked by the coordinator on Linux (type check, 128 unit tests, both icon entries' pictures in light and dark, looked at) and on main; the open canvas hot-reloaded it.
