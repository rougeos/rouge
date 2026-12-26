---
id: T671
title: Kit — Quick Look changes the filename but keeps the old picture
status: done
owner: unassigned
area: kit
created: 2026-12-23
updated: 2026-12-23T07:05Z
parent: T650
---

## Goal

The owner in T650, 2026-12-23 UTC

“Up/down is still broken. The name changes but not the content.”

Show an Image from one of three 1440 × 900 SVG byte buffers. Switch to the next buffer in the same window. The title follows the selection but the picture stays behind. Drawing a new window for each selection hides the issue.

The Files agent spotted a request for the previous source in image.rs when replacing the source of a measured image. The latest sample also keys the image by filename. Check both paths. This blocks T650, the attachment dialog in T659 and confidence in turning pages in T643.

## Done when

- [ ] Reproduce on one surface. Compare visible pixels after A to B to C to A for equal-size images, with and without a new key. A stale completion cannot overwrite newer content.
- [ ] Supply the fix to the Files and Preview agents during their rounds. Keep rendering shared by all callers. Verify the library fix with the focused Kit checks.

## Log

- 2026-12-23T07:05Z done

## Result

The same fault as T672, opened by both sides in the same minute. T672 is the one that is kept: it has the fix's branch and the list of what the check must cover (a source swapped in place, and a new element in the same box).
