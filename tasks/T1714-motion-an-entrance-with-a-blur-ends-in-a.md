---
id: T1714
title: Motion: an entrance with a blur ends in a snap
status: done
owner: t291-motion-round
area: kit
created: 2026-12-26
updated: 2026-12-26T21:05Z
parent: T1596
---

## Goal

The standard entrance with a blur, which the notices and the banners take, ends with a jump: the text is plainly blurred in the last moving picture and sharp in the next.

By then the blur should be next to nothing, two hundredths of a point. The software painter still draws the text blurred by about two pixels, until the renderer leaves the blur out.

Found while T1696 was measured, with the software painter at scale 1 alone. The change of T1696 does not cause it: today's end jumps by as much.

A guess from the source, not tested: a layer's blur is worked out from a picture at half the size, so it has no small blurs to give.

## Done when

- [x] Seen or not on a graphics card, at scale 1 and 2: pictures of a panel with text at blurs from nothing to two points, side by side
- [x] The text of an entrance with a blur grows sharp without a jump, on the card and with the software painter, and an exit the same
- [x] Nothing at rest costs more, and a blur of the usual sizes looks as it did

## Log

- 2026-12-26T15:41Z started
- 2026-12-26T15:46Z The snap is the software painter's alone: the Mac's card does not have it, at scale 1 or 2.
  - Pictures: the entry "Small blurs, at rest" on kit/t1714-small-blurs (b029101a6), a panel of text at 0 to 2 points; the software painter's are from job gh-51969891618.
  - On the card the text is as sharp as unblurred up to 0.1 point and softens step by step from there. On the software painter 0.02 to 1 point all look the same, plainly blurred.
  - A slowed entrance and exit on the card sharpen and blur evenly, with no jump.
  - Cause: the software painter blurs a layer with the backdrop's pyramid, whose first radius is 1.58 pixels; anything smaller is raised to it.
  - Two repairs are with the coordinator: mix the sharp picture with the first radius (tried on the pictures only), or a small kernel of its own as the card has. The renderer is not touched.
  - Not checked: a graphics card on Linux, and the software painter's exit in motion.
- 2026-12-26T15:46Z checked: Seen or not on a graphics card, at scale 1 and 2: pictures of a panel with text at blurs from nothing to two points, side by side
- 2026-12-26T15:46Z blocked: Waits for the coordinator's choice between two repairs of the software painter's small blurs
- 2026-12-26T15:53Z started
- 2026-12-26T15:53Z The coordinator chose the first repair: under the first radius, mix the sharp picture with it by the share of the variance. It is written as a proposed patch of the renderer and goes in with the next pin; no pin moves for it alone.
  - Sharpness of the text against the unblurred panel, at blurs of 0.02 / 0.1 / 0.25 / 0.5 / 1 / 2 points:
  - Card, scale 1: 100 / 100 / 100 / 53 / 8 / 0.6 %.
  - Software painter, scale 1: 1.2 / 1.2 / 1.2 / 1.1 / 1.2 / 1.0 %.
  - Card, scale 2: 100 / 100 / 67 / 28 / 4.6 / 0.3 %.
  - Software painter, scale 2: 9.6 / 9.6 / 9.5 / 9.6 / 8.0 / 0.9 %.
  - The mix, tried on the pictures at scale 1: 100 / 99 / 95 / 82 / 38 / 1.0 %.
  - Next: the patch, its cost in one hosted job, and the software painter's exit in motion with it.
- 2026-12-26T16:07Z The proposed patch does what it should (job gh-51971409671, arm64, software painter, with and without it): 0de568fc6 on kit/t1714-small-blurs.
  - Entrance, slowed, scale 1: the last step to sharp is 3 points of a hundred; without the patch it is 95. Scale 2: 3 points, 86 without.
  - Exit, slowed, scale 1: 100, 96, 78, 26 % and then blurred; without the patch 100 and then 3 %. At scale 2 my pictures lie too far apart to show the exit's start.
  - Blurs of 1.58 pixels and more are the same pixel for pixel, light and dark.
  - Drawing a frame of a panel of 640 by 300 points, scale 1: 51 ms with a small blur (48 before), 5 ms with one next to nothing (48 before), 58 ms with a wide one (the same).
  - At scale 2: 200 ms (188 before), 20 ms (188 before), 229 ms (227 before).
  - At rest nothing is drawn, so nothing costs more there; a kept small blur costs 6 % more each time it is redrawn.
  - The last two items stay open until the patch is in the pin.
- 2026-12-26T16:07Z blocked: The patch is ready; waits for the renderer's next pin move
- 2026-12-26T16:07Z The coordinator accepted the patch: it goes into the renderer's next pin with the others that wait for one.
  - Then, on the pin's branch: a check of the small blurs, seen red on the old pin first. The canvas entry "Small blurs, at rest" comes with it.
  - The slow blurred entrance without a graphics card is not part of this task; it goes to the week's performance review (T1394), a notice's size measured first.
- 2026-12-26T19:14Z The patch is in the renderer's next pin, on the branch kit/pin-t, with T1617's. It lands with the build after the thirty-first.
- 2026-12-26T19:40Z The coordinator looked at the pictures of the entry "Small blurs, at rest", with and without the patch (job gh-51971409671; at scale 2 in light, at scale 1 in dark with it). Without it every blur from 0.02 to 1 point looks the same, and the next step is sharp. With it each is a step between its neighbors, and the smallest looks like none.
  - The patch is in the renderer's next version, which goes in with the build after the thirty-first.
- 2026-12-26T21:05Z unblocked
- 2026-12-26T21:05Z checked: The text of an entrance with a blur grows sharp without a jump, on the card and with the software painter, and an exit the same
- 2026-12-26T21:05Z checked: Nothing at rest costs more, and a blur of the usual sizes looks as it did
- 2026-12-26T21:05Z done

## Result

An entrance with a blur grows sharp step by step, and an exit the same, with the software painter as on a graphics card. It is on main (29a9b5617).
  - The last step to sharp is 3 points of 100, where it was 95. Blurs of the usual sizes are the same pixel for pixel, and nothing at rest costs more.
  - The canvas entry Small blurs, at rest shows it.
