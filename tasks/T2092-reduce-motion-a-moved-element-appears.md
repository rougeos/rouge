---
id: T2092
title: Reduce Motion: a moved element appears without the fade the page promises
status: done
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T14:59Z
parent: T1639
---

## Goal

With Reduce Motion on, `kit/docs/motion.md` promises that something that moves is shown at its new place with a short fade. Today it is there at once, with no fade.

The smallest example is a bar that is out of sight above the window and comes down: `absolute inset-x-0 h-7 motion-move`, at `-top-7` or `top-0` by a state. The drawn record shows it at the new place in one frame, fully opaque.

The cause was read in the renderer: a position counts as movement and is made instant, and nothing adds a fade. Found while the menu bar over full screen apps was tried (T1639).

## Done when

- [ ] With Reduce Motion on, an element that moves with the Move motion is at its new place in one frame and fades in there, seen in the drawn record
- [ ] The page about motion and the check say the same
- [ ] A spinner, a progress bar and a drag are as they were

## Log

- 2026-12-27T14:59Z done

## Result

The same as T1724, which was there already. The example and the cause are in its log now.
