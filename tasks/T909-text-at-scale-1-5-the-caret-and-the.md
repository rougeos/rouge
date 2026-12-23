---
id: T909
title: Text: at scale 1.5 the caret and the selection's highlight are one pixel apart
status: queued
owner: t656-app-package
area: kit
created: 2026-12-23
updated: 2026-12-23T16:18Z
---

## Goal

At a display scale of 1.5 the caret and the highlight of a selection can start one screen pixel apart. At scales 1 and 2 they agree.

We ship scales between 1 and 2, so this is seen.

Found while T821 was measured on Linux: at 1.5 the caret's place along the line is off by up to a third of a point, on either side.

At that scale 38 older checks of the caret's height and of the selection's rows also fail, with and without T821's patch. They were written for scales 1 and 2. Which of them show a real fault is part of this task.

## Done when

- [ ] At scales 1.25, 1.5 and 1.75 the caret and the highlight start on the same screen pixel, in fields and text areas, light and dark
- [ ] The text field checks that were written for scales 1 and 2 also hold at 1.5, or say why a number differs there
