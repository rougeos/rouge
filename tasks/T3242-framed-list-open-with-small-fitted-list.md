---
id: T3242
title: Framed List / Open With: small fitted list has overflow and scrolls when clicking the last item
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T10:36Z
---

## Goal

Fix vertical overflow in small framed Lists (such as the Open With dialog when there are only a few apps, e.g. 2) so that when the list is sized to fit all its rows, there is zero scroll overflow and clicking the last item never scrolls the list.

The owner, 2027-01-02: "Other mini bug: on the Open With dialog: when there's a small number of apps we fit the list to the number of apps (say 2), but clicking the last item still scrolls. That list should not have any overflow if the dialog has been sized to it (small list)."

Root cause pointer:
- kit/packages/components/src/list.tsx:1114 sets the outer framed List box height to framedHeight(framedTops(sections)), while the outer box also carries border-hairline (list.tsx:354).
- kit/packages/components/src/list-framed.ts:46 computes all = tops[last] + 2 * FRAMED_ENDS without accounting for the frame's top/bottom border (and verify exact rendered section heading / row / padding heights in listFramedRows.tsx at scales 1, 1.75, and 2).
- As a result, the inner scroll viewport is slightly shorter than the content even for a 1- or 2-item fitted list, creating slight overflow and causing clicking the last row to trigger a scroll.

Fix the framed List sizing math so any fitted framed List (all <= FRAMED_MOST) has zero scroll overflow across scales 1x, 1.75x, and 2x (both with and without section headings, and with 1, 2, 3, ... items up to the cap), and add a regression check asserting scrollHeight <= clientHeight (max scroll == 0) and zero scroll movement on clicking the last item.

## Done when

- [ ] Small fitted framed Lists (including Open With with 1-6 apps and section headings) have zero vertical overflow (max scroll == 0) at 1x, 1.75x, and 2x scales
- [ ] Clicking the last item in a small fitted Open With / framed List causes zero scrolling
- [ ] Automated regression check added to framed_list / open-with tests and green on both x86_64 and aarch64
