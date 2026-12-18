---
id: T184
title: Files: Back and Forward as joined buttons
status: in-progress
owner: files toolbar agent
area: kit
created: 2026-12-18
updated: 2026-12-18T09:38Z
---

## Goal

The owner, 2026-12-18: "Let's used joined buttons in the file app for the back forward." The Files window has both forms behind a switch since T126 (Back and Forward as two buttons 4 pt apart, the default; or joined in one shape with a short separator), shown side by side in a compare entry. Wanted: joined is what the Files window uses.

## Done when

- [ ] Back and Forward in the Files window are joined buttons by default, everywhere the window is shown (its own entries, the desktop example); the separate form is removed if nothing else needs it, with the compare entry and the canvas switch
- [ ] The toolbar's checks hold with the joined form (spacing, one row, accessibility roles and names, focus order, disabled states, no ring on press), and the pictures are updated with the difference explained
- [ ] The workflow run read by the coordinator; landed on main; looked at from the Mac's renderer

## Log

- 2026-12-18T09:30Z started
- 2026-12-18T09:30Z Added by the owner, 2026-12-18: "For the buttons in the files toolbar, there's no reason new folder and share to be spaced closer." Today the two are in a toolbar group, 4 pt apart, while the toolbar's own items are 10 pt apart. They take the toolbar's own spacing; a check holds the gaps after the title equal. Other uses of the closer group are listed and shown, not changed.
- 2026-12-18T09:30Z Addition from the owner via the coordinator: "For the buttons in the files toolbar, there's no reason new folder and share to be spaced closer." New Folder and Share get the toolbar's own gap instead of the group's 4 pt; a check that the gaps after the title are all equal is added.
- 2026-12-18T09:32Z Branch kit/t184: Files always joins Back and Forward (navigation prop, canvas knob and compare entry removed); New Folder and Share are direct children of the toolbar; checks added for the group's name, the press on one member, focus order and equal gaps after the title. Pushed with [skip ci]; running checks on the remote machine.
- 2026-12-18T09:38Z Remote run 20261218-093220-51ba passed: typecheck, structure test, prototypes and prototypes-settled parts (new: files.a11y-navigation-group, files.navigation-press-on-member-only, files.navigation-focus-order, files.layout.toolbar-gaps-equal at 10/10/10/10). Pushed without the skip mark for the workflow run.
