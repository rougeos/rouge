---
id: T1260
title: Settings — Connect the saved update preference to the shared app service
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:44Z
parent: T852
---

## Goal

Use the Kit T1254 Watch and SetUpdates methods in a Settings controller. Replace the generated interface in T1255 with the shared definitions. One Watch covers open Settings consumers, and none stays open after the last one closes.
Keep the real design in T372. No windows, preview changes or calls on the person’s account. This task covers the independent controller and its checks only.

## Done when

- [ ] Demonstrate initial, external, unknown, unreadable and failed readings with recorded or generated replies through Kit. An acknowledged write uses the saved value. An uncertain write never repeats by itself. Old callbacks and replies must not change a newer screen.
- [ ] Verify the Settings types, dependency declarations and checks, including two mounted readers and reopening. Confirm that job progress alone does not redraw the setting. Report the actual system and screen work left to T852.

## Log

- 2026-12-24T05:43Z started
- 2026-12-24T05:44Z Kit now has both typed methods. SetUpdates reports the saved value, and Watch supplies complete snapshots with a distinct missing reason. I will use one shared subscription while the Settings readers are mounted and check actual Kit calls against a private generated service.
