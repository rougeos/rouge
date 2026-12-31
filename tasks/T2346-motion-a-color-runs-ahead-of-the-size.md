---
id: T2346
title: Motion: a color runs ahead of the size that moves with it
status: done
owner: t160-cursors
area: kit
created: 2026-12-28
updated: 2026-12-29T03:19Z
parent: T1893
---

## Goal

A color that moves with a motion class arrives long before a size or a place that moves with the same class.

Found while the segmented control was built (T1893), on screen frames: with the pill and its letters on the same class, the letters' color is 65 to 86 percent done when the pill's leading edge is at 30 to 45 percent.

The cause is not looked into yet. It is most likely in how the renderer carries a color along the spring, so it holds for every color that moves, not for this control alone.

It is repaired at its root, and no control borrows a slower class to hide it.

## Done when

- [x] The cause is named, with a check that measures a color and a size that move with the same class and sees them apart on today's build
- [x] Both are in step within a few points, light and dark, and nothing that was at rest looks different
- [x] The segmented control's letters keep step with its pill, seen on screen frames

## Log

- 2026-12-28T23:05Z assigned: t160-cursors
- 2026-12-28T23:05Z started
- 2026-12-28T23:31Z Cause: the renderer springs a text color on half the duration (rune-runtime commit/apply.rs, spring_tc), on purpose, for theme crossfades. Measured on a 4 s spring (gh-52407026642): size 42 percent, letters 77 percent in lightness (a 2 s spring), fills 42. A repair is on the fork; proposed to kit-coordinator.
- 2026-12-28T23:31Z The repair is agreed: a text's color follows the element's own spring, and leads only where a theme crossfade asks for it. First the lowest contrast on the way is measured for the controls whose letters and fill change together.
- 2026-12-28T23:57Z Repaired and proven by trial on both: color-motion 4 fail (the letters) on today's pin, 8/0 patched; segmented 16/0, motion-set 144/0, animated-number 44/0. arm64 gh-52409183108, x86_64 gh-52409192517. Letters now within 0.04 of the box's place. Not seen: the segmented control on screen frames (the third item).
- 2026-12-28T23:57Z checked: The cause is named, with a check that measures a color and a size that move with the same class and sees them apart on today's build
- 2026-12-28T23:57Z checked: Both are in step within a few points, light and dark, and nothing that was at rest looks different
- 2026-12-28T23:57Z Read: the renderer's one commit and its reason are right. It goes into the last pin of the sixty-eighth build, with T2195's. Open: the letters against the pill on screen frames.
- 2026-12-29T00:25Z Screen frames (grim, scale 2, six presses, light and dark), the segmented control's letters against its pill's leading edge. Before (kit/joint-68 e345cfa5de): pill 0.30, letters 0.63 to 0.66; pill 0.61, letters 0.91. New pin (kit/t2346-color 8f15533267): letters within 0.04 of the pill in every frame (0.30/0.30, 0.61/0.62, 0.82/0.81). Runs gh-52414996957 and gh-52414969266, arm64. macOS comes with the joint run.
- 2026-12-29T00:25Z checked: The segmented control's letters keep step with its pill, seen on screen frames
- 2026-12-29T00:31Z Read by the coordinator, in the 68th joint tree with the renderer's pin pin-2026-12-28i.
- 2026-12-29T00:31Z blocked: Done; waits for the landing of the 68th alone.
- 2026-12-29T03:19Z done

## Result

A text's color moves at its own element's pace.
On main with the desktop's 68th build (fbf812412d), whose whole run was read on arm64, x86_64 and macOS.
