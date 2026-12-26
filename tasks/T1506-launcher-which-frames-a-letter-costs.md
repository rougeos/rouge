---
id: T1506
title: Launcher: which frames a letter costs
status: done
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-25T07:51Z
parent: T972
---

## Goal

A letter typed in the launcher changes what is on the screen in as few frames as it can.

The newest reading of the launcher on a real machine looks as if a letter whose results change costs three frames, not two. That is worked out from the times; nobody has seen it.

A repair of the renderer that is about to land (T1492) takes away one frame that panels drew twice, so the measuring starts after it: one job on a hosted runner that names what each frame changes.

From the same reading, to be looked at with it: the panel answers its key a little later than in the image before. It is far below one refresh of the screen, and nobody would see it, but it is not known why.

## Done when

- [x] Named by a run: which part of the panel each frame after a letter changes, with the renderer's pin of T1492
- [x] A frame that is not needed is gone, or it is written down why it stays
- [x] The same for the time from the key to the panel: whether the desktop's own changes made it longer between the two images

## Log

- 2026-12-24T23:12Z assigned: t1506-letter-frames
- 2026-12-24T23:12Z started
- 2026-12-24T23:16Z Measuring job started on a hosted arm64 runner (gh-51684779133): frames after each letter and Backspace, and key to panel, this build and 443b9a1d7
- 2026-12-25T00:43Z Found: a letter whose results change costs 2 frames for the letter and list, plus a third with identical pixels when rows with icons are new or move (image elements' layout callback makes the renderer build again). Without pictures: 2 frames. Trial of the repair running in a job (gh-51695992574), nothing of the product changed.
- 2026-12-25T00:58Z Step 1 done, list sent to kit-coordinator. A letter costs: field frame (~20 ms), list frame (~40 ms), and a third frame with identical pixels, delivering the layout report of image elements; without that callback for ready pixels every case is 2 frames (trial, gh-51697176422). Key to panel: no difference from 443b9a1d7 under the headless compositor. Waiting for the coordinator's answer before changing the product.
- 2026-12-25T02:38Z blocked: Waiting for kit-coordinator's answer to the list of step 1 (sent as agentcom message 10144): whether to repair the third frame as proposed, and whether holding a frame for the app's answer is wanted.
- 2026-12-25T05:16Z started
- 2026-12-25T05:18Z Step 2: repair on kit/t1506-letter-frames at b9c7a0257 (no layout callback for ready pixels fitted to their box; no false 'no size of its own' for a picture sized by insets; checks in launcher.py and presented.py). The one 3-frame key in 368 was the menu bar's clock: the panel committed twice in all 38 of that case. Check job gh-51730835900 (green, then today's behaviour put back) and the whole kit run started.
- 2026-12-25T05:56Z Kit run 51732300886 failed in one thing: the typecheck of the presented check's test app (fixed, 20a2bbc46, with the launcher page's figures). The whole run is started again.
- 2026-12-25T06:35Z Ready to land: kit/t1506-letter-frames at 20a2bbc46. Whole kit run 51735513087 passed on arm64, x86_64 and macOS (6141 and 6056 PASS lines, 0 FAIL). Report sent to kit-coordinator.
- 2026-12-25T06:35Z assigned: kit-coordinator
- 2026-12-25T06:35Z Accepted by the coordinator at 20a2bbc46: read whole, and run 51735513087 read job by job (green on both processor types and on macOS; the new lines pass on each).
  - One change at the landing: the check allows one frame a letter too. Fewer is no fault.
  - It goes into the next joint build.
- 2026-12-25T07:51Z checked: Named by a run: which part of the panel each frame after a letter changes, with the renderer's pin of T1492
- 2026-12-25T07:51Z checked: A frame that is not needed is gone, or it is written down why it stays
- 2026-12-25T07:51Z checked: The same for the time from the key to the panel: whether the desktop's own changes made it longer between the two images
- 2026-12-25T07:51Z done

## Result

On main in 813692c7b: a letter in the launcher costs two frames, the field's and the list's. A third, with the same pixels, came of asking where a picture was laid out that needs no answer; kit run 51744978387 and desktop run 51740838218, read job by job.
In the test setup the first letter's results come after about 50 ms, before after about 70. The page's targets are not met yet: the results come with the third refresh.
From the key to the panel there was no difference from the image before, read under the headless compositor. Not shown: a real screen and a graphics card.
