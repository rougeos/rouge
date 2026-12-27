---
id: T1941
title: Desktop: the animation of a window that is minimized, and its way back
status: in-progress
owner: t622-window-edge
area: kit
created: 2026-12-27
updated: 2026-12-27T06:09Z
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
