---
id: T614
title: Style: a transition class beside a spring class silently overrides the spring
status: in-progress
owner: t451-window-align
area: kit
created: 2026-12-23
updated: 2026-12-31T02:37Z
waiting: the owner
preview: canvas kit/t614-notch-shape: Desktop: a new song's title under the notch, three speeds
---

## Goal

Found by the motion agent while writing the inventory of animations (T291), 2026-12-23, confirmed by reading the style resolver in TypeScript: a `transition` class written beside a spring class overrides the spring, whatever the order of the two.

So `transition spring-smooth` moves on the plain 0.15 s transition and not on the spring. The now-playing pill's title is written that way and moves in 0.15 s where 0.5 s was meant. The Rust resolver reads the same way; it was not run.

To do:

- decide the rule (the coordinator's lean: a spring or motion class always wins over a bare `transition`, in both resolvers, since nobody writes a spring to have it ignored) and write it in the style package's README;
- a unit test in both resolvers, and a check over the library, the shell and the apps for every place the pair is written today, with what each place does before and after;
- the places the owner has already judged (the pill's title among them) do not change their motion without the owner seeing it: each is listed with its before and after, and shown in a compare where the difference can be seen.

## Choice

In the now playing prototype around the notch, the title of a new song opens out of the black for a moment. How fast should the black grow?

Today it takes 0.15 s. It was written to take 0.5 s, and a fault in our styles hid that. The fault is repaired, and I kept 0.15 s so that nothing you have seen changes unasked.

I recommend 0.3 s: it is our standard motion for a change of size, and the panel beside it opens in the same time.

1. 0.3 s, the standard motion for a change of size
2. 0.15 s, as today
3. 0.5 s, as it was first written
4. Show me the three side by side first

Lean: 1

## Answer

- 2026-12-26T09:45Z wrote: Show me what you're talking about in a preview.

## Thread

- 2026-12-26T09:47Z agent, state: making a small preview: the three speeds one above the other, playing by themselves
- 2026-12-26T09:49Z agent, state: the preview is made; checking that it plays before I say so, a few minutes
- 2026-12-26T09:53Z agent, iteration 1: Press Open Preview: the three speeds are one above the other, and the same song changes on all three at once.
  - what it is: on a laptop with a notch, when the song changes, the black under the notch grows for 3 seconds to show the new title, then goes back up
  - the question is only how fast the black grows and goes back: 0.15 s as today, 0.3 s (our standard for a change of size, what I recommend) or 0.5 s
  - it plays by itself every 5 seconds; choose "When I press" to play it with Next Song instead
  - your turn: which of the three, or another time to try
- 2026-12-27T01:52Z owner: Can you add a slider so that I can see a specific frame of the animation?
- 2026-12-27T01:52Z agent, state: seen
- 2026-12-27T01:53Z agent, state: working on it: a slider that holds all three at the same moment
- 2026-12-27T01:56Z agent, state: the slider is made; checking that its frames match the real animation, a few minutes
- 2026-12-27T02:00Z agent, state: growing matches the real animation; one move on the way back does not yet, fixing it
- 2026-12-27T02:08Z agent, iteration 2: There is a slider now: move it, and all three stop at the same frame.
  - Growing or Going back chooses the way; each step is one frame of a 120 Hz screen, and its time is beside it
  - By itself or When I press plays it again
  - I compared its frames with pictures of the real animation, both ways: they match
  - a correction: I told you the now-playing panel beside the notch opens in the same time as 0.3 s. It is written to take 0.3 s, but a fault makes it take 0.15 s, so 0.15 s is what you saw and judged
  - your turn, two answers: which speed for the black (I still recommend 0.3 s, our standard for a change of size)? And should the panel take 0.3 s like the black, or stay as you saw it? I would give both the same time; I can put the panel in this preview at both speeds if you want to see it first
- 2026-12-28T09:58Z owner: The animation isn't really correct. Just like with the now playing card, the content should come down as it blurs.
  - And the content inside the pill should also come down with it.
- 2026-12-28T12:56Z agent, state: working on it: the title and what is in the pill come down with the black as the blur clears, like the now playing card
- 2026-12-28T13:54Z agent, iteration 3: The title now comes down out of the notch with the black, its blur clearing on the way, and the artwork and the level come down with it.
  - all of it goes back up the same way, as the now playing card does
  - the slider still holds any frame, and the three speeds are kept
  - at the fastest speed (0.15 s), a faint trace of the old artwork shows for a moment beside the black, around 0.03 s
  - your turn: does the title come down the way you meant?
- 2026-12-31T01:53Z owner: Can't open preview.
- 2026-12-31T01:54Z agent, state: Seen: the preview does not open. Finding out why.
- 2026-12-31T01:57Z agent, iteration 4: It opens now. It was my fault: the folder that this preview runs from had been cleaned away. Press Open Preview again.
  - What you see is what I posted on December 28: the title comes down out of the notch with the black, its blur clearing on the way, and the artwork and the level come down with it.
  - It plays by itself. The slider holds any frame, and the three speeds are one above the other.
  - your turn: Does the title come down the way you meant? And which speed? (my pick: 0.3 s, our standard for a change of size)
- 2026-12-31T02:07Z owner: If you look at frame 4, you can see that the animation is buggy in two different ways:
  - 1. The menu bar items that are going down overflow the menu bar. They should be clipped by the menu bar.
  - 2. The inverse rounded corners appear by themselves, detached from the pill shape.
- 2026-12-31T02:08Z agent, state: Seen, both: the items must be cut off at the bar's edge, and the round corners must stay part of the pill in every frame. Working on it.
- 2026-12-31T02:37Z agent, iteration 5: Both faults are repaired. Close the preview if it is open, then press Open Preview.
  - The artwork and the level of the bar are cut off at the bar's lower edge now. Below it you only see the new ones, inside the black.
  - The black and its round corners are one shape in every frame: the corners grow with it, from nothing, and shrink with it on the way back.
  - So the black's lower corners are smaller too while it is still small. At rest it looks as before.
  - I looked at every frame, growing and going back, at the three speeds. It was in pictures, not in a window.
  - The desktop's own menu bar has the same fault with the corners today. The repair goes there too, with your word on this.
  - your turn: Is it right now? And which speed? (my pick: 0.3 s, our standard for a change of size)

## Done when

- [x] The rule written and held by a test in both resolvers
- [x] Every place that writes the pair listed with its motion before and after; nothing the owner judged changes unseen
- [ ] Landed on main; the apps coordinator told

## Log

- 2026-12-23T17:18Z assigned: t451-window-align
- 2026-12-23T17:19Z started
- 2026-12-23T17:32Z The rule, in both resolvers on kit/t679-style-drops: a spring-* or motion-* class wins over transition beside it, whatever the order, at rest or under a variant. A duration-* or ease-* beside a spring is an error (it would do nothing), but where it times an entrance and an exit alone. Of a spring and transition-none, the later one wins.
  - Every place that writes the pair, from the compiled styles of all 375 modules: three, all of the notch's title pill, which the owner has seen.
  - the pill (nowPlayingNotch.tsx, Pill): 0.15 s before; 0.5 s, no bounce, by the rule
  - the pill's inside curves that travel with it (nowPlayingNotch.tsx, Shape): the same
  - the curves' fade (barFillet.tsx): the same
  - They keep their 0.15 s: spring-smooth is taken out of the three, and their compiled motion is the same as before. What they take is the owner's to say.
- 2026-12-23T17:50Z The three places are with the coordinator as a question for the owner: 0.3 s (the standard Resize, recommended), 0.15 s as today, or 0.5 s as it was written. Nothing waits for it: they keep 0.15 s until then.
- 2026-12-23T17:56Z asked: In the now playing prototype around the notch, the title of a new song opens out of the black for a moment. How fast should the black grow? Today it takes 0.15 s. It was written to take 0.5 s, and a fault in our styles hid that. The fault is repaired, and I kept 0.15 s so that nothing you have seen changes unasked. I recommend 0.3 s: it is our standard motion for a change of size, and the panel beside it opens in the same time. (1: 0.3 s, the standard motion for a change of size; 2: 0.15 s, as today; 3: 0.5 s, as it was first written; 4: Show me the three side by side first)
- 2026-12-23T18:22Z checked: The rule written and held by a test in both resolvers
- 2026-12-23T18:22Z checked: Every place that writes the pair listed with its motion before and after; nothing the owner judged changes unseen
- 2026-12-26T09:45Z answered: Show me what you're talking about in a preview.
- 2026-12-26T09:47Z The owner asks to see it: a design round on kit/t614-notch-title, a canvas entry with the three speeds playing the same change of song at once
- 2026-12-26T09:49Z preview: canvas kit/t614-notch-title: Desktop: a new song's title under the notch, three speeds
- 2026-12-26T09:49Z The preview is on kit/t614-notch-title at a87c4eb13: one entry, the three speeds one above the other, the same song changing on all three
  - types clean, drawn off screen in light and dark
  - a hosted run (gh-51930508972) plays it and reads the three frame by frame before it is posted
- 2026-12-26T09:53Z The preview plays as meant, read frame by frame in a headless canvas (gh-51930508972), and is posted to the owner as iteration 1
  - 0.15 s: 90% of the way after 99 ms, at rest after 211 ms
  - 0.5 s: 90% after 323 ms, at rest after 709 ms
  - 0.3 s: between the two; only its end was timed cleanly, 211 to 241 ms from 90% to rest, as a 0.3 s spring gives
  - "When I press" stops it changing by itself, and Next Song plays one change
  - the branch is for choosing only: the speed that is chosen replaces the $pace variants, then the checks and a run
- 2026-12-27T01:53Z The owner, 2026-12-27, in the thread: "Can you add a slider so that I can see a specific frame of the animation?" Being added to the entry
- 2026-12-27T01:56Z The slider is on the branch at 2ada0ce36: a step is a frame of a 120 Hz screen, up to 0.75 s, growing or going back, all three speeds at the same moment
  - the renderer cannot stop a motion half-way, so each part is drawn where its own spring or curve puts it
  - gh-52041089605 compares it with real frames caught mid-motion before it is posted
- 2026-12-27T02:00Z The held frames against real ones (gh-52041089605)
  - growing: every part within 0.02 points of the real motion
  - going back: the artwork and the level beside the notch are already up in the bar where the held frame has them about 6 points lower; being measured (their move is a timed curve, the rest are springs)
- 2026-12-27T02:05Z Found while checking the slider: the now-playing panel beside a notch opens in 0.15 s, not in the 0.3 s it is written to take (gh-52041511946: the curve is right, the fitted time 148 ms, both ways)
  - its style (nowPlayingMover.tsx) has the time in one variant and the curve in another; each is worked out against the base alone, so the curve's carries the 0.15 s of the base's transition and overwrites the 0.3 s
  - it was already so on 2026-12-21, when the owner judged that panel; the entry's switch for 0.2, 0.3 and 0.4 s has done nothing for the eased curves
  - of 327 styles with variants read, this is the only one; the menu bar's own overlay is on a spring and is not touched
  - the question of 2026-12-23 said the panel opens in the same time as 0.3 s: not true as it plays; corrected with the next iteration
  - not repaired here: the owner judged what they saw; reported to the coordinator
- 2026-12-27T02:08Z Iteration 2 posted: the slider, on the branch at a87b1ed99
  - compared with the real motion in a headless canvas (gh-52041932799), both ways: sizes within 0.03 points, the title's fade the same, the artwork beside the notch within 0.01 points; seven real frames next to the held ones look the same
  - not tried: dragging the slider by hand in the preview's window, which only the owner opens
  - asked with it: whether the panel beside the notch takes 0.3 s or stays at 0.15 s, as it was judged (T1908 is the fault behind it)
- 2026-12-28T12:56Z started
- 2026-12-28T13:06Z The title comes down with the black, on the branch at e25e7d057; main is merged in, and the preview needs no new native module (main's fits)
  - the pill's content hangs from the black's lower edge: 26 points down, as wide as the black at every moment, its blur of 6 points and its fade clearing on the black's own spring
  - the bar's artwork and level come down 27 points into their places in the pill while they fade with a blur in 0.1 s; before, they stopped after 8
  - back the same way; the bar's own two show again near the end, as the card's do
  - the notch is drawn solid: what passes behind it is not seen, as on the real one
  - three hosted jobs compare it with the held frames before it is posted
- 2026-12-28T13:17Z The first comparison with real frames found a fault on the way out: the title began up to 25 points wider than the black (gh-52301617205)
  - its start width was still moving when it set off; it now lands at once
  - all else was within 0.02 points of the held frames, both ways, at the three speeds; the same three jobs run again
- 2026-12-28T13:25Z The title's start was still too wide at 0.3 and 0.5 s (gh-52303023197): landing at once is lost when another change reaches the renderer in the same frame, and the level's bars change all the time
  - the title now has no spring until it sets off, so nothing can move its start
  - the notch entry's stills are the same as main's (gh-52303076268); the three jobs run again
- 2026-12-28T13:28Z The cause of the title's wide start is being tested, not only read (gh-52304858447)
  - asked by the coordinator: if it holds, it is a fault of the framework and gets its own task
  - the smallest example moves a box with `instantly`, alone and next to an ordinary change; the title of the commit before is run with the level's timers on and stopped
- 2026-12-28T13:36Z Corrected: the cause of the title's wide start is not known, and the repair is not proven yet
  - the reading in the entry of 13:25Z (another change in the same frame) did not hold up: in the smallest example the box never moved, 0 of 12 (gh-52304858447); that example did not show that both changes were in one frame
  - the commit before the repair also had the right width in 2 of 2 runs there, and a wrong one in gh-52303023197: the fault comes and goes
  - so the green runs of 43374bf73 (numbers gh-52304369072, real frames gh-52304403427, film gh-52304437021) do not prove the width by themselves
  - running now: 20 songs on each of the three commits, quiet and on a busy machine, and an example that is sure to share a frame
- 2026-12-28T13:53Z The title's start width is repaired at 43374bf73, by count (gh-52306327509)
  - 20 songs at three speeds, on a quiet and on a busy machine: a wrong width in 0 of 120, against 22 of 120 on the commit before and 120 of 120 on the first
  - the sheets of 43374bf73 were looked at both ways, in light and dark, and real against held; they go to the coordinator for a yes before the iteration
  - the framework's part: a move sent with `instantly` travelled in 20 of 20 runs among ordinary changes, and in 0 of 20 alone (gh-52306290425); one more run separates the same frame from a later one before a task is written
- 2026-12-28T13:54Z Iteration 3 posted, on the branch at 43374bf73, after the coordinator's yes to the sheets of frames
  - not seen: the artwork's flip (the runner's painter does not draw it), the preview's window on the Mac, dragging the slider by hand
  - main has a newer change to the canvas's scroll bars that this branch lacks; it does not touch this entry
  - after the owner's word: the faint spurs beside the black in the first frames, which are older than this change
- 2026-12-28T14:02Z The framework's part is still open: gh-52309210896 did not tell the two causes apart
  - one ordinary change 4 or 40 ms from the `instantly` move never made it travel (0 of 80), but the example's count of batches was read mid-motion and says nothing, so it is not known whether any pair shared a frame
  - running again with the two batches sent back to back, and the count read from its target
- 2026-12-28T14:09Z The framework's fault is shown and is T2394 (gh-52310635924)
  - an `instantly` move travels when an ordinary batch is sent back to back with it (20 of 20 before it, 11 of 20 after it), and never alone or 40 ms apart
  - the title's comment names it, at 823d1ab1b; only the comment changed since iteration 3
- 2026-12-28T21:56Z When the owner has answered: the way around in the title's start can go (T2394, fbb0eee353 on kit/t2394-title, two files).
  - Merge main into this branch first: its framework is older than the repair, and without the repair the title's start goes wrong again.
  - The branch stays as posted until then.
- 2026-12-31T01:56Z The preview did not open for the owner: its worktree had been removed. Restored at 823d1ab1b1 with a ready module, and drawn off screen. Five other rounds had the same fault and are restored.
- 2026-12-31T01:57Z The preview did not open for the owner: its worktree had been removed. It is back, on 072a0e0338 (the preview window's tabs of main added), with a ready module, and was drawn off screen. Five other rounds had the same fault.
- 2026-12-31T02:08Z The owner, 2026-12-31, at frame 4 of the slider:
  - "The menu bar items that are going down overflow the menu bar. They should be clipped by the menu bar."
  - "The inverse rounded corners appear by themselves, detached from the pill shape."
  - being repaired on kit/t614-notch-shape, on today's main; the corners are separate pieces that fade by themselves today, they become part of the shape
- 2026-12-31T02:37Z The two faults the owner saw at frame 4 are repaired on kit/t614-notch-shape, not yet shown to the owner
  - the corners were a separate box of fixed size that faded on its own, and the pill's lower corners did not shrink with what hung below the bar
  - now the drop, the lower corners and the two fillets come from one value on one spring
  - the bar's artwork and level moved down and out before the black had grown; they are now cut at the bar's lower edge
  - every frame of the slider, both ways, three speeds, and real frames read by pixel: one black shape, nothing outside it
  - the desktop's own menu bar has both faults and is not changed
- 2026-12-31T02:37Z preview: canvas kit/t614-notch-shape: Desktop: a new song's title under the notch, three speeds
- 2026-12-31T02:37Z Iteration 5 posted at 3a9e48b175 (kit/t614-notch-shape), looked at by the coordinator: frames 0 to 90 both ways, three speeds
  - one value moves the drop, the lower corners and the joining corners; the bar's own items are clipped at the bar's edge while the title is out
  - after the word: the speed as our standard, the trial's switch goes, the same repair in the desktop's bar (barFillet, nowPlayingNewSong, nowPlayingItem), its checks
  - the check of the standard motions names two files until a speed is chosen
