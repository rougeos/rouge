---
id: T2864
title: Typography — Review Inter and monospace together at the same point size
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T05:00Z
waiting: the owner
parent: T507
preview: canvas kit/t2864-mixed-text: Inter and monospace in one line
---

## Goal

Show a focused canvas for judging mixed text by eye. Put monospace commands, file names and numbers inside ordinary Inter sentences, on the same baseline and at the same nominal size. Include sizes people see in the desktop, including 11 pt.

Owner in T507, 2026-12-31 at 04:55 UTC

I still want a different task to review font sizes. The goal is to see mixed Inter/Mono text, and make sure that at a same font size they look roughly the same size. But that's a different task.

T2833 measured separate samples. This round needs mixed text in context and a visual decision by the owner. Keep Terminal’s 11 pt setting and its focus outline separate.

## Thread

- 2026-12-31T05:00Z agent, iteration 1: Inter and monospace in the same lines, at 11, 13, 14 and 16 points, light and dark.
  - The control at the top changes the monospace text in place, so a difference shows as a jump.
  - Same Size: both at the same size. Their letters come out almost equally high: Fira Code's capitals are 3% lower than Inter's, its small letters 1%.
  - As Today: we have a rule that draws code a point smaller beside 13 and 14 point text. That is what makes it look small there.
  - 3% Larger: Fira Code's capitals exactly as high as Inter's.
  - Monospace takes more width in any of them, since each letter has the same room.
  - your turn: which one looks right? My pick is Same Size everywhere, so the rule of a point less goes.

## Done when

- [ ] Give the owner an Open Preview entry with Inter and monospace mixed in the same lines at equal point sizes. Include realistic words and numbers, in light and dark.
- [ ] Record the owner’s visual judgment and any agreed next step. If a shared adjustment is wanted, account for the effect on wrapping and alignment before changing the scale.

## Log

- 2026-12-31T05:00Z started
- 2026-12-31T05:00Z preview: canvas kit/t2864-mixed-text: Inter and monospace in one line
