---
id: T1973
title: List: the unread count reads on every accent, yellow included
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-31T22:16Z
blocked: the count at rest is a small design round that follows the owner's answer on a sidebar's long badge (T1974)
waiting: the owner
parent: T862
preview: canvas kit/t1973-unread-count: List: the unread count
---

## Goal

White on the yellow accent is hard to read: 1.9 to 1 in light, 2.9 in dark (measured under T862). A list's unread count is drawn so.

D250 says that no words are in the accent, only black or white. The count is a word on an accent fill, so the fill stays and the word's color is picked by the fill: black where the accent is light, white where it is dark.

The same rule holds for any text on an accent fill, a default button's title included. The look of today's buttons is the owner's: if a button's title would change for an accent, it is shown to the owner first.

## Thread

- 2026-12-31T22:16Z agent, iteration 1: The number of unread items in a list, on each color Setup offers: white as today, or black or white by the color?
  - A is today's. On gold, the default, the number is hard to read: 1.9 to 1 in light, where 4.5 is the usual least for text.
  - B takes black on every color but indigo, as the name of a selected row already does. It reads at 4.6 to 1 or better on every color. I would take B.
  - Selected rows are the same in both.
  - Not part of this: the check in a checkbox and the dot of a radio button stay white on light colors, as today. Say so if you want to see those as well.

## Done when

- [ ] The count of unread items reads at 4.5 to 1 or better on every accent, light and dark, on a selected row and beside it
- [ ] A check measures it for every accent
- [ ] Mail's, Messages' and Notes' lists show it

## Log

- 2026-12-27T06:08Z assigned: t1974-sidebar-badge
- 2026-12-27T06:44Z started
- 2026-12-27T06:44Z Cause: the count's number is always white (text-on-accent), not the accent's ink (accent-ink, T127). Drawing today beside the new one for the eight accents; its round goes out after T1974's.
- 2026-12-27T06:47Z Compare picture drawn (hosted job gh-52070644514, entry not yet on a branch).
  - With the accent's ink the number reads at 4.5 to 1 or better on all eight accents; red takes black (5.4).
  - On a selected row under violet, today's code would draw a white number on a white capsule. Violet cannot be chosen yet.
- 2026-12-27T06:57Z The pictures of the count on eight accents, light and dark, are looked at.
  - With the violet accent the count of a selected row is white on white today and cannot be read. That is repaired by itself in the next build and does not wait for the design answer.
  - Whether the count at rest turns black on light accents is the round.
- 2026-12-27T07:00Z The white-on-white number on a selected row (violet) is fixed apart from the round, as a patch handed to kit-coordinator.
  - The check was red with today's code (violet, 1.0 to 1) and green with the change.
  - Hosted job gh-52072000354: types ok, 201 component tests pass.
- 2026-12-27T08:15Z On main (ae8d13980): the count of a selected row reads with every accent, violet included. Left: the count of a row at rest, which is a small design round after T1974's answer.
- 2026-12-27T09:55Z blocked: the count at rest is a small design round that follows the owner's answer on a sidebar's long badge (T1974)
- 2026-12-31T22:14Z started
- 2026-12-31T22:14Z Making the canvas entry 'List: the unread count' on kit/t1973-unread-count: A white as today, B the accent's ink, on the accents Setup offers.
- 2026-12-31T22:16Z Entry 'List: the unread count' is on kit/t1973-unread-count (ebea7038a7): the nine colors Setup offers, A white as today, B black or white by the color; a row at rest and a selected row. Looked at off screen, light and dark.
  - B reads at 4.5 to 1 or better on all of them (also green, red and purple, which a wallpaper can give). Today's white is as low as 1.9 (Gold, light).
  - The shipped list draws as before. Waiting for the coordinator to look, then the owner's choice.
- 2026-12-31T22:16Z preview: canvas kit/t1973-unread-count: List: the unread count
- 2026-12-31T22:16Z assigned: kit-coordinator
