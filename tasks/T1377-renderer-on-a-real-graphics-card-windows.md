---
id: T1377
title: Renderer: on a real graphics card, what is asked for reaches the screen within one refresh
status: done
owner: t258-painter
area: kit
created: 2026-12-24
updated: 2026-12-24T20:02Z
parent: T820
---

## Goal

The first reading of our windows' frames on a computer with a real graphics card says that a frame reaches the screen later than it could, with the processor nearly at rest, and later still beside a second window that moves in the same app.

It looks like waiting in turn, and not like too much work.

What that reading does not say is how often a window draws that moves by itself, as in a scroll or a menu. That can be every refresh all the same. So the first thing is a reading of both, apart.

Then the cause, shown by a reading and not by a guess, and the repair where the cause is: in the renderer, in the framework or in the compositor.

The readings of that computer stay out of this page and of every tracked file.

## Done when

- [x] The cause is shown: with it taken away the same reading changes, and with it put back it returns
- [x] On the computer that showed it, one, two and three windows of one app that move by themselves draw at each refresh, and what a press asks for is on the screen within one refresh more than the least that the compositor allows
- [x] A check holds it without that computer, or the page says why none can
- [x] What a second graphics driver does is known, on the laptop

## Log

- 2026-12-24T09:55Z Begun. First a correction of what is known: the reading that opened this task had the first window wait for each frame to be on the screen before it asked for the next, so it gave the time from asking to the screen, not how often a moving window draws.
  - Next is a pack that reads the two apart, for one, two and three windows, in one run of about two minutes; tried on a hosted runner under our compositor first.
- 2026-12-24T09:55Z reworded the title; it was: Renderer: on a real graphics card, windows that move draw once each refresh
- 2026-12-24T09:55Z reworded the goal; it was:
  - The first reading of our windows' frames on a computer with a real graphics card says that an app's window moves at only a part of the screen's refresh rate, with the processor nearly at rest. A second window that moves in the same app slows both.
  - It looks like waiting in turn, and not like too much work. Everything that moves in our apps is less smooth than the screen allows for as long as this stands: scrolling, menus, windows' own motion.
  - First the cause, shown by a reading and not by a guess. Then the repair where the cause is: in the renderer, in the framework or in the compositor.
  - The readings of that computer stay out of this page and of every tracked file.
- 2026-12-24T09:55Z reworded item 2 of 'Done when'; it was: On the computer that showed it, one moving window draws once each refresh, and so do two and three of one app
- 2026-12-24T09:55Z reworded item 4 of 'Done when'; it was: What a second graphics driver does is known, on the laptop, and what a press takes to its picture is no longer than before
- 2026-12-24T10:05Z The goal's first paragraph now says without a figure what the reading showed, as agreed with the OS coordinator.
- 2026-12-24T10:19Z The bench of the pace (kit/tests/bench/frame_pace.*, on kit/t1377-pace) ran whole on a hosted runner, on the card's path over a software driver, and its pack is with the OS coordinator for the test PC.
  - Windows that move draw at every refresh there, one, two and three of them, in every present mode. Whether they do on a real card is not known yet: the old bench did not measure it.
  - A window asked for one frame after the other needs two refreshes on the card's path and one with the processor's painter, so this half is seen without the test PC. The frame log says why: the renderer draws the same pixels once more after each frame somebody waits on (deliver_window_after_presented), and that frame takes the next refresh.
  - Next: a patch for it, the same reading with it and without it, and a check.
- 2026-12-24T10:21Z The second of the two refreshes is found, in the renderer: a frame that somebody waits on never counts as the one the window rests on, so the same picture is drawn once more. A patch and a check follow. The third refresh beside a moving window, and whether moving windows miss refreshes on a real card, wait for the reading there.
- 2026-12-24T10:25Z On the real card, windows that move draw at every refresh: one, two and three of one app, in every present mode. So the task's title is not so. What the old bench read is the time from asking to the screen.
  - What is late there, as on the hosted runner: a change made as the word comes that the one before is on the screen. It takes one refresh more on the card's path than with the processor's painter.
  - The cause, by reading: in the renderer, the place that was to arm the quiet check after that word only asks whether it is armed, so the same picture is drawn and presented once more. The patch is one line (kit/patches/rune/proposed/after-presented-quiet.patch on kit/t1377-pace).
  - Going now: hosted job gh-51565253894, both modules, the new check 'presented' and the bench with and without the patch.
- 2026-12-24T10:26Z On a real graphics card, windows that move draw at every refresh, one, two and three of them in one app. What is late there is a change made as the word comes that a picture is on the screen.
  - The cause is one line in the renderer: it asks whether the quiet check is armed where it was to arm it, so the same picture is drawn once more. A patch and a check that holds it are being tried, with and without the patch.
  - What stays after that is in the compositor's own timing: T1390.
- 2026-12-24T18:05Z The hosted job of this morning, read. The patch does what it should on a software driver.
  - A change made as the word comes that the one before is on the screen is shown every 16.7 ms with it and every 33.4 ms without, also beside a window that moves. Thirty such changes are 30 frames with it and 60 without.
  - The job said 'failed' for two faults of the check, not of the patch:
  - it read the window's color in the middle of the screen, where the pointer's arrow is, which is black
  - it counted the frames the app made. The processor's painter makes the second one too and hands nothing over, so it loses no refresh. The check now counts what the desktop drew.
  - main is merged into the branch, and the job goes again on x86_64. The laptop's pack is made, and its two minutes are asked for.
- 2026-12-24T18:08Z The laptop has answered, with the renderer as it is and with the patch in one run. It is the same there, on a second graphics driver.
  - Windows that move draw at every refresh, one, two and three of them, in every present mode, with the patch and without it.
  - A change made as the word comes that the one before is on the screen comes one refresh sooner with the patch, alone and beside a window that moves. With the runs before and after it, which are without the patch, it is as late as before.
  - What is left beside a moving window is the compositor's own timing, as on the test PC: T1390.
  - Its figures stay out of this page.
- 2026-12-24T18:08Z checked: The cause is shown: with it taken away the same reading changes, and with it put back it returns
- 2026-12-24T18:08Z checked: What a second graphics driver does is known, on the laptop
- 2026-12-24T18:27Z The x86_64 job, read (gh-51640384962). The check holds on the window with the patch, on both painters, and fails without it on the card's path only, as it should.
  - A change made meanwhile that nobody asks about is drawn, at twelve distances around the word.
  - One line of it, the color of a shell surface, read the desktop's background: the test page had no height there. Mended; the check alone goes again on arm64 (gh-51643726538).
  - The patch is reported as ready for the renderer's next pin. The check fails until the pin has it, so the branch lands with that pin or after it.
  - The test PC's pack is made, and its minute is asked for: item 2 waits for that.
- 2026-12-24T18:31Z The patch goes into the renderer's next pin, and the branch lands with it (the coordinator). The check's part moves to shard 1, the shortest of main's newest run. Left: the check's own job on arm64, and the test PC's reading.
- 2026-12-24T18:36Z The test PC has answered, with the renderer as it is and with the patch in one run.
  - One, two and three windows that move draw at every refresh, with the patch and without it.
  - A change made as the word comes that the one before is on the screen comes one refresh sooner with the patch, alone and beside a window that moves. That is as soon as with the processor's painter.
  - In a window that moves by itself such a change is as late as before, on both painters. The patch does nothing for that case; it is in the handover of T1390.
  - No press was made in this run. The change made as the word comes stands in for one, so item 2 is left for the coordinator to judge.
  - Its figures stay out of this page.
- 2026-12-24T18:40Z The arm64 job, read (gh-51643726538): the window's lines hold with the patch on both painters, and only the card's path fails without it.
  - A correction: the shell surface's color line was not mended by a height. The check's strip was never a shell surface, as only a program that the compositor starts gets one. All its lines so far say nothing about shell surfaces, the passing ones too.
  - It is now started by the compositor, on main with today's pin merged in (28e592de5). The job is gh-51645795027.
- 2026-12-24T18:41Z Kit coordinator: item 2 accepted on the test PC's and the laptop's runs. The renderer's repair does the same for a change made as the word of a shown picture comes as for one made after a press: both wait for the same next picture, and both machines show it one refresh sooner. No press was made in those runs.
- 2026-12-24T18:58Z Job gh-51645795027 read (kit/t1377-pace at 28e592de5, arm64, software driver).
  - Windows: every line holds with the patch. Without it, asked and chain fail on the card's path only.
  - Shell surface, now a real one: still and meanwhile hold. Asked and chain fail on both painters, with the patch and without it: 60 frames for 30 changes, 33.4 ms apart.
  - So shell surfaces have the fault too, from another cause, and this patch does not cure it. Earlier I said, from reading the code, that they never had it: that was wrong. It is T1492 now.
  - The check judges the windows, and only reports the shell surface's two counts until T1492 is done. Head 37be61c53, being run with the patch in gh-51648459539.
- 2026-12-24T19:06Z Job gh-51648459539 read: the check passes on the head to land, 37be61c53, with the patch (arm64, software driver).
  - Windows, both painters: one frame for each one asked for, 30 frames for 30 changes, 16.7 ms apart; nothing drawn at rest; a change made meanwhile is drawn.
  - Shell surface: still and meanwhile pass. Its two counts are reported and not judged: 60 frames for 30 changes (T1492).
  - The branch lands with pin-2026-12-24m, not before it: without the patch the check fails.
  - Not run: the patch on macOS, where it also changes windows drawn on the card.
- 2026-12-24T19:06Z checked: A check holds it without that computer, or the page says why none can
- 2026-12-24T19:11Z Kit coordinator: gh-51648459539 read by its agent: 30 frames for 30 changes in windows of both painters, 16.7 ms apart; a change made meanwhile is drawn. Item 2 is accepted. The branch is in the thirteenth's tree, with the pin that has the patch. Still to read there: macOS, where the patch changes windows drawn on the card (os.mac.present.*). A shell surface's part goes on in T1492.
- 2026-12-24T19:11Z checked: On the computer that showed it, one, two and three windows of one app that move by themselves draw at each refresh, and what a press asks for is on the screen within one refresh more than the least that the compositor allows
- 2026-12-24T20:02Z done

## Result

On main in 97b61465d: the renderer's half; kit run 51653501697 on arm64 and macOS, and desktop run 51653505813 on both processor types, read job by job. The compositor's half is T1390, and what a shell surface draws too often is T1492.
