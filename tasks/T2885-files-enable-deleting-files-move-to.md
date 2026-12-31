---
id: T2885
title: Files: enable deleting files (Move to Trash, Trash view, and Empty Trash) on installed images
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-31
updated: 2026-12-31T07:23Z
parent: T1451
---

## Goal

Expose deleting files (Move to Trash, Delete Immediately / Empty Trash, keyboard shortcuts, and context menu) in the running Files app on Rouge images.

Owner, 2026-12-30 (M1 Air on Image 34):

we're missing a trash in the dock, and the ability to delete files from Files.

Coordinate with OS on the second half of T783 (which currently blocks T1451 by leaving fresh accounts without the private Trash mount) and with Kit on the Dock Trash item, so a user on M1 Air can move files to Trash, view Trash, put items back, and empty Trash from Files.

## Done when

- [ ] Coordinate with OS T783 so Trash is provisioned on fresh accounts in published images (unblocking T1451).
- [ ] Files exposes Move to Trash (context menu + keyboard shortcut), Trash view, Put Back, and Empty Trash / Delete cleanly in the running app.
- [ ] Verified end-to-end on a Rouge image on both architectures.

## Log

- 2026-12-31T07:19Z started: The owner reported missing Trash and file deletion on the Air with image 34. Start with the Files preview using sample items. Check the current Home controllers and agree with Kit on opening Trash and requesting Empty Trash from the dock.
- 2026-12-31T07:20Z Preparing a Files List preview over sample data on desktop 84. Keep the Trash location separate from ordinary Home folders. Put Back will offer another name when Home already has that item. Empty Trash is a design question only.
- 2026-12-31T07:20Z Kit and Apps agree that Files shows the confirmation before emptying and handles the items. The dock needs the empty or full state, a count for accessibility, Open Trash, a request to empty it, and a way for dropped items to reach Files without the dock reading paths. Confirm the source of the count with OS.
- 2026-12-31T07:21Z OS has started the second half of T783 for new and existing accounts. Kit is reviewing the dock in T2884. Proposed that Files provide a count while windowless and report unavailable separately. Verify the Home mount and both folders before presenting Trash as usable.
- 2026-12-31T07:21Z OS targets image 36 or 37 if more work is needed. New accounts will start with Trash and existing accounts will move once at sign-in. Images 33 and 34 can already read both layouts. Verify a missing private mount gives an unavailable status.
- 2026-12-31T07:22Z Proposed the Files interface to OS and Kit. Count payloads up to 1,000, including those missing their original location. Do not count a record without a corresponding item. Watch for changes while subscribed and release at sign-out. The dock requests confirmation in Files. A drop waits for an actual outcome and never silently retries.
- 2026-12-31T07:23Z The sample uses the existing List menu and a separate Trash table with original folders and dates. The preview offers the shortcut from T081 and Delete only while the list has focus. The Empty Trash dialog uses Kit’s Cancel default.
- 2026-12-31T07:23Z Correction from Kit after reading the drag support. The dock receives the dropped paths. It cannot pass the drag itself. Keep dropping unavailable until Kit supports dragging Files selections and Files can match the offer and identities. Open and request confirmation to empty can go first. Kit T2889 covers removing only the confirmed item.
