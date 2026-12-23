---
id: T709
title: Files — Keep Quick Look on the current version of the selected item
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T10:09Z
parent: T650
---

## Goal

Connect the current folder listing to the item Quick Look displays. Keep a picture through an unrelated rename. Change it if the file at the same name is edited or replaced. Retain the selected thumbnail while the row scrolls away.

Reuse the shared reader in T706. Keep the design in T650 and the panel in Kit T102. Use generated files and a controlled reader to exercise changes before the decoder arrives.

## Done when

- [ ] Build a nonvisual source for the browser and dialogs. Keep filenames with the same display text distinct.
- [ ] Exercise selection changes, file changes during a read, closing and reopening, scrolling and cancellation. Show that no superseded item or thumbnail can return.
- [ ] Review the code with the shared reader and Kit panel. Land the checked Files change when its dependencies are available.

## Log

- 2026-12-23T10:06Z started
- 2026-12-23T10:06Z Working from main 7859d9759 with T706’s current openForQuickLook signature and T102 at f2f2b5fe9. The file version comes from the exact FolderEntry object, which T706 refreshes when a named picture changes. Reusing Kit’s cancellation signal and leaving decoding and panel ownership with Kit.
- 2026-12-23T10:09Z The standalone selection source uses a caller-supplied MIME hint. T524’s queue supplies a thumbnail only for the same path and exact entry. Once retained, the picture survives scrolling. Closing or changing selection aborts a pending open. Kit owns a handle after it has been returned.
  - Mac checks passed with the actual T706 reader and a controlled native open. The cases include equal labels with different byte keys, a late handoff, scrolling and a replacement under the same name. Checking the combined T706 and T707 branch with Kit T102 and T690 in an isolated copy.
