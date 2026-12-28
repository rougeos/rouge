---
id: D560
title: Start a rename with the name shown in Files
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D527]
specs:
  - specs/16-files-app.md
---

# Start a rename with the name shown in Files

Keep a hidden extension hidden when editing starts. Show extensions when two files would otherwise have the same name, and ask whether an added extension should replace the original or stay alongside it.

**Decided on 28 December 2026 by the owner in T634.**

## Context

A folder contains `Lake.jpg`, `Map.jpg` and `Map.pdf`. Shortening both Maps would make them look identical. Revealing a hidden extension only when someone presses Return would turn `Lake` into `Lake.jpg` just as they start typing.

## Options

The two previews showed the same list. One always revealed the full name during rename. The other started with the name in the list. The owner also considered always showing extensions or always hiding them.

## Why

The owner found a change in visibility during rename confusing and wanted to keep the two Maps distinguishable. The owner chose the second preview.

## Consequences

Typing `Shore` over `Lake` preserves the hidden `.jpg`. Typing `Shore.png` offers `Shore.png` and `Shore.png.jpg`. The same choice applies when typing `Map.png` over the selected part of `Map.jpg` leaves `.jpg` visible at the end.

The label of a file can change when a sibling is renamed. Check for matching names in the whole folder, even if a search filters out the other file. Keep the full name for actions and confirmation. Which extensions to hide by default remains open.

## Related decision and specification

This refines [D527](D527-confirm-extension-changes.md) and supersedes no earlier decision. See [Files, next interactions](../specs/16-files-app.md#next-interactions-under-review).
