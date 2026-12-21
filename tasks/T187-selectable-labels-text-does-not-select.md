---
id: T187
title: Selectable labels: text does not select under the pointer in a headless session
status: queued
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-18T09:51Z
---

## Goal

Found during T181 (2026-12-18): a label with selectable text (the select-text class) at 13 pt showed no selection in a headless session under a slow pointer drag or a double click, so its highlight could not be measured.

Either selectable labels do not select under the pointer, or the test's synthetic pointer does not reach them.

By the code, a label's highlight is the whole line box (18 pt at 13 pt text) while a field's is now the caret's height (16 pt): the owner should see both side by side once a label can be selected.

## Done when

- [ ] Said which it is, with evidence: a bug in selectable labels or in the test input; fixed
- [ ] A check that a drag and a double click select text in a selectable label; a picture of a label's selection beside a field's at the same size, with both heights

## Log

- 2026-12-18T09:51Z assigned: kit coordinator
