---
id: T2430
title: Screen reader: the launcher, the menus and the desktop's questions say where the keyboard is
status: in-progress
owner: t2414-reader-press
area: kit
created: 2026-12-28
updated: 2026-12-28T17:07Z
parent: T2414
---

## Goal

With a screen reader on, the desktop's own surfaces are silent. A window tells the reader that it has the keyboard. The launcher, a menu and a question do not, so nothing is read as they open or at Tab.

Found in a trial for T2414 on 2026-12-28. One line in the renderer repaired it there.

## Done when

- [ ] A surface of the desktop (launcher, menu, question) tells the accessibility bus that it has the keyboard, and each move of the focus in it, seen over the bus
- [ ] A check of it that is red without the repair, on arm64 and x86_64
- [ ] A change in the renderer is a patch on our fork, in a pin's move

## Log

- 2026-12-28T16:27Z started
- 2026-12-28T16:29Z The patch is on kit/t2430-surface-focus (b990fcf81), against f110fd92: a layer surface tells its adapter of the keyboard, as a window does.
  - A menu in a surface of its own told it already (shell-menus.reader.focus); the launcher and the questions did not.
  - The launcher's check has three new lines, launcher.heard.*. gh-52337209729 runs them on arm64 with two faults; x86_64 follows. The question's own check comes with T2414.
- 2026-12-28T16:46Z gh-52337209729 (arm64): with the patch the launcher tells its field as it opens and the result that a letter selects, and nothing once it is away. shell-menus 29 and questions 25 pass.
  - Two lines were red. launcher.right-at-another-scale is T2396's. The other was my check, which had one result only to move between; it has two now.
  - Running on arm64 and x86_64, with two faults each: gh-52340216522 gh-52340238633 .
- 2026-12-28T17:07Z gh-52340216522 (arm64) and gh-52340238633 (x86_64): in both the reader is told the field, each result selected (Settings, then Songs) and nothing once the panel is away. Two lines were red all the same: my check awaited the apps in another order than the panel has.
  - Repaired in the check alone, and running again on both: gh-52343889533 gh-52343915191 .
