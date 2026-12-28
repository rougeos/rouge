---
id: T1893
title: Segmented control: the selection moves to the segment that was chosen
status: done
owner: t1893-build
area: kit
created: 2026-12-27
updated: 2026-12-28T13:05Z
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
- 2026-12-28T09:00Z agent: Settled: B at 0.2 s. That switch was only for trying: "Your press" is you pressing a segment, "The app" is the app changing it by itself, for example from a menu. It moves the same way in both, so there is nothing to choose. It is being built now.

## Done when

- [x] A canvas entry shows today's control beside at least three forms of the movement, on two, three and five segments, of equal and of different widths, with text and with icons, in a toolbar and on plain ground, in light and dark
- [x] Quick presses in a row, a press while it still moves, the arrow keys with Space, a choice made by the app and a disabled segment have all been tried, and none of them jumps
- [x] With Reduce Motion on, nothing travels
- [x] The owner has chosen the form and its length
- [x] It is built in the library for every segmented control, with a check, pictures and an entry in kit/docs/changes.md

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
- 2026-12-28T09:00Z assigned: t1893-build
- 2026-12-28T09:01Z started
- 2026-12-28T09:01Z Build branch kit/t1893-build from origin/main. The owner, 2026-12-28: "Yes for: 0.2s, option B." and "I don't understand the Your Press / The App choice." (that switch was only the preview's: the movement is the same for both). Plan sent to the coordinator.
- 2026-12-28T09:16Z Built on kit/t1893-build (not yet run): the pill in segmentedControl.tsx with segmentedPill.tsx and segmentContent.tsx, a part 'segmented' and a change note. Coordinator: yes to the plan, the 20 ms by a timer included.
- 2026-12-28T09:45Z Hosted jobs gh-52265304274, gh-52266870998, gh-52268234601 on kit/t1893-build (121485067): types ok; the part segmented 16 of 16 with main's part green before it; faults seen red for first draw, stretch, Reduce Motion, no motion, padding, options, refused, disabled and the settled picture; at rest pixel for pixel today's but a chosen disabled segment (now disabled ink). Found on screen frames: a text color moves about twice as fast as the pill on the same spring (ink 65-86% done when the pill's leading edge is 30-45%); asked the coordinator.
- 2026-12-28T09:53Z Coordinator: B, keep as the owner saw it; the letters running ahead of the pill is a fault of color motion in the library, its own task from the coordinator. Merged main (ef2562900), whole kit run with x86_64 and macOS started. The window-resize check, never seen red, is dropped.
- 2026-12-28T10:44Z Coordinator accepted aria-hidden in the core, with three conditions: done (the core's log names a focusable element inside a hidden part, with a core test; JSDoc, protocol.md and a New entry in the change note; boolean only). core.json committed, main merged (81c6f8c2f). Whole kit run with x86_64 and macOS started, and a hosted job for the core test with its fault.
- 2026-12-28T11:22Z checked: Quick presses in a row, a press while it still moves, the arrow keys with Space, a choice made by the app and a disabled segment have all been tried, and none of them jumps
- 2026-12-28T11:22Z checked: With Reduce Motion on, nothing travels
- 2026-12-28T11:22Z checked: The owner has chosen the form and its length
- 2026-12-28T11:22Z checked: It is built in the library for every segmented control, with a check, pictures and an entry in kit/docs/changes.md
- 2026-12-28T11:22Z Whole kit run 52278478751 on 81c6f8c2f passed, arm64, x86_64 and macOS (26 and 27): no FAIL line in the behaviour logs, segmented checks 19 of 19 on both. Core test for the hidden-focus warning seen red with the check taken out (gh-52278515995: 649 passed clean). Handed in to the coordinator for landing.
- 2026-12-28T12:46Z Hand-off: kit/t1893-build at 81c6f8c2f43727a14d0b0fbeca4c38ad7177d685, pushed, whole run 52278478751 passed. Left: landing (merge t454's padding if it landed first). No job running.
- 2026-12-28T13:05Z done
- 2026-12-28T13:05Z checked: A canvas entry shows today's control beside at least three forms of the movement, on two, three and five segments, of equal and of different widths, with text and with icons, in a toolbar and on plain ground, in light and dark

## Result

On main with the 57th build (97088bf3b). The raised segment stretches toward the one chosen and closes up behind, in 0.2 s, as the owner chose. With Reduce Motion it is there at once. Apps is told.
