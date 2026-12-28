---
id: T1567
title: Compositor: what a frame costs without any blur, and what of it need not be drawn
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-25
updated: 2026-12-26T14:51Z
parent: T1566
---

## Goal

A frame without any blur already takes a large part of the time there is at 120 pictures a second, by the one figure we have. That figure holds our work on the processor, the card's work and any wait together, so nobody knows which part it is.

Six scenes to look at: the desktop at rest with something small moving; a window dragged; a list scrolled in a large window; a video in a window; a window or a video over the whole screen; and all of it at the size of a 5K screen.

To find out for each: what is drawn, how much of it lies under something opaque, how large the changed area is, and whether the card could show the app's picture itself with nothing drawn by us.

First the reading and the list, no change to what is drawn.

## Done when

- [x] For each of six scenes the pixels a frame writes and reads are counted, by what draws them, and how many of them nobody sees
- [ ] The processor's part of a frame is read by its steps, on both real machines
- [ ] For each scene it is known whether the card shows an app's picture directly, and if not, the reason the library gives
- [x] A ranked list of what to cut on a page, with what each saves, accepted by the coordinator
- [ ] What is accepted is built, one change at a time, each with its reading before and after and pictures that do not differ

## Log

- 2026-12-25T22:43Z assigned: t1567-base-frame
- 2026-12-25T22:43Z started
- 2026-12-25T22:43Z Branch kit/t1567-base-frame from origin/main b7b9d52fb. Reading the compositor's render path and earlier readings.
- 2026-12-25T22:44Z Read the render path, the output's set-up and the library's DrmCompositor at our pin. Plan sent to kit-coordinator; no code yet, waiting for the answer.
- 2026-12-25T22:50Z Built frame_cost (control command), test/frame-cost.py and a check step; pushed ae9297060 on kit/t1567-base-frame. Hosted job gh-51859987919 runs: build, the step with five faults, the six scenes.
- 2026-12-25T23:08Z Page desktop/compositor/docs/proposals/frame-cost.md written (counts, causes, ranked cuts). Head c1f3eeb98.
  - The check step: 12 pass, 0 fail, and all five faults seen red (hosted job gh-51860773472).
  - Whole desktop run of the branch started; to be read job by job.
- 2026-12-25T23:28Z Whole desktop run 51862020284 (c1f3eeb98): six compositor parts green, part 1 red on both architectures.
  - The cause was mine: the new step used the scratch folder of scale_cost. Fixed.
  - Added two scenes with our material, a shorter report, and merged main (T985 part 1); head aff108ace, being built in hosted job gh-51864324678.
  - By the coordinator's word no whole run of my own after the merge: it takes the head into one joint tree.
- 2026-12-25T23:35Z Hosted job gh-51864324678 on the merged head: clippy clean, unit test passed, steps scale_cost and frame_cost 12 pass 0 fail, 18 scenes headless and 8 against a running (headless) compositor.
  - Page updated with the material scenes. Handed to the coordinator for its joint tree.
- 2026-12-25T23:37Z Step 1 read whole and accepted, with five small corrections (two doc comments, a map that grew, three lines of text). The counts, on hosted runners, of test windows: opaque windows cost up to 1.15 times the pixels that changed, a dragged window with our material 1.5 times at 2560x1600 and 1.3 at 5K. Next: a plan for showing an app that covers the screen from its own picture. The commands for the real machines go out from the joint tree, with T1563's and T1568's.
- 2026-12-25T23:43Z The coordinator's five fixes made: head 4e2165494, hosted job gh-51865315766 green (step 12 pass, 0 fail).
  - Step 2 plan sent to the coordinator; no code until it answers.
- 2026-12-25T23:43Z Step 1's head 4e2165494 accepted; it is in the joint tree. Plan for step 2 accepted: an app that covers the screen is told what the screen itself takes, and its picture is then shown as it is; whatever lies over it is composed as today, the lock's cover above all. A trial on a virtual card comes first, two jobs at the most. Nothing new is told to apps before both outside readers have read it.
- 2026-12-25T23:43Z Step 2 (an app over the whole screen shown from its own picture) started on branch kit/t1567-scanout: reading first, then at most two trial jobs on a virtual card.
- 2026-12-25T23:51Z Trial on a virtual card (hosted jobs gh-51866139790, gh-51866520895): our compositor runs there with a plane for the pointer and spare planes.
  - An app's full-screen picture was composed, not shown directly: the library refused it because its layout differs from ours.
  - Sent to the coordinator with a proposal and a request for one more job.
- 2026-12-25T23:54Z Third and last trial job (gh-51867185075) started, by the coordinator's word: the advice behind its switch, the app's buffer followed on the card's planes under a notification and the lock.
  - Found by reading: the library also never shows an app's picture whose device it was not told, which no app tells; with the switch on we now set it.
- 2026-12-26T00:08Z On the virtual card a full-screen app's own buffer is on the screen's plane with the switch on (gh-51867966385), never with it off.
  - Under the lock's cover never; with a notification over it 6 of 145 samples still had it, order not kept, so not judged.
  - Reported to the coordinator with what a lasting check would cost.
- 2026-12-26T00:09Z Coordinator's yes to the lasting check, with six terms (order of frames, the flag, formats, a provoked refusal, a run without the device told). Started on kit/t1567-scanout after merging kit/joint-u.
- 2026-12-26T00:13Z Lasting check written and pushed (c0bc37f34, [skip ci]): job scanout in desktop.yml (arm64, no container), test/scanout-check.py, feature scanout-check; format gate, layout compare, advice kept under another window, refusal count in frame_cost. Hosted build gh-51869279448 running.
- 2026-12-26T00:21Z a748b512b6 builds and passes clippy with and without the check's feature (gh-51869530955). Whole desktop run 51870097538 started by hand, the new scanout job in it.
- 2026-12-26T00:35Z The lasting check is green in a box on a virtual card: gh-51871216506, 33 PASS, 0 FAIL, its fault seen red. The job's first run in desktop.yml (51870097538) was red because the check's build gave the app no card node; repaired. Page lines written. A new desktop run follows.
- 2026-12-26T00:37Z checked: For each of six scenes the pixels a frame writes and reads are counted, by what draws them, and how many of them nobody sees
- 2026-12-26T00:37Z checked: A ranked list of what to cut on a page, with what each saves, accepted by the coordinator
- 2026-12-26T00:37Z On main in 1f7469a97: `frame_cost` and the page with the counts and the ranked cuts; kit run 51867236382 and desktop run 51867239540, read job by job.
  - At work: the first cut, an app over the whole screen shown from its own picture, behind a switch that is off.
- 2026-12-26T00:37Z The first cut, an app over the whole screen shown from its own picture, passes its own check on a virtual card: 33 of 33 (gh-51871216506).
  - With a notification, a menu, a second window or the lock's cover over it, no frame was the app's picture, from the first one that holds the thing over it.
  - A deliberate fault and a refused commit are both seen; with the switch off nothing changes.
  - Still to come: the whole desktop run on its last head, the system area's reading of the workflow, and both outside readers. It stays off until then.
- 2026-12-26T00:38Z First desktop run 51870097538 (a748b512b6): the four arm64 parts, portal and touchpad green, scanout red (repaired since). Whole run 51872047687 started on 3668ae09b. os-coordinator asked to read the new job (message 10508).
- 2026-12-26T00:39Z os-coordinator read the scanout job at 3668ae09b and finds it fine for main (message 10509); it did not judge scanout.rs. Its condition: the feature scanout-check is never a default nor turned on by another feature; ask again if the job ever needs a secret, a write token, a cache or a privileged container.
- 2026-12-26T00:45Z scanout job green on the real workflow (33 PASS, 0 FAIL, run 51872047687, parts still running). Coordinator accepted the branch with fixes (10510): done in d1816b493 with kit/joint-v merged; building (gh-51872834143). The switch stays off until T1573 is on main.
- 2026-12-26T00:56Z Run 51872047687 green (arm64 parts 1596, 1588, 1814, 1622 PASS, 0 FAIL; scanout 33/0). Whole run on the merged head d1816b493 started: 51874001883.
- 2026-12-26T01:00Z The merged head d1816b493 is read whole, and by one outside reader. Its points are judged and with the agent: the way is to be open only for the window that was told of it and is in front at that moment, a window refused once is composed from then on, and the check refuses for real. It stays off.
- 2026-12-26T01:07Z Points of an outside reading, taken (4c1dd8708 and a page line): the app's way open for one window alone, a refused window composed for life, the check's refusal hands nothing over, no zero-copy told. Check in the box gh-51874682309: 40 PASS, 0 FAIL, both faults seen red. Waiting for run 51874001883 to end before the whole run on the new head.
- 2026-12-26T01:13Z 51874001883 green (parts 6620 PASS, 0 FAIL; scanout 33/0). Whole run on the new head e7cc70ea1 started: 51875964419; coordinator told.
- 2026-12-26T01:15Z Accepted at e7cc70ea1 and in the next joint tree (kit/joint-v), switched off.
  - Desktop run 51874001883: 6,620 checks and 0 failed on arm64, and 34 of 34 on the virtual card. The new head's own check: 40 of 40 (gh-51874682309), both faults seen.
  - One check was never seen red: that the app is told nothing when the advice is made anew. It stays as a guard.
  - It is switched on only after T1573 is on main, a second reading of the code, and a try on a real card.
- 2026-12-26T01:32Z 51875964419 on e7cc70ea1: compositor parts 6620 PASS, 0 FAIL, scanout 40/0; portal(arm64) red on two file-dialog checks in code this branch does not touch (not rerun, cause not proven). Coordinator told. Branch accepted at e7cc70ea1; nothing more from me.
- 2026-12-26T02:18Z On main in 8a510373f, switched off: an app over the whole screen shown from its own picture, with its own job in the desktop's run on a virtual card; kit run 51878237684 and desktop run 51878240395, read job by job.
  - It is switched on only after T1573, the second outside reading and a try on a real card.
- 2026-12-26T03:58Z t1567-base-frame's part has ended: step 2's cut 1 was accepted at e7cc70ea1 and, by kit-coordinator, is on main with the joint tree (446f31226). The quiet is that, not a stall. The task's next step is the coordinator's.
- 2026-12-26T03:58Z assigned: kit-coordinator
- 2026-12-26T03:58Z The agent's part is done, and the task is with the coordinator. It stays switched off until three things are true:
  - an app's picture is shown only once it is finished (T1573), which is in the next build;
  - the second outside reading is done, which can start on the 26th;
  - it has run on a real card.
- 2026-12-26T14:38Z The second outside reading has begun, on the code as it is on main today. The first condition is met: an app's picture is shown only once it is finished (T1573, on main).
- 2026-12-26T14:51Z The second outside reading is done and judged, each point against our source and the library's. Nothing in it shows a wrong picture on the screen, and the switch stays off.
  - Before it can be on:
  - the points of both readings that are left are settled (the coordinator has them);
  - it runs on a real card, a refused picture included.
