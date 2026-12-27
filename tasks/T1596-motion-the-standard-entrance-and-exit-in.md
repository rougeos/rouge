---
id: T1596
title: Motion: the standard entrance and exit in the library, with and without a blur
status: done
owner: t291-motion-round
area: kit
created: 2026-12-26
updated: 2026-12-26T15:26Z
preview: canvas kit/t1596-page-cost: The standard entrance and exit; The standard entrance and exit, with a blur; The standard entrance and exit, with a blur on the material
---

## Goal

What appears and leaves on the desktop moves in one standard way. Whether it also blurs as it fades is put together by hand today, so an app cannot simply take it.

The owner, 2026-12-26, approving T203's design: "let's actually expand the standard animation library to have entrance/exit standard animations with and without blur so that other apps can benefit."

The movement is settled (T291, D229) and does not change. The blur's size is the one of `blur-fade`: an eighth of the smaller side, 2 to 12 pt.

T203 lands on today's classes and takes the names when they are there.

## Done when

- [x] The standard entrance and exit each have a name in the library, without a blur and with one, for TSX and for Rust, on the settled values (0.25 s in, 0.2 s out, 4% of its size)
- [x] Every part of the library and the desktop that appears or leaves takes one of the two by its name, not by classes put together by hand, and a check says so. (Three pieces that fade without the 4% stay on the check's list, each with its reason: the now playing item, the title beside the camera, the lock screen's note.)
- [x] Reduced motion: neither moves nor blurs, both fade
- [x] The canvas shows the two side by side on a small, a middle and a large panel, on plain ground and on the blurred material
- [x] kit/docs/motion.md says when to take which; an entry in kit/docs/changes.md; the apps coordinator is told

## Log

- 2026-12-26T13:06Z assigned: t291-motion-round
- 2026-12-26T13:06Z started
- 2026-12-26T13:06Z Started with the plan the coordinator asked for: names, places, the check, whether Rust is needed, and CrossFade's exit against Appear's. No code before their answer.
- 2026-12-26T13:10Z Plan sent to the coordinator; no code before the answer.
  - Names proposed: enter-standard, exit-standard, enter-standard-blur, exit-standard-blur; classes, the same in TSX and Rust, no component.
  - Eight elements of the library and the desktop take them with no change in how they move, and the web demo's popover.
  - CrossFade's exit (0.25 s) is the one that differs from D229 (0.2 s). Proposed: keep it as a written exception, as a shorter exit would take the content under the floor its own check holds (0.44 against 0.45, by calculation).
  - To decide by the coordinator: the names, and CrossFade.
- 2026-12-26T13:10Z blocked: Waits for the coordinator's answer to the plan (#11196): the names, and whether CrossFade keeps its 0.25 s exit as a written exception.
- 2026-12-26T13:16Z started
- 2026-12-26T13:16Z The coordinator accepted the plan as it stands (#11215): the four names, and CrossFade's 0.25 s exit as a written exception. Work starts on kit/t1596-standard-motion.
- 2026-12-26T13:26Z kit/t1596-standard-motion pushed at 8ca2652c7: the four names in both resolvers, the nine places that take them, the check with its three rules, the canvas page, motion.md and changes.md.
  - On the Mac, off-screen: the page's panels come on a spring of 0.252 s and leave on one of 0.198 s, from 96%; with reduced motion they only fade; pictures in light and dark, and mid-change, looked at.
  - One fault for each rule, put into product files, is named by the check.
  - Now one hosted job: unit tests, the two resolvers, the same faults, the names read from every frame drawn (with three faults of their own), the menus, the menu's exit, the library and the prototypes.
- 2026-12-26T13:33Z preview: canvas kit/t1596-standard-motion: The standard entrance and exit
- 2026-12-26T13:45Z The first hosted job is read (gh-51954191206 on 8ca2652c7).
  - Green: 254 unit tests, types, 895 class lists and 84 components the same in both resolvers, one fault for each of the check's rules named, and 504 behaviour checks (menus, the menu's exit, the library, the prototypes) with no FAIL.
  - Red, and mine: the new drawn check saw no exit at all, because its fixture took away the row around the element, and what is in a parent that goes, goes at once with it. Seen off-screen: 0 leaving frames before, 15 after. Repaired in b633c4a46; motion.md now says it for an app's author.
  - Not judged: four checks of the notification column's content, too few frames on that runner. They run again on the build machine.
  - Now: gh-51956352923, the drawn check five times and its three faults.
- 2026-12-26T13:53Z The names read from every frame drawn (gh-51956352923 on b633c4a46, green): five rounds of five, in on a spring of 0.25 s, out on one of 0.20 s, from and to 96%, the blur with the fade; with reduced motion a fade alone, both ways.
  - Three faults, each turns red the one check it should: the exit on the entrance's time, no blur in the blurred names, reduced motion not on.
  - Still running on the build machine: the four checks of the column's content that the hosted runner could not judge.
- 2026-12-26T13:56Z checked: The standard entrance and exit each have a name in the library, without a blur and with one, for TSX and for Rust, on the settled values (0.25 s in, 0.2 s out, 4% of its size)
- 2026-12-26T13:56Z checked: Reduced motion: neither moves nor blurs, both fade
- 2026-12-26T13:56Z checked: The canvas shows the two side by side on a small, a middle and a large panel, on plain ground and on the blurred material
- 2026-12-26T13:56Z Ready to land: kit/t1596-standard-motion at b633c4a46, sent to the coordinator.
  - The build machine judged what the hosted runner could not (20261226-134547-8460): the prototypes twice, 303 checks each, no FAIL and nothing unjudged. The column's content comes on 0.25 s and goes on 0.20 s, with its blur, 40 ms behind the edge.
  - Merged with main 842d2ee8c as a trial: no conflict, and the check on motions passes on the merged tree, today's apps included.
  - Not run: x86_64, macOS and the whole kit workflow, which the coordinator's joint run covers.
  - Two items left open for the coordinator: the second, as three pieces that fade without the 4% stay on the check's list with their reasons (the now playing item, the notch's title, the lock screen's note); and the last, as the apps coordinator is told when it lands.
- 2026-12-26T13:56Z blocked: Ready to land at b633c4a46: waits for the coordinator's twenty-eighth build.
- 2026-12-26T14:35Z started
- 2026-12-26T14:35Z The joint run 51959417788 is red on one line, canvas.switch: the page opens in 7.88 frames (131 ms), the budget is 6.
  - The first question: does an element with enter-standard-blur or exit-standard-blur cost anything at rest. Then the page itself. Branch kit/t1596-page-cost from the joint head; one hosted job, one thing taken away at a time.
- 2026-12-26T14:38Z The page's cost: one hosted arm64 job is measuring (gh-51962281644, from ba8eb4ca0).
  - Opening: the page as it is and eleven copies with one thing taken away each, five visits a copy, with every frame's time by stage.
  - At rest: the page's twelve panels with no presence, the plain names, the blur names, an exit's blur only, and a blur that is really kept, on plain ground and on the material, while the ground under them is redrawn.
  - Read in the renderer's source, not yet seen in a run: a blur that has ended is set to exactly 0, and only a blur above 0 gives an element a layer.
- 2026-12-26T14:46Z The page's cost, first job (gh-51962281644): from the press to the first picture, in frames of 60 Hz, median of five visits.
  - As it is 7.25; the plain names in place of the blur names 3.83; no material on the panels 4.67; both 1.24; no large size 3.29; no shadow 6.20; no shapes 7.18.
  - No entrance at all 0.75. Exits only, with the blur names among them, 0.77: an exit's blur costs nothing until the panel leaves.
  - So the time is the first frame of twelve entrances at once: six with a blur, six on the material. The ground, the shapes and the shadow are not the cause.
  - At rest is not measured yet: the renderer's frame log is not written by the software painter. A second job (gh-51963270689) counts processor time a redraw instead, with a blur that is really kept as its control.
- 2026-12-26T14:53Z The second job (gh-51963270689): at rest the blur names cost nothing. Processor time for 40 redraws under twelve still panels: on plain ground 457 ms with no presence, 458 with the plain names, 458 with the blur names, 3809 with a blur that is really kept (the control); on the material 5356, 5349, 5348.
  - The coordinator's decision (#11421): three entries. Without a blur on both grounds; with a blur on the plain ground; with a blur on the material, at most 4.5 frames as measured there, with a smaller large panel. No budget of its own.
- 2026-12-26T14:55Z The page is three entries at be8554f28 on kit/t1596-page-cost (the canvas file and one line of motion.md; not checked yet).
  - On the material with a blur the large panel is 200 by 140, with the same 12 points of blur.
  - Job gh-51964336429: canvas.switch three times whole, the first frames, pictures, and the opening of the three entries beside the old page and four other sizes.
  - first-frame.entries does not judge these entries: it opens the components' and prototypes' folders only, and skips what is declared as moving, as the old page was.
- 2026-12-26T14:55Z preview: canvas kit/t1596-page-cost: The standard entrance and exit; The standard entrance and exit, with a blur; The standard entrance and exit, with a blur on the material
- 2026-12-26T15:02Z Ready at be8554f28 on kit/t1596-page-cost, on the joint head ba8eb4ca0. Job gh-51964336429, arm64:
  - canvas.switch passed three times whole. First visits, budget 6: without a blur 3.2 frames, with a blur on plain ground 2.8, on the material 3.9 to 4.0. The old page took 7.28 in the same job.
  - Pictures of the three entries, light and dark, looked at and right.
  - Not judged: first-frame.entries does not cover these entries. Not measured: x86_64, where the old page took 6.3 to 6.5 on a slow runner.
- 2026-12-26T15:02Z blocked: Ready to land at be8554f28: waits for the coordinator's twenty-eighth build.
- 2026-12-26T15:26Z reworded item 2 of 'Done when'; it was: Every part of the library and the desktop that appears or leaves takes one of the two by its name, not by classes put together by hand; a check says so
- 2026-12-26T15:26Z checked: Every part of the library and the desktop that appears or leaves takes one of the two by its name, not by classes put together by hand, and a check says so. (Three pieces that fade without the 4% stay on the check's list, each with its reason: the now playing item, the title beside the camera, the lock screen's note.)
- 2026-12-26T15:26Z checked: kit/docs/motion.md says when to take which; an entry in kit/docs/changes.md; the apps coordinator is told
- 2026-12-26T15:26Z done

## Result

On main in 4d1679ffb: the standard entrance and exit are four names, each with and without blur, for any app; the whole runs 51964774395 (kit) and 51965202683 (desktop) read job by job.
- With reduced motion each is a fade.
