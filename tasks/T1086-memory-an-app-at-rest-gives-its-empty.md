---
id: T1086
title: Memory: an app at rest gives its empty JavaScript memory back
status: done
owner: t451-window-align
area: kit
created: 2026-12-23
updated: 2026-12-24T05:05Z
---

## Goal

An app of ours that has nothing to do holds much more JavaScript memory than its objects need. The Tasks app holds 55 MB for objects that take 18, since the engine gives memory back only at a collection, and an app at rest never asks for one (T421).

One collection once the app has been at rest for a while gives most of it back: Tasks from 108 to 66 MB, Files from 45 to 41.

It costs the app's JavaScript one stop of 9 to 19 ms, 54 at worst, while drawing goes on. The first change of screen afterwards takes about 2 ms longer.

## Done when

- [x] What our programs hold while they are left alone is measured over minutes on both architectures, and says whether a collection of ours at rest is worth having
- [x] How long the rest is comes from a trial: the figures for two or three lengths are on the page, with what the next change of screen costs
- [x] What an idle Tasks does by itself is less: it looks at every file once a minute, with the saving in processor time and memory measured on both architectures
- [x] The memory of Tasks, Files and the desktop's program before and after, on both architectures

## Log

- 2026-12-23T22:35Z started
- 2026-12-23T22:35Z Started, on kit/t1086-rest, from the joint tree (f7c7c3a09) with the memory page and its bench merged in.
  - The coordinator's points are the ground: what counts as rest, never while a key, a scroll or a drag may come next, one place in the code for this and for a kept app without a window (T541), lengths of 15, 30 and 60 s tried.
  - First question to settle: whether the bar's clock keeps the desktop's program from ever resting.
- 2026-12-23T22:37Z The desktop's program can rest: its bar wakes once a minute, for the clock and the battery together. With 15 or 30 s of rest it rests between two ticks, with 60 s never.
  - So that it does not collect after every tick, a second condition: from the second collection on, the memory must have grown by some 4 MB since the last one.
  - How rest is told: no event and no commit for the whole length, no unfinished work, next to no processor time on the app's thread; and from the backend, no key, press or scroll and nothing moving, a blinking caret left out.
  - Told to the coordinator, with the one new request this needs between the app's JavaScript and the backend.
- 2026-12-23T22:46Z First version on kit/t1086-rest (d06fdc357), pushed without a workflow run.
  - The rule: packages/react/src/release.ts, one place for a kept app's last close and for the rest; the request rest and its answer (protocol.rs, backend-rune's rest.rs, docs/protocol.md), which says only how long ago, never what was pressed.
  - Its unit test (packages/react/test/rest.test.mjs, 9 cases) passes on the Mac; with each part of the rule taken away in turn (nine faults) it fails each time. The types pass.
  - Not run yet: the check in a real window (test/rest.py: typing, moving, scrolling, dragging, a turning ring, a number drawn again and again, a thread that computes) and the bench for the length (tests/bench/rest.py). Both are in the first hosted job, with the core's list.
- 2026-12-23T23:00Z First hosted job (gh-51456480628, arm64): it compiles, the core's 8 interface tests and its others pass, and core.json has the new request and its answer.
  - In a real window the rest is judged and collected: still, typing, dragging, a number drawn again and again and a thread that computes came out as they should.
  - Three FAILs of the check were the check's own: it moved the pointer beside the window, not in it, which rightly held nothing. Repaired.
  - The FAILs of lifetime and launches come from the module, built without the checks' hooks. The second job (gh-51458843536) builds it with them, then runs the bench for 15, 30 and 60 s.
- 2026-12-23T23:27Z The second hosted job (gh-51458843536, arm64, the module with the checks' hooks):
  - `lifetime` and `launches` have no FAIL. Of the new check `rest`, still, typing, dragging, commits, computes and motion pass; moving, scrolling and "after the person" fail. The fault is the check's: its typing ended with the key held down, which repeats and is typing for ever. The first job had four such lines and not three, as I wrote.
  - The trial of the lengths said nothing yet: Tasks never came to rest, at 15, 30 or 60 s. What is known of why: its clock moves every 20 s, and it lists its folder and looks at every file in it every 2 s, twice, which is about 2.3 ms of work a second.
  - Pushed 08ec6163d: the key is let go; with `KIT_TRACE` an app says what ended a rest; the bench can stop an app's slow timers, so that three lengths can be compared; the memory bench can wait past a rest. The third job runs: the check, what keeps the bar, Files and Tasks from resting, then the lengths.
- 2026-12-24T00:04Z Third hosted job (gh-51463507145, arm64): the check `rest` passes whole, 14 lines, 51 s.
  - The lengths, one pair of Tasks windows each, the first change of the screen after the rest, collected against never collected, at the median: 15 s 34.2 against 31.4 ms (71 wakes), 30 s 34.7 against 32.5 (41), 60 s 35.0 against 31.9 (21). So it costs 2 to 3 ms, and how long the rest was makes no difference.
  - The later changes cost a little more too, each view the first time it is shown after the collection (0.5 to 5 ms); the six together 11 to 17 ms.
  - Each collection gives back 17 MB of JavaScript memory in windows in use.
  - Left alone for 100 s: the desktop's program is collected once after its start and not after its next minute's tick, as meant. Tasks was held by its folder's re-scan (09168f990 ends that; the coordinator took it, #8627). Files draws something every 2 s on that machine and never rests: what it is comes from the fourth job.
  - The fourth job runs on arm64 (gh-51469318931) and x86_64 (gh-51469343776): the parts it touches, Tasks' own tests, the memory of the three programs before and after, and on x86_64 the lengths.
- 2026-12-24T00:21Z Fourth job, arm64 (gh-51469318931): `rest` whole, `lifetime` and `launches` no FAIL (one and four lines not judged on that machine, as before), the 38 unit tests of Tasks' store and reports and of the rule pass.
  - Its own memory, two pools, median of three starts, never collected against as it ships: Tasks 115.3 to 76.7 MB, the desktop's program 97.0 to 93.6 MB. Tasks now comes to rest 15 s after its start.
  - Files stays at 46 to 47 MB, because it never rests there: it shows "Can't open this folder". It opens `~/user`, which a Rouge home has and the runner has not. It tries again every 2 s and draws each time.
  - So the Files figures of T421's page are of a window with an error in it. A further job (gh-51472183866) measures it over a home with files, and reads what it draws without one.
- 2026-12-24T00:40Z Files over a home that has its folder, never collected against as it ships: arm64 44.6 to 39.7 MB (gh-51472183866), x86_64 43.1 to 38.6 (gh-51473208068). It rests as it should.
  - Without the folder it told its window of the same error every 2 s and drew the sidebar's rows each time. Told to the apps coordinator, who had it repaired (T1134).
  - Tried together on a trial branch (gh-51474303687, arm64): nothing drawn for 22 s and one collection while the folder is missing; the folder made, its file is shown in one batch, 2 s later.
  - Still running: the x86_64 half of the fourth job (gh-51469343776).
- 2026-12-24T00:43Z Fourth job, x86_64 (gh-51469343776): `rest` whole, `lifetime` and `launches` no FAIL, the same five lines not judged as on arm64, 38 unit tests pass.
  - Its own memory, never collected against as it ships: Tasks 113.2 to 73.9 MB, the desktop's program 75.7 to 72.4.
  - The first change after a rest, collected against never: 15 s 37.5 against 35.7 ms, 30 s 38.9 against 36.0, 60 s 40.0 against 36.8. So 2 to 3 ms as on arm64, at any length. The Reports list pays more the first time it is shown again: about 5 ms on arm64, 8 to 9 on x86_64.
  - The length is 15 s (coordinator, #8722). All figures are on docs/records/app-memory.md, "The collection at rest, as built", with a line that T421's Files figures were read with no folder to show.
  - kit/t1086-rest is at db14f9659. One proof is still running (gh-51475667355, arm64): the check with the rule broken on purpose, to see it fail.
- 2026-12-24T00:43Z checked: An app with its window open and nothing to do gets one collection, and no second one until it has worked again
- 2026-12-24T00:43Z checked: How long the rest is comes from a trial: the figures for two or three lengths are on the page, with what the next change of screen costs
- 2026-12-24T00:43Z checked: The memory of Tasks, Files and the desktop's program before and after, on both architectures
- 2026-12-24T00:52Z checked: It never runs while the person types, scrolls or drags, nor while something moves in the window, and a check holds that
- 2026-12-24T00:52Z The check fails when the rule is broken (gh-51475667355, arm64), and passes whole again without the faults.
  - The backend forgetting the person and the motion: moving, scrolling and moves fail, as they should, and with them the two that wait for the collection after.
  - The app's thread's own work not counted: computes fails, as it should.
  - Typing and dragging still pass with either fault, because the events that reach the app hold them too; that half is covered by the unit test, which fails for each of nine faults.
  - Done from my side: kit/t1086-rest at db14f9659, for the seventh tree.
- 2026-12-24T01:00Z The coordinator asks me to carry it onto the seventh tree so far (kit/joint-g0, 9afc139f0; #8919), where an app has several windows: what counts as a use of the app is said again for any window, with a case in the check.
- 2026-12-24T01:04Z Carried onto the seventh tree (9afc139f0): kit/t1086-on-g at 7a59949e1, a merge of kit/t1086-rest. Types and 47 plain tests pass on the Mac; the first hosted job runs (gh-51478895128, arm64).
  - What counts as a use of the app now, with several windows: a key, a press, a move of the pointer, a scroll or a drag in any of its windows, something that moves in any of them, a menu open over any of them, and a change that the app draws in any of them. They have one JavaScript memory, so they rest together or not at all.
  - Closing a window changes nothing in this, the app's own first one included.
  - The rule needed no new code for it: the renderer keeps one last input for the thread that serves all windows, and every window's frames pass the same place.
  - New in the check `rest`, with an app of two windows: the pointer over the second one, and a key pressed there that nothing listens to, hold the rest; once after them. With the first window closed, a ring that turns in the second holds it; once after it.
  - One line of the tree itself: the shared interface list had not been written again for KIT_FONT_SCRIPTS (T251), so its test fails on 9afc139f0. It is written in this merge.
- 2026-12-24T01:10Z The first hosted job of the merge (gh-51478895128, arm64) stopped at the compile, in the tree's own popup_exit.rs and not in this work. The core's tests had passed before that, the interface's list with them.
  - The tree has the repair since (d198bcb43), and the list's missing name too. Both merged: kit/t1086-on-g at 4d54cedc9, second job gh-51479910313.
- 2026-12-24T01:32Z The merged head's job (gh-51479910313, arm64, 4d54cedc9) is read: everything passes but one line of the new window case, and the long reading showed a fault of the rule. Both are changed on kit/t1086-on-g, 9222fc79c, which also holds the seventh tree up to b0a37d6cf.
  - What counts as a use, with several windows: a key, a press, a scroll or a move of the pointer at any window of the app, a change drawn in any of them, a motion in any of them. One window in use keeps the whole app from being collected. The check does this with the second of two windows, and with the app's own window closed.
  - rest.windows.keys failed in the check, not in the app: nothing was collected while keys were pressed, but the check also asked that the backend's answer was what held it. A key is sent to the app whether or not anything listens, so the app never gets as far as asking. The check no longer asks that for keys.
  - The fault: Tasks, left alone, was collected again at 55 s and at 75 s, after nearly every redraw of its times (every 20 s). Each redraw grows its heap's pages by some 5 MB and the limit was 4 MB.
  - Now an app that worked with nobody at its windows since the last collection is collected again only once it has added 16 MB; 4 MB stays where somebody was there. The unit test fails with that limit taken out.
  - 205 plain tests and the types pass. The jobs on 9222fc79c run: gh-51483300067 (arm64), gh-51483323105 (x86_64), with Tasks left alone for five minutes, which is what has to show that the repeats are gone.
- 2026-12-24T01:40Z The coordinator accepts 16 MB where nobody was at the windows, and wants to read how often Tasks is collected then, and the highest and lowest memory in between, beside Tasks without the change.
  - The two jobs that run read the memory once, at the end, so they cannot say the highest and lowest. kit/tests/bench/rest.py gets --alone: two copies of Tasks side by side with their own timers, one never collected, both read every second.
  - It runs for ten minutes in jobs of its own: gh-51484442075 (arm64), gh-51484469931 (x86_64), on the same head, 9222fc79c, with the bench sent in the job. It is committed with the page's figures.
  - If the highest is not clearly under the copy that is never collected, the page says that the rule gives such an app nothing.
- 2026-12-24T01:50Z gh-51483300067 (arm64, 9222fc79c) is read. rest passes whole, the keys in the second window included; lifetime, several-windows and launches have no FAIL, six lines UNJUDGED as on every hosted runner; 48 plain tests pass.
  - Correction: each redraw of Tasks does not grow its heap by 5 MB, as I wrote. After the collection it grew by 4 MB in three redraws, then by about 0.3 MB each, to 7.6 MB after fourteen.
  - So with the 16 MB limit Tasks was collected once in five minutes, at 15 s, and held 67.3 MB of its own at the end.
  - The job is red because the memory bench stopped at Files. Most likely since T891 Files does not start without a data folder of its own, and the bench gave it none. The error itself was filtered out of the output, so the next run has to confirm it. The bench gives Files a folder now, not pushed yet.
- 2026-12-24T01:52Z gh-51483323105 (x86_64, 9222fc79c) is read, and says the same as arm64: rest passes whole; lifetime, several-windows and launches have no FAIL, the same six lines UNJUDGED; 48 plain tests pass.
  - Tasks alone for five minutes: collected once, at 15 s, its heap grown by 5.5 to 7 MB afterwards, 64.3 MB of its own at the end.
  - Red at the same last step, the memory bench at Files.
- 2026-12-24T02:01Z The ten minutes are read (gh-51484442075 arm64, gh-51484469931 x86_64), and they change what this task may claim.
  - Tasks started and left alone, with its own clock:
  - Collected at rest, at 13 s of the reading: from 101 MB of its own to 55. Not again in ten minutes. Median 63.1 MB (arm64) and 61.6 (x86_64), highest after that 71.9 and 69.7.
  - Never collected by us: V8 did the same by itself at 28 s, from 106 MB to 61. Median 66.4 and 64.7 MB, as large as the other copy at the end.
  - So for such a start the rule gives 45 MB back some 15 s earlier, then about 3 MB. The page's 38.6 and 39.3 MB for Tasks were read at 24 s, just before V8 would have done it: true at that second, and misleading.
  - What still stands, from the earlier jobs: Tasks used every 15, 30 or 60 s with its clock stopped held 18 to 29 MB more at the median where it was never collected (one early trial, gh-51458843536, collected nothing and does not count).
  - Not known yet: Tasks used and then left alone with its clock, and Files and the desktop's program over minutes. gh-51487566592 (arm64) and gh-51487581527 (x86_64) measure those on 67bc6786a, with limits of 4 and 8 MB beside 16. The page is written anew from them.
- 2026-12-24T02:36Z gh-51487566592 (arm64, 67bc6786a) is read: programs used, then left alone as they ship. Their own MB, at the median.
  - Tasks, used, then alone with its clock, from the second minute to the fifth:
  - as built, collected at rest (16 MB): 82 to 89 after the first use, 88 to 92 after the second.
  - never collected by us: 81 to 91, and 86 to 91. V8 collects by itself 19 to 27 s after the use. There is no gain.
  - with a limit of 4 MB: 76 to 81, and 84 to 85, some 5 MB less, for a collection every 20 to 40 s for as long as the app is open. With 8 MB: 79 to 86, and 86 to 90.
  - Files, started and not used much: 36.2 against 39.4, 3 MB less for all of its minutes.
  - The desktop's program: 102 to 125 as built, 93 to 96 never collected, in two runs one after the other. It moves by steps of 22 MB that are not JavaScript memory, so this says nothing for the rule or against it.
  - By the coordinator's test (clearly less, for minutes, in real use with its clock running) Tasks fails. x86_64 runs still. One case is open: an app that was used and has no clock.
- 2026-12-24T02:39Z gh-51487581527 (x86_64, 67bc6786a) is read and agrees with arm64.
  - Tasks, used, then alone with its clock, from the second minute to the fifth, own MB at the median:
  - as built: 78 to 86 after the first use, 86 to 88 after the second. Never collected by us: 81 to 90, and 89 to 92. That is 2 to 4 MB.
  - with a limit of 4 MB: 77 to 81, and 79 to 80, so 4 to 12 MB less than never, for a collection about every 20 to 40 s.
  - Files: 34.6 against 37.3, 3 MB less for all of its minutes. V8 collected it by itself between 30 and 60 s.
  - The desktop's program: about 3 MB at 14 s, and V8 gives the same 3 MB back by itself some 15 s later. The two runs lie 15 MB apart from their start on, before any collection, so that gap is not the rule's.
  - So Tasks fails the coordinator's test on both architectures.
  - Last question, before the rule is left out: an app that was used and then has nothing to do at all. Files, now used by the bench, and Tasks with its clock stopped, ten minutes each: gh-51493294757 (arm64), gh-51493312396 (x86_64), on 5a96e5f71. The product's code is the same as at 9222fc79c.
- 2026-12-24T02:55Z gh-51493294757 (arm64) and gh-51493312396 (x86_64), on 5a96e5f71, are read: Tasks with its clock stopped, used twice, five minutes alone after each. One copy of each kind, so a few MB between them can be chance.
  - V8 collects by itself here too, 24 s after the first use and 117 s after the second. An app that is quite still is not left with its empty memory, as the code's comment says.
  - Own MB, collected at rest against never collected by us:
  - arm64: 77 to 81 against 80 to 82 after the first use; 77 to 80 against 93 to 95 after the second until V8 collected, then 80 to 81 against 80 to 82.
  - x86_64: 68 to 72 against 78 to 80 after the first use; 68 to 70 against 87 to 88 after the second until V8 collected, then 71 against 74 to 75.
  - So the gain is 15 to 18 MB for up to a minute and a half after a use, and afterwards between nothing and 10 MB.
  - The Files half failed in the bench: a table's row refuses the inspector's press. The bench now uses the pointer. Files is measured again on 1f6a4df2c: gh-51495661003 (arm64), gh-51495676286 (x86_64). It is the last measurement; the decision follows from it.
- 2026-12-24T03:16Z Files used is read (gh-51495661003 arm64, gh-51495676286 x86_64, on 1f6a4df2c), and the rule is left out, by the coordinator's test.
  - Correction: I wrote that Files holds 3 MB less for all its minutes. Most of that gap was there before anything was collected; two copies of one program start up to 10 MB apart. Judged against their own start:
  - Tasks, used, with its clock: 0 to 4 MB apart in the fifth minute, no more than at the start.
  - Files: no gain after its first use; 3 to 4 MB after its second, where V8 had not collected within five minutes.
  - The gap of up to 10 MB in Tasks with its clock stopped (x86_64) was there from the start too.
  - What stays is on kit/t1086-finding, 4ae53160f, made from the seventh tree's 5064ce351:
  - docs/records/app-memory.md, corrected: it said to build this collection first, from readings 6 s after the start. It now says what programs hold over minutes, and why the rule was left out.
  - tests/bench/alone.py, which reads programs for minutes; memory.py starts Files again (T891).
  - Tasks looks at every file once a minute instead of every 2 s. New in it: once more 2 s after a watch begins. macOS often misses a change made in that moment (12 of 45 tries three at a time, 10 of 45 with the tree's own code), and once a minute would have left it unseen for that long. 0 of 45 now.
  - The rule's own code stays on kit/t1086-on-g, 1f6a4df2c, not merged.
  - Types and the 55 tests of Tasks pass. Its check runs: gh-51498901127 (arm64), gh-51498914200 (x86_64). It also measures what the minute saves in processor time, since its first reason went with the rule.
- 2026-12-24T03:33Z gh-51498901127 (arm64, 4ae53160f) is read: 19 tests of the folder's watch pass on Linux, alone.py and memory.py both work, Files included (so T891 was the cause of the earlier stop).
  - Tasks looking at every file once a minute, beside a copy that looks each 2 s, as the tree has it now:
  - processor time while alone: 410 ms in 120 s against 930.
  - own memory in the fifth minute: 96 MB against 123 after the first use, 98 against 148 after the second. The copies were 9 MB apart at the start.
  - So this change is worth taking by itself. x86_64 (gh-51498914200) runs still.
  - The page says that Tasks holds 60 to 90 MB after the first half minute. Here it held 83 to 104, so the page's range is corrected once x86_64 is read.
- 2026-12-24T03:35Z unchecked: An app with its window open and nothing to do gets one collection, and no second one until it has worked again
- 2026-12-24T03:35Z unchecked: It never runs while the person types, scrolls or drags, nor while something moves in the window, and a check holds that
- 2026-12-24T03:35Z Finished on my side: kit/t1086-finding at 24063e564 is ready for the seventh tree. It is made from 5064ce351, the tree's head now, and merges without a conflict.
  - The collection at rest is left out, so I took the ticks off the first and the third item under Done when: they were true of a branch that does not land. How the task closes is the coordinator's word.
  - Checked on 4ae53160f, on both architectures (gh-51498901127 arm64, gh-51498914200 x86_64): the 19 tests of the folder's watch, both benches, Files in the older one included. The three commits after it change the page only. On the Mac: types, and the 55 tests of Tasks.
  - Not run: the full run, which is the tree's.
  - Tasks looking at its files once a minute instead of every 2 s, x86_64:
  - 400 ms of processor time in 120 s alone against 640.
  - In the fifth minute 92 MB of its own against 116 after the first use, 95 against 152 after the second; 10 MB of that was there at the start.
  - Both architectures: the copy that looks every 2 s gave some 70 MB back at once, 274 and 294 s after the second use. So the gain is shown for five minutes and no longer.
  - The page also says now that T421's Files figures are of a window that showed an error, which stood only in this log.
- 2026-12-24T03:40Z reworded item 1 of 'Done when'; it was: An app with its window open and nothing to do gets one collection, and no second one until it has worked again
- 2026-12-24T03:40Z reworded item 3 of 'Done when'; it was: It never runs while the person types, scrolls or drags, nor while something moves in the window, and a check holds that
- 2026-12-24T03:40Z Taken by the coordinator into the seventh tree (98fa85581, the spec's line in 373ed10af). The coordinator rewords items 1 and 3 to what was found and closes the task when the tree lands. No work is under way here; the rule's three branches stay as trials.
- 2026-12-24T04:20Z blocked: waits for the seventh tree's landing
- 2026-12-24T05:05Z checked: What our programs hold while they are left alone is measured over minutes on both architectures, and says whether a collection of ours at rest is worth having
- 2026-12-24T05:05Z checked: What an idle Tasks does by itself is less: it looks at every file once a minute, with the saving in processor time and memory measured on both architectures
- 2026-12-24T05:05Z done

## Result

On main in 9de383658: an app left alone gives its memory back without help of ours, so no rule was added. What the Tasks app did by itself was the cost: it looks at every file once a minute now, less than half the processor time and about a third less memory at rest; kit run 51506102329 and desktop run 51506106486, read job by job (Linux on both processors, macOS).
