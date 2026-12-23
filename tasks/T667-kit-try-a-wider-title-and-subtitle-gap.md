---
id: T667
title: Kit — Try a wider title and subtitle gap in ToolbarTitle
status: in-progress
owner: t643-preview-window
area: kit
created: 2026-12-23
updated: 2026-12-23T07:05Z
blocked: Waiting for the owner’s spacing choice in T643.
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
