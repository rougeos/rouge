---
id: T2863
title: Context menu — Keep the folder row highlighted when picking an action
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T04:54Z
parent: T2417
---

## Goal

In the Files preview for T2417, keep Documents selected. Right-click Downloads in the list or sidebar and press Remove from Dock. Watch the targeted row during the press and dismissal. The owner sees it lose focus briefly.

Owner in T2417, 2026-12-31 at 04:51 UTC

Yes that's good. Ship it. One detail: clicking on a menu item unfocuses the row for just a few frames. We need to get kit coordinator on the case to get it fixed.

The entry is Apps/Files/Keep a folder in the dock on kit/t2417-keep-dock at 892f6e13f1. A ContextMenu with shouldFill wraps Table or Sidebar. Its single item changes the sample list of pinned folders while leaving the selected row alone. Check which part of the focus or highlight disappears before fixing it in Kit.

## Done when

- [ ] Reproduce or rule out an intermediate loss of focus or highlight frame by frame for Table and Sidebar, with a different row selected.
- [ ] Keep the intended row and keyboard focus consistent across choosing an item and cancelling. Check the shared control on both processors.
