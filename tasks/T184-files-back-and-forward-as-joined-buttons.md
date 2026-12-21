---
id: T184
title: Files: Back and Forward as joined buttons
status: done
owner: files toolbar agent
area: kit
created: 2026-12-18
updated: 2026-12-18T11:41Z
---

## Goal

The owner, 2026-12-18: "Let's used joined buttons in the file app for the back forward."

The Files window has both forms behind a switch since T126 (Back and Forward as two buttons 4 pt apart, the default; or joined in one shape with a short separator), shown side by side in a compare entry.

Wanted: joined is what the Files window uses.

## Done when

- [ ] Back and Forward in the Files window are joined buttons by default, everywhere the window is shown (its own entries, the desktop example);
  - the separate form is removed if nothing else needs it, with the compare entry and the canvas switch
- [ ] The toolbar's checks hold with the joined form (spacing, one row, accessibility roles and names, focus order, disabled states, no ring on press), and the pictures are updated with the difference explained
- [ ] The workflow run read by the coordinator; landed on main; looked at from the Mac's renderer

## Log

- 2026-12-18T09:30Z started
- 2026-12-18T09:30Z Added by the owner, 2026-12-18: "For the buttons in the files toolbar, there's no reason new folder and share to be spaced closer."
  - Today the two are in a toolbar group, 4 pt apart, while the toolbar's own items are 10 pt apart. They take the toolbar's own spacing; a check holds the gaps after the title equal.
  - Other uses of the closer group are listed and shown, not changed.
- 2026-12-18T09:30Z Addition from the owner via the coordinator: "For the buttons in the files toolbar, there's no reason new folder and share to be spaced closer."
  - New Folder and Share get the toolbar's own gap instead of the group's 4 pt; a check that the gaps after the title are all equal is added.
- 2026-12-18T09:32Z Branch kit/t184: Files always joins Back and Forward (navigation prop, canvas knob and compare entry removed); New Folder and Share are direct children of the toolbar;
  - checks added for the group's name, the press on one member, focus order and equal gaps after the title. Pushed with [skip ci]; running checks on the remote machine.
- 2026-12-18T09:38Z Remote run 20261218-093220-51ba passed: typecheck, structure test, prototypes and prototypes-settled parts (new: files.a11y-navigation-group, files.navigation-press-on-member-only, files.navigation-focus-order, files.layout.toolbar-gaps-equal at 10/10/10/10).
  - Pushed without the skip mark for the workflow run.
- 2026-12-18T09:54Z Workflow run 50268171837 on 3daa13f8 passed (arm64, 7 jobs; x86_64 and macOS not needed).
- 2026-12-18T09:54Z Pictures (run 50268171837 against main's 50263134930): the compare entry's two are gone;
  - changed only where the Files window is drawn (Files' six entries, the desktop's three, materials' three, windows' one), light and dark at scales 1 and 2; no library, Tasks or example picture changed.
  - Geometry: Back stays at 104 (8 from the zoom light); the joined shape is 57 wide against 60 (forward 136 to 133), so the title starts 3 pt earlier (174 to 171), its gap from the navigation still 10;
  - the view switch and New Folder move 6 pt toward the start (582 to 576, 746 to 740), Share and search stay.
  - ToolbarGroup keeps users: library canvas entries, the code example and the components' test app; Messages and Tasks do not use it. Done on my side; for the coordinator to review.
- 2026-12-18T09:56Z Landed on main as 8fcb77bf (run 50268171837 read: 7 arm64 jobs green; merged cleanly, four files).
  - Looked at on the Mac's GPU renderer at scale 3, dark: Back and Forward are one joined shape after the window controls; the view switch, New Folder, Share and the search field are evenly spaced.
  - Hot-reloaded into the owner's canvas (health clean). To be marked done on main's run.
- 2026-12-18T11:41Z done

## Result

Landed as 8fcb77bf: Files joins Back and Forward and spaces its toolbar evenly; looked at on the Mac's renderer.

Main's run 50282002598 on bd9d6227 read by the coordinator: all 12 jobs green, arm64 and x86_64 (build, unit and pictures, conformance, both behaviour shards) and the macOS compile.
