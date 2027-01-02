---
id: T3087
title: Tables and lists: a screen reader that remembers the rows hears of a new order
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T21:48Z
parent: T3075
---

## Goal

When the rows of a table change their order, a fresh question to the accessibility tree is answered right (T3075). On the bus only changed names were seen, and no word that the children changed.

A screen reader may keep the order that it has read and not ask again. Whether one then reads the old order is not known.

## Done when

- [x] Known what a reader that keeps the order of the rows (as Orca does) has after a new order, with a check that asks as it does
- [ ] If it keeps the old one: a new order is told in the way the accessibility bus has for it, without more work for apps that nobody listens to
- [x] Checked on both processors

## Log

- 2027-01-01T17:50Z started
- 2027-01-01T17:58Z Known: a reader that remembers the rows keeps the old order (x86_64, run 53176577896: libatspi with its cache switched on, Table and List, turn and swap).
  - Its children and each row's index stay as first read, 2 s after the change. The extents it reads are new, so its first row is drawn last. A fresh question is right.
  - No signal of the change arrives on the bus: no object:children-changed. Names that change do arrive.
  - Without the cache switched on, the same reader sees the new order.
  - Where: the renderer's Linux bridge, rune-a11y/src/linux/wrapper.rs, notify_children_changes: it tells only of children added and removed, so the same children in another order give nothing. Nothing is built yet.
- 2027-01-01T17:59Z Proven with a client that remembers the rows (run 53176577896): after a new order it still has the old order and the old number of each row, while the places are new. Our side never says on the bus that the children changed their order.
  - The repair is in the renderer's Linux part, as a patch: the rows that moved are told, and the one with the focus is never told as gone. First it is looked at whether the usual reader on Linux keeps the rows, and that it does not begin to speak at each new order. For desktop 94
- 2027-01-01T18:28Z checked: Known what a reader that keeps the order of the rows (as Orca does) has after a new order, with a check that asks as it does
- 2027-01-01T18:28Z checked: Checked on both processors
- 2027-01-01T18:28Z Built as a proposed renderer patch with its check (branch kit/t3075-row-order, c608d9ee1e).
  - Orca keeps the children (read in the sources of Orca 50.3 and at-spi2-core 2.60.8), and says nothing when told of children added or removed.
  - Check row-order with libatspi's cache on, runs 53178848956 (arm64) and 53178869876 (x86_64): 32 fail without the patch, 52 pass with it.
  - Nobody reading: 0 comparisons of lists, 200 with a reader (trial build).
  - The check is red until the pin has the patch, so they land together. The box gains one package (gobject-introspection).
- 2027-01-01T18:29Z The repair is a patch of the renderer (kit/t3075-row-order), read by the coordinator and taken for desktop 94. With a client that remembers the rows, 32 checks fail without it and all 52 pass with it, on both processors. The chosen row and the one with the focus are never told as gone, and with no reader there is no work.
  - By its source, the usual reader on Linux says nothing aloud at such a change; it was not run.
  - Left: the renderer's pin moves with desktop 94. A box without a role is T3088
- 2027-01-01T18:44Z The focused child is now found from the focused node up, not by walking every row (edfbb4c6f6). Check row-order run once more: 52 pass, 0 fail (x86_64, run 53180770841).
- 2027-01-01T18:44Z The last change is read and taken: the focused row is found from the focus up. The repair is a commit of our renderer fork now, local, and is pushed with desktop 94's pin
- 2027-01-01T21:48Z On main with desktop 94 (8bb87493d5), green on both processors. Open until it has been seen on image 44
