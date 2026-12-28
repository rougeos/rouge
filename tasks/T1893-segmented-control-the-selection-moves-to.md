---
id: T1893
title: Segmented control: the selection moves to the segment that was chosen
status: in-progress
owner: t1893-segmented
area: kit
created: 2026-12-27
updated: 2026-12-28T08:49Z
preview: canvas kit/t1893-segmented: Segmented control: the selection moves (compare)
---

## Goal

The owner, 2026-12-27, in T1592's thread: "Unrelated: let's have another agent work on animating segmented controls."

Today the raised segment is gone from one place and there at the next at once: each segment draws its own. No motion was the rule for ordinary controls so far (D62).

It is a design round: a preview with choices comes first, and nothing changes in the library before the owner has chosen.

## Thread

- 2026-12-27T01:38Z agent, iteration 1: Four forms under each other: today, A travels, B stretches, C fades; all pressable.
  - Switch at the top: 0.3 s or 0.2 s, and your press or the app choosing.
  - Try quick presses, and long jumps on Day to Year, in light and dark.
  - The text changes color along with the pill, not after it.
  - My pick: A at 0.2 s.
  - your turn: which form, and which length?
- 2026-12-28T08:49Z owner: - Yes for: 0.2s, option B.
  - I don't understand the Your Press / The App choice.

## Done when

- [ ] A canvas entry shows today's control beside at least three forms of the movement, on two, three and five segments, of equal and of different widths, with text and with icons, in a toolbar and on plain ground, in light and dark
- [ ] Quick presses in a row, a press while it still moves, the arrow keys with Space, a choice made by the app and a disabled segment have all been tried, and none of them jumps
- [ ] With Reduce Motion on, nothing travels
- [ ] The owner has chosen the form and its length
- [ ] It is built in the library for every segmented control, with a check, pictures and an entry in kit/docs/changes.md

## Log

- 2026-12-27T01:27Z assigned: t1893-segmented
- 2026-12-27T01:28Z started
- 2026-12-27T01:28Z Branch kit/t1893-segmented from origin/main. Plan: a copy of the control beside a canvas entry; one pill laid out by a hidden mirror row moves on its layout spring. Finding: matched draws above the labels (the renderer's matched_in_place is not exposed).
- 2026-12-27T01:38Z preview: canvas kit/t1893-segmented: Segmented control: the selection moves (compare)
- 2026-12-27T01:38Z Preview on kit/t1893-segmented: today beside A (travels), B (stretches), C (fade); 0.3 s or 0.2 s; press or app.
  - checked off screen: at rest all three are pixel for pixel today's (11 controls, light and dark; a wrong pill radius is caught); ten quick presses stay in the track; under Reduce Motion A lands at once
  - ink moves on the pill's spring, in step with it, not held back until it arrives
  - B under Reduce Motion would show a wide pill for about 30 ms; a real B needs a spring per edge
  - for the library: an app's commit that changes an equal-width control's width glides pill and segments together
  - not tried by key: arrows with Space (the press was sent through the inspect interface)
- 2026-12-27T01:45Z After iteration 1 (the coordinator asked):
  - the pill's place read in 48 long jumps (A and B, both lengths, both ways, 4 runs each): it never goes back a step; the one odd frame in my strip was from separate presses with uneven picture delay, and one-run pictures go one way only
  - pressed look and focus ring: today, A, B and C now match pixel for pixel with forced states; C had hidden the ring on the chosen segment, repaired
  - focus on another segment moves no pill; arrow keys cannot be sent through the inspect interface on the Mac (no key operation), so arrows with Space were not tried as keys
