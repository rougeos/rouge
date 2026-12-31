---
id: T1941
title: Desktop: the animation of a window that is minimized, and its way back
status: in-progress
owner: t622-window-edge
area: kit
created: 2026-12-27
updated: 2026-12-30T15:33Z
waiting: the owner
parent: T780
preview: canvas kit/t1941-minimize: Dock: minimizing (try)
---

## Goal

How a window goes to the dock when it is minimized, and how it comes back.

The owner, 2026-12-27, choosing the standard animation for windows that open and close (T1116): "We will need work on the minimize animation though. Not sure if another agent is already working on this."

Earlier, on the dock (T780): "Minimizing works great. I might tweak the animation, but that's a separate work track."

It starts with a design round on the dock's own preview, where minimizing already moves. What a round has to show:

- the way there and the way back, each at normal speed and slowed down
- a small window, a large one and a full one, from the middle and from the side of the screen
- several in a row, and one that is called back while it is still on its way
- a window with video in it, and one with the see-through material
- what it is with reduced motion

It has to hold 120 pictures a second on the desktop, so each idea says what it costs to draw.

## Thread

- 2026-12-27T04:44Z agent, iteration 1: Four ways for a window to go to the dock and come back. My pick is Curved: you see where the window goes, it stays readable on the way, and it moves as one picture, which is light to draw.
  - Try it: press a window's yellow light, then its picture in the dock. Press the picture while the window is still on its way, and it turns round. Speed has a slow setting, and Minimize All sends all three windows.
  - Curved: the window gets narrow first, then drops into its place.
  - Pulled In: the dock pulls the window in, bottom edge first. The coordinator looked up whether anyone holds rights to this movement and found none still in force, but one record could not be read and this is not a lawyer's word.
  - Straight: the window shrinks in a straight line to its place.
  - In Place: the window fades where it stands, and its picture appears in the dock.
  - What this page can't show well: in Pulled In, tilted text looks rough and the film stands still. In the other three the film drifts a little. The desktop would not have these faults.
  - With reduced motion, the desktop would only fade the window, whichever way you choose. On this page only In Place does that; the others jump.
  - No frame time on a real graphics card is known yet, for any of the four. The way you choose is measured on both real machines before it lands.
  - I checked all of this in pictures taken off screen, mostly slowed down. I have not seen it move at normal speed, so please judge the timing yourself.
  - Your turn: which way?
- 2026-12-27T04:46Z agent: A correction on reduced motion, on this page only: In Place fades, Curved and Straight jump, and Pulled In still moves. On the desktop all four would fade, as I said.
- 2026-12-28T09:51Z owner: Let's go with curved for now. But also: this whole preview is REALLY slow, not sure if it's the blur or something else, but we're going to need all this to be WAY faster on the real OS.
  - Also, I feel like the curve is always in the same direction. Maybe that should depend on window position or something.
- 2026-12-28T09:52Z agent, state: Curved it is. I'm measuring what makes the page slow first, then the curve's direction.
- 2026-12-28T10:21Z agent, iteration 2: The curve now depends on where the window stands, and the page is much lighter to draw.
  - A window on the left of the screen curves out to the left, and one on the right curves out to the right. The nearer it is to the side, the more it curves; from the middle it goes straight. It comes back on the same side.
  - To try it: Files is on the left, Messages in the middle, Videos on the right. You can drag them, and the curve follows. Under The curve, As Before is the path you had, to compare.
  - What made the page slow: it drew every window from scratch for each frame, and made new pictures of the windows while they moved. The blur was only a small part. Now each window is one finished picture, and a frame takes 9 ms instead of 23, measured off screen.
  - The desktop doesn't have this problem: there an app's window already is a finished picture, and only that picture moves. Its real speed isn't measured yet. Before this lands I measure it on both real machines, and it has to hold 120 frames a second.
  - The other three ways are gone from the page.
  - I checked it in pictures taken off screen, mostly slowed down, and have not seen it in a window at normal speed.
  - Your turn: is By Side the curve you had in mind, and is it strong enough?

## Done when

- [ ] The owner has chosen how a window goes to the dock and comes back, from a preview that moves
- [ ] The movement is described with its numbers in kit/docs/motion.md, and what it asks of the compositor is on a page
- [ ] It is built in the compositor with the dock, seen on both real machines, and with reduced motion it is a fade

## Log

- 2026-12-27T03:48Z Begun on kit/t1941-minimize, from kit/t780-dock at 6a7e5238a. A plan goes to the coordinator before anything is built.
  - Tried off screen, in a scratch page: a window that is pulled into its place in the dock, drawn as a picture cut into strips, as the renderer has no way to bend a picture.
  - With 40 or 96 strips the edge is a staircase. With 240 (one every 2 points) the shape reads as one, and text shows small steps when it is held still.
  - A changed frame through to its pixels, at scale 2 on a busy Mac, two runs, medians: one piece 15 and 16 ms, 240 strips 19 and 23, 480 strips 27 and 30. Only the difference says something: 3 to 8 ms for 240.
  - So the page can show it. What it costs our compositor is not measured.
- 2026-12-27T04:33Z The page is on kit/t1941-minimize (f67ae8e91): four ways, normal and slow, a small, a large and a full window, one with a film, all three at once.
  - Filmed off screen at six times slower and looked at: each way there and back, called back on its way, the film window, the three sizes, light and dark, reduced motion.
  - Found and fixed that way: the fade in place landed at once; lines of the background between the strips of Pulled In; its first frame came late for a full window; a second, small film beside the moving window.
  - Pulled In is drawn as thin strips on the page, so tilted text shows steps. No frame time on a graphics card is known for any way.
- 2026-12-27T04:33Z preview: canvas kit/t1941-minimize: Dock: minimizing (try)
- 2026-12-27T04:46Z Iteration 1 posted: four ways, my pick is Curved. Waiting for the owner's choice.
  - Filmed off screen for all four: there and back, called back on the way, light and dark, reduced motion. For Curved and Pulled In only: small and full windows, the film window, all three at once.
  - The coordinator's reading of the public records on Pulled In: nothing found still in force, one record not read, not a lawyer's word.
  - Not known: the frame time on a graphics card. Not seen by the agent: the page in a window at normal speed.
- 2026-12-27T06:09Z The coordinator looked at the films of Curved and Pulled In, taken off screen: there and back, with the window's picture landing in its place in the dock. Both are as the round describes them. At normal speed and in a window: not seen.
- 2026-12-28T09:04Z priority: high
- 2026-12-28T09:52Z The owner chose (thread, 2026-12-28T09:51Z): "Let's go with curved for now. But also: this whole preview is REALLY slow, not sure if it's the blur or something else, but we're going to need all this to be WAY faster on the real OS."
  - And: "Also, I feel like the curve is always in the same direction. Maybe that should depend on window position or something."
  - Next: measure what makes the page slow, make it fast, and draw the curve by where the window stands and where it goes.
- 2026-12-28T10:04Z priority: cleared
- 2026-12-28T10:06Z Measured why the page is slow, off screen at scale 2 on a busy Mac. Only the differences say something.
  - A changed frame of the page takes 23 ms, where an empty one takes 5.5. So it can't reach 60 pictures a second there.
  - The three windows drawn in full cost about 6 ms of it, their blurs 3 to 5 ms, the wallpaper's bands 2 ms. The dock and the waiting pictures are the rest.
  - The same wallpaper and windows as finished pictures, without the blurs: 9 ms.
  - The film redraws all of it 30 times a second, also when nothing else moves.
  - On top of that the page makes new pictures of the windows while one is moving: 270 to 420 ms of work for one window.
  - Next: every window on the page is one picture, made once, at rest and on its way.
  - The desktop has neither cause: an app's window is one finished picture there.
- 2026-12-28T10:21Z Iteration 2 posted (ac0d059ad, and main's canvas repair on top): the path bends by where the window stands, and the page is drawn from finished pictures.
  - The rule: the path leaves the straight line at a right angle, outward, by the window's center: nothing in the middle of the screen, most at its sides. For a 480-point window at the edge that is about 80 points.
  - The strength is 800. At 1200 a window at the right edge went up to 34 points off the screen on its way back; at 800 it is 10 (25 for a window of 300). The left window bends about as much as in the path the owner chose. The times are as they were.
  - Measured off screen at scale 2 on a busy Mac, medians: a changed frame of the page 8.9 ms (23.4 before), an empty one 4.8 (5.5 before). Files and Messages are smaller on the new page, so part of the gain may be that. Nothing holds the app's thread while a window moves (up to 171 ms at a time before).
  - Filmed slowed down and looked at: left, middle and right window, light, full size, called back on its way, all three at once. Found and fixed that way: the film in a window started its way at the wrong size.
  - Not seen: the page in a window at normal speed. Not measured: anything on the desktop.
  - Open: the check of one-off motions names two files of this round (the moving window's springs, the dock picture's delay). It did so in round 1 too. They go on its list with the numbers in kit/docs/motion.md once the design is settled.
- 2026-12-30T07:12Z The owner, 2026-12-29, using the M1 laptop (image 28): "The minimize animation should make the icon fade in only at the end, when the window is already pretty small."
- 2026-12-30T07:16Z Begun on kit/t1941-icon: the icon on a minimized window's small picture is to fade in only at the end. First step: frame strips of the real compositor and dock as they are now.
- 2026-12-30T07:21Z The owner, 2026-12-29, of the M1 laptop: "Volume up/down/mute + Brightness up/down all work well. Animation is good."
- 2026-12-30T07:21Z The line on volume and brightness above stands here by mistake; it is about those keys and not about minimizing.
- 2026-12-30T09:10Z Takes over (the earlier agent was cut off). Found: the change is committed on kit/t1941-icon, but the hosted runs ran the branch before it: the head was never checked. The strips so far show the old behaviour one way only; the way back was not caught. Adding a check in the real dock, then checking the head.
- 2026-12-30T09:11Z Head f84bd5c6b8 (the check in the real dock added). Checking it with and without the change on a hosted job, with frame strips both ways.
- 2026-12-30T09:54Z Head checked: the compositor's way step passes in both renderers (93 checks) and fails 10 with the change taken out; the real dock check passes and fails without it. Frame strips before and after, both ways, light and dark, are in build/t1941/. Running the rest of the dock's check now.
- 2026-12-30T10:31Z Done on kit/t1941-icon at 3360759179: the whole dock check passes (86), the new check among them. Strips: build/t1941/compare-*.png (before on top), full frames in before/ and after/. Not landed, not seen on the M1.
- 2026-12-30T10:31Z Read by the coordinator at 3360759179, with its pictures: right, and in Build 81. The icon fades in as the window comes near its place in the dock, and is over the window from there; before, it stood in the dock from the first moment. Written into kit/docs/motion.md. Left: the owner's look on the laptop.
- 2026-12-30T15:33Z What is built of this is on main with the desktop's 81st build (c0b80c9d85) and reaches a computer with image 33. Open until its last points are seen there.
