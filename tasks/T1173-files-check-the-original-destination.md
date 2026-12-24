---
id: T1173
title: Files — Check the original destination before queuing a copy or move
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T02:03Z
parent: T797
---

## Goal

T1168 reproduced both files going to a different folder when a local caller used only the confirmed name. Connect the local folder chooser to the existing transfer preparation. Carry the actual folder choice across the wait. Before accepting the job, compare the identity of the open destination with that choice.

Keep the desktop dialog answer unchanged. The browser stays read-only until the transfer controls are approved and can handle Quit. Use generated files only.

## Done when

- [ ] A confirmed destination starts one group for the exact source entries. Changing the destination during confirmation, after confirmation or before queue admission never starts work in a replacement folder. Cover a missing identity and byte names.
- [ ] Canceling a request or retiring the source before admission starts no job. Repeated confirmation cannot duplicate the group. Already queued operations outlive the view. Check both copy and move with focused controller and filesystem coverage.
- [ ] Review the patch, confirm Linux results on both targets and land the change. Keep the visible commands and window verification with the design tasks.

## Log

- 2026-12-24T02:02Z started
- 2026-12-24T02:03Z T1168 also reproduced the wrong destination with a retained listing and delayed notifications. Compare the chosen folder itself before accepting the group. Existing confirmation and cancellation remain independent of the desktop transport.
- 2026-12-24T02:03Z Preparing a separate Linux arm64 replay using the existing generated Home cases from T1168. It will check the public transfer call and the identity at admission, including delayed watch events. The original diagnostic files remain unchanged.
