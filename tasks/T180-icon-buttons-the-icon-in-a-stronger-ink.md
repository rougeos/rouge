---
id: T180
title: Icon buttons: the icon in a stronger ink (fewer grays)
status: done
owner: look agent
area: kit
created: 2026-12-18
updated: 2026-12-18T11:41Z
---

## Goal

The owner, 2026-12-18: "I'm thinking the icons in iconButtons could be darker (light mode) or lighter (dark mode). I'm tired of too many shades of grey."

Today an icon button's icon is drawn in the secondary ink at rest and turns to the primary ink while pressed or open; a text button's label is in the primary ink.

Wanted: the icon in a stronger ink, so that an icon button reads as strongly as a text button beside it, and one shade of gray fewer in a toolbar.

## Done when

- [ ] A canvas compare entry: icon buttons (filled and bare, in a toolbar and alone, joined, toggled on, disabled, every size) with today's secondary ink and with the primary ink, light and dark, the switch defaulting to today's until the owner says;
  - and what pressed and open look like when the rest state is already primary, with a proposal
- [ ] A count, before and after, of the distinct grays a toolbar shows (Files, Messages, Tasks), and which other secondary inks would look out of step if icon buttons change (sidebar icons, the search field's glass, the table's sort mark), shown, not changed
- [ ] The owner's choice applied as the default; checks and docs updated; the workflow run read by the coordinator; landed on main; looked at from the Mac's renderer

## Log

- 2026-12-18T09:09Z started
- 2026-12-18T09:32Z Built: IconButtonInkContext in Button.tsx (default 'secondary', today's look unchanged; 'primary' sets the base icon button and joined members to the primary ink at every state, the fill alone marking pressed, open and on) and the entry 'Icon buttons:
  - the icon's ink (compare)' (packages/components/src/iconButtonInk.canvas.tsx, written to component-style.md; the structure test passes, typecheck clean).
  - Pictures and gray counts made on the remote machine (the laptop's slots were contended).
  - First count, toolbar strip of each window at scale 2, every ink and fill grouped within 6 levels: Files light 9 grays before, 7 with primary icons;
  - Files dark 8 and 8; Tasks 7 and 7 light, 6 and 6 dark. Why so little: the segmented control's unselected labels (Tasks' status filter) stay in the secondary ink, so that gray stays;
  - and in dark a disabled primary icon (166) no longer matches the disabled segments (122), adding the gray the enabled icons took away.
- 2026-12-18T09:35Z Pushed kit/t180 at 3933fc1c (origin/main merged) for the workflow run. Remote checks on 478766b9: typecheck clean, component-structure test 4/4.
  - Gray counts (top strip of each window, every ink and fill within 6 levels, scale 2), today's and primary: Files 9 and 7 light, 8 and 8 dark; Tasks 7 and 7, 6 and 6;
  - Messages 6 and 6, 5 and 5. Pressed, open and on with primary: the fill alone, as a text button; enough also for the bare button (no fill at rest, fill-3 pressed).
  - Out of step, shown not changed: light text buttons and the segmented control's unselected labels (I would bring those two along), sidebar rows at rest, the search field's glass and placeholder, the table's sort mark and headers, the subtitle.
  - Pictures at scale 2: build/t180/pics/entry-{before,after}-{light,dark}.png.
- 2026-12-18T09:37Z The push at 3933fc1c started no run: the workflow's path filter compares with the branch's previous push, which already held the code, so only docs and tasks differed.
  - Started the run by hand on kit/t180: 50267987019.
- 2026-12-18T09:52Z Run 50267987019 passed on 3933fc1c (arm64: build, unit and pictures, conformance, behaviour 1 and 2). Ready for the coordinator.
- 2026-12-18T09:53Z Landed on main as 858d0583 (run 50267987019 read: arm64 green; the merged tree is the tested one plus docs and task files). The entry's picture read by the coordinator (light, primary side).
  - The new entry file needs a canvas restart to appear; it comes with the next one.
  - Gray counts in the toolbar's strip, today's then primary: Files 9 to 7 light, 8 to 8 dark; Tasks 7 to 7 and 6 to 6; Messages 6 to 6 and 5 to 5. Open for the owner's choice.
- 2026-12-18T10:06Z The owner chose, 2026-12-18: "I still want the icon of icon buttons at rest to be darker. Maybe the same color as the selected icon."
  - So the primary ink at rest becomes the default (branch kit/t180-2); pressed, open and on are shown by the fill alone.
  - Nothing else is brought along: the light text button and the segmented control's unselected labels stay a question for the owner.
- 2026-12-18T10:07Z Owner, 2026-12-18 (through the coordinator): "I still want the icon of icon buttons at rest to be darker. Maybe the same color as the selected icon."
  - The Primary side becomes the default (kit/t180-2).
  - Still a question for the owner, not changed: other secondary inks that sit beside icon buttons: the light text button's label, the segmented control's unselected labels, sidebar rows at rest, the search field's glass and placeholder, the table's sort mark and headers, the toolbar subtitle.
- 2026-12-18T10:18Z kit/t180-2 at c6758e60 (from origin/main): IconButton's base variant and joined members in text-primary at every state;
  - IconButtonInkContext, the 'strong' variant, the Member ink variant and the compare entry removed (the before/after now lives in components.md); folderAndShareIcons' mock icon button follows.
  - Docs: design/components.md (icon button base variant, disabled), design/tokens.md (roles).
  - Disabled: the whole control fades (40% light, 65% dark), so a disabled icon button now equals a disabled text button (primary faded);
  - a disabled segment is tertiary with no fade: light icon 150 vs segment 155 (before 179), dark icon 166 vs segment 122 (before 122). That is the opacity on a different base ink; not adjusted.
  - Pictures, all entries at scale 2, main vs branch: 84 of 236 differ (82 changed plus the removed entry's 2);
  - every differing pixel lies in an icon button or joined group, except in entries where a tree box was not found (Messages' compose button) or a material's blur sees the changed icons (Materials selection and menu-bar entries, the windows try), each checked by eye: icon ink only.
  - Remote: typecheck clean, structure 4/4. Run 50274644610 (started by hand).
- 2026-12-18T10:34Z Run 50274644610 passed on c6758e60 (kit/t180-2).
- 2026-12-18T10:36Z The owner's choice landed on main as b1510c5d (run 50274644610 read: arm64 green on the branch; main had the solid-buttons try since, so the coordinator resolved Button.tsx by hand: the try keeps its surface, its own ink rule goes; the merged tree type-checks and passes the structure test).
  - Looked at on the Mac's renderer at scale 2, Files toolbar, light and dark: New Folder in the primary ink; Share, disabled with nothing selected, faded.
  - To show the owner as it is: in dark a disabled icon button (the primary ink at 65%) is close to an enabled one, and no longer matches a disabled segment (166 against 122).
- 2026-12-18T11:41Z done

## Result

Landed as 858d0583 (the compare) and b1510c5d (the owner's choice): an icon button's icon is the primary ink at rest.

Open for the owner: the other secondary inks beside the buttons; the disabled look in dark.

Main's run 50282002598 on bd9d6227 read by the coordinator: all 12 jobs green, arm64 and x86_64 (build, unit and pictures, conformance, both behaviour shards) and the macOS compile.
