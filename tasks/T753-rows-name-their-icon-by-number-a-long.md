---
id: T753
title: Rows name their icon by number: a long folder opens sooner, with less memory
status: done
owner: t389-perf
area: kit
created: 2026-12-23
updated: 2026-12-23T16:32Z
---

## Goal

A row names its icon by number, and each icon's drawing is sent once.

Measured on Files' first 12,000 rows (T734): three quarters of the time after the rows are prepared is one message of 32.5 MB to the framework's core. About 30 MB of it is the same few icon drawings, written out again for every row. With no icons at all, the first frame came 40 ms sooner (178 ms instead of 218) and the open folder held 75 MB less memory.

An icon element already sends its drawing once and names it by number. A row of a table, a list or a sidebar does not.

It serves the owner's rule that the Files app opens instantly (D91).

## Done when

- [x] The change of the protocol is written in a few lines and agreed with the coordinator before the code: how a record names an icon, when a drawing may be forgotten, and what an unknown number does
- [x] Built for tables, lists and sidebars, with checks: the drawing is sent once however many rows use it, and the pictures of every entry are the same as before
- [x] Measured again on Files' cold start: the first frame and the memory held, beside today's figures

## Log

- 2026-12-23T11:11Z The protocol is written and sent to the coordinator; no code before the answer.
  - A record's field may name its drawing by number, as an icon element does, with the same numbers and the same definition ahead of it.
  - The reconciler writes it for the fields a list's template binds to an icon, so tables, lists, sidebars and an app's own template lists need no change.
  - The core gives the record the drawing itself under a number never used twice, held by the list while a record names it, as decoded pictures are.
  - An unknown number draws no icon and keeps its place, with one line on standard error; the rest of the batch applies.
- 2026-12-23T11:13Z The coordinator agreed to the protocol, all six points, and to taking the records instead of copying them, as a commit of its own. Two checks added: the app's thread starting again with a list open, and a drawing that changes under the same name. Started on kit/t753-icons-by-number.
- 2026-12-23T11:20Z Built, not yet compiled: a row's record names its icon by number, the drawing is sent once, and a list holds it while one of its rows names it. On its own commit, the records are taken instead of copied.
  - Seen so far: 5 plain tests over a stand-in for the native side pass (table, list and sidebar each send a drawing once for 30 rows; one drawing shared by a table and an icon element; a changed icon reaches its row).
  - Queued on the build machine: the core's tests, and the parts for lists, tables and the canvas's reload, which now leaves a table open and compares its rows' icons.
- 2026-12-23T11:20Z Correction: nothing is queued. The build machine refused the job: 14 GB free, and no run starts under 15. The Rust has still not been compiled. Asked the coordinator where to build instead.
- 2026-12-23T11:21Z Pushed cdf91e0ff for a full hosted run, which the coordinator starts: it is the first compile of the Rust. Files' cold start is measured later, on the coordinator's word.
- 2026-12-23T11:52Z Run 51319855966 on cdf91e0ff: red in one place, the core's test code did not compile (four calls of a function with a new parameter). Everything else on arm64 is green, the new reload check and every entry's pictures included; x86_64 did not start.
  - Fixed, main merged, pushed as d0fc554ed. The core's tests are queued on the build machine (20261223-115146-a87e, 5th in line).
- 2026-12-23T12:02Z The core's tests pass on the build machine at d0fc554ed (20261223-115146-a87e): 255 passed, 0 failed, the four new ones about icons among them. Ready for the full hosted run, which the coordinator starts.
- 2026-12-23T14:59Z checked: The change of the protocol is written in a few lines and agreed with the coordinator before the code: how a record names an icon, when a drawing may be forgotten, and what an unknown number does
- 2026-12-23T14:59Z checked: Built for tables, lists and sidebars, with checks: the drawing is sent once however many rows use it, and the pictures of every entry are the same as before
- 2026-12-23T14:59Z assigned: t389-perf
- 2026-12-23T14:59Z On main as 2e8fedd4b (run 51347768497, both architectures and macOS, read by the coordinator). Left: Files' cold start measured again on the build machine, beside the figures of before; t389-perf takes it with its next job.
- 2026-12-23T15:05Z Files' cold start is measured again in the same job as T857, the way T734 measured it: 12,000 files, from the start to the first presented frame with the rows, memory held 1.2 s later, 12 starts each, before and after in turn. It waits for the build machine.
- 2026-12-23T15:47Z Files' cold start with 12,000 files, measured the way T734 did, on the Linux build machine, 12 starts each in turn, load about 3.
  - From the start to the first presented frame with the rows: 177 ms before (153 to 191), 135 ms with this change (125 to 148).
  - Memory the app holds of its own, 1.2 s later: 231 MB before, 110 MB with this change.
  - Processor time up to then: 200 ms before, 160 ms after.
  - Beside T734's figures, taken on another machine under a load of 18 to 47: 218 ms with the icons and 178 with none, and 75 MB less memory with none. Only the differences compare, not the times themselves.
  - Not read: the size of the message to the framework's core. My probe for it printed nothing.
- 2026-12-23T15:48Z checked: Measured again on Files' cold start: the first frame and the memory held, beside today's figures
- 2026-12-23T16:32Z done

## Result

Rows name their icon by number. Files' first frame with 12,000 files: 177 to 135 ms; memory 231 to 110 MB. On main.
