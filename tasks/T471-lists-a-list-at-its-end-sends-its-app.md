---
id: T471
title: Lists: a list at its end sends its app the same Range event about 190 times a second
status: in-progress
owner: t042-rebase
area: kit
created: 2026-12-22
updated: 2026-12-22T12:31Z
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

## Log

- 2026-12-22T12:17Z started
- 2026-12-22T12:20Z Started on kit/T471-range-loop (from origin/main f62c98f4).
  - The coordinator's question: is an empty range (first past last) meant, and what should the app be told past the last row?
  - Not meant. Range says the rows from first up to last (exclusive). The range is worked out from the list's row-height estimate (visible_rows), and only last is clamped to the count.
  - So when rows are taller than the estimate (Messages' bubbles), a list at its end has offset / estimate past the count: first 601, last clamped to 600. That is an accident of the clamp, not a value anyone chose.
  - What the app should be told at its end: the last rows, as many as the viewport holds at the estimate, ending at the count: [max(0, count - n), count). An empty range only for an empty list (0, 0).
  - Where the loop is: both lists (vlist in view.rs, tlist in template.rs) keep the last range sent in a Cell made each time the element is built, so every rebuild sends it again.
  - Measuring on main first (remote run 20261222-122037-6e8c): batches and Range events a second, and CPU, over 10 idle seconds at the end and in the middle, in Messages and a small example with rows taller than the estimate.
- 2026-12-22T12:31Z Measured on main (f62c98f4), remote machine, 10 s each; Range events counted by the lists probe (a scratch line on the remote only makes the template list record them as the vlist does).
  - Example, 600 rows taller than the list's estimate:
  - Idle, at the end and in the middle, both lists: 0 Range, 0 batches, 0.0 to 0.1% CPU.
  - With a counter elsewhere committing every 50 ms: 18.2 Range a second for 18.2 batches, the same range each time, at the end and in the middle, both lists; CPU 3.3 to 6.8%.
  - Template list at its end: range [627, 600], first past last. The VirtualList's rows are sized to the estimate, so its end range is [575, 600].
  - Messages (the test entry, worker model, under sway):
  - Idle at the end and in the middle: 0 Range, 0 batches, 0.0 to 0.2% CPU. Its end range is [600, 600]: 600 rows, an empty range.
  - Typing 20 keys over 10 s: 22 Range events (one a key), the same range each time.
  - So on main the Range is sent again on every run of the view (each commit, each key), unchanged, at the end or anywhere: one per rebuild, not a loop that feeds itself at rest.
  - The 190 a second the held-input agent saw were on its branch (T444), during typing with the input hold: as many view runs. Not reproduced at rest on main.
  - Fix: keep the range last sent per list across builds, and clamp it so first never passes last.
