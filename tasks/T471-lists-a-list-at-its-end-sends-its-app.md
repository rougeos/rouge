---
id: T471
title: Lists: a list at its end sends its app the same Range event about 190 times a second
status: in-progress
owner: t042-rebase
area: kit
created: 2026-12-22
updated: 2026-12-22T12:17Z
---

## Goal

Found while tracing the held input's failed run (T444), and true on main without it: a list that is scrolled to its end and its app are in a loop.

The list's element sends its app a Range event when the visible range differs from a value that is made anew each time the element is built. The app answers with a commit, the commit rebuilds the list, the new value differs again, and Range is sent again.

Measured by the held-input agent in Messages with its thread at the end: 9,164 Range events in 47 seconds, about 190 a second, nearly all the same one (first 601, last 600, for 600 rows). That is CPU and wakeups for every list at its end, on every platform, while nothing moves.

## Done when

- [ ] The cause confirmed and measured on main first: Range events a second and the process's CPU time over 10 idle seconds, for a list at its end and one in its middle, in Messages and in a small example.
- [ ] Fixed in the library: a list that is not moving sends no Range, at its end or anywhere; an empty range (first past last) is handled on purpose, not by accident.
- [ ] A check that fails before the fix: an idle list at its end sends no Range event and the app's process uses next to no CPU over a few seconds; in a part and a shard.
- [ ] Checked by the coordinator and on main; the apps' coordinator told.
