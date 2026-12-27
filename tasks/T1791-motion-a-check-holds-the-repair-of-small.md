---
id: T1791
title: Motion: a check holds the repair of small blurs
status: done
owner: t291-motion-round
area: kit
created: 2026-12-26
updated: 2026-12-26T22:06Z
parent: T1714
---

## Goal

An entrance with a blur grows sharp step by step since T1714. The repair is a patch of ours to the renderer, and no check of its own holds it.

When the renderer moves to a newer version in January, the patch could get lost and nothing would turn red. A small check in the pictures or the conformance suite prevents that.

## Done when

- [x] With the software painter, a panel blurred by 0.1, 0.25 and 0.5 points is sharper than one blurred by 1 point and no sharper than one without a blur, read from pixels
- [x] Seen red on the renderer's version before the repair, and named in the table of patches in kit/patches/rune/README.md

## Log

- 2026-12-26T21:07Z started
- 2026-12-26T21:08Z The check is written: apps/canvas/test/small-blurs.mjs, on kit/t1791-small-blurs-check (a34895e5e, from main).
  - It rides on a start the picture suite makes already, the one that draws the pill ends at scale 1 and 2, so no app starts more.
  - How sharp a text is, is read from its pixels. 0.1, 0.25 and 0.5 points have to be no sharper than no blur, and sharper than 1 point by half again: the old renderer drew them a fifth sharper at scale 2, so "sharper" alone would have passed there.
  - Tried on the pictures kept from T1714: 8 of 8 lines pass with the repair at each scale, and 6 of 8 fail without it.
  - A hosted job now runs the suite's own lines on the pin of main and on 463df184, the pin before.
- 2026-12-26T21:15Z checked: With the software painter, a panel blurred by 0.1, 0.25 and 0.5 points is sharper than one blurred by 1 point and no sharper than one without a blur, read from pixels
- 2026-12-26T21:15Z checked: Seen red on the renderer's version before the repair, and named in the table of patches in kit/patches/rune/README.md
- 2026-12-26T21:15Z The check is green on the pin of main and red on 463df184, the pin before the repair (job gh-52008903553, arm64, software painter; the picture suite's own lines).
  - Pin of main: 16 of 16 lines pass at scale 1 and 2, light and dark, and the 36 lines of the pill ends, which share the start, pass as before.
  - Old pin: the 6 lines for 0.1, 0.25 and 0.5 points fail at each scale; the 2 that only say there is text pass.
  - The table of patches names the check. Finished on my side: a34895e5e on kit/t1791-small-blurs-check.
- 2026-12-26T21:15Z blocked: Finished; waits for the coordinator's build
- 2026-12-26T21:15Z checked: With the software painter, a panel blurred by 0.1, 0.25 and 0.5 points is sharper than one blurred by 1 point and no sharper than one without a blur, read from pixels
- 2026-12-26T21:15Z checked: Seen red on the renderer's version before the repair, and named in the table of patches in kit/patches/rune/README.md
- 2026-12-26T21:15Z Read by the coordinator (a34895e5e, job gh-52008903553): 16 lines pass at scale 1 and 2, light and dark. On the renderer's version before the repair the six lines of the small blurs fail at each scale, and the two that only say that there is text pass. It goes into the next build.
- 2026-12-26T22:06Z done

## Result

On main since 2026-12-26 (d03b844eb and a7c4ce4f7). Sixteen new lines in the picture suite hold it, on both processor types.
