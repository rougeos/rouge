---
id: T739
title: Files — What should stay selected when a file is replaced while Files is closed?
status: done
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T12:10Z
parent: T737
---

## Goal

T737 restored a folder, its selected row and the sort order on the first listing. When the original was removed, nothing was selected. A different file at the same path became selected automatically on the next restore.

Choose the rule for restoring selections. This concerns highlighting an item only. Restoring a window must never open a document, grant access or repeat a file operation.

## Choice

You restart with Report.pdf selected in Files. While Files was closed, another file took its place. Should the replacement be highlighted?

I recommend restoring the selection only when Files can recognize the same item at that location. That avoids making a new item the target of your next action. Some editors replace a document when saving, so an ordinary save could also clear the selection. Checking identity may add work for large selections.

The current behavior follows the name. In T737 even a folder called Report.pdf inherited the highlight. Nothing opened or changed automatically.

1. Highlight only the same item at that location. Clear the highlight if unsure.
2. Keep the highlight if the name and kind still match, even after replacement.
3. Restore by name alone, as today.

Lean: 1

## Answer

- 2026-12-23T12:01Z option 1: Highlight only the same item at that location. Clear the highlight if unsure.

## Done when

- [x] Record the choice in the Files spec. Distinguish an unavailable folder, an edit and a replacement without assuming every filesystem offers a permanent identifier.
- [x] Give the implementation a check for large selections and restoring an older database, preserving unrelated work.

## Log

- 2026-12-23T10:59Z started
- 2026-12-23T10:59Z asked: You restart with Report.pdf selected in Files. While Files was closed, another file took its place. Should the replacement be highlighted? I recommend restoring the selection only when Files can recognize the same item at that location. That avoids making a new item the target of your next action. Some editors replace a document when saving, so an ordinary save could also clear the selection. Checking identity may add work for large selections. The current behavior follows the name. In T737 even a folder called Report.pdf inherited the highlight. Nothing opened or changed automatically. (1: Highlight only the same item at that location. Clear the highlight if unsure.; 2: Keep the highlight if the name and kind still match, even after replacement.; 3: Restore by name alone, as today.)
- 2026-12-23T11:05Z T740 measured the cost of checking the parent and selected items on a warm Linux filesystem. Restoring one selection took 0.48 ms extra. For 100 it took 1.32 ms and for 12,000 it took 126.80 ms. Checking only name and kind took 1.08 ms for 12,000.
  - An ordinary save by replacement and a different file both changed identity. An edit in place kept it. The measurements exclude SQLite, the first listing and rendering. No change to the current selection rule.
- 2026-12-23T12:01Z answered: option 1 (Highlight only the same item at that location. Clear the highlight if unsure.)
- 2026-12-23T12:07Z The owner, 2026-12-23 — “Highlight only the same item at that location. Clear the highlight if unsure.”
  - T785 covers the upgrade, interrupted and unavailable cases, and measurements at 1, 100 and 12,000 selections. T737 will recheck the reported replacement.
- 2026-12-23T12:10Z checked: Record the choice in the Files spec. Distinguish an unavailable folder, an edit and a replacement without assuming every filesystem offers a permanent identifier.
- 2026-12-23T12:10Z checked: Give the implementation a check for large selections and restoring an older database, preserving unrelated work.
- 2026-12-23T12:10Z done

## Result

D517 landed in c0cf39cd7. T785 covers implementation and older windows. T737 will repeat the replacement case.
