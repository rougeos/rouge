---
id: T1164
title: Files — Create and open folders for a copy without overwriting another item
status: in-progress
owner: t641-rename
area: kit
created: 2026-12-24
updated: 2026-12-24T01:51Z
parent: T1160
---

## Goal

Files can already copy a single regular file between two open folders. A directory tree needs to preserve exact names and empty directories, reject copying into itself or a descendant, and stop if the destination changes.

Today creating a directory and reopening the name are separate calls. Compare the smallest practical Kit operations for identifying ancestors and opening a newly created directory. Explain remaining races on each supported platform. Leave the timing of the final name to Apps and the owner.

## Done when

- [ ] Trace an ordinary new folder, an occupied name, a link, a changed ancestor, a directory moved during the operation, a non-text name and copying a folder into its child.
- [ ] Tell Apps what guarantees are available, what needs a new operation, and what limitations would require a product decision. Leave the existing single-file behavior unchanged.

## Log

- 2026-12-24T01:46Z assigned: t641-rename
- 2026-12-24T01:46Z started
- 2026-12-24T01:46Z Started with the reading: one page in kit/docs/proposals, no code. T1070's patch stays first when its job ends.
- 2026-12-24T01:51Z The reading so far, before the page.
  - Linux 7.4 has no call that makes a folder and opens it at once (read: fs/open.c refuses O_CREAT with O_DIRECTORY; mkdirat gives no folder back). So there are two calls, and another folder can come between them.
  - Tried on this Mac with made-up folders: a folder made over any item, a broken link too, is refused as taken; nothing is followed.
  - A walk that compares each folder it enters with the folders of the copy that are open never copies into itself, also when the copy is moved into the source meanwhile. Looking only before the start is not enough, nor is comparing only the top folder.
  - A trial on Linux runs now (gh-51486103758): ext4, memory and a container's layers, and what Files can do with Node alone.
