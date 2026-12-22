---
id: T471
title: Lists: a list at its end sends its app the same Range event about 190 times a second
status: done
owner: t042-rebase
area: kit
created: 2026-12-22
updated: 2026-12-22T16:13Z
---

## Goal

Found while tracing the held input's failed run (T444), and true on main without it: a list that is scrolled to its end and its app are in a loop.

The list's element sends its app a Range event when the visible range differs from a value that is made anew each time the element is built. The app answers with a commit, the commit rebuilds the list, the new value differs again, and Range is sent again.

Measured by the held-input agent in Messages with its thread at the end: 9,164 Range events in 47 seconds, about 190 a second, nearly all the same one (first 601, last 600, for 600 rows). That is CPU and wakeups for every list at its end, on every platform, while nothing moves.

## Done when

- [x] The cause confirmed and measured on main first: Range events a second and the process's CPU time over 10 idle seconds, for a list at its end and one in its middle, in Messages and in a small example.
- [x] Fixed in the library: a list that is not moving sends no Range, at its end or anywhere; an empty range (first past last) is handled on purpose, not by accident.
- [x] A check that fails before the fix: an idle list at its end sends no Range event and the app's process uses next to no CPU over a few seconds; in a part and a shard.
- [x] Checked by the coordinator and on main; the apps' coordinator told.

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
- 2026-12-22T12:40Z Fixed in the library (commit 6c92fd93 on kit/T471-range-loop):
  - kit-core: visible_range, the range a list of count rows tells its app: first <= last <= count always. At its end, the last rows a viewport holds at the estimate; empty only for an empty list (0, 0). Unit cases in crates/core/tests/style.rs.
  - backend-rune: rows::report_range, called by both lists (vlist in view.rs, tlist in template.rs). It keeps the range last sent for each list in the shared state, across builds, and sends only a change. The template list's ranges now reach the lists probe too, as the vlist's did.
  - The check: behaviour part range (packages/components/test/parts/450-range.sh, shard 3; range.py, app/range.tsx).
  - Before the fix (main's crates, with a scratch line on the remote only so the probe sees the template list's ranges; run 20261222-123619-7c72): 5 FAIL. Template list at its end told [627, 600]; at rest while the app commits every 50 ms, 55 ranges in 3 s (template, end and middle) and 54 (VirtualList, end and middle).
  - After the fix (run 20261222-123614-d3c3): 8 PASS, 0 failures; kit-core's style tests 17 passed.
  - The idle checks (no commits at all, at the end) pass before and after: on main a list at rest with nothing committing sends nothing and uses 0.0 to 0.7% CPU. The repeat needs a build, which any commit gives.
  - Docs: protocol.md and protocol.rs state the range's contract; lists.md; changes.md has the Fix entry; ci.md the part's row.
- 2026-12-22T12:40Z checked: The cause confirmed and measured on main first: Range events a second and the process's CPU time over 10 idle seconds, for a list at its end and one in its middle, in Messages and in a small example.
- 2026-12-22T12:40Z checked: Fixed in the library: a list that is not moving sends no Range, at its end or anywhere; an empty range (first past last) is handled on purpose, not by accident.
- 2026-12-22T12:41Z First measurements on main, 12:40Z (the agent's): a list at rest with nothing committing sends nothing, in Messages too (0 to 0.2% CPU). What repeats is one Range for each build of the list's element, the same range each time: 18 a second with a commit every 50 ms, one a key while typing. A loop that feeds itself was not reproduced.
  - That does not agree with the 190 a second seen in the held input's run. The coordinator asked both agents to settle which is true before either branch lands: something else commits that often in that run and Range rides on it; or Messages' own handler feeds itself in a state not yet tried; or it happens only with the hold.
  - The fix so far, on its branch: the last range is kept across builds and clamped (a template list at its end told its app rows 627 to 600 of 600). A new check, 5 failing before and none after, on the remote machine.
- 2026-12-22T12:44Z The coordinator asks to reconcile the two measurements (190 a second in the prototypes run on the T444 branch, against none at rest on main) before the branch comes for landing.
  - Replaying the prototypes' Messages checks' own steps and state (1000x600, the watched nodes, the sends, the replies, the search, ctrl+End), each phase recorded: Range, commits and frames a second and CPU. On main (with the scratch line so the template list's ranges are seen) and on the fix: remote runs 20261222-124447-17fc and 20261222-124448-763c.
- 2026-12-22T12:55Z Settled on main, 12:55Z, by replaying the Messages checks step by step (the agent's remote run): one Range for each run of the list's view, the same range each time (18 while sending in the long conversation, for 22 view runs and 5 commits in 2.3 s), and an empty range past the end. Range does not make Messages commit: with the fix the same steps give the same commits and 1 or 2 ranges. No loop that feeds itself.
  - So the 190 a second seen in the held input's run is not main's: main has no 190 view runs a second in that state. It belongs to the held-input branch, to be confirmed by that agent's run with the hold off.
  - Found beside it, on main and not Range: Messages at rest with its message field focused uses 25 to 45% of a processor (T476).
- 2026-12-22T13:00Z Reconciled with the held-input agent's count (remote 20261222-124722-3e32, main, the prototypes' Messages steps replayed phase by phase):
  - Range is one per run of the view, the same range each time. Sending in the long conversation: 18 x [601, 600] for 22 view runs and 5 commits in 2.3 s; the search: 40 ranges for 43 view runs.
  - Range does not make Messages commit: on the fix the same phases give the same commits (2.2 a second while sending) and 1 or 2 ranges. No loop that feeds itself on main.
  - The 190 a second needs as many view runs a second, which main does not have in that state: the rate is the T444 branch's. The coordinator corrects it with the owner.
  - Separate finding, the same on main and on the fix: Messages at rest with its message field focused uses 25 to 45% of a processor (about 10 frames a second, 5 to 8 ms of encoding each); with the search field focused, 1 to 4%. Now T476.
  - The check covers that state: a focused growing field, 14 keys typed at the list's end, Return adding a row (the template list follows its end).
  - Main's crates (remote 20261222-125459-0233): 8 FAIL, among them range.template.typing (14 x [627, 600] for 14 keys), range.template.end ([655, 600]), range.template.typing.sent ([629, 601]).
  - The fix, the commit before the last change of order (remote 20261222-125112-440e): every check passed but range.template.end, which saw nothing because the template list opens at its end. The check now reaches the end from the middle; its rerun on the remote was lost (the machine's queue), so the workflow judges it.
  - Pushed with [x86_64], main merged: d8a76d3a, run 51063511027.
- 2026-12-22T13:03Z Settled, 13:03Z: the 190 a second (up to 1,228 in one second) belonged to the held-input branch alone. Its hold rebuilt the tree after each answer from the app, and each build sent the list's Range again, which made the hold wait again. main has no such loop. What is main's, and what this task fixes: one Range for each build of the list with an unchanged range, and the empty range past the end. The check rebuilds the tree several times at rest and expects no Range event.
- 2026-12-22T13:14Z Run 51063511027 on d8a76d3a (main merged): every arm64 job and macOS passed; the part range ran in shard 3, 12 PASS, 32 s. x86_64 running.
- 2026-12-22T13:14Z checked: A check that fails before the fix: an idle list at its end sends no Range event and the app's process uses next to no CPU over a few seconds; in a part and a shard.
- 2026-12-22T14:49Z Run 51063511027 on d8a76d3a passed, every job, on both architectures and macOS. Its x86_64 jobs (second attempt, after the runners' plan change) passed: unit-pictures, conformance, behaviour-1 to -4 and the build.
- 2026-12-22T14:50Z Run 51063511027 on d8a76d3a read by the coordinator: every job passed on arm64, x86_64 (second attempt, after the mass cancel) and macOS; the range part's own lines read on both architectures: 12 PASS each, no Range event told at rest in the middle or at the end, none while typing, idle CPU 0.3 to 0.7% under its bound of 2.0.
  - Not landed as it is: main gained the autocorrect work after the branch's base, the changes file conflicts, and one source file is merged from both sides, so the landing tree is one no run has seen. A new run is about two hours at today's runner cap (T492).
  - An exception, argued: the agent merges main, proves the merged head on the remote machine at CI speed (the build, the core tests, the range and autocorrect parts and the list parts that share that file), and the coordinator lands that head; main's own run is then the full check of the combination, read by the coordinator.
- 2026-12-22T14:52Z The coordinator's argued exception (14:50Z): main gained the autocorrect work (T343) after this branch's base, so the tree to land is one no workflow run has seen, and a new run is two hours at today's queue.
  - Merged origin/main (b11b4ff7) into the branch: bfe59dc8, pushed with [skip ci]. changes.md keeps both 2026-12-22 entries; ci.md's range row now says 32 s on arm64.
  - view.rs merged by git from both sides: the same function, build_inner, in hunks about 70 lines apart (ours in the virtual list's branch and the imports, main's in the field's spelling and its focus handler), sharing no variable.
  - Checks of the merged head on the remote machine, run 20261222-145118-d64f: the build as the workflow's, the type check, kit-core's and kit-autocorrect's tests, and the behaviour parts range, autocorrect, spelling, lists and template.
- 2026-12-22T14:54Z range.virtual.typing.sent passes either way: it asks for at most two ranges, none past the last row.
  - What it sees: the virtual list tells nothing, since a VirtualList cannot follow its end (shouldFollowEnd is the TemplateList's only), so a row added at its end leaves the rows in view and the range unchanged. The template list follows its end and tells one range, [578, 601].
  - The tightened form, for the next change to the check (the coordinator's ruling): the virtual list tells nothing; the template list tells exactly one range, ending at 601.
- 2026-12-22T14:58Z The merged head bfe59dc8, checked on the remote machine (run 20261222-145118-d64f), passed:
  - build, type check, and the kit-core and kit-autocorrect tests;
  - range 12 PASS, lists 115, template 5, spelling 14: the same counts as workflow run 51063511027 on both architectures;
  - autocorrect 15 PASS, a part that came with main.
  - Sent to the coordinator for landing.
- 2026-12-22T14:59Z Landed on main as 439e5c54 (the merged head bfe59dc8; the tree on main under kit/ and desktop/ is the branch's, byte for byte). The coordinator read: the branch's run 51063511027, green on both architectures and macOS, with the range part's 12 lines on each; and the remote proof of the merged head (the build, the type check, the core and autocorrect tests; range 12, lists 115, template 5, spelling 14, autocorrect 15, no failure).
  - The landing commit starts no run of its own: the next landing of the day's batch starts one run on main for the lot (T492), which the coordinator reads. Until then main at this commit has been seen whole by no workflow run.
  - Left for later: the check range.virtual.typing.sent passes either way; its tightened form is in the log above.
- 2026-12-22T14:59Z checked: Checked by the coordinator and on main; the apps' coordinator told.
- 2026-12-22T16:13Z done

## Result

A list that is not moving sends no Range event, at its end or anywhere; the check that failed before the fix is in the workflow. Main's kit run 51094405084 on d33469c7 read by the coordinator: every job green on arm64, x86_64 and macOS; per job no FAIL and nothing unjudged on arm64 (on x86_64 the parts that need our compositor are not judged, by design: the compositor is built for arm64 only). Main's two desktop runs (51094405002, 51094517999) green, no FAIL.
