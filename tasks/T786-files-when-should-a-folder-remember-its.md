---
id: T786
title: Files — When should a folder remember its layout?
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T12:10Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T775
---

## Goal

Decide the scope of the view switch in T775. Reopening a window keeps its working view under D501. T637 covers sort order independently.

## Choice

You switch Pictures to Large Icons, then open Documents. Should Documents also use Large Icons?

I recommend one view per window. Columns stays on while you browse down a folder tree. An explicit “Remember for This Folder” could let Pictures open in Large Icons across windows without changing other folders.

Reopening a window restores the view you left it in. Sorting is a separate choice in T637. Icons always arrange themselves.

1. Use one view throughout this window, with an explicit option to remember a folder across windows.
2. Use one view throughout this window, with no folder preferences.
3. Remember each folder’s view automatically in this window only.
4. Remember each folder’s view automatically across windows.

Lean: 1

## Done when

- [ ] Record the answer and check navigation, new windows and restoring two windows with different views.

## Log

- 2026-12-23T12:10Z started
- 2026-12-23T12:10Z asked: You switch Pictures to Large Icons, then open Documents. Should Documents also use Large Icons? I recommend one view per window. Columns stays on while you browse down a folder tree. An explicit “Remember for This Folder” could let Pictures open in Large Icons across windows without changing other folders. Reopening a window restores the view you left it in. Sorting is a separate choice in T637. Icons always arrange themselves. (1: Use one view throughout this window, with an explicit option to remember a folder across windows.; 2: Use one view throughout this window, with no folder preferences.; 3: Remember each folder’s view automatically in this window only.; 4: Remember each folder’s view automatically across windows.)
