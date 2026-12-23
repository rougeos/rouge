---
id: T821
title: Caret: centered on the insertion point
status: queued
owner: no agent yet
area: kit
created: 2026-12-23
updated: 2026-12-23T12:50Z
---

## Goal

The caret stands on the insertion point, as on the Mac.

Our caret is 2 pt wide and is drawn from the insertion point to the right, so it touches the letter after it. The Mac's is centered on the point, 1 pt to each side (measured, kit/docs/caret.md). It shows in every text field, and most at the start of a line and between two narrow letters.

Found by the emoji picker's agent on 2026-12-23.

## Done when

- [ ] The caret is centered on the insertion point in every text input, at scale 1, 1.5 and 2, on whole pixels
- [ ] At the start and the end of a line it is not cut by the field's edge
- [ ] kit/docs/caret.md says so; the pictures and the caret's checks hold it
