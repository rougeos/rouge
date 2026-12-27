---
id: T1975
title: Files — Distinguish translated and nested shortcuts in the Favorites sample
status: done
owner: Files language agent
area: apps
created: 2026-12-27
updated: 2026-12-27T06:23Z
parent: T1690
---

## Goal

Use T1972’s generated folders to try a private improvement to the names people see in Favorites. Two different destinations can both read Dokumente or 문서. Even the parent name can repeat.

Compare the labels in the active language. Keep folder identities and the existing treatment of Home intact. Leave the owner’s current previews in place and the unavailable badge to Kit T1974.

## Done when

- [x] Show the matching translated name and repeated parent in the private sample. Compare with English and preserve ordinary labels that are already clear.
- [x] Review the examples and record what should change in T1690. Leave interaction and installation checks until design approval.

## Log

- 2026-12-27T06:16Z started: Trying parent hints for matching labels in a private copy of the Favorites comparison. Keeping Home, exact path keys and the unavailable badge as they are.
- 2026-12-27T06:17Z I will show a path suffix only for colliding shortcuts. Keeping the distinguishing parent first should help when the end is cut off. A slash cannot be part of a literal folder name. This also keeps Maps (Trips) distinct from a generated hint.
- 2026-12-27T06:18Z English now shows Projects/Documents. German shows Projekte/Dokumente and Korean shows 프로젝트/문서. The distinguishing parent stays visible at 160 points. A/Trips/Maps and B/Trips/Maps both fit next to a folder actually named Maps (Trips).
  - The first scoped type check found that the earlier Favorites sample lacked the current onSearch prop. Restored the navigation and optional app menu bindings in the private copy and the Files type check passed. The unavailable badge is unchanged.
- 2026-12-27T06:21Z Compared the old and new sidebars in three languages. The old sample shows Maps (Trips) three times. The new one shows both paths and leaves the literal name alone.
  - All nine offscreen draws succeeded, giving 54 pictures. The private comparison and two-file proposal are ready for T1690.
  - Names with equivalent Unicode forms may still look identical after all parents are shown. The exact destination keys remain unchanged. No interaction or installation checks.
- 2026-12-27T06:23Z Reviewed the naming change and drawings in three languages. I repeated the Files type check successfully. T1690 records the result and remaining cases. Kit tracks the unavailable badge in T1974.
- 2026-12-27T06:23Z checked: Show the matching translated name and repeated parent in the private sample. Compare with English and preserve ordinary labels that are already clear.
- 2026-12-27T06:23Z checked: Review the examples and record what should change in T1690. Leave interaction and installation checks until design approval.
- 2026-12-27T06:23Z done

## Result

The private comparison separates matching translated labels and repeated parent names. The registered design is still awaiting review in T1690.
