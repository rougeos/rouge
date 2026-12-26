---
id: T1052
title: Files — Should Back and Forward highlight a replacement?
status: queued
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-26T12:23Z
parent: T117
---

## Goal

T1049 found that Back and Forward can highlight a completely different item at the old name, then remember it for the next launch. D517 covers reopening a saved window. Decide whether that rule also applies within a live browser window.

## Choice

You select Report.pdf, visit another folder and press Back. In the meantime a different item took its name. Should Files highlight it?

I recommend using the rule you chose for reopening a window. Keep the highlight after an edit in place. Clear it after a replacement or when Files cannot confirm the original. Some editors replace a document on save, so the highlight can disappear after a normal save.

Today even a folder named Report.pdf inherits the highlight. It can become the target of your next action. Nothing opens automatically.

In T1049 the check took about 16 ms for 12,000 selected items on a warm local disk. You could browse immediately while the highlights were pending.

1. Highlight only confirmed items, as when reopening Files.
2. Keep the highlight for the same name and kind, even after replacement.
3. Keep following the name alone on Back and Forward.

Lean: 1

## Answer

- 2026-12-26T10:15Z option 2: Keep the highlight for the same name and kind, even after replacement.

## Done when

- [x] Record what happens on returning to a folder after a replacement or an edit, including when an earlier selection could not be checked.
- [ ] Keep unrelated navigation, search and sort available. Give the chosen behavior checks for large selections, a change of folder during a check and a later restart.

## Log

- 2026-12-23T21:14Z asked: You select Report.pdf, visit another folder and press Back. In the meantime a different item took its name. Should Files highlight it? I recommend using the rule you chose for reopening a window. Keep the highlight after an edit in place. Clear it after a replacement or when Files cannot confirm the original. Some editors replace a document on save, so the highlight can disappear after a normal save. Today even a folder named Report.pdf inherits the highlight. It can become the target of your next action. Nothing opens automatically. In T1049 the check took about 16 ms for 12,000 selected items on a warm local disk. You could browse immediately while the highlights were pending. (1: Highlight only confirmed items, as when reopening Files.; 2: Keep the highlight for the same name and kind, even after replacement.; 3: Keep following the name alone on Back and Forward.)
- 2026-12-26T10:15Z answered: option 2 (Keep the highlight for the same name and kind, even after replacement.)
- 2026-12-26T12:23Z D531 keeps the highlight within the window only if the exact name and kind still match. Reopening a saved window follows D517. Separate checks before acting still apply.
- 2026-12-26T12:23Z checked: Record what happens on returning to a folder after a replacement or an edit, including when an earlier selection could not be checked.
