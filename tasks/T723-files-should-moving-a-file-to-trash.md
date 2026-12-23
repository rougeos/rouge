---
id: T723
title: Files — Should moving a file to Trash remove it from ordinary app access?
status: done
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T12:10Z
parent: T721
---

## Goal

Decide how much of Trash an app with general access to Home should see. T721 covers the trade-offs. The OS review of which files an app may send to Trash stays in Q179.

Start with files in Home. If an item cannot move safely, leave it where it is. Offer another name or location if putting it back would overwrite a file or the original folder is gone.

## Choice

After you move a document to Trash, should a sandboxed app with general access to Home still be able to browse that document and see its original location?

I recommend keeping Trash private from those apps. OS tested a standard Trash folder on the Home volume. With a change to the image, the test app could send a file to Trash and could no longer browse it there. A 300 MB file moved in under 0.1 ms. Programs outside the sandbox could still see it.

You would still see the folder in Home as Trash, in keeping with D90. I propose Undo and Put Back first. If a move is unsupported, keep the original. If restoring would overwrite a file, offer a different name or folder. Leave permanent deletion and automatic cleanup for a later decision.

1. Keep Trash private from sandboxed apps with general Home access
2. Let those apps browse Trash too

Lean: 1

## Answer

- 2026-12-23T12:00Z option 1: Keep Trash private from sandboxed apps with general Home access

## Done when

- [x] Record the owner’s expectation for access to discarded items and their original locations. Confirm the first scope for moving and restoring files.
- [x] Update the Files plan and coordinate the required storage and move operations with OS and Kit.

## Log

- 2026-12-23T10:27Z started
- 2026-12-23T10:27Z asked: When I move a document to Trash, should apps with general access to my files still be able to browse it and see where it came from? I recommend keeping Trash private. A regular folder in Home would be simpler, but an app with access to Home could browse or change its contents. OS is checking how to keep moves fast while protecting Trash. I propose starting with Home, Undo and Put Back. If a move is unsupported, leave the original alone. If a restore would overwrite another file, offer a different name or folder. Leave permanent deletion and automatic cleanup for a later decision. (1: Keep Trash private from ordinary app access; 2: Let apps with access to Home see Trash too)
- 2026-12-23T10:30Z reworded: After you move a document to Trash, should a sandboxed app with general access to Home still be able to browse that document and see its original location? I recommend keeping Trash private from those apps. OS tested a standard Trash folder on the Home volume. With a change to the image, the test app could send a file to Trash and could no longer browse it there. A 300 MB file moved in under 0.1 ms. Programs outside the sandbox could still see it. You would still see the folder in Home as Trash, in keeping with D90. I propose Undo and Put Back first. If a move is unsupported, keep the original. If restoring would overwrite a file, offer a different name or folder. Leave permanent deletion and automatic cleanup for a later decision. (1: Keep Trash private from sandboxed apps with general Home access; 2: Let those apps browse Trash too)
- 2026-12-23T10:30Z Reviewed the OS T724 trial on image c972fac7a. Today the normal move fails on the Home mount. With the trial mount option and a precreated per-account folder, an extra sandbox rule prevented the test app from seeing discarded items through its Home grant. The move itself took under 0.1 ms for 300 MB and for a directory of 2,000 entries.
  - The folder must exist before sandboxed apps start. Unsandboxed programs can still see it. A document-only grant could not use the portal for this operation. The prototype also allowed writes to a temporary masked directory that would be lost. Sent the latter concern to OS for follow-up.
  - D90 requires the user to see every entry. A visible Trash row in Home would represent the actual folder. No permission or storage choice has been made.
- 2026-12-23T11:21Z Kit flagged that GIO may choose a different Trash when an app gets its own data directory. Files has no GIO Trash call yet. Keep the Home-volume trial in T724 independent of the app’s private data folder. The owner’s choice remains open.
- 2026-12-23T12:00Z answered: option 1 (Keep Trash private from sandboxed apps with general Home access)
- 2026-12-23T12:07Z The owner, 2026-12-23 — “Keep Trash private from sandboxed apps with general Home access”.
  - Sent the Home storage and sandbox work to OS in T783 and the reversible operation to Kit in T784. Q179 remains separate.
- 2026-12-23T12:10Z checked: Record the owner’s expectation for access to discarded items and their original locations. Confirm the first scope for moving and restoring files.
- 2026-12-23T12:10Z checked: Update the Files plan and coordinate the required storage and move operations with OS and Kit.
- 2026-12-23T12:10Z done

## Result

D516 landed in c0cf39cd7. OS T783 and Kit T784 cover the Home storage and move operations. Permanent deletion and the portal remain separate.
