---
id: T769
title: Compositor: a closed menu in its own surface fades
status: in-progress
owner: unassigned
area: kit
created: 2026-12-23
updated: 2026-12-23T15:30Z
---

## Goal

A menu that has a surface of its own closes at once today, while a menu drawn in its window fades (T760).

The app cannot keep the surface for the fade: the popup holds the keyboard and the next press until it is destroyed, so the press after a menu closes would be lost.

So the compositor fades the last picture of a popup that has gone. It animates nothing today, so this is a piece of its own.

## Done when

- [ ] A popup of ours that is destroyed fades by the standard exit (D229), drawn by the compositor from its last picture; a press during the fade goes to what is behind it
- [ ] Reduce Motion: the standard's short fade, in place
- [ ] What it costs a frame is measured, and nothing is drawn once the fade has ended

## Log

- 2026-12-23T14:56Z started
- 2026-12-23T15:02Z Read: the compositor's popups, materials and frames, and how the framework closes a popup. The design, before any code:
  - The app says it, at the close: one request of a small protocol of ours, 'this popup leaves by the standard exit' (or by the short fade, with Reduce Motion), sent right before it destroys the popup. The compositor cannot know it by itself: whose popup it is, whether it has an exit at all, and T760's rules (a menu that another replaces, or whose page went, goes at once) are known only in the app.
  - The app names no number. The spring, 96% and 0.2 s are the compositor's own, from the standard.
  - As the popup goes, the compositor draws it once into a picture of its own: its surfaces, its tint and its blur as last shown. After that, one element fades, so parts that overlap fade as one, and nothing of the app's is held.
  - It is drawn in its window's place in the order, under any popup opened later, and moves with the window. It is no surface, so it takes no press and no key.
  - What was never on screen does not fade. What has no picture (the app crashed, a size past the bound) goes at once, as today.
  - Bounds, since any app may ask: the length is fixed, and the pictures together hold at most one screen's pixels; past that the oldest goes.
  - The checks hold the fade's clock still, to read a frame partway; the cost of a frame is measured with and without one, and the frames are counted after its end.
  - Next: the compositor's half with its checks, on a hosted run. The framework's half follows, once T760 is on main.
- 2026-12-23T15:03Z From T535's agent, by reading, not run: a press outside does not pass by the place where the framework would say the exit.
  - The compositor sends popup_done; the renderer destroys the popup by itself, and our backend hears of it afterwards. So 'sent right before it destroys the popup' covers Escape and a pick, not a press outside.
  - Suggested: the app says the exit once, when the popup is made, and takes it back before a close that must be at once. The compositor applies what stands when the popup goes. No renderer change is needed.
- 2026-12-23T15:04Z The overlay surfaces' agent read the design and found a hole: a press outside. There the renderer destroys the popup by itself, and the app hears of it only after, too late to ask for a fade. So a pick and Escape would fade and a press outside would not.
  - Changed: the app says it as it opens the popup, it holds until the popup goes, and the app takes it back before a close that must be at once. The check closes a menu all three ways.
- 2026-12-23T15:14Z The compositor's half is written and on kit/t769-popup-fade (46c24d845), not compiled before its first hosted run, 51365974317.
  - What is in it: the protocol, the kept picture and its fade for both painters, the check's step popup_exit (24 checks a painter) and the README.
  - Next: the run's result, then an outside reader on bounds and lifetimes.
- 2026-12-23T15:26Z First hosted run (51365974317): it compiles, and of the 26 checks a painter all pass but the ones below. Everything else of the compositor's check passes.
  - On both painters: held at its start the screen is the one with the popup open (0 apart; 1 with a material); half way it has the curve's strength and size on each edge; reduced motion stays in place; 16 frames, then none, and the screen byte for byte as before.
  - Failed, the check's own faults: the window was not moved, since the probe asked with an older press; and three large popups covered each other whole, so the bound on pixels was not what stopped them.
  - Failed, looked at: at 1.5 on the CPU painter an opaque popup's outermost pixels differ by up to 81. The painter writes a scaled opaque buffer with a dark line round it; the picture mixes those pixels with the window instead. The check now judges them for that.
  - Making a picture of 700x500: 2.0 ms on the CPU, 0.5 ms with OpenGL ES on llvmpipe. The outside reader is at it now.
- 2026-12-23T15:30Z The outside reader's nine findings are read against the source. Real, and being changed:
  - A popup counted as on the screen when it had been shown once, however long ago: now only if the last frame showed it.
  - A popup dismissed by a press outside left the screen before its client destroyed it, so a frame could pass with neither: the picture is now made when it leaves the screen, whichever comes first.
  - The work of making pictures was bounded only while they were held; closing the window gave the room back at once. It is now charged for a quarter of a second whatever happens to the window.
  - Three menus deep, the innermost was drawn under the outermost for the time of the fade.
  - Smaller: the size is known before anything is read, dead surfaces are refused, and a blur made for another shape is left out.
  - Does not apply: the renderer is made once, at the start; and the popup's place is no longer added up from its parents.
