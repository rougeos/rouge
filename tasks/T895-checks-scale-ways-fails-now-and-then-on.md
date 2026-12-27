---
id: T895
title: Checks: scale_ways fails now and then on a busy machine
status: done
owner: scroll agent
area: kit
created: 2026-12-23
updated: 2026-12-23T16:54Z
---

## Goal

The compositor's check `scale_ways` fails now and then in one line, "switched to the shrink way at run time".

Seen on 2026-12-23 on the shared arm64 build machine, on a compositor of that morning: 3 of 12 tries, on both renderers. Each time the client said that it was told 180, the scale before the switch, instead of 240.

- In two of the three the picture was right all the same.
- In the third the picture was not a fresh start's either: 34,455 pixels differed.

The likely cause was found in T511: a client is told its new scale after the first picture drawn the new way, and the check waits 50 ms for that. A busy machine can take longer.

The third try's picture is not explained by a look at the code yet. If the client drew at the old scale because the check asked it to too early, the same repair covers it; if not, it is a fault of the compositor.

## Done when

- [x] The check waits, with an end, until each client was told the new scale, then draws and compares the picture
- [x] A client that is told the wrong scale, or none, still fails it: shown once with a mutant
- [x] scale_ways passes ten times in a row on both renderers on a busy build machine

## Log

- 2026-12-23T16:42Z started: On its own branch from main, kit/t895-scale-told.
- 2026-12-23T16:43Z The repair is on main already: it came with T563 (46d500b7d), today at 16:16Z. The failures this task was made from were seen on an older tree.
  - Before it answers what it was told, and before it draws again, the check's client now asks the compositor something and waits for the answer. What was sent before is then in, however late. The check gives up on a client after 10 s.
  - The third failure's picture is explained too, by T563's own measurement: a client made to draw at the old scale shows exactly those 34,455 pixels on the unchanged build. So it is not a fault of the compositor.
  - So no change of code is planned here. What is left is to show it: a compositor that tells its clients nothing, and one that tells a wrong scale, must fail the check; and main must pass it many times on a loaded machine, beside the old tree, which should not.
  - That is queued on the build machine.
- 2026-12-23T16:48Z Shown on the build machine, on main at 19cfc74ac. No code was changed, so there is nothing to land.
  - main: scale_ways ten times on each renderer, four at once: 20 of 20 pass.
  - The old tree, the same way right after: 4 of 12 fail, all in the lines about switching the way at run time. So the load was enough to bring the fault out.
  - A compositor that tells its clients nothing at the switch, and one that tells them a wrong scale, both fail those two lines on both renderers, and no other line. The same program with the fault turned off passes whole.
  - With nothing told, the picture on the cpu painter differs by 34,229 pixels, the number T563 measured for a client that draws at the old scale.
  - The first try with the two faulty compositors did not count: a helper program was missing from their folder, and other lines failed for that.
  - For the coordinator to close.
- 2026-12-23T16:48Z checked: The check waits, with an end, until each client was told the new scale, then draws and compares the picture
- 2026-12-23T16:48Z checked: A client that is told the wrong scale, or none, still fails it: shown once with a mutant
- 2026-12-23T16:48Z checked: scale_ways passes ten times in a row on both renderers on a busy build machine
- 2026-12-23T16:54Z done

## Result

The repair was on main already, with T563 (46d500b7d): 20 of 20 pass there, and a compositor that tells nothing or a wrong scale fails exactly the two lines about the switch. Nothing to land.
