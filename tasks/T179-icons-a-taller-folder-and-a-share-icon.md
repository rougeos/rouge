---
id: T179
title: Icons: a taller folder, and a share icon whose box is less rectangular
status: done
owner: share icon agent
area: kit
created: 2026-12-18
updated: 2026-12-18T11:41Z
---

## Goal

The owner, 2026-12-18: "I'm still not a big fan of the share icon. The box is too rectangular. Either it needs to be taller (while keeping the bottom ligne alignment), or narrower.

But maybe the problem is that the folder is too squat. Can you check if we overrode the folder in [the reference app] and if so use that folder instead?

(If the folder is taller, that would give us more options for Share)."

Checked by the coordinator:
- the reference app does not override the plain folder;
- it has one folder of its own, a folder with a plus at its corner, drawn one unit taller than the stock one (y 3 to 21 on the 24 grid, where the stock folder ends at 20) so that it lines up with the other title bar icons.

Our folder is the stock one (20 wide, 17 tall); our share icon's box is 18 wide and 12 tall.

## Done when

- [ ] The folder (and its filled twin) is an override one unit taller, y 3 to 21, after the reference app's taller folder;
  - every other folder-shaped icon of the set listed with what the same change would do to it, shown, not changed
- [ ] The share icon redrawn with a less rectangular box: taller with its bottom line kept on the folder's, or narrower;
  - three or four candidates beside the folder and the other toolbar icons at 14, 16 and 20 pt in a canvas entry, light and dark, the recommended one the default
- [ ] Optical checks: the icons' bottom lines and heights beside each other in the toolbar, measured; the filled twins follow
- [ ] The workflow run read by the coordinator; landed on main; looked at from the Mac's renderer

## Log

- 2026-12-18T09:09Z started
- 2026-12-18T09:17Z Waiting on the shared build lock (all three slots held) for a 10-second twin build (build.mjs) in the Linux build machine; queued since 01:11 machine time.
- 2026-12-18T09:28Z Pushed kit/t179 at b75a3b93 (the run to land on; the two commits before it were [skip ci] for the remote machine).
  - Remote checks on the branch: typecheck clean, icons test 7/7, component-structure test 4/4; the compare entry rendered at scale 1 and 2, light and dark.
  - Measured from those pictures: the share's bottom equals the folder's within 0.43 unit at every size and scale (0.00 at scale 2), folder-plus sits 0.6 to 1.07 units higher (left at 20).
- 2026-12-18T09:30Z The previous push (an empty commit) started no run: the workflow's path filter saw no change under kit/. Pushed c719062f with a one-line note change; run 50266754066 started.
- 2026-12-18T09:48Z Run 50266754066 on c719062f passed (arm64, 7 jobs).
  - Pictures read: compare entry at scale 1 and 2, light and dark; Files prototype shows the taller folder in its rows and share C in its toolbar beside the unchanged folder-plus.
  - Finished; ready for the coordinator's review.
- 2026-12-18T09:51Z started
- 2026-12-18T09:51Z Follow-up: folder-plus takes the taller folder, on branch kit/t179-2.
- 2026-12-18T09:51Z Landed on main as 7c5e5850 (run 50266754066 read; the old share entry's deletion resolved against the canvas cleanup; the entry moved to Foundations/Icons; American spelling in its text).
  - Looked at on the Mac's GPU renderer at scale 3: share C sits on the folder's bottom line and its box reads close to square; folder-plus stands a unit short beside it, as the agent reported.
  - Follow-up on branch kit/t179-2: folder-plus takes the taller folder (the reference app's taller folder is itself a new-folder icon).
  - The new entry needs a canvas restart to appear in the owner's canvas.
- 2026-12-18T10:01Z Follow-up on kit/t179-2: folder-plus on the taller folder (bottom 21, plus centered at 13.5, twin through own).
  - Remote: typecheck clean, icons test 7 pass, structure test 4 pass; pictures read: New Folder and Share end on the same row in the Files toolbar at scale 1 and 2. Pushed for the workflow run.
- 2026-12-18T10:03Z README-only push (4e6932f3) started no run (Markdown alone is filtered); 647417b4 with a one-line note change started run 50271951513.
- 2026-12-18T10:17Z Run 50271951513 on 647417b4 (kit/t179-2): passed: run 50271951513 on 647417b4e6 (p. Finished; ready for the coordinator's review.
- 2026-12-18T10:17Z The follow-up landed on main as 79e7549c (run 50271951513 read: arm64 green): folder-plus on the taller folder's body, the plus at 13.5.
  - The Files toolbar's magnified picture read by the coordinator: New Folder and Share end on one line.
  - Measured and not applied: a half-unit shift would make the bottom line crisp at 16 pt but hurts 14 and 20 pt; the plus at 13 or 14 would be crisp at 16 pt at scale 1 but half a unit off center.
  - Open for the owner: folder-open, and whether crispness at 16 pt at scale 1 matters enough to snap there.
- 2026-12-18T11:41Z done

## Result

Landed as 7c5e5850 and 79e7549c: the taller folder, the share icon with a squarer box, folder-plus on the same body.

Open for the owner: folder-open; crispness at 16 pt at scale 1.

Main's run 50282002598 on bd9d6227 read by the coordinator: all 12 jobs green, arm64 and x86_64 (build, unit and pictures, conformance, both behaviour shards) and the macOS compile.
