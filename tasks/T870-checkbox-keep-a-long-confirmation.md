---
id: T870
title: Checkbox — Keep a long confirmation readable in a narrow panel
status: done
owner: t298-bar-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T18:08Z
parent: T497
---

## Goal

In the 760 × 560 Onboarding recovery example, a large Checkbox in a 412-point content column cuts off the end of the confirmation. Try “I’ve saved the sample recovery key and kept it somewhere safe.” The current short English label fits, but a longer translation may hide what the user agrees to.

## Done when

- [x] Offer a shared way to keep the complete confirmation visible at this width with a large type size. Keep the check mark aligned and the full label accessible and clickable.
- [x] Check both themes, keyboard focus and short labels. Tell Apps which behavior to use in T497.

## Log

- 2026-12-23T14:50Z started: On one branch with T860.
- 2026-12-23T14:52Z assigned: t298-bar-pictures
- 2026-12-23T14:57Z Built: a2bf9ff41 on kit/t860-dialog-height, one branch with T860. Not proved yet.
  - The label wraps, the row grows, the box stays on the first line. It is the rule the radio's rows had already: Radio does not have this fault.
  - The same batch as T860's checks it: the new check checkbox-label, and one-line labels old against new, pixel by pixel.
- 2026-12-23T15:00Z Switch wraps too, asked by the coordinator (#6518): ae3a22573. The track stays on the first line. Type and structure checks pass; nothing of it has run yet.
- 2026-12-23T15:10Z Old against new over every canvas picture of the components, the Tasks app, the prototypes and the examples, light and dark (batch 20261223-145657-c504, before Switch): 720 of 724 the same, byte for byte.
  - The other four are one entry, Control sizes, and differ in one faint pixel each, by 1 to 13 of 255: the end of a one-line Checkbox label. Probably ink that the old label's clipping cut off; the next batch prints that pixel.
- 2026-12-23T15:50Z Read the second job (20261223-151034-70e6): long labels wrap at each size in a real window, in light and dark, with the box on the first line. In an earlier entry I wrote that pictures were the same "byte for byte": the comparison is pixel for pixel. The new check stopped at its first question and is repaired; it runs again with T860's.
- 2026-12-23T15:51Z On 41b640796: the check runs in T860's hosted job gh-51373952771, with the change and without it. Waiting for it.
- 2026-12-23T16:05Z Proved in the hosted job gh-51373952771, on 41b640796, arm64.
  - With the change, three times over: every check of the labels passes, a click on the last line and Space included.
  - On main's components the five long labels of the checkbox and the switch fail, as they must (their rows stay one line high). The radio's pass there too: it wrapped before.
  - One-line labels: the row's height and the mark's place are the same on both, at the three sizes.
- 2026-12-23T16:08Z Pictures, hosted job gh-51373990802: a one-line label is drawn as before in every picture of the canvas, but for one pixel at its end in "Control sizes" (1 to 13 steps of 255), probably ink that the old clipping cut. Waits for T860's job, then the one hosted run for both.
- 2026-12-23T16:34Z In the hosted job gh-51380003157 the label's check passes three times over again. The one hosted run for this and T860 is started on 8113aa737, with main merged in.
- 2026-12-23T17:03Z The run 51383190700 (8113aa737) has ended, and everything about the labels passes in it. Its one fault is a page of T860's, repaired in 6e345e82e.
- 2026-12-23T17:17Z In the coordinator's tree A, with T860 (6e345e82e). For Apps, T497: once it is on main there is nothing to pass and nothing to work around.
  - A Checkbox's label that is too long for its row wraps by itself, at every size. The box stays on the first line, and every line can be pressed.
  - Give the row `min-h-*` and not a fixed height, so that it can grow.
- 2026-12-23T17:17Z checked: Offer a shared way to keep the complete confirmation visible at this width with a large type size. Keep the check mark aligned and the full label accessible and clickable.
- 2026-12-23T17:17Z checked: Check both themes, keyboard focus and short labels. Tell Apps which behavior to use in T497.
- 2026-12-23T17:17Z Told apps-t497 which behavior to use. All of "Done when" is true on arm64: both themes, keyboard focus and short labels were compared with main's. The landing is the coordinator's.
- 2026-12-23T18:08Z done

## Result

On main in 91f0ea560. The long label of a checkbox or a switch wraps, and the whole of it can be pressed and read out.
