---
id: T2394
title: Motion: a change made with instantly moves after all when another change shares its frame
status: in-progress
owner: t614-notch-title
area: kit
created: 2026-12-28
updated: 2026-12-28T14:39Z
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

- [ ] An `instantly` change lands at once whatever else reaches the renderer in its frame, and the ordinary change beside it still moves
- [ ] A behavior check sends the two batches back to back, in both orders, and fails without the repair
- [ ] The same is tried for a second window and a surface, and for the two changes in one batch of the React renderer
- [ ] The title under the notch is looked at again: whether its way around is still needed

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
