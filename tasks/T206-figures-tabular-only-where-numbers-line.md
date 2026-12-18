---
id: T206
title: Figures: tabular only where numbers line up one above the other
status: in-progress
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-18T22:49Z
---

## Goal

The owner, 2026-12-18, after asking why the 1 in the Tasks app's sidebar counts looked odd (Inter's tabular 1 is a separate, wider glyph): "For now, let's try to only use tabular nums when it's _really_ needed. Like when numbers are one above the other and need to match. We'll decide later if we do something about the 1."

## Done when

- [x] Tabular figures removed from row-end counts, badges, list markers and the Tasks app's list; kept in a table's number cells, the code view's line numbers and the window animation page's stacked values; the rule in kit/design and D62
- [ ] Proven on main's run

## Log

- 2026-12-18T22:24Z started
- 2026-12-18T22:24Z checked: Tabular figures removed from row-end counts, badges, list markers and the Tasks app's list; kept in a table's number cells, the code view's line numbers and the window animation page's stacked values; the rule in kit/design and D62
- 2026-12-18T22:24Z On main as d4d7eba7: type check clean, structure test passes.
- 2026-12-18T22:25Z Seen in the Tasks app's own window (its renderer's snapshot, the app left as it was): the sidebar's counts 11, 18, 58 and 5 in the font's own figures.
- 2026-12-18T22:49Z The push that carried this change had a board commit marked [skip ci] at its head, so no run started on main; one started by hand (gh workflow run kit.yml --ref main) at 22:49Z.
