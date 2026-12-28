---
id: T1297
title: Files — What should happen to the original after a move to another disk?
status: done
owner: apps-coordinator
area: apps
created: 2026-12-24
updated: 2026-12-27T03:00Z
parent: T797
---

## Goal

On one volume Files can rename a file. Moving from Home to another disk needs a separate copy. T1295 found that the final name could still be absent after all the bytes had been written.

Decide what a person should expect after a verified copy of a regular file. A copy that cannot be verified, a changed source or an interrupted operation must leave the original alone.

## Choice

Windows normally copies to the other disk and then removes the original, freeing the space. A successful move in GNOME Files also leaves the file only at its destination.

I’d follow that convention. Only remove the original after verifying the destination and confirming the source has not changed. If either check fails, leave the original and explain what was copied. Trash gives an extra way back but keeps using space.

Which should Files do after a verified move?

1. Remove the original to free the space.
2. Put the original in Trash for recovery.

Lean: 1

## Answer

- 2026-12-27T02:54Z option 1: Remove the original to free the space.
- 2026-12-27T02:55Z option 1: Remove the original to free the space.; What does macOS do? I guess the other option is to only propose copy on drag and drop to external media so make it a 2 step operation to move.

## Thread

- 2026-12-26T12:08Z agent: Windows normally copies across disks and removes the original after a successful copy. GNOME Files also leaves the item at its new location. I’d follow that convention after checking the destination and that the original hasn’t changed. I’ve put that choice back in your inbox.
- 2026-12-27T02:56Z agent: Finder copies when you drag a file to another disk. Hold Command during the drag to move it. You can also copy with ⌘C, then move with ⌥⌘V in the destination. [Apple’s shortcuts](https://support.apple.com/en-us/102650) describe both.
  - I recommend an ordinary drop always copies across disks. An explicit Move would free the original space after verification. I’ll separate the gesture choice from what a verified Move does.

## Done when

- [x] Record the choice and its limits in the Files spec. Keep the existing refusal until the full operation can meet those limits.

## Log

- 2026-12-24T07:01Z started
- 2026-12-24T07:01Z asked: You choose Move to send a file from Home to another disk. Once Files verifies the new copy and confirms the original is unchanged, what should happen to the original? I recommend moving it to Trash. The file leaves its old folder and can be recovered, but it still uses space until you empty Trash. If the copy loses information, the original changes or Files cannot verify the result, keep the original and explain why. (1: Move the original to Trash automatically; 2: Ask before moving the original to Trash; 3: Remove the original permanently to free space; 4: Offer Copy Instead and keep the original)
- 2026-12-26T11:24Z answered: What's standard in other OSes?
- 2026-12-26T12:01Z [Windows](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-movefileexw) implements a cross-volume move by copying and deleting. [GNOME Files](https://help.gnome.org/gnome-help/files-copy.html) removes the source from its original folder on a move.
- 2026-12-26T12:01Z asked: Windows normally copies to the other disk and then removes the original, freeing the space. A successful move in GNOME Files also leaves the file only at its destination. I’d follow that convention. Only remove the original after verifying the destination and confirming the source has not changed. If either check fails, leave the original and explain what was copied. Trash gives an extra way back but keeps using space. Which should Files do after a verified move? (1: Remove the original to free the space.; 2: Put the original in Trash for recovery.)
- 2026-12-27T02:54Z answered: option 1 (Remove the original to free the space.)
- 2026-12-27T02:55Z answered: option 1 (Remove the original to free the space.); What does macOS do? I guess the other option is to only propose copy on drag and drop to external media so make it a 2 step operation to move.
- 2026-12-27T02:59Z D548 records removal only after verification of the copy at the requested name and confirmation that the same unchanged original can be removed. Kept the existing refusal for moves between volumes.
  - I answered the Finder question in the thread. T1931 asks about a drop gesture separately from the result of a verified move.
- 2026-12-27T03:00Z checked: Record the choice and its limits in the Files spec. Keep the existing refusal until the full operation can meet those limits.
- 2026-12-27T03:00Z done

## Result

D548 in 688064ef2 requires the verified copy and unchanged source before removal. Files still refuses moves between disks. T1931 covers how a drop requests a transfer.
