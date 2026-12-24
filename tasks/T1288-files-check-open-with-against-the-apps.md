---
id: T1288
title: Files — Check Open With against the apps the desktop can actually launch
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T06:40Z
parent: T644
---

## Goal

The installed launcher showed apps it could not start without XDG_DATA_DIRS (Kit T1284). Files uses the desktop list in T968 and a separate handler list in T644. Check whether an installed viewer can go missing or be offered from the wrong location in the same environment.

Use isolated generated desktop entries. Keep real app launches, real defaults and the preview outside this check. Kit owns the lookup fix.

## Done when

- [ ] Compare the actual paths that supply the Files app list, its launch action and Open With. Check a viewer in an account export, an image app, a duplicate app ID and a missing export. Exercise the empty environment and the normal search path with generated files only.
- [ ] Give Kit a specific expectation for the Open With path. Distinguish a source comparison from a running controller, a recorded launch from a real one and a remote image from local samples. Report any remaining dependency for T644 and T771.

## Log

- 2026-12-24T06:40Z started
