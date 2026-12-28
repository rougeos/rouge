---
id: T338
title: Presence: a leaving element slides when its parent lays out again during its fade
status: in-progress
owner: t291-motion-round
area: kit
created: 2026-12-21
updated: 2026-12-27T03:45Z
blocked: The framework's own repair touches the renderer's layout; it is made after the renderer's move in January (T385).
preview: canvas kit/t338-compare: Desktop: now playing as the track changes
---

## Goal

Seen in the lock screen's round (2026-12-21): an element that leaves with a fade is drawn where it stood inside its parent. If the parent lays out again because of that removal (a row as wide as its content, centered in a column, shrinks and centers again), the leaving element slides with it while it fades. The owner saw 'Signed in' slide to the right as it faded; the round worked around it by making the row full width.

A leaving element stays where it was on screen while it fades, whatever its parent does. CrossFade with an instant resize in a centered parent may show the same.

## Choice

When the track changes, may the old title fade where it stands?

Today the old title first jumps 7 to 18 points to the side, and fades there. It is a fault of the framework: the item takes the new title's width at once, and what is leaving moves with it. The repair is ready.

I ask because you designed this change of title, and the repair changes how it looks.

Open Preview shows both: today's above, the repaired one below. Next Track moves both at once. The lower one is a stand-in that draws what the repair does, so that nothing has to be compiled on your Mac.

1. Yes: it fades where it stands
2. No: keep today's look for this title
3. Not yet: I will say more in the thread

Lean: 1

## Answer

- 2026-12-26T10:14Z wrote: I gave more feedback.

## Thread

- 2026-12-23T20:45Z agent, iteration 1: now playing in the black bar, today and repaired: the old title as the track changes
  - press Next Track, which goes on in both at once, and watch the old title as it fades. Today it first jumps 7 to 18 points to the side; repaired, it fades where it stands. The repaired one is a stand-in on today's renderer; at rest the two are the same
  - your turn: may the old title fade where it stands, or keep today's jump?
- 2026-12-26T10:13Z owner: This is still not good. The width of the element should animate. Right now the other elements around it jump, which is not what we want.
  - I thought we had fixed this already.
- 2026-12-26T10:14Z agent, state: working on it: you had settled this for the bar with the overlays (22 December), and I showed you the older item, which never got it. The same entry gets the width that animates
- 2026-12-26T10:15Z agent, iteration 2: the item's width now moves as the track changes
  - You had settled this on 22 December, for the bar with the overlays. The older now playing screens never got it, and I built my comparison on one of those. That was my mistake.
  - press Next Track: the artwork, the artist and the bars move to their new places while the title and the artist cross-fade. I read every frame of four changes: nothing jumps, each part takes about 0.3 to 0.45 seconds
  - your turn: is this right? If so, it becomes the only way the item changes, on every now playing screen
- 2026-12-27T01:54Z owner: Yes that looks right.
- 2026-12-27T01:54Z agent, state: thank you: it goes onto every now playing screen, with a check that holds it

## Done when

- [x] Reproduced in a small entry: a centered row losing a child that fades out; and CrossFade with resize instant in a centered parent
- [ ] The cause and the fix (in the framework's presence handling, or a renderer change through the fork), with a behaviour check that reads the leaving element's place over the frames of its fade
- [ ] The lock screen's workaround removed if the fix makes it unneeded

## Log

- 2026-12-22T04:58Z assigned: unassigned
- 2026-12-23T19:12Z assigned: t291-motion-round
- 2026-12-23T19:13Z started
- 2026-12-23T19:19Z A check of where a leaving element is drawn, frame by frame, is written and pushed (kit/t338-leaving-place, c0f5a5dda; part leaving-place): nine small boxes in the middle of a wider one, each losing something that fades. It runs now on the desktop's joint tree as it is, where it should fail.
  - From reading the renderer: what leaves stays a child of its box and is drawn at the box's start plus its last place in it, so it goes wherever the box goes. That is not what I had written in T760's log, which is about what is drawn over what.
- 2026-12-23T19:24Z The coordinator's word on what the repair may change (2026-12-23T19:24Z): now playing as the owner saw it in T313 is not changed by a repair on the quiet.
  - First a list of every place that moves, with figures; what the owner has judged keeps today's look, or stays out, until they have seen it.
- 2026-12-23T19:32Z Reproduced on the desktop's joint tree (gh-51417216553), twice over: in all seven cases where a box is centered again, what leaves is drawn off its place in every frame of its fade, by exactly what its box moved.
  - A row that loses its second word: 43 points to the side from the first frame. CrossFade with an instant resize, in a centered parent: 44 points. A box that moves twice: 43 one way, then 13 the other.
  - So it does not slide, it jumps at once and fades there. The eye reads that as a slide.
  - A repair is written as a proposed renderer patch (leaving-keeps-its-place, against ebdc7cf0). It is being compiled and checked, with a list of every place it moves in the designs we have checks for.
- 2026-12-23T20:07Z The repair was built and played (job gh-51419770027, arm64, head 32cfbb4a7): all 8 leaving-place checks pass in 3 of 3 plays, what leaves is at its place in every frame.
  - The 13 other parts that hold something that leaves: 750 checks passed, none failed.
  - The same job listed everything the repair moves. Two of those were wrong, and the rule is narrower now:
  - a box pushed by a line above it that gets taller (the motion page) was held; it carries what leaves it again,
  - and a box on its way on a spring was taken for one that jumped when something else changed (the bar's title, 2 to 3 points).
  - Next: the same job again with both cases in the check, and with the accepted now playing title (T313) played, for its figures.
- 2026-12-23T20:37Z checked: Reproduced in a small entry: a centered row losing a child that fades out; and CrossFade with resize instant in a centered parent
- 2026-12-23T20:37Z The narrower repair is proven (job gh-51426779602, hosted arm64, head 7734e328b): 10 of 10 leaving-place checks in 3 of 3 plays, and 754 checks in the 14 other parts, none failed, none unjudged. kit/t338-leaving-place is at 032108e6d, which adds notes only.
  - What is seen to change in the designs that have checks:
  - Now playing as accepted in T313 (one cross-fade of title and artist): the old text stays where it stood. Today it jumps by 7 to 18 points at the first frame of its fade (14.6, 10.5, 18.5 and 6.6 on the four track changes).
  - Now playing as one system with the overlays (T194): nothing moves. The 2 to 3 points of the first version are gone.
  - The lock screen's line under the field: held by the renderer in place of the fixed width.
  - Not run: x86_64 and macOS. The second and third 'Done when' stay open until the patch is in the pin and the branch is on main.
- 2026-12-23T20:41Z The coordinator's word (2026-12-23T20:40Z): the owner sees the changed title in now playing before this lands.
  - The branch has main and the fifth joint tree, and the renderer's pin with the patch (9d987067); head 46b143c1f. One run on arm64, x86_64 and macOS is started.
  - The preview is not on this task yet: a branch's macOS run keeps no native module, and a preview takes only one that main's workflow made. Opening it would compile on the Mac.
  - Waiting for the coordinator's choice of how to show it.
- 2026-12-23T20:45Z preview: canvas kit/t338-compare: Desktop: the old title as the track changes (compare)
- 2026-12-23T20:45Z A comparison for the owner is ready (kit/t338-compare, 349d0162b, from main; it is not to land): the now playing item as it is today, and a stand-in for the repaired one, with one button that moves both to the next track.
  - Played off-screen on main's own module: at rest the two are the same, byte for byte, on all four tracks. The item takes the same widths as in the hosted job, so today's jumps are the same: 14.6, 10.5, 18.5 and 6.6 points. The stand-in's old text did not move in the frames read.
  - The preview compiles nothing: it found main's module. Iteration 1 is posted. Waiting for the owner.
- 2026-12-23T20:52Z asked: When the track changes, may the old title fade where it stands? Today the old title first jumps 7 to 18 points to the side, and fades there. It is a fault of the framework: the item takes the new title's width at once, and what is leaving moves with it. The repair is ready. I ask because you designed this change of title, and the repair changes how it looks. Open Preview shows both: today's above, the repaired one below. Next Track moves both at once. The lower one is a stand-in that draws what the repair does, so that nothing has to be compiled on your Mac. (1: Yes: it fades where it stands; 2: No: keep today's look for this title; 3: Not yet: I will say more in the thread)
- 2026-12-23T21:17Z The full run of the repair (51433462587, head 46b143c1f, on the fifth joint tree): macOS compiles and passes, and every arm64 job passes but the pictures one. leaving-place is 10 of 10 in the suite, in 12 s.
  - The pictures job failed on one thing of mine: the line I had put in the now playing entry for the preview pushed its desktop below the stage, six lines for that one entry. The comparison has an entry of its own now, so the line is gone (824601369).
  - x86_64 did not run, as it waits for arm64. A new run with x86_64 is started.
- 2026-12-23T22:25Z The repair is green on both architectures: run 51440140755, head 824601369, every arm64 and x86_64 job. macOS ran in it too and is green. leaving-place is 10 of 10 on each.
  - The lock screen without its fixed width: 30 off-screen pictures of its 15 entries, the same byte for byte as with it, on today's renderer. So nothing changes at rest; the fade is what the renderer's patch holds.
  - It is ready but for two things: the owner's answer on the old title, and the pin that has the patch.
- 2026-12-26T10:14Z answered: I gave more feedback.
- 2026-12-26T10:14Z The owner in the thread, 2026-12-26T10:13Z:
  - "This is still not good. The width of the element should animate. Right now the other elements around it jump, which is not what we want."
  - "I thought we had fixed this already."
  - So the item's width moves to the new title's width, and what stands beside it in the bar moves with it. The question I asked is not answered with a yes: nothing lands. I look first at whether main animates this width somewhere already.
- 2026-12-26T10:15Z preview: canvas kit/t338-compare: Desktop: now playing as the track changes
- 2026-12-26T10:15Z Iteration 2 is posted (kit/t338-compare, 49aecc568, for the owner's look; it is not to land as it is).
  - What was wrong: the owner settled this change of width in T194 on 2026-12-22, and only the bar with the overlays has it (NowPlayingTextChangeContext, `separate`). The older now playing entries still take a new width at once, and my comparison was built on one of them.
  - The entry now draws the plain item with the settled change. The stand-in and the item of before are gone from it.
  - Every frame of four track changes read off-screen, on the module main made: the item, the title, the artist and the bars move over 250 to 445 ms. The largest step between two frames is 6.0 points of a 38.1 point change; before, the whole change came in one frame.
  - If the owner says yes: this becomes the only way the item changes on every now playing screen, with a check of it. The framework's repair (kit/t338-leaving-place) is a matter of its own and waits; no now playing screen would then show what it changes.
- 2026-12-27T01:54Z The owner in the thread, 2026-12-27T01:54Z, on iteration 2 (the item's width moves as the track changes): "Yes that looks right."
  - So the settled change becomes the only way the now playing item changes, on every now playing screen: NowPlayingTextChangeContext goes, and with it the change that took the new width at once.
  - Then a check that the item's width and what stands beside it move, read frame by frame.
  - The framework's repair (kit/t338-leaving-place) stays a matter of its own.
- 2026-12-27T01:57Z The settled change is now the only one, on kit/t338-now-playing-width (8db12dcc2, from main): the switch and the way that took a new width at once are gone from the title and the item. Types are clean.
  - A new check reads the plain item frame by frame as the track changes: its width, its start, the artist and the level each have to move over several frames.
  - A job runs it, with the neighboring checks, on this branch and on main's code, where it has to be red. It also looks at the notch's title as a second track comes while it shows, and compares the desktop's still pictures with main's.
  - The shell's real menu bar draws no title yet, so nothing shipped changes.
- 2026-12-27T01:59Z The framework's own repair, for an element that leaves while its parent lays out again, rests on the branch kit/t338-leaving-place (824601369): the coordinator's word, 2026-12-27. With the item's width moving, no screen of ours shows the fault, and the renderer moves to its upstream's newest version in January.
- 2026-12-27T02:06Z The check is green on the branch and red on main's code (job gh-52041150278, arm64, software painter).
  - On the branch, three rounds of three: the item's width, its start, the artist and the level each go at most 12 % of their way in a frame, with 13 frames under way.
  - On main's code: the item's width, its start and the level take the whole way in one frame.
  - The checks of the bar's middle and of settled pictures are green. None of the desktop's 164 still pictures differs from main's.
  - Open: the notch's title when a second track comes while it shows. My look at it did not start (a wrong path); a second job does it alone.
- 2026-12-27T02:08Z The notch needs nothing more (job gh-52042144731): as a second track comes while its title shows, the pill, the artwork and the level move over 7 frames or more, as on main, and the artist now does too. I read places there, not whether a text is cut at the pill's edge for a moment.
  - How fast that pill grows is the owner's open question in T614 and is not touched.
  - Ready to land: 8db12dcc2 on kit/t338-now-playing-width.
- 2026-12-27T02:08Z blocked: Ready to land; waits for the coordinator's build
- 2026-12-27T03:45Z The now playing item's width is on main in 07ddb7870 (the thirty-sixth). What is left is the framework's own repair for a leaving element, kept on kit/t338-leaving-place, and with it the lock screen's workaround.
- 2026-12-27T03:45Z blocked: The framework's own repair touches the renderer's layout; it is made after the renderer's move in January (T385).
