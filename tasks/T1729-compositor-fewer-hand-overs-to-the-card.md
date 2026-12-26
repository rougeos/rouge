---
id: T1729
title: Compositor: fewer hand-overs to the card in a picture
status: in-progress
owner: t1729-handovers
area: kit
created: 2026-12-26
updated: 2026-12-26T17:21Z
parent: T1566
---

## Goal

On one of the two real machines a picture now and then takes much longer than the others. The cause is known (T1582): the graphics library cleans up after a set number of hand-overs to the card, whatever else the picture does.

The trial with one window makes few of them. A real session makes many more, going by how often the long picture comes there. That number is worked out and was never counted.

So first the count: which step makes how many hand-overs, and what they grow with (windows, pictures of apps, blurs). The software painter makes the same calls, so a hosted machine can count them.

Then the cut. A change in the library we stand on is not wanted; a way to draw that does not ask for a hand-over is.

The bar is the owner's: 120 pictures a second with room to spare, also with a 5K screen.

## Done when

- [ ] The hand-overs of a pass are counted by the step that makes them, with one, three and six windows, the menu bar and the dock, with and without a blur, on both processor types
- [ ] What decides their number is said in one rule, held against those counts
- [ ] What can go without a change in the library is proposed with what it saves, and what was agreed is built, with the pictures the same to the byte
- [ ] A check holds the count for a fixed scene, seen red with one hand-over more

## Log

- 2026-12-26T17:21Z assigned: t1729-handovers
- 2026-12-26T17:21Z started
- 2026-12-26T17:21Z Began. Branch kit/t1729-handovers from main. First the count, with the measuring build of the T1582 trial.
