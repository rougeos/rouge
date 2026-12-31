---
id: T2394
title: Motion: a change made with instantly moves after all when another change shares its frame
status: done
owner: t614-notch-title
area: kit
created: 2026-12-28
updated: 2026-12-28T21:57Z
---

## Goal

A change made with `instantly(fn)` is to land at once. It moves on its spring instead when an ordinary change reaches the renderer in the same frame. Every app can meet it.

Found in T614: the title under the notch began wider than its black in 22 of 120 songs, because the level's bars change all the time beside it.

The smallest example, a box with a spring that is moved from 100 to 300 points:

```tsx
const Moved = tiwi.view`h-[20px] bg-black spring-smooth`;

// any ordinary update, here a value that nothing is bound to
native.setValue("any", performance.now());
// travels for half a second; without the line above it lands at once
queueMicrotask(() => instantly(() => setW(300)));
```

What was measured, 20 runs each (gh-52310635924, headless on Linux, the renderer at the pin of 2026-12-28):

- the move alone: it never travelled
- an ordinary batch sent just before it: it travelled in 20 of 20
- an ordinary batch sent just after it: in 11 of 20
- an ordinary batch 40 ms after it: never
- among ordinary changes all the time: in 20 of 20

What an author sees: a reset or a first measure that is to jump slides now and then, more often on a busy machine or beside something that changes often. The canvas's own zoom, the artwork's flip and the rows that a list draws while it scrolls use `instantly` too; whether they show it was not looked at.

Where the two are merged, as read in the code and not traced in a run:

- `kit/crates/backend-rune/src/host.rs:468`: an animated batch calls `tx.animated()`; a batch that is to land at once says nothing
- the renderer has one mark for the frame, and one that asks for motion decides for all: `asked_motion |=` in `crates/rune-runtime/src/runtime/input/action/queue.rs:742`, read in `frame/step.rs:395`
- a window or a surface that has not taken its share yet has the same rule: `is_animated |=` in `host.rs:96` (not tried)
- the other way round, `pendingAnimate && animate` in `kit/packages/react/src/reconciler.ts:314`: an ordinary change in one batch with an instant one would land at once instead of moving (not tried)

`kit/docs/protocol.md` ("Motion") promises that a batch without `animate` lands at once.

A mark for the whole frame cannot serve both changes: with `tx.instant()` the ordinary change would jump instead. So the mark likely belongs to the elements that a batch touched, or the two batches to two frames. To be decided here.

The way around it until then: give the element no spring until it is to move, as the title does (`nowPlayingNotch.tsx`): 0 of 120 since.

## Done when

- [x] An `instantly` change lands at once whatever else reaches the renderer in its frame, and the ordinary change beside it still moves
- [x] A behavior check sends the two batches back to back, in both orders, and fails without the repair
- [x] The same is tried for a second window and a surface, and for the two changes in one batch of the React renderer
- [x] The title under the notch is looked at again: whether its way around is still needed

## Log

- 2026-12-28T14:09Z Two words on the goal, from the agent of T614
  - that the level's bars are what shares the frame in the title is likely, not shown: the run with the level stopped had no fault either way (gh-52304858447)
  - 22 of 120 are title drops: 20 songs at three speeds, on a quiet and on a busy machine (gh-52306327509)
- 2026-12-28T14:10Z assigned: t614-notch-title
- 2026-12-28T14:10Z started: from kit/joint-61a, on kit/t2394-instantly: first the lines at fault, the repair and a trial of the two similar places, to the coordinator
- 2026-12-28T14:39Z The fault is shown in all three places, and the repair is written.
  - A further window's untaken share has it too: with the share held until both batches are in, the instantly change travelled 4 of 4, in both orders (gh-52312725269).
  - In React's batch it is the reverse: an ordinary change in one handler with an instantly one jumps.
  - The repair: the tree keeps for each node whether its last change lands or moves, and in a frame that holds both, each element is told its own. A batch can hold both kinds, by a new operation.
  - Told to the coordinator at 14:23Z (this entry was meant for 14:24Z; the tool had refused it).
- 2026-12-28T14:39Z The repair works (gh-52314797083): the check is green with it, 11 of 11, and without it 6 of 11 are red, in a further window and in React's batch each time.
  - In the app's own window only 1 trial of 24 was red without it: an idle window draws the first batch before the second comes. Now something else moves in the window meanwhile.
  - Clippy, the backend's tests and the React unit tests are green.
  - Red: two of the core's interface tests. A new operation needs an example and its line in the recorded list. The core's tests after them did not run.
  - Now a second hosted job on 3d53d71a9 (gh-52317327319): the list written by its tool, all of the core's tests, the check with and without the repair, and eight parts beside it.
- 2026-12-28T15:00Z The head for the 63rd is 6f8f9cea0, on kit/joint-62-main; told to the coordinator.
  - Green with the repair (gh-52317327319, hosted arm64): the check, 11 of 11, all of the core's tests, clippy, and eight parts beside it (motion, lists, several windows and surfaces, reduced motion, exits).
  - Red without it in the same job: 7 of 11. Two batches back to back travel in 6 of 6 in the app's own window and in 4 of 4 in a second one, in both orders.
  - Not proven: the fault in a shell surface (the trial comes next), x86_64, macOS, a whole run, and what noting each changed node costs.
- 2026-12-28T15:01Z checked: A behavior check sends the two batches back to back, in both orders, and fails without the repair
- 2026-12-28T15:11Z checked: An `instantly` change lands at once whatever else reaches the renderer in its frame, and the ordinary change beside it still moves
- 2026-12-28T15:11Z checked: The same is tried for a second window and a surface, and for the two changes in one batch of the React renderer
- 2026-12-28T15:11Z The head for the 63rd is e09e160cb, in place of 6f8f9cea0: only the check changed between them.
  - A shell surface had the same fault: without the repair 4 of 4 travelled in both orders, with it none (gh-52321213677). The part: 13 of 13 green with the repair, 9 of 13 red without it, 81 s.
  - Open: the title under the notch, whether its way around is still needed. Its code is on T614's branch.
- 2026-12-28T15:11Z e09e160cb is read by the coordinator and in the 63rd.
  - Two things follow on main once the 63rd is there: the title under the notch without its way around, and the cost of noting each changed node (a frame's time with a table of some hundred rows changing at once, with and without the note, one hosted job).
- 2026-12-28T15:44Z The two follow-ups run now, on the 63rd's content (8f2aa4d65), from a branch of trials that does not land (kit/t2394-follow, e4729c0b7).
  - The title without its way around: 20 songs at three speeds, quiet and busy, with the repair and without it, and the title as it is beside them (gh-52328923342).
  - The cost of noting each changed node: a table of 300 and of 1,000 rows that all change at once, with the repair and without it in turns, one build twice under two names to see what the measurement can tell apart (gh-52328935057).
  - T614's own branch is not touched: the owner's preview opens it.
- 2026-12-28T16:04Z The title still needs its way around, for now (gh-52328923342): with it 0 of 120 songs set off at a wrong width; without it 8 of 120 with the repair, 33 of 120 without the repair.
  - Not known yet: whether the repair misses a case, or the plain title has a fault of its own. The leftover widths look like a start that was never drawn: the title waits 30 ms between setting its start and setting off, and on a busy machine both may reach one frame, where the last one counts. A guess until it is traced.
  - Now: a trace of the batches, the frames and the drawn widths of the songs that go wrong (gh-52332524945).
- 2026-12-28T16:07Z What noting each changed node costs (gh-52328935057, a table of 300 rows, 1,500 nodes changing at once, builds in turns).
  - An ordinary change: below what the measurement can tell apart (14.7 and 14.4 ms a frame's update for the same build twice, 14.5 without the note).
  - A frame that holds both kinds costs more than it should, on main: 16.0 against 13.8 ms with one box landing beside the table, 30 against 15 ms with the whole table landing beside one box that moves. Each marked element is built again by the next view.
  - The repair of that: only the outermost element that lands is marked, what is in it takes it over (kit/t2394-marks, d29aa8eaf, base 8f2aa4d65). Its checks run (gh-52333067894), and the same measurement of the three builds (gh-52333148222).
- 2026-12-28T16:24Z The trace (gh-52332524945) disproves what was guessed here: in the 11 songs of 135 that went wrong on a busy machine, the start and the set-off had frames of their own.
  - Read in the renderer instead: it runs the view more than once for one commit, when a list turns out to show more rows, a place that was read has moved, or the focus or the caret did. Main tells what lands only in the first run, and the renderer draws the last: such a change moves after all. That is a fault in the repair on main, not in the title.
  - That it is what the 11 songs show is likely, not shown yet.
  - Repaired on kit/t2394-marks, 5afca440f (base 8f2aa4d65): what is told holds for every run of one commit. The part instantly has a new check for it, grown. Also, by the coordinator's question: what was given no curve to follow, as the one that has it lands, is built again after, with a unit test.
  - Running, nothing read yet: gh-52336063535 (tests and parts, and grown against main's files), gh-52336156505 (the title's count, repaired and as on main), gh-52336185354 (the cost).
- 2026-12-28T16:39Z The title without its way around, counted on one runner (gh-52336156505, 5afca440f), over three speeds.
  - Kept busy: with the repair 0 of 135 songs set off at a wrong width, as on main 20 of 135. Quiet, with the repair: 0 of 45.
  - So the wrong songs came from the framework, and the title needs no way around once this repair is on main.
  - Unit tests of the core and the backend, and clippy, are green on d500eae03 (gh-52337761000); the test for the coordinator's question is red without its repair.
  - Cost, still of the head before the repair (d29aa8eaf, gh-52333148222), 300 rows, a frame's commit: all rows move, 13.7 ms against 13.8 without T2394, less than the bench tells apart; the whole table lands beside one box that moves, 20.6 ms against 27.9 on main and 13.9 without.
- 2026-12-28T16:54Z The fault on main is shown (gh-52335852986): with a list that grows in the same frame, what instantly changes travels in 6 of 6 changes with main's files, and in 0 of 6 with the repair, on a quiet machine.
  - The cost on the repaired files (gh-52336185354): 300 rows that all move, 13.4 ms a frame's commit against 13.8 on main and 13.9 without T2394. A whole table that lands, 20.4 against 28.3 and 13.4. 1,000 rows that all move gave 56.9 against 53.3 and 52.5, with rounds that overlap; it is measured again with ten rounds (gh-52339456359).
  - One needless copy of the noted changes is out since (32b867d2c).
  - It goes to the 65th. The head is 4437b7050, with its change note; its whole proof runs in two jobs, gh-52341655207 and gh-52341684648, the second with our compositor, for the halves that were unjudged so far.
- 2026-12-28T16:54Z unchecked: An `instantly` change lands at once whatever else reaches the renderer in its frame, and the ordinary change beside it still moves
- 2026-12-28T17:04Z The cost over ten rounds (gh-52339456359, the code of 32b867d2c), 1,000 rows, a frame's commit, with the least and the most of a round:
  - all rows move: 65.3 ms (62.2 to 67.4), main 66.0 (61.9 to 68.9), without T2394 65.3 (59.0 to 70.0): nothing the bench can tell apart.
  - one box lands beside them: 69.1 (64.4 to 73.0), main 70.8 (66.3 to 74.1), without 65.9 (60.3 to 69.5).
  - the whole table lands beside one box that moves: 103.9 (93.3 to 108.4), main 135.7 (108.6 to 144.7), without 64.4 (60.3 to 69.3).
  - A correction to the entry before: the four rounds there overlapped with main's and not quite with those without T2394. Ten rounds do not show that difference again.
  - The checks of 32b867d2c are green (gh-52339426334): instantly with grown, motion-set, motion-reduced, several-surfaces, the unit tests of the core and the backend, clippy.
- 2026-12-28T17:43Z The head for the 65th: e1e6f26e6 on kit/t2394-65, six commits on main at the 64th (642944739). Its whole proof is on it:
  - gh-52345885007: instantly twice (14 checks, grown with 0 of 6 travelling), motion-set, lists, motion-reduced, unseen-exit, menu-exit, menu-switch, held-scroll, the unit tests of the core and the backend, clippy.
  - gh-52345961545: overlay-surfaces (115), several-windows (114) and several-surfaces (24) with our compositor, none unjudged; and with the files of main grown fails, 6 of 6 travelling, and nothing else does.
  - Not tried: x86_64, macOS, the whole kit run.
  - The lowest round without T2394 in the cost above is 58.9 ms, not 59.0.
- 2026-12-28T19:19Z In the 65th's joint tree (kit/joint-65), on main with that build, about 22:30Z. The compositor's run of that tree is green on both processors.
- 2026-12-28T19:56Z checked: An `instantly` change lands at once whatever else reaches the renderer in its frame, and the ordinary change beside it still moves
- 2026-12-28T19:56Z On main with the 65th build (3d698d72c). Left: the title under the notch is looked at again.
- 2026-12-28T21:37Z The title's way around is looked at again, now that the repair is on main (3d698d72c).
  - It is not on main nor on kit/joint-66: only the version posted for the owner on T614 has it. So a trial branch, kit/t2394-title, from kit/joint-66 (c7e90c504e): one commit brings the title as posted, the next takes the way around out.
  - Two hosted jobs: gh-52390883330 (types, the title's numbers in its motion, real frames against held ones) and gh-52390891837 (wrong starts counted without and with the way around, busy and quiet).
- 2026-12-28T21:56Z The title under the notch no longer needs its way around, now that the repair is on main.
  - Without it, on the framework of kit/joint-66: 0 of 270 songs start at a wrong width (180 on a busy machine, 90 on a quiet one, three speeds); with it, 0 of 270 as well (gh-52390891837). Before the last repair it was 20 of 135 on a busy machine.
  - Its numbers in motion are within their limits in two runs, the title as wide as the black at every reading; seven real frames match the held ones, and were looked at (gh-52390883330).
  - Nothing of this lands by itself: the title is still only on T614, which waits for the owner. The change is fbb0eee353 on kit/t2394-title, a trial branch, not to land.
- 2026-12-28T21:56Z checked: The title under the notch is looked at again: whether its way around is still needed
- 2026-12-28T21:57Z done

## Result

A change that is to land at once does so whatever else reaches the renderer in its frame, and the ordinary change beside it still moves. On main since the 65th build (3d698d72c).

The title under the notch no longer needs its way around: 0 of 270 songs began at a wrong width without it, 180 of them on a busy machine (gh-52390891837). It comes out of T614's branch once the owner has answered there.
