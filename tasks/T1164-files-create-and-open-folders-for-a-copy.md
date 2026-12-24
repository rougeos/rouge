---
id: T1164
title: Files — Create and open folders for a copy without overwriting another item
status: done
owner: t641-rename
area: kit
created: 2026-12-24
updated: 2026-12-24T05:05Z
parent: T1160
---

## Goal

Files can already copy a single regular file between two open folders. A directory tree needs to preserve exact names and empty directories, reject copying into itself or a descendant, and stop if the destination changes.

Today creating a directory and reopening the name are separate calls. Compare the smallest practical Kit operations for identifying ancestors and opening a newly created directory. Explain remaining races on each supported platform. Leave the timing of the final name to Apps and the owner.

## Done when

- [x] Trace an ordinary new folder, an occupied name, a link, a changed ancestor, a directory moved during the operation, a non-text name and copying a folder into its child.
- [x] Tell Apps what guarantees are available, what needs a new operation, and what limitations would require a product decision. Leave the existing single-file behavior unchanged.

## Log

- 2026-12-24T01:46Z assigned: t641-rename
- 2026-12-24T01:46Z started
- 2026-12-24T01:46Z Started with the reading: one page in kit/docs/proposals, no code. T1070's patch stays first when its job ends.
- 2026-12-24T01:51Z The reading so far, before the page.
  - Linux 7.4 has no call that makes a folder and opens it at once (read: fs/open.c refuses O_CREAT with O_DIRECTORY; mkdirat gives no folder back). So there are two calls, and another folder can come between them.
  - Tried on this Mac with made-up folders: a folder made over any item, a broken link too, is refused as taken; nothing is followed.
  - A walk that compares each folder it enters with the folders of the copy that are open never copies into itself, also when the copy is moved into the source meanwhile. Looking only before the start is not enough, nor is comparing only the top folder.
  - A trial on Linux runs now (gh-51486103758): ext4, memory and a container's layers, and what Files can do with Node alone.
- 2026-12-24T01:57Z The page is written: kit/docs/proposals/copying-a-folder.md on kit/t1164-folders, fd31d8503. It waits for the kit coordinator's reading and for Apps to say that it fits. Nothing is built.
  - One operation is missing: make a folder and get it back open. The rest Files can do on Linux with Node and the operations there are.
  - Another folder can take the name between making and opening. In 827,000 rounds with another program swapping without a pause the wrong one was opened 1,179 times, and its date of birth gave it away each time.
  - A look before the start does not keep a copy out of itself. Comparing each folder with the open folders of the copy does, in all three cases tried.
  - Not known: an item that is moved, during the copy, to a part that is done. Only the dates of the folders tell.
  - Tried on Linux (ext4, memory, a container's layers: gh-51486103758, gh-51486314495, gh-51486805304) and on macOS, on made-up folders. btrfs was only read.
- 2026-12-24T02:00Z Accepted by the kit coordinator, and Apps says that one operation fits. The build begins.
  - Settled with both: what fails after the folder was made is an outcome of its own, never 'failed'. A destination whose items cannot be identified is refused before anything is made. On macOS the call says at once that it is not there.
  - btrfs is seen now, on a Linux machine whose disk is btrfs: 323,000 rounds, the wrong folder opened 2,039 times, its date of birth told every time, the right one never refused. The three cases of a copy into itself end there too.
  - A btrfs subvolume inside the folder is opened, listed and filled as any folder.
  - New there: a folder that is open lists what it held when it was opened. An entry made since comes only when it is opened again or read from the start.
- 2026-12-24T02:06Z Written: createFolder in the core, its binding, the package's side and its README, with the rule that keeps a copy out of itself. kit/t1164-create-folder at ef4022067.
  - What fails after the folder was made is 'unproven', with a reason: another item, or the system's code. 'failed' means that nothing was made.
  - Every operation of the package takes the open folder as it is.
  - gh-51488315717 compiles it for the first time, runs the checks and leaves each look out once. The same checks then run on btrfs, from its test program.
- 2026-12-24T02:14Z Apps found a fourth case (T1175): a part of the copy that is finished and closed, moved to where the copy has not been yet, is copied once more. The rule in the README and on the page is now: compare with every folder the copy has made, by identity, until it ends.
  - A finished part that is moved away is missing from the copy; comparing what a folder holds before it is closed tells.
- 2026-12-24T02:17Z First compile read (gh-51488315717, ef4022067, arm64).
  - The core's file operations: 115 of 115, on ext4 and the memory file system. With another thread swapping, 20,000 rounds: another folder refused 57 times, never given.
  - Four of the looks left out one at a time: each is caught, by the check meant for it.
  - The package's tests: 74 of 74. Types, the interface, components, commands and Files' own tests (502) pass.
  - The apps package's tests failed: they need the module built for the checks, and this job had the product's. gh-51490063642 runs them with the right one, with clippy, and brings the checks' program along for btrfs.
  - No check covers two of the looks: that the folder is the person's own, and that it is on the same mount. Both need another user or a mount.
- 2026-12-24T02:29Z checked: Trace an ordinary new folder, an occupied name, a link, a changed ancestor, a directory moved during the operation, a non-text name and copying a folder into its child.
- 2026-12-24T02:29Z checked: Tell Apps what guarantees are available, what needs a new operation, and what limitations would require a product decision. Leave the existing single-file behavior unchanged.
- 2026-12-24T02:29Z Finished on my side: kit/t1164-create-folder at b1cef7b7f, for the seventh tree.
  - gh-51490063642 (arm64): the core's whole tests, clippy on the core and the module, the package 74 of 74, apps 76 and cli 83 pass. The apps package had failed only for want of the checks' build of the module.
  - On btrfs, with the program that job built: file checks 115 of 115, the folder's six times in a row; the package's 73, one skipped that needs a place without identities. 10,000 swaps there: another folder refused 21 times, never given.
  - Not run: x86_64, macOS (where the call is only ever 'unsupported'), and the kit run's volumes with a FAT and an exFAT stick.
  - No check covers the look at whose folder it is and at the mount.
- 2026-12-24T04:09Z blocked: Waits for the kit coordinator: it is in the seventh joint tree (8cb1dd2f5, d2bd2d65c), whose full run has still to show x86_64, macOS and the FAT and exFAT sticks. Nothing is left to do for the agent.
- 2026-12-24T05:05Z done

## Result

On main in 155b6b962, with the page on copying a folder; kit run 51506102329 and desktop run 51506106486, read job by job (Linux on both processors, macOS). Keeping the copy and clearing up after it are product questions with the owner.
