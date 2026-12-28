---
id: T1291
title: Settings — Check a viewer replaced during a default app choice
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-28T02:43Z
parent: T645
---

## Goal

In Files T1288 a viewer with the same ID but another name replaced the app shown in Open With. Settings can save an app from the default list or from a direct invitation. Compare those paths with Kit T1290 before the new press contract is chosen.

Review existing code on main with generated readers and a recording writer. Keep the real preferences, public interfaces and previews untouched.

## Done when

- [x] Check a default opened manually and by invitation. Compare a changed name for the same ID, a removed viewer, a different file type and a refresh that overlaps a save. Separate stale callbacks from a still current callback with an old list. Check if the screen can claim the earlier name after readback.
- [x] Report what Settings can guard with current Kit, what must be checked when saving and what to exercise when Kit T1290 is available. Preserve the existing handling of ambiguous writes. No real default changes.

## Log

- 2026-12-24T06:49Z started
- 2026-12-24T06:50Z The current Settings action passes only the type and viewer ID. Kit checks ID membership before waiting for the writer lock, then verifies the saved desktop ID. Neither step compares the name that was shown.
  - Replaying manual and invited selections from main 56e6ded01, including what happens when a newer invited lookup resolves to a kind already in the list.
- 2026-12-24T06:51Z Manual, listed invitation and detail-only invitation all rejected retired callbacks and duplicate presses. A still-current action sent only the type and ID even after the name changed. The recorder returned saved and the new list supplied the new name.
  - A newer alias lookup returned PairSystem for image/png, but the controller preferred the existing canonical row PairAccount. Checking whether a switch just after a save can be distinguished from one before it.
- 2026-12-24T06:52Z Two runs produced 30 matching records. Changing the viewer before the press, before writer resolution or just after the save gave identical controller state after readback. The latest list supplied PairSystem. The save result had the ID and no name. An earlier refresh could show PairAccount while saving was blocked, but could not overwrite the fresh result. A timeout or rejected save stayed uncertain without a retry.
  - For T1290 carry the displayed choice from both kind readers into the writer, compare again after taking its lock and refuse a change before handing off. Settings can retire a known stale offer, ask again after refresh and keep any uncertain write distinct. The lock does not freeze installations.
  - Run bash build/t1291/replay. The controller used generated replies and a recording writer only. Details and follow-up cases in build/t1291/README.md.
- 2026-12-24T06:52Z checked: Check a default opened manually and by invitation. Compare a changed name for the same ID, a removed viewer, a different file type and a refresh that overlaps a save. Separate stale callbacks from a still current callback with an old list. Check if the screen can claim the earlier name after readback.
- 2026-12-24T06:52Z checked: Report what Settings can guard with current Kit, what must be checked when saving and what to exercise when Kit T1290 is available. Preserve the existing handling of ambiguous writes. No real default changes.
- 2026-12-24T06:53Z Independently reproduced all 30 records byte for byte. Readback cannot identify a changed viewer at the time of the press. Kit accepted the three readers and the save check in T1290. T1293 addresses an older canonical row winning over newer detail in Settings, independent of the writer.
- 2026-12-24T06:53Z blocked: Waiting for Kit T1290 after the chooser design in T644. Recheck the viewer that was shown when a default was chosen.
- 2026-12-28T02:43Z done

## Result

The Settings study reproduced the replaced viewer issue with 30 matching records. The installed fix and save check stay with T645 and Kit T1290.
