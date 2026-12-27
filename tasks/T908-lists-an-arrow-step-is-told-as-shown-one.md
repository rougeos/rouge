---
id: T908
title: Lists: an arrow step is told as shown one to two frames later once the list scrolls
status: done
owner: t389-perf
area: kit
created: 2026-12-23
updated: 2026-12-23T19:34Z
---

## Goal

Stepping down a list with the arrow key takes one to two frames longer as soon as the list has to scroll for the new row.

Found by the Quick Look work (T102). On the lab's machine a step takes 14 ms from the key to the frame, and 51 once the list scrolls. In a hosted job the same step went from 10 to 32 ms, the same each time.

What that work showed:

- It is the scrolling. The same rows lose nothing in a window where they all fit.
- The key arrives as fast. The time is lost between the app's render and the report that its frame was shown.
- The wait for rows has no part in it (KIT_ROWS_SYNC=0 changes nothing).

Not known: whether the frame itself is late on the screen, or only the report of it.

## Done when

- [x] Known from the frames themselves: whether the frame with the new row is late, or only its report
- [x] The cause is named, with a run that shows it
- [x] Mended, or the reason not to is written; a check fails without the change

## Log

- 2026-12-23T16:17Z started
- 2026-12-23T16:17Z The first run is started: a plain list stepped with the arrow key, without Quick Look, on a hosted runner. It lists each frame of a step, with its scroll offset and the time the display showed it.
  - Read before it: the selection and the scroll leave the app in one batch, so a second frame would come from the renderer (its scroll callback asks for one) or from the scroll bar that appears.
  - From the apps work (T906): in Files' own code there is no fixed step like this one, from the selection to the request for the picture. That was measured without painting.
- 2026-12-23T16:23Z First run (gh-51379602417): a plain list has no late step. Each step is told as shown after 17 ms, scrolled or not, on both painters, and the report comes with the frame that holds the new offset.
  - Two reasons not to stop there. The frame recorder was on, which makes the renderer draw one more frame for each key, and that can hide a late one. And Quick Look's panel was not open, as it was where the late step was seen.
  - Second run started (gh-51380865852): recorder off; no panel, a plain box that looks like the panel, and the panel itself. It counts the frames and the processor time of each step.
  - Corrected: the note before said the renderer's scroll callback asks for a second frame. That is another kind of callback than the one our list uses.
  - From T906, on Linux: Files' own code takes 0.3 ms from the selection to the request for the picture, at the edge of the list as in its middle.
- 2026-12-23T16:40Z Not reproduced yet in a small app: scrolling alone is not the cause, and neither is a panel over the list nor a photo in it.
  - Runs gh-51380865852 and gh-51382326679, frame recorder off, the painter as shipped, 20 steps each. A scrolled step is told as fast as the others: 3 ms after the app's code in a plain list, 5 with Quick Look's panel, 6 to 8 with a photo in it.
  - Seen on the way: a step waits one refresh more (16 ms) when another frame was drawn just before it. In one run the panel's own "Loading…" timer (500 ms) fell on the next key press, and steps went from 5 to 17 ms, scrolled or not.
  - So the late step is probably such a frame too, drawn just before the one that counts. What draws it is not known.
  - Next (gh-51384383637, started): the Quick Look bench's own app beside the small one, on its branch, with what each sends to the compositor.
- 2026-12-23T16:51Z The cause is found, and the frame is really late, not only its report (gh-51384383637, with what the app sends to the compositor).
  - The scroll bar of the step before is fading out when the next key comes. It stays 550 ms after a scroll and fades for 240, and the bench pressed every 700 ms. Pressed every 400 or 500 ms, the same steps are not late.
  - What happens in a late step, seen in each of the four that were logged, in the bench's app and in a small one:
  - the window draws the fade 60 times a second, and the key waits for the next of those frames (12 to 14 ms);
  - that frame gives the key to the app and goes out without its answer, which takes the app a few ms on its own thread;
  - the answer is drawn in the frame after, and shown one refresh later.
  - From the key to the screen: 44 to 46 ms, against about 10 when nothing moves (5 in the small app). The lab's 14 and 51 ms fit that.
  - So the scroll bar is only one case: any motion in the window should do the same to a key or a click that the app answers. Being measured now with something that turns and keys at random moments (gh-51386854801).
- 2026-12-23T16:51Z checked: Known from the frames themselves: whether the frame with the new row is late, or only its report
- 2026-12-23T16:59Z It is not about lists: while anything moves in a window, a key that the app answers takes about 41 ms to the screen (gh-51387748146).
  - A small list with a spinner beside it, 60 keys at random moments, twice, on a 60 Hz test display. Medians from the key's arrival to the frame on the display:
  - the painter we ship: 3 ms with nothing moving, 40 to 41 with the spinner (90% under 47);
  - the GPU painter: 17 to 24 ms with nothing moving, 40 to 41 with the spinner.
  - With the spinner the app's code hears of the key 8 to 9 ms after it arrived; with nothing moving, at once.
  - The test display shows a frame at once when the window was at rest; a real one shows it at its next refresh, so there the figures at rest are up to 16 ms higher.
  - Text typed in a field should not be touched by this: the renderer draws it without asking the app. Read in the code, not measured.
  - A likely mending exists: the renderer has a mode, off by default, that gives a key or a press to the app when it arrives, while drawing keeps its pace. It is being compared with today's now (gh-51387847964).
  - Corrected from the entry on the cause: the key waited 11 to 14 ms in those four steps, and was on the screen after 43 to 46.
- 2026-12-23T16:59Z checked: The cause is named, with a run that shows it
- 2026-12-23T17:09Z The renderer's immediate mode takes one refresh away (gh-51387847964, keys, 60 each, twice, in mixed order).
  - With the spinner, from the key to the screen: 40 ms today, 25 with it, on both painters. The app's code hears of the key at once, not after 8 ms.
  - With nothing moving: no difference, 3 ms on the painter we ship and 17 on the GPU painter (one of today's two runs there read 24).
  - Clicks are not measured: my script's clicks did not reach the list. They come next.
  - Plan: turn it on for keys and for presses in our windows, with a check that counts the frames that go out between a key and its answer.
- 2026-12-23T17:12Z The change is on kit/t908-list-step (72b6fe220): the renderer's immediate mode is on for keys and presses, in windows and shell surfaces, on Linux.
  - macOS keeps the old way until it is measured there. A menu in a surface of its own does too; those are off by default.
  - A new check, `input-at-once`: the same app as shipped and told to wait for the frame. A key and a click must reach the app at least 4 ms sooner as shipped, with a ring turning.
  - A hosted job runs it (gh-51391313178), with the other input parts, a control that must fail, and the clicks measured to the screen.
  - My earlier clicks never reached the list: the test pointer reads whole numbers only, and my positions had decimals.
- 2026-12-23T17:30Z Clicks are measured (gh-51391313178, 60 each, twice, on a runner 1.5 times slower than the reference). From the click to the screen, medians:
  - With a spinner: 55 and 57 ms before, 25 and 26 now, on the painter we ship. On the GPU painter 55 and 59 before, 23 now.
  - With nothing moving: 3 ms both ways on the painter we ship. On the GPU painter 39 before, 23 now.
  - The new check passed four times: keys reach the app 8 ms sooner, clicks 24.
  - Ten other input and focus parts ran in the same job, none failed. One line was not judged: focus-at-start needs our compositor, which that job does not have.
  - The control showed a fault in the check: with the change off it said UNJUDGED on that slow runner, not FAIL. It no longer asks the speed gauge, since it compares two runs on one machine.
  - The coordinator agreed to the change (#7406) and asked for typing order to be covered.
  - held-typing already has a key's repeats, an input method's text between held keys, and a key during a composition.
  - input-at-once now also types fast in a text of 300 lines, holds a key, composes, and clicks between keys.
  - The branch is merged with the joint tree j4. A second hosted job tries the new lines.
- 2026-12-23T17:40Z Second hosted job, on the head merged with j4 (4568b8d95, gh-51394964656):
  - Keys and clicks reach the app 8 and 24 ms sooner in all five turns. With the change off both lines now FAIL, twice.
  - held-typing passes: a key's repeats, an input method's text between held keys, a composition, a stall.
  - My four new typing lines FAIL in every mode, the change off included. Nothing at all was typed into the long field, so they say nothing about order yet. A short job looks for the reason (gh-51397091359).
- 2026-12-23T17:45Z Why nothing was typed into the long field (gh-51397091359): my test clicked outside the window.
  - The inspect interface gives a long area's bounds as the height of its whole text, 4814 points for 300 lines, not of the box one sees. Its centre is far below the window.
  - A click on the first line works at 3, 20 and 300 lines, with and without an input method. The check now clicks there (3aa656d80), and runs again (gh-51398140616).
- 2026-12-23T17:53Z Typing order holds with input given at once (gh-51398140616, five turns).
  - 112 keys, one each 12 ms, in a text of 300 lines: letters, arrows, Return and Backspace, all in their place.
  - A key held down, then another: a run of the first, then the second. Three keys, a click in another field, three keys: each three in its own field.
  - With the change off, and with the input hold off, the order is right too, so these lines guard it and do not show the change.
  - The composition was right twice and not judged after that. The test's input method was at fault: a second one in a session numbered its commits on from the first, and the compositor ignored them. Mended in the test tool, and run again.
- 2026-12-23T18:03Z The test tool is mended: the composition is judged and right in every start (gh-51399800080).
  - As shipped, five turns: all six lines of input-at-once pass. held-typing passes too.
  - With the change off, two turns: the two timing lines fail, the four about order pass.
  - The branch is merged with main (171946f81) and pushed, 84de94555. Its one full run is 51401646096.
  - Not covered: macOS, which keeps the old way, and a menu in a surface of its own.
- 2026-12-23T18:31Z checked: Mended, or the reason not to is written; a check fails without the change
- 2026-12-23T18:31Z The one full run is green: 51401646096 on 84de94555, arm64 and macOS. 4,674 lines pass, none fails, 8 are not judged.
  - None of the 8 is about input: four of launches need rights the runner does not give, two of the display's scale need another display, and the Mac flick with reduced motion could not be judged (two lines).
  - input-at-once passes there in all six lines, in behaviour-3, 28 s.
  - x86_64 did not run: nothing in the change depends on the processor.
  - It waits for the landing.
- 2026-12-23T18:33Z main moved during the full run: it now has the renderer at f17fb003, with new patches in the input path. 51401646096 ran on 432b3e09 and did not see them.
  - The change is in the joint tree C (3703f545c), unaltered, on the new pin. That tree's full run, 51407557066, is the one that decides.
  - A hosted job repeats the input parts and the new long-press part on the branch merged with main, e8c1fd7ec (gh-51407843309).
- 2026-12-23T18:48Z On the renderer main has now (f17fb003), the input parts pass: 173 lines, none fails (gh-51407843309, e8c1fd7ec, arm64).
  - Press and hold fires after 0.51 s, in four rounds with the change and one without it: the same.
  - input-at-once passes in the parts' run, and no line of it failed in three more turns.
  - Two lines are not judged, focus-dismiss and shell-menus: they need our compositor. The joint tree C's run has it (51407557066).
- 2026-12-23T19:03Z The joint tree C (3703f545c) passes on arm64 and macOS (51407557066); its x86_64 part still runs. I read the logs of the two behaviour jobs that hold my parts, 1,877 lines passed and none failed.
  - input-at-once: six of six. Keys reach the app 8 ms sooner, clicks 24.
  - With our compositor: shell-menus 14 and focus 10, all pass. My own job could not judge those two parts.
  - Four lines are not judged, all of launches, for rights the runner does not give.
  - What is left is the landing.
- 2026-12-23T19:34Z done

## Result

On main in f18e71d70: with something moving, a key is answered on the screen after 25 ms where it took 40, a click after 25 where it took 55; kit run 51407557066 and desktop run 51407565533, read job by job (Linux arm64 and macOS).
