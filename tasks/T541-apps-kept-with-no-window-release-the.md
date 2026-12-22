---
id: T541
title: Apps kept with no window: release the closed window's host and tree
status: done
owner: performance agent
area: kit
created: 2026-12-22
updated: 2026-12-22T22:06Z
---

## Goal

Found while fixing a check of T486 (an app may outlive its last window): when an app that stays running closes its last window, the renderer keeps that window's host and its last tree.

Measured in T486's step 1: 34.1 MB with the window open, 33.6 MB kept, so the close frees about 0.5 MB.

An app that is kept for hours with no window (Files, by design) should hold what it needs to open its next window fast, and not the whole tree of the last one. What is kept on purpose, and what is only not yet freed, is the first thing to find out.

## Done when

- [ ] What the renderer and the framework keep after the last window closes, by size, read with the memory tools we have
- [ ] What is released, and what the next window's opening time then costs, measured both ways
- [ ] The lifetime check's memory bound lowered to what is measured, with its argument

## Log

- 2026-12-22T16:59Z Found while proving T486's first step (2026-12-22): asked for idle, a window the app has closed times out in 3 of 5 rounds at 4 CPUs, never at 2 CPUs, and not when the app's last batch is delayed 300 ms after the close. The agent's reading, not proven: a batch that lands while the window is being torn down leaves its host marked as having work that no frame will ever do. To measure with this task: whether a kept app in that state is at rest (no CPU, no frames).
- 2026-12-22T17:44Z From T486's proof (2026-12-22, six rounds at 4 CPUs with the old check): a kept app whose closed window does not answer idle (1 round in 6: timed out after 5 s) is at rest all the same: under 10 ms of CPU in the 3 s after the close and in the 3 s after the wait, and its frame counter does not move over 6 s. So the fault is in the idle answer for a window the app has closed, not in the app.
- 2026-12-22T17:46Z Raised to now, 2026-12-22: the apps side measured the Files app kept with no window (1,000 files, two watches): 36.2 MB of private memory before its first window, 50.8 MB after one open and close, 163.3 MB after thirty. About 4 MB a cycle, without bound.
  - A lead from the Files agent, confirmed by the coordinator reading the reconciler on main: every host node is put in the reconciler's map of nodes when created, and only the root of a removed subtree is taken out of it (removeChild and removeChildFromContainer forget the child alone); the node's props, with their handlers and records, stay reachable for every descendant. React calls detachDeletedInstance for each host node of a deleted subtree, which today only releases image bytes.
  - So this is not only the kept app: any subtree removed in any app leaves its descendants behind. How much of the 4 MB a cycle is this, and how much the renderer's own kept host, is to measure.
- 2026-12-22T17:46Z assigned: performance agent
- 2026-12-22T17:46Z started
- 2026-12-22T17:46Z started
- 2026-12-22T17:50Z The apps side's control run, 2026-12-22 (the test's inspection turned off, to rule the instrumentation out): the same growth, 51.0 MB of private memory after the first close and 160.3 MB after the thirty-first, unchanged after 4 s at rest. So the inspection is not the cause.
  - The same run read the JavaScript heap: 12.9 MB before the first reopen, 23.1 MB before the thirtieth. So of about 109 MB of growth, about 10 MB is in JavaScript (the reconciler's map is there) and about 99 MB is native: the core's tree, the renderer's kept host, or what they hold (text, images, layers). The coordinator's reading: the reconciler's leak is real and the smaller part; the native side is where the measurement goes first.
- 2026-12-22T17:54Z Branch kit/t541-release-tree, head ce2368af ([skip ci]); measuring job 20261222-175355-913d submitted.
  - The lead holds, in the reconciler we pin (react-reconciler 0.34): after the commit, React visits each fiber of a deleted subtree and calls detachDeletedInstance for every host component in it, the root included. It is reached only through a parent's deletions, never for a node still mounted. removeChild sees the root alone. So the fix is to forget each node in detachDeletedInstance (commit 8b0d36f6).
  - A message for an id that is gone: the handler's lookup returns at once. The one exception is 'rows', which is answered so that a frame waiting for rows does not hang. Nothing else reads the map.
  - The core's tree deletes a removed subtree recursively, with its inputs, rows, lists and arrangements. Reading it shows no table that keeps the removed nodes.
  - New counters: stats.nodes (the reconciler's map), and an inspect op 'memory' with the core's tables, the backend's editors, and glibc's bytes in use against those it holds free. The lifetime app takes LIFETIME_ROWS (that many buttons, each with a handler) and a 'memory' command (JS heap after a forced collection, the map's count, live HostNodes).
  - The check, kit/packages/react/test/forget.test.mjs, is part of npm test: after a subtree's removal, the map's count is back to its value before the subtree, exactly, and so is the count of live HostNodes.
  - The job measures, at 4 CPUs, thirty cycles with 1,000 buttons, before and after the fix: private memory by mapping, the JS heap, the map, the core's tables and malloc's in-use bytes.
- 2026-12-22T17:58Z Waiting: job 20261222-175355-913d is fourth in the remote machine's line for a slot (submitted 17:53Z). Meanwhile I'm reading the renderer's close path: release_gpu_when_closed destroys the window and its GPU device on close, and an open recreates them.
- 2026-12-22T18:08Z Job 1 (20261222-175355-913d, at 4 CPUs, 1,000 buttons, thirty cycles, before and after the reconciler's fix):
  - The check fails before the fix: after one removal 152 nodes where 2 were expected; after thirty cycles 4,652 where 152 were; after a full unmount 4,651 where 0 were.
  - Private_Dirty from the first close to the 30th: 85.0 to 157.1 MB before (+72), 82.8 to 106.2 MB with the fix (+23).
  - JS heap in use after a forced collection: 7.9 to 42.7 MB before, 6.7 to 6.2 MB with the fix. The map grew 2,000 a cycle before (60,000 at the 30th, as many HostNodes alive) and stays at 0 with it.
  - The core's tree holds 0 nodes after every close, both ways: not a source.
  - Native, both ways: malloc's bytes in use go from 30.2 to 44.7 MB in one step between cycles 10 and 20. glibc holds about 42 MB free from the first close on, the open window's peak not given back. That free memory is most of the difference between the windowless start (33 MB) and the first close (83 MB).
  - The reopen's first frame is unchanged: a median of about 64 ms before and 59 ms with the fix.
  - Job 2 (20261222-180841-4ace) runs eighty cycles with the fix, then trims the allocator: whether the native step is bounded, and how much the free memory is.
- 2026-12-22T18:09Z First split, from the agent's job on the remote machine (an app with 1,000 buttons opened and closed thirty times, 4 CPUs): private memory from the first close to the thirtieth grows by 72 MB before the fix and by 23 MB with the reconciler's fix. The JS heap went from 7.9 to 42.7 MB and is flat at 6.5 MB with the fix; the reconciler's table kept 2,000 nodes a cycle, all alive, and keeps none now. The core's tree is empty after every close, both ways.
  - What is left is native and the same both ways: the bytes in use step from 30 to 45 MB once between the tenth and twentieth cycle, and the allocator holds about 42 MB free from the first close on, the open window's peak not given back.
  - Ruled by the coordinator: the reconciler's fix lands now on its own branch with its failing-first check, after the parts where subtrees leave mid-animation are run ten times at 2 and at 4 CPUs; the native side follows from the agent's second job (80 cycles, then a trim).
- 2026-12-22T18:11Z The reconciler's fix is on its own branch for landing: kit/t541-forget, head 4f2ede9c, from main, [skip ci].
  - It holds the fix, forget.test.mjs, stats.nodes, and a Note in kit/docs/changes.md: a late event no longer calls a removed descendant's handler. The commit lists each message that can still arrive for a removed id and what it does now.
  - The parts job the coordinator asked for, where subtrees leave while something happens to them (menus, dialogs, cross-fade, animated number, closing, lifetime, canvas reload; lists and windows), costs about 90 minutes of slot time for the first set at 10+10 rounds, and 2 h 15 more for lists and windows. A split is proposed to the coordinator; job 2 runs first.
- 2026-12-22T18:11Z On the coordinator's word, job 3 is cut to about 35 minutes. On kit/t541-forget it runs the first set (menus, dialogs, cross-fade, animated-number, closing, lifetime, canvas-reload) three rounds at 2 CPUs and three at 4, then lists and windows once at 2 CPUs. The workflow on both architectures is the rest of the proof. It goes in after job 2, which is fourth of five in the line.
- 2026-12-22T18:16Z A change of plan by the coordinator: the reconciler's fix goes straight to a workflow run on its own branch instead of a 35-minute job on the remote machine, since the workflow has runners free (main's last run: 16 minutes, no job waiting) and the remote line is five deep.
- 2026-12-22T18:17Z On the coordinator's word, job 3 is dropped and the workflow is the proof for the reconciler's fix. kit/t541-forget has main merged; head 88da4703, with [x86_64-now] in its message, starts the run: every part once on both architectures. Job 2 (the native side) keeps its place in the remote line.
- 2026-12-22T18:21Z Job 2 (20261222-180841-4ace, with the fix, 80 cycles, 4 CPUs):
  - forget.test.mjs: 3 of 3 pass.
  - Private_Dirty after a close: 84.7 MB at the 1st, 93.0 MB from the 5th to the 35th, then 106.9 to 107.1 MB from the 40th to the 80th. JS heap in use flat at about 6.2 MB, the map at 0, the core's tree at 0.
  - The one step is a single allocation of glibc's own mappings doubling: mmapped bytes go from 14.7 to 28.6 MB between cycles 35 and 40, exactly the step in bytes in use (30.8 to 44.7 MB). In job 1 the same step came between cycles 10 and 20. Nothing grows over the 40 cycles after it. A table grown with the count of windows would have doubled again by then, so it looks bounded. Its owner is not named yet.
  - malloc_trim after the 80th close: 107.1 to 84.5 MB (-22.6 MB, all from [heap]); glibc then still reports about 43 MB free.
  - Job 4 (20261222-182104-46b9): 120 cycles, the large mappings named by their first bytes, then ten cycles trimmed at each close, with the trim's time and the next open's.
- 2026-12-22T18:27Z Job 4 (120 cycles, 1,000 buttons, 4 CPUs; run 20261222-182104-46b9): the step is one block, and it is bounded.
  - One glibc block, served by mmap: 13.9 MB from the first open, realloc'd once to 27.7 MB between cycles 5 and 10 (mallinfo's mmapped rose 14.7 to 28.6 MB, exactly its growth). It did not move again through cycle 130.
  - Its first word past glibc's header is a counter that grows by about 2,000 a cycle, the host nodes made by one open (20k at the doubling, 257k at cycle 130). The rest of its first 48 bytes are zero.
  - So it is bounded by the largest window, not by the count of windows: 13 times as many nodes were made after the doubling with no growth. The cycle of the doubling differs between runs (5-10, 10-20, 35-40), which fits a hash table rehashing with a random seed.
  - Not yet named: a further job reads its tail (a hash table's control bytes) and finds what holds a pointer to it.
  - malloc_trim(0) at a close: 1.7 to 6.0 ms (median 3.7 ms over 10). It gave back 19.5 MB of private memory at cycle 120.
  - The next open after a trim: median 54.0 ms, against 56.3 ms for the ten opens before without one. No cost seen.
  - This job forced no garbage collection, so its private memory (96 MB at cycle 1, 188 to 213 MB later, falling at each major collection) is not comparable with job 2's; its malloc figures are (in use 30.2 to 46.4 MB, 41 MB held free).
- 2026-12-22T18:32Z Its run was cancelled while it waited in the queue (about 20 jobs at once for the whole repository, eight runs waiting). It is checked with three other landings in one run on a combined branch (kit/train-1222a, run 51137026675), which the coordinator reads and lands from.
- 2026-12-22T18:32Z The workflow proof of the reconciler fix moved to the coordinator's train kit/train-1222a (run 51137026675), which carries kit/t541-forget at 88da4703. The coordinator cancelled the branch's own run and reads the train's run itself.
  - A run on kit/t541-release-tree was started by my merge push ff478268, which lacked [skip ci]. The coordinator cancelled it, and every push there now carries [skip ci].
- 2026-12-22T18:45Z The block is named: kit-core's Tree.nodes, a HashMap<NodeId, Node> (jobs 5 and 6, runs 20261222-182833-68e9 and 20261222-183541-6ebf).
  - Job 5 found what points into the block: one word in the main heap, then the words 0x1fff, 0x1ba7, 0 and a random hash key. That is a hashbrown table of 8,192 buckets (mask 8,191) holding 0 items, with 7,079 inserts left before it next grows.
  - Its control bytes start 28,377,088 bytes into the block, so 3,464 bytes a bucket. Job 6 measured size_of::<(NodeId, Node)>() = 3,464 (Node 3,456, Props 3,360).
  - 4,096 buckets give 13,862 kB and 8,192 give 27,720 kB: the two sizes seen.
  - The first word is the key of a removed entry, a node id, which is why it grows by the nodes made at each open.
  - So it is ours, not the renderer's. A map never shrinks, so it keeps room for the largest tree ever shown; the tombstones of removed nodes make it grow once at a random cycle. Bounded, not a leak.
  - The core's own counts stay right (0 nodes after a close); only the table's capacity is kept.
- 2026-12-22T18:46Z The native 14 MB block is named: the core tree's own map of nodes. Each entry is 3,464 bytes, the node's props stored inline being 3,360 of them; the map never shrinks, so it keeps room for the largest tree ever shown, and it grew once when removed entries' marks filled it. Proven from the block's size (4,096 and 8,192 buckets give exactly the 13.9 and 27.7 MB seen), the one pointer into it, and the measured size of an entry.
  - Ruled: when the tree is empty the map is replaced by an empty one, and memory is given back to the system after the last window's close (3.7 ms, no cost to the next open), now; the node boxed in the map next, on a measurement of frame times; the props' own size is a task of its own (T566).
- 2026-12-22T18:50Z Cut 1 and the release, as the coordinator ruled (#2808), committed as c76307a7 on kit/t541-release-tree ([skip ci]).
  - kit-core: when an Op::Remove leaves the tree with no node, Tree.nodes is replaced by an empty map. New core test a_tree_left_with_no_node_gives_its_map_back.
  - backend-rune: when a batch empties the tree of an app kept with no window, closing::tree_emptied starts a thread that calls malloc_trim(0) 200 ms later, unless the window is open again by then.
  - Where it runs: after close_requested has answered Close and the window has been torn down, and never inside a frame's commit. It is compiled for glibc only, and nothing runs on other targets.
  - lifetime.py gains the cycles case: 1,000 buttons, 30 cycles. Its rooms are provisional until job 7 (run 20261222-184954-e235) measures five runs at 4 CPUs and two at 2, then the seed with the map kept.
- 2026-12-22T19:06Z Job 7 (run 20261222-184954-e235, c76307a7): cut 1 and the release work, but 14 MB still grows over 30 cycles.
  - Core test: 15 of 15 pass with the fix. Seeded (the tree.rs change reversed), a_tree_left_with_no_node_gives_its_map_back fails.
  - Cycles case, 1,000 buttons, private memory in MB as start / first close / 30th close:
  - With the fix, 4 CPUs, five runs: 33.0-34.4 / 41.8-43.3 / 56.7-58.0. Growth 13.7 to 16.1 MB.
  - With the fix, 2 CPUs, two runs: growth 8.1 and 13.7 MB.
  - Seeded with the map kept, 4 CPUs, two runs: 33 / 57.0-57.4 / 83.6-85.0. Growth 26.5 and 27.6 MB; the first close keeps 24 MB, against 8-10 MB with the fix.
  - So the fix keeps 14 MB less at the first close and about 27 MB less at the 30th. The 30 cycles take 4.0 s.
  - The verdict line cut the native figures off, so they now print on a line of their own. Job 8 (run 20261222-190641-8f4a) samples every 5 cycles to 60 to find where the remaining growth goes.
- 2026-12-22T19:09Z The reconciler's fix landed on main as 6ff61289 from the combined run (the unit test 'unmounting the whole tree forgets every host node' passes on both architectures). The native cuts go on.
- 2026-12-22T19:10Z The apps side measured Files (1,000 entries, 60 closes) before and after the reconciler fix, same native build: the worker's heap at the end fell from 63.1 to 28.1 MB, but the process's private memory still rose from 59.8 to 253.8 MB (before: 56.3 to 260.9), about 3.2 MB a close, not leveling. The block named so far (the core's node map) is bounded at 27.7 MB at most, so it does not explain this. Ruled: cut 1 with the trim is measured against this case before anything else; if the growth remains, the cause is not named and a heap profile between closes 10 and 30 comes next.
- 2026-12-22T19:15Z Job 8 (run 20261222-190641-8f4a, c76307a7): with cut 1 and the release, the lifetime app's memory levels off.
  - Private memory after each close, 1,000 buttons, collected: 33 MB at the start, 40 at close 1, 46 at 2, 53 at 10, then 55 MB flat from close 15 to close 60.
  - The core's tree is at 0 after every close. glibc's in-use bytes go from 8.8 to 15.8 MB at close 1, then 16.8 at 60. The release took 0.3 to 1.0 ms each time.
  - What grows is the main heap's dirty pages, 18 to 30 MB, over the first 15 closes, while glibc holds 52 MB free: freed memory on pages that a live allocation still holds, which a trim cannot give back. It stops growing at close 15.
  - Next, the Files case the coordinator asked for: job 9 (run 20261222-191510-1600), 1,000 entries, 60 closes.
- 2026-12-22T19:22Z The Files case measured with the first native cut and the trim in (1,000 entries, 60 closes): private memory 45.2 MB after the first close, 80.4 at 10, 146.1 at 30, 233.5 at 60. It still climbs 3.2 MB a close, of which 1.9 MB is memory in use; the allocator holds only 10 to 20 MB free throughout and the core's tree is empty after every close. So it is a leak of live native memory, not fragmentation.
  - The lifetime app with 1,000 plain buttons levels at 55 MB from close 15, so the difference is the template list Files shows its entries in. A first reading of the code: the template list's scratch, keyed by the list's node, is never removed when a list goes.
  - Ruled: name the holder by counts at two closes (and all of the 3.2 MB, by kind of mapping), show the leak in a kept app with a template list and nothing of Files as a check that fails today, then fix it where the holder is. The second cut waits.
- 2026-12-22T19:24Z Job 9 (run 20261222-191510-1600): the Files case, 1,000 entries, 60 closes, with cut 1 and the release.
  - Private memory at closes 1, 10, 30 and 60: 45.2, 80.4, 146.1 and 233.5 MB. glibc's in-use bytes: 14.9, 32.5, 70.4 and 127.0 MB.
  - So 3.2 MB of private memory a close, 1.9 MB of it in use. glibc holds only 10 to 20 MB free, and the core's tree is at 0: live native memory left by each window.
  - The lifetime app with 1,000 buttons levels off at 55 MB; Files shows its entries in a template list.
  - Committed 8e607e27 (the memory op counts the template lists' scratch trees and actions, rows' tables and the shared maps) and cbff16b3 (lifetime app: a 1,000-row template list; check lifetime.sway.list-cycles, private memory at close 30 within a room of close 10, room provisional).
  - Job 10 (run 20261222-192418-ecd4): both cases, the tables at closes 1, 10 and 30, private memory by mapping at closes 10 and 30, and what grew between them.
- 2026-12-22T19:29Z Main's run 51144959754 read: the reconciler's fix is in with every job green.
- 2026-12-22T19:36Z Job 10 (run 20261222-192418-ecd4) names the Files leak: the template lists' scratch trees, never dropped.
  - Files, 60 closes: the backend keeps one scratch tree per template list ever opened, two per window. At close 60: 120 scratch trees, 24,349 scratch nodes, 2,219 row actions, 120 entries in rows.rs's lists and in each shared scroll, range and rect map. The core's tree is at 0.
  - By mapping, closes 10 to 30: the main heap +38.2 MB (1.9 MB a close, glibc's in-use growth: the scratch trees); anonymous mappings +19.9 MB (1.0 MB a close, new 256 KB and 1.26 MB maps); the rest +0.3 MB.
  - The 1.0 MB of anonymous maps is not named. The worker's own heap, as Files' check reports it, grows 0.24 MB a close.
  - The lifetime app with a 1,000-row template list shows it without Files: 20 rows, 140 scratch nodes a close; heap +18.8 MB from close 10 to 30, anonymous maps flat. lifetime.sway.list-cycles FAILS today: growth 18.7 MB against a room of 8 MB.
  - Fix committed as 993498bb: the core counts the nodes it deletes, and a batch that deleted any sweeps the tables of ids no longer in the tree (template scratch and actions, rows.rs's lists and busy, the shared scrolls, at_end, ranges, rects, offsets and targets).
  - Job 11 (run 20261222-193600-812c): the list case five times at 4 CPUs and twice at 2, the buttons case three times, then Files' 60 closes with the tables.
- 2026-12-22T19:37Z The holder of Files' growth is named by counts: the backend kept a scratch tree for every template list ever opened and never dropped it. After 60 closes: 120 scratch trees, 24,349 nodes, while the app's own tree was empty. That is 1.9 MB of the 3.2 MB a close; 0.24 MB is Files' worker; about 0.75 MB a close is not named yet.
  - A kept app with a 1,000-row template list and no Files shows it too, and its new check fails on today's code: 18.7 MB of growth over 20 closes against a room of 8 MB.
  - The fix is written (the backend drops its entries for nodes the tree no longer holds) and its proof job is running. The coordinator asked for the sweep's cost and for the unnamed part to be measured again after it.
- 2026-12-22T19:40Z Per the coordinator (#2903), the sweep is replaced before measuring it: committed 4f394825 ([skip ci]).
  - An Op::Remove now reports the nodes it deleted as Effect::Deleted, the subtree's root and every descendant. The backend removes exactly those ids from its tables, so the work grows with the deleted nodes and not with the tables.
  - A deleted list's scratch tree takes its row actions with it. BindTarget::ALL lists every target, guarded by an exhaustive match, for the bindings keyed by (node, target).
  - The removal is counted and timed in the backend's stats and in the inspect memory op.
  - Job 11, which measured the replaced sweep, was stopped before it started.
  - Job 12 (run 20261222-194039-0751) measures:
  - the cost with 10,000 live entries (a crate test kept out of the repository);
  - the list case 5 + 2 runs and the buttons case 3;
  - Files' 60 closes with tables and mappings;
  - the demo's React list scrolled, async and sync, with the removal's cost per op.
- 2026-12-22T19:46Z Job 12 (run 20261222-194039-0751, 4f394825): the list fix holds, and the removal is cheap.
  - The removal's cost, with 10,000 live entries in each table: a node with no entries, median 0.08 µs; a node with entries, median 0.25 µs (p99 0.38 µs); a 3,000-node close in one op, 233 µs.
  - Scrolling the demo's React list (rows unmounting): mean 0.17 to 0.33 µs an op of 4 nodes, worst 7.1 µs.
  - lifetime.sway.list-cycles after the fix: growth 0.38 to 1.36 MB in seven runs, against 18.7 MB before. All PASS; room set at 4 MB.
  - lifetime.sway.cycles: ten runs give growth 8.1 to 16.1 MB and a first close of 7.7 to 14.0 MB; with the map kept, 26.5 to 27.6 and 23.7 to 24.5 MB. Rooms set at 20 and 18 MB (22215257, ecf46bb0, also in kit/docs/ci.md).
  - Files, 60 closes, private memory at closes 1, 10, 30 and 60: 43.5, 61.6, 86.6 and 118.1 MB (before: 45.2, 80.4, 146.1 and 233.5). In use flat, 12.8 to 15.5 MB; no scratch tree left.
  - What remains, about 1.25 MB a close, is in anonymous mappings, mostly new 256 KB maps (a V8 heap page's size). Files' worker heap rises 12.1 to 33.6 MB over 60 closes. Not yet named by object: I've proposed heap snapshots of the worker at closes 10 and 30 to the coordinator.
- 2026-12-22T19:46Z The fix is measured. A kept app with a 1,000-row list now grows 0.4 to 1.4 MB over 20 closes (18.7 MB before); the backend's tables are empty after every close. Files after 60 closes: 118 MB private (233 before), memory in use flat at 15.5 MB (127 before).
  - The fix removes exactly the nodes deleted, at 0.08 to 0.25 µs a node; the coordinator read the change whole.
  - What still grows in Files, about 1.25 MB a close, is the worker's JavaScript heap with its pages; two heap snapshots will name the holder.
  - Open before the run: the 1,000-button case's bound was loosened after failing, and must be judged where the app has levelled instead.
- 2026-12-22T19:48Z The coordinator accepted 4f394825 (#2930) and asked for two things before the workflow run. Both are in job 13 (run 20261222-194806-e675).
  - The buttons case's rooms, argued again: judge where the app levels off, over 60 closes, with ten good runs, three seeded with the node map kept, and three with the reconciler's forget undone.
  - Files' worker heap: V8 heap snapshots at closes 10 and 30, diffed by constructor and retainer. The snapshot line goes into reopen.ts in the job only, never committed; the apps coordinator is told.
- 2026-12-22T19:56Z Job 13 (run 20261222-194806-e675):
  - Files' worker heap, snapshots at close 10 and close 30: live objects 11.4 to 11.8 MB, 0.02 MB a close, mostly compiled code and the current folder listing. Nothing accumulates, of Files or of our packages.
  - The remaining 1.1 MB a close of anonymous memory is the worker's uncollected garbage (its heapUsed rises 12.1 to 33.6 MB while the live set stays flat).
  - Buttons case, 60 closes. Ten good runs: close 40 to 60 grew -0.3 to +1.8 MB, and close 60 sat 20.1 to 24.1 MB over the start.
  - Reconciler seed (a leak at each close): +51.3 MB late, 170 MB over the start. Node-map seed (bounded): -1.4 to +0.3 MB late, 47.1 to 50.8 MB over the start.
  - The case is now judged on late growth within 8 MB and close 60 within 34 MB of the start. Committed c2c040ae, after the merge of main 71b18cf6.
  - Workflow run 51154861522 on c2c040ae ([x86_64-now]), on the coordinator's word.
- 2026-12-22T19:56Z The worker's heap, from two snapshots 20 closes apart: live objects grew 0.02 MB a close; nothing of Files and nothing of the framework's packages accumulates. What still grows (about 1.1 MB a close) is garbage the JavaScript engine has not collected yet. The proof (a forced collection at each close) and a measured choice of what a kept app should do when its last window closes are asked as the next job.
  - The 1,000-button case is now judged where the app has levelled: growth from close 40 to 60 within 8 MB (good runs -0.3 to +1.8, the seeded leak +51) and close 60 within 34 MB of the start (good runs 20 to 24, the bounded fault 47 to 51). Accepted by the coordinator. Run 51154861522 is the landing's run.
- 2026-12-22T20:02Z Job 14 started (remote run 20261222-200156-6c45), on the coordinator's word (#2966):
  - Files over 60 closes, with the worker's heap collected at each close: a major collection, then a last-resort one;
  - against a cap on the worker's young generation (6 MB), then on its old generation (48 MB);
  - against nothing, twice.
  - Each run gives private memory at closes 10, 30 and 60, the close's time, the collection's time, and the heap's spaces.
  - The size of the main thread's isolate is measured too: in the worker model it is held in the native loop, and JavaScript cannot reach it.
  - The hooks are patched in the job only and committed nowhere.
- 2026-12-22T20:08Z Job 14 (run 20261222-200156-6c45, passed, 0 failures in each trial):
  - The hook on the window's release never ran: the person's close marks the window hidden before the release is synced, so the major and last-resort runs measured nothing. Job 15 asks the collection from the person's close.
  - Private memory at closes 1, 10, 30 and 60, with no change: 54.8, 65.5, 84.9 and 119.6 MB; again: 42.7, 62.6, 84.0 and 117.9 MB.
  - Worker's young generation capped at 6 MB: 46.0, 52.5, 55.9 and 56.3 MB, level from close 30.
  - Old generation capped at 48 MB: 44.3, 64.4, 83.5 and 76.4 MB.
  - A close takes 28 to 30 ms, median, in every run.
  - The main thread's isolate is 7.4 MB physical (5.5 MB used), the same in every run.
  - Job 15 (run 20261222-200847-a379) started.
- 2026-12-22T20:12Z Job 15 (run 20261222-200847-a379, passed, 0 failures in each of 7 trials), Files over 60 closes. Private memory at closes 1/10/30/60, start 35-36 MB:
  - nothing: 46.2/63.6/85.1/115.5 and 45.8/64.4/89.7/123.5 MB;
  - major collection 50 ms after each close: 44.3/49.2/52.3/52.4 MB, 4.2 ms median;
  - last-resort collection: 40.9/42.0/42.0/44.1 MB, 8.2 ms median (11.3 max);
  - young generation capped at 6 MB: 45.4/51.9/53.7/57.2 MB; at 16 MB: 46.2/64.5/69.0/71.8 MB;
  - 6 MB cap and last-resort: 40.0/40.6/41.5/41.4 MB.
  - Proof: the growth is dead objects in the worker's young generation, which grows from 4 to 54-56 MB physical; a collection keeps the worker's heap at 13 MB. The main thread's isolate is 7.4 MB and flat.
  - Close 28-30 ms and next open 26-31 ms medians in every variant.
  - Proposal, sent to both coordinators: one last-resort collection in the worker after a kept app's tree is released, and no cap. It lands as a second commit, after the run.
- 2026-12-22T20:13Z The rest of a kept app's growth is proved to be uncollected garbage in the worker's JavaScript heap: with a collection at each close Files stays at 41 to 44 MB over 60 closes, against 115 to 123 MB with nothing done; the collection takes 8 ms (12 at most) with no window to draw, and the next open is not slower.
  - Decided by the coordinator: when a kept app's last window closes, the framework asks the worker for one thorough collection 50 ms later, cancelled if a window opens first. No cap on the heap (a cap still grows and costs while the app is in use). The app's code never gets a collection function of its own. It is a second landing, after the first.
- 2026-12-22T20:15Z Run 51154861522 on c2c040ae passed, every job.
  - lifetime.sway.cycles: late growth 328 and 216 kB, and 14.7 and 16.0 MB over the start (arm64 and x86_64).
  - lifetime.sway.list-cycles: growth 716 and 652 kB.
  - Counts, arm64: unit-pictures 838 PASS; conformance 252; behaviour 411, 450, 596 and 457; no FAIL.
  - behaviour-2 (x86_64) has 12 UNJUDGED, all 'no compositor' (the compositor job runs on arm64 only). The lines went to the coordinator.
  - The coordinator decided the second landing (#3021, #3024): one last-resort collection in the worker 50 ms after a kept app's tree is released. It is cancelled by a launch when it arrives, by a window being claimed, and at quit.
- 2026-12-22T20:15Z The native fix is on main as 88012e40, from c2c040ae on run 51154861522, read by the coordinator: every job green on both architectures; the 1,000-button case's late growth 0.3 and 0.2 MB (room 8), the list case 0.7 MB (room 4); no failure; the 24 unjudged lines on x86_64 are the twelve names that need our compositor. The apps side is told the commit for its Files repeat. Next: the collection at the last close.
- 2026-12-22T20:18Z The apps side's own Files repeat on main at 88012e40 (one run): 21 of 21 checks; private memory grows by 79 MB over 60 closes against 194 MB before the fix (59% less); all 61 first draws correct; warm open 29 ms median, 38 ms at the 95th percentile. The worker's heap still grows from 15 to 49 MB, which the next landing addresses.
- 2026-12-22T20:23Z Second landing, the collection at rest (#3021, #3024), committed on the branch as 84ddd54f ([skip ci]), after the merge of main adadc805:
  - kit/packages/react/src/release.ts: one last-resort collection 50 ms after a kept app's window tree is released. It is taken privately (the flag is put back) and falls back to a full collection where refused, said once.
  - It is held by a launch's arrival, a window's claim and the process's end.
  - Checks: unit cases (release.test.mjs), launches.kept-release (bus Activates just before and after the wait, no gc in sight), and lifetime.sway.rest (60 closes read with no collection of the check's own; provisional 8 MB room).
  - The doc line and the changes entry are written.
  - Job 16 (remote run 20261222-202324-8428): unit and types; kept-release at 4 and 2 CPUs; lifetime 5+2 runs; seeded with the collection off; Files memory and opens before and after the timer.
- 2026-12-22T20:35Z Job 16 (run 20261222-202324-8428, on 84ddd54f):
  - Fault found: the collection was armed only if no host node was left at the end of the removing commit. React forgets removed nodes in passive effects after that commit, so the lifetime and launches apps never collected (0), and the unit cases failed. Fixed in the worktree: arm at that commit, and require the released tree when the collection fires.
  - Seed data (collection not running), lifetime.sway.rest close 10 to 60: +30.9 to +62.3 MB over 10 runs.
  - Files with the collection: 37.0/40.3/41.6/42.6 MB at closes 1/10/30/60. Switched off: 43.5/63.2/86.3/120.0 MB.
  - Open's first draw 200 ms after the close: median 37.0, p95 41.6 ms with the collection; 26.2 and 37.8 ms without. To be measured again.
  - Job 17 asked of the coordinator.
- 2026-12-22T20:35Z The second landing's first measuring job found its own fault: the collection was armed only when no node was left at the end of the commit, and React forgets a removed subtree a moment later, so it never ran in the check's apps (it did in Files, which commits again). Fixed by the agent. Where it ran, Files stays at 37 to 43 MB over 60 closes against 44 to 120 MB without.
  - One thing to settle before it lands: the next open's first correct draw may cost 5 to 10 ms more after a last-resort collection (one run each, not enough to say). The coordinator's rule for the next job, three arms interleaved (off, a plain major collection, last-resort): if last-resort slows the next open by more than 3 ms at the median or 5 ms at the 95th percentile and the major one does not, the landing uses the major collection, which kept Files flat at about 52 MB.
- 2026-12-22T20:36Z Job 17 started (remote run 20261222-203627-8ab1, at 5b49ab47, the arming fix), on the coordinator's word (#3057):
  - unit cases; kept-release at 4 and 2 CPUs; rest 5+2 runs;
  - Files with three arms interleaved (off, major, last-resort), three rounds. Each arm gives memory at closes 1/10/30/60 and the first correct draw of opens 10 ms, 70 ms, 200 ms and 2 s after a close, with the young generation's size before and after each collection.
  - The coordinator's rule: if last-resort costs the next open more than 3 ms at the median or 5 ms at p95 against off, in two rounds of three, and major does not, the landing uses major.
- 2026-12-22T20:51Z Job 17 (run 20261222-203627-8ab1, at 5b49ab47):
  - Unit 9/9; types clean; kept-release PASS 4/4. Launches 9-17 ms after the arming held the collection; launches 89-333 ms after found one run, 7-15 ms.
  - Files, three arms over three rounds. By the coordinator's rule, last-resort costs the next open (2 s median +3.7 and +3.2 ms, 10 ms p95 +11.9 and +5.7 ms) and major does not (one round only).
  - Files' memory at close 60: off 61-68 MB (88 MB at close 30); major 58-61 MB; last-resort 42-43 MB.
  - Young generation: major keeps about 12 MB; last-resort shrinks it to 256 kB, and each open grows it again.
  - The rest case failed on its own condition (its cycles reopen at once, so collections are held), not on memory: +2.4 to +4.5 MB against +30.9 to +62.3 MB off.
  - Proposed: the major collection, the rest condition 'collections at the reads', and job 18 for the room.
- 2026-12-22T20:52Z Three arms on Files, interleaved over three rounds (off, a plain full collection, the last-resort one), opens 10 ms, 70 ms, 200 ms and 2 s after a close. Decided by the coordinator: the landing uses the plain full collection.
  - Memory over 60 closes: off 52 to 88 MB and uneven; full 51 to 61 MB, flat; last-resort about 41 MB.
  - The next open: the evidence that last-resort slows it is weak (+3.2 and +3.7 ms at the median 2 s after a close in two rounds, -4.5 in the third; the 95th percentiles differ by up to 12 ms even where no arm collects, so they say nothing).
  - Why the full one all the same: that weak signal, a mechanism that explains it (last-resort shrinks the young generation to 256 kB and the next open grows it again; the full one keeps its 12 MB), half the pause (4.1 ms against 8) and a simpler call.
  - The price: about 15 MB more resident memory for a kept app than last-resort would give.
- 2026-12-22T20:53Z The coordinator decided (#3084): the plain full collection. The flavor's fallback and its unit case go, and the rest case needs a collection at each read.
  - The coordinator's reading, as written in the doc and the comments: the 95th-percentile leg does not discriminate (with 15 opens it is the largest value, and the arms differ by up to 12 ms where none collects).
  - The 2 s medians (+3.2 and +3.7 ms for last-resort, -4.5 in round 1) are a weak signal. Major rests on that signal, its cause (the young generation shrunk to 256 kB against 12 MB kept) and half the pause (4.1 against 8 ms), at about 15 MB more at rest.
  - Committed 91d7da19 ([skip ci]). Job 18 (remote run 20261222-205313-f58d) is for the rest case's room with the full collection, the worst pause, and one Files run.
- 2026-12-22T20:58Z Job 18 (run 20261222-205313-f58d, at 91d7da19):
  - Unit 8/8; types clean; kept-release PASS at 4 and 2 CPUs; worst pause 11.8 ms, median about 3.8.
  - Files with the full collection: 45.7/52.5/53.3/59.6 MB at closes 1/10/30/60, 0 failures, next open 36.5/41.0 ms median/p95.
  - The full collection does not keep lifetime.sway.rest flat (FAIL 7/7): close 10 to 60 +25.5 to +61.2 MB, the same as with the collection off (+30.9 to +62.3).
  - The heap's pages, close 10 to 60: 43.7-62.1 to 74.4-84.6 MB, where last-resort gave 7.7-8.5 MB. The young generation keeps its high-water size through a full collection.
  - Proposed to the coordinator: full, then last-resort when the young space is over about 16 MB; or a cap on the young generation; or accept the full collection and say so. The choice is the coordinator's.
- 2026-12-22T20:59Z The coordinator's choice of the plain full collection was wrong for the general case, shown by the agent's next job before anything landed: a full collection empties the young generation but keeps its size, so an app used hard between rests keeps all of it. The rest case grew 25 to 61 MB with it, the same as with no collection, against 2.4 to 4.5 MB with the last-resort one (heap pages 74 to 85 MB against 8 MB).
  - Decided, and the measuring ends here (four rounds): the landing is the last-resort collection alone, the only arm flat in every case measured. Its price as measured, no stronger: perhaps 3 ms on the first open after a rest, and a pause of about 8 ms that runs only with no window open.
  - Not built, kept as options if that open cost is ever shown real: a full collection first and the last resort only past a bound; a cap on the worker's young generation.
- 2026-12-22T20:59Z The coordinator decided (#3091): the last-resort collection alone, the only arm that was flat in every case measured. Its price is stated as measured: perhaps 3 ms on the first open after a rest, and an 8 ms pause with no window open.
  - Options not built, should the open's cost ever be shown to be real:
  - a full collection, then a last-resort one when the young space is over a bound;
  - a cap on the worker's young generation at its start.
  - Committed 569616c9 ([skip ci]): the last-resort release with its refused-flavor fallback and unit case, the rest case's 16 MB room, and the doc, changes and CI-doc text.
  - Job 19 (remote run 20261222-205947-e827) confirms the head as it will land.
- 2026-12-22T21:09Z Job 19 (run 20261222-205947-e827, at 569616c9) passed every check.
  - Unit 9/9; types clean; kept-release PASS at 4 and 2 CPUs (worst pause 10.0 ms).
  - lifetime.sway.rest PASS 7/7: +2.9 to +9.2 MB against the 16 MB room; worst pause 12.2 ms.
  - cycles and list-cycles PASS.
  - Files 37.8/39.6/43.2/47.2 MB at closes 1/10/30/60, 0 failures, next open 22.6/30.9 ms (median/p95).
  - The head went to the coordinator for the reconciler review and the run's word.
- 2026-12-22T21:11Z Main merged (80fb7976): the conflicts were with T569's early-close code in reconciler.ts and with changes.md, both resolved.
  - A claim told of an early close holds no collection.
  - The collection is armed after a flush with nothing to send as well.
  - A collection that finds host nodes still there is due again at the next commit (e0d44d14).
  - isClosed() is renamed hasNoWindow(). The rest room is written beside its fourteen runs (worst +9.2 MB).
  - Waiting for kit/t569-null-first-commit to push its merge of main; then I merge it and run one job on the merged tree.
- 2026-12-22T21:13Z Merged kit/t569-null-first-commit (20d8ca8f) as 88325d81. The conflict was in claimWindow: a claim that opens nothing (told of an early close, or isShown false) holds no collection due. Read for the three cases:
  - A visible start before the first claim arms nothing: syncWindow waits for the first claim, and the window stays shown.
  - A <Window isShown={false}> at a start hides the window, marks one collection due and arms it; its content is not mounted, so it runs once. Harmless.
  - A close of the unclaimed start window marks it due at once. The next commit arms it, and the claim later told of the close does not hold it; it runs once the tree is released.
  - Job 20 (remote run 20261222-211258-9479) is on the merged tree.
- 2026-12-22T21:18Z Job 20 (run 20261222-211258-9479, on 88325d81, the merged tree) passed.
  - React unit cases 37/37; types clean; lifetime and launches whole: 62 PASS, 0 FAIL, 1 UNJUDGED (lifetime.ours: no compositor in the container).
  - At 2 CPUs, kept-release and rest PASS.
  - Workflow run 51172273542 started on 88325d81, on the coordinator's word: x86_64 after arm64, and macOS.
- 2026-12-22T22:01Z Run 51172273542 on 88325d81 passed, every job.
  - lifetime.sway.rest +1.1 and +3.5 MB (arm64, x86_64) against the 16 MB room; worst pause on a runner 19.4 ms.
  - kept-release PASS on both; cycles and list-cycles PASS.
  - Counts, arm64: unit-pictures 838, conformance 252, behaviour 411/492/596/457 PASS; no FAIL.
  - behaviour-2 (x86_64) has 13 UNJUDGED, all 'no compositor'.
  - The lines went to the kit coordinator and the apps coordinator. The second landing is ready for the kit coordinator to land.
- 2026-12-22T22:02Z The second part is on main as 6b4b4ca7: a kept app at rest runs the collection that gives its heap back, held off while a window is opening. From run 51172273542, read by the coordinator: no failure on either architecture or on macOS; at rest an app grows 1.1 MB (arm64) and 3.5 MB (x86_64) over 60 closes against 16 MB of room; the worst pause 19.4 ms, with no window open. The apps side repeats its Files workload on it.
- 2026-12-22T22:02Z Both landings are on main: 88012e40, the native fix, and 6b4b4ca7, the collection at rest.
  - What remains, sent to the coordinator: cut 2 (Box<Node> in the core's node map; patch in scratch, unbuilt, its condition of conformance and canvas-switching timings at 2 and 4 CPUs unmet).
  - The props are T566's. The hybrid collection and the young cap are unbuilt options.
  - Branches kit/t541-release-tree and kit/t541-forget are landed.
  - Proposed: close with cut 2 as a follow-up. The coordinator decides.
- 2026-12-22T22:03Z Correction: the id in the entry before this one is wrong. That push was refused (main had moved) and the coordinator logged before reading its result. The landing is on main as f4c3e3f5, the same tree.
- 2026-12-22T22:03Z done
- 2026-12-22T22:06Z The apps side repeated its Files workload on the landing (f4c3e3f5): 1,000 entries, 60 window closes, 30 command-line opens, all 21 checks passed. Files kept with no window grew 4.4 MB over 60 closes, against 78.9 MB before this part: 94 percent less. The worker's heap stayed at 9.4 to 10.0 MB throughout. A window opens in 30 ms (median); the command-line open's median was 5 to 7 ms higher in this one run than before, which is the collection held off, as designed, and is watched.

## Result

A kept app no longer grows with each window it opens and closes. Two landings: the native side forgets a closed window's nodes (88012e40), and at rest the app runs the collection that gives its heap back, held off while a window is opening (f4c3e3f5).

Measured on the hosted runners at the landing: over 60 closes an app at rest grows 1.1 MB (arm64) and 3.5 MB (x86_64); the worst pause is 19.4 ms, with no window open.

What is left is its own task: the node map's growth by doubling (the task created with this one's closing). The props' size is T566. A hybrid collection and a cap on the young generation were weighed and not built.
