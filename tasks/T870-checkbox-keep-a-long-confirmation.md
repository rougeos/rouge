---
id: T870
title: Checkbox — Keep a long confirmation readable in a narrow panel
status: in-progress
owner: t298-bar-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T15:10Z
parent: T497
---

## Goal

In the 760 × 560 Onboarding recovery example, a large Checkbox in a 412-point content column cuts off the end of the confirmation. Try “I’ve saved the sample recovery key and kept it somewhere safe.” The current short English label fits, but a longer translation may hide what the user agrees to.

## Done when

- [ ] Offer a shared way to keep the complete confirmation visible at this width with a large type size. Keep the check mark aligned and the full label accessible and clickable.
- [ ] Check both themes, keyboard focus and short labels. Tell Apps which behavior to use in T497.

## Log

- 2026-12-23T14:50Z started: On one branch with T860.
- 2026-12-23T14:52Z assigned: t298-bar-pictures
- 2026-12-23T14:57Z Built: a2bf9ff41 on kit/t860-dialog-height, one branch with T860. Not proved yet.
  - The label wraps, the row grows, the box stays on the first line. It is the rule the radio's rows had already: Radio does not have this fault.
  - The same batch as T860's checks it: the new check checkbox-label, and one-line labels old against new, pixel by pixel.
- 2026-12-23T15:00Z Switch wraps too, asked by the coordinator (#6518): ae3a22573. The track stays on the first line. Type and structure checks pass; nothing of it has run yet.
- 2026-12-23T15:10Z Old against new over every canvas picture of the components, the Tasks app, the prototypes and the examples, light and dark (batch 20261223-145657-c504, before Switch): 720 of 724 the same, byte for byte.
  - The other four are one entry, Control sizes, and differ in one faint pixel each, by 1 to 13 of 255: the end of a one-line Checkbox label. Probably ink that the old label's clipping cut off; the next batch prints that pixel.
