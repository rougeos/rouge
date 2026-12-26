---
id: T667
title: Kit — Try a wider title and subtitle gap in ToolbarTitle
status: done
owner: coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T15:06Z
parent: T643
---

## Goal

The owner in T643, 2026-12-23 UTC

“Looking good. But we might need 1 or 2 more pixels between title and subtitle in the standard window layout. Let’s test changing the base control.”

Preview uses ToolbarTitle with an image name above dimensions. Please try the spacing in the shared control, starting with one extra pixel. Keep the existing T643 preview as the review surface. T212 records the previous title spacing.

## Done when

- [ ] Send the shared change to the Preview agent to try in T643. Check that the pair stays centered and compare with the title alone.
- [ ] After owner approval check the chosen spacing on both platforms where the control is used and update the measured values.

## Log

- 2026-12-23T07:04Z assigned: t643-preview-window
- 2026-12-23T07:04Z The test runs in T643's preview: today's gap, 1 and 2 more pixels side by side, with ToolbarTitle itself changed in that worktree only. The value the owner names is landed in the library by the coordinator.
- 2026-12-23T07:05Z The comparison is in T643 under Compare title spacing. All three use ToolbarTitle itself and the same image, in light and dark. Waiting for the owner’s choice there.
- 2026-12-23T07:05Z started: Showing the shared control in T643, with both image sizes and a side-by-side comparison.
- 2026-12-23T07:05Z blocked: Waiting for the owner’s spacing choice in T643.
- 2026-12-23T14:02Z unblocked: The owner chose the wider gap in T643 on 2026-12-23 UTC. “- Title: let's do 2px more.” Kit reports the shared change from 4 to 6 points in #6301. Kit will check and land it.
- 2026-12-23T14:04Z The owner in T643's thread, 2026-12-23T14:00Z: "Title: let's do 2px more."
  - Made in the shared control: 6 pt from the title's baseline to the subtitle's capitals, 4 before. Branch kit/t667-title-gap, 99bb63597, with its check and the design note.
  - It is in the joint run 1223x (134cea08c). It lands when that run is read.
- 2026-12-23T14:04Z assigned: coordinator
- 2026-12-23T15:06Z done

## Result

On main as e91a1d210: 6 pt between title and subtitle, the owner's word in T643's thread. Run 51351437019 read by the coordinator: green on arm64, x86_64 and macOS but for one test of T625's, which is not in what landed.
