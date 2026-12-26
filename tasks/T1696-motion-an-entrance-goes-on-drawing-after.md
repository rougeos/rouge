---
id: T1696
title: Motion: an entrance goes on drawing after it has ended
status: done
owner: t291-motion-round
area: kit
created: 2026-12-26
updated: 2026-12-26T16:56Z
parent: T1596
---

## Goal

An element that enters with the standard entrance is at its place after 0.25 seconds. The window goes on drawing for at least 0.6 seconds all the same, with and without blur.

Seen on a hosted machine with the software painter, in the measurement of T1596's page (gh-51963270689): 39 or 40 frames for one panel, to the end of the recording. The blur's own layer lasts about 20 frames, as it should. By 1.4 seconds after the press nothing is drawn any more.

Frames that show nothing new cost power, and they take time from the frames that do.

- First find who asks for them: the animation's own end, the presence that waits to remove an element, or something of the page.
- Then look whether it is the same for a notification, a menu and a dialog.

## Done when

- [x] The cause is known, with the place in the source, and a trial shows it
- [x] After an entrance or an exit has reached its end, the window draws at most two more frames, with and without blur
- [x] A check counts the frames after the end and is seen red without the repair

## Log

- 2026-12-26T15:14Z The cause, read in the renderer's source and worked out: an entrance or exit is one progress from 0 to 1, and its spring counts as ended only within 1/100,000 of the end, because the progress may carry any distance. For our spring of 0.25 seconds that is 0.57 seconds, for the exit's 0.2 seconds 0.45; the measurement saw 0.6.
  - With an end within 1/512 it is 0.33 and 0.27 seconds. That is less than half a step of an 8-bit color, and an eighth of a pixel at the edge of a window that grows from 96%.
  - The renderer has a setting for it (rest_within) that our backend does not use yet. To be shown by a trial.
- 2026-12-26T15:14Z assigned: t291-motion-round
- 2026-12-26T15:14Z started
- 2026-12-26T15:15Z Started, on kit/t1696-presence-end from 143e96265.
  - A doubt to settle first: the spring's end within 1/100,000 comes at 0.57 s, which is 34 frames, and T1596's recording had 39 or 40. That recording was 0.65 s long and full to its end, so it does not say when the drawing stopped.
  - The first job measures the times of all frames over 1.6 s, and has controls that tell the spring from anything else: a curve of a fixed length, a spring twice as long, an element with no entrance.
- 2026-12-26T15:17Z The job that measures it: gh-51966922224, hosted arm64, on the joint head itself; nothing is pushed.
  - Fourteen cases, three rounds each, in and out: fade, standard with and without a blur, on the material, a slide, a scale from 85%, a push, a roll, a popover, a dialog, a menu.
  - Controls: no entrance at all, a curve of a fixed 0.25 s, and a spring twice as long. If only the spring keeps the frames coming, the first draws nothing more, the second stops at 0.25 s and the third doubles.
  - Then the same with the draft (an end within 1/512), and pictures around the end of a slow entrance against the settled one.
- 2026-12-26T15:28Z The first job (gh-51966922224) lost its table of frames to a fault of my script (a wrong id for the menu's row); a second one runs.
  - What it did show: with the draft, the last moving picture of a panel with text and a blur is up to 159 of 255 steps away from the settled one, over some 20,000 pixels. So the end is not nothing to the eye there.
  - Not known yet: whether today's later end jumps the same way, and what of it is the blur, the scale or the fade. The second job takes pictures around both ends, each of the three by itself.
- 2026-12-26T15:40Z The cause, shown (gh-51968221219): the spring alone. The last frame of a standard entrance comes 612 ms after the first; with an end within 1/512, 339 ms. 41 frames become 24.
  - Controls: no entrance draws one frame; a curve of a fixed 0.25 s ends at 259 ms both times; a spring twice as long ends at 1157 ms, then 676.
  - Exits end at 241 ms with or without it: the renderer lets go of what is too faint to see. So the change is for entrances only; a push and a roll keep the renderer's own end.
  - The end cannot be seen for a fade (2 of 255 steps) or a scale (9, on the text's edges).
  - A finding of its own, there today too: with a blur the software painter still draws the text blurred when the blur is down to 0.02 points, so the entrance ends in a snap to sharp. Told to the coordinator, not touched here.
  - 4c9cfe232 on kit/t1696-presence-end: the change and a check that counts the frames after the end. The job gh-51969663964 checks it, with the change and without.
- 2026-12-26T15:40Z checked: The cause is known, with the place in the source, and a trial shows it
- 2026-12-26T15:41Z Read by the coordinator: the spring alone keeps the frames coming. An entrance now ends after about 0.34 s of drawing where it was 0.61, with 24 pictures in place of 41. Exits already ended in time.
  - The change is for the entrance only (kit/t1696-presence-end 4c9cfe232); its check runs now, with and without the change.
- 2026-12-26T15:47Z With the change (4c9cfe232, job gh-51969663964, arm64, software painter) the new checks are green in three rounds of three, and the whole motion group is green.
  - After the end at 338 ms an entrance draws one more frame, with and without a blur; an exit draws none after 270 ms.
  - The job ended early on a line of its own script, not on a check. So the menus' exits and the run without the change, which has to be red, have not run yet; a second job does those two.
- 2026-12-26T15:55Z checked: After an entrance or an exit has reached its end, the window draws at most two more frames, with and without blur
- 2026-12-26T15:55Z Read by the coordinator and taken into the twenty-ninth build. Without the change both new checks fail, with 18 frames drawn after the end; with it there is one.
- 2026-12-26T15:55Z checked: A check counts the frames after the end and is seen red without the repair
- 2026-12-26T15:55Z The check is seen red without the change (job gh-51970509901, same head with the change taken out): only the two new checks fail, with 18 frames after the entrance's end where the change leaves one. The other 11 checks of the group pass there.
  - The menus' exits have not been checked with the change yet: their test app was not bundled in my job, so they did not start. A third job runs them alone.
- 2026-12-26T16:02Z The menus' exits are green with the change (job gh-51971473719, parts menu-exit, fade and cross-fade; 103 PASS, 0 FAIL or UNJUDGED).
  - Finished on my side: 4c9cfe232 on kit/t1696-presence-end, from the joint head 143e96265. All checks ran on arm64 with the software painter; the full run is the coordinator's build.
- 2026-12-26T16:02Z blocked: Finished; waits for the coordinator's build (the twenty-ninth or the thirtieth)
- 2026-12-26T16:07Z The coordinator has it in the twenty-ninth build's tree.
- 2026-12-26T16:56Z done

## Result

On main in 55420eff9. An entrance asks for no more frames once nothing new can be seen of it. Checked with and without blur on both processor types (kit 51975667918), and seen red without the repair.
