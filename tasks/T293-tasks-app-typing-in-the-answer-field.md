---
id: T293
title: Tasks app: typing in the answer field lags
status: done
owner: typing agent
area: kit
created: 2026-12-21
updated: 2026-12-22T00:16Z
---

## Goal

The owner, 2026-12-21, using the Tasks app to answer questions: "typing in the field is a little laggy. Is that a controlled field?"

What is known:

- The fields are controlled in React (value and onChange): the answer's text area in choice.tsx, the New Task dialog's fields, the search field.
- The framework is meant to draw a typed key in the frame of the key, before the app has answered (the accepted exception for typed keys), so a controlled field should not by itself be late.
- The text's state is local to the answer form, so a key does not re-render the details' log.
- On that day the board's files were being rewritten by the hundreds (a layout pass) and about fifteen agents were logging; the app reads each changed file again (2,100 such lines in its log).

To find, with measurements and not guesses: where the delay between a key and the frame that shows it comes from, in the Tasks app, on a quiet board and on a busy one; then the fix.

## Done when

- [x] Measured: key to frame in the answer's text area, quiet board and busy board, on Linux and in the macOS test VM
- [x] The cause named, with the measurement that shows it
- [x] Fixed, with a check that fails before and passes after
- [ ] The owner has typed in the rebuilt app

## Log

- 2026-12-21T04:19Z started
- 2026-12-21T04:23Z Measuring first. A bench added on kit/t293-typing: kit/apps/tasks/test/typing.py (and typing.sh)
  - the Tasks app over a copy of the real tasks/ folder, two tasks waiting on the owner (a short question; 40 paragraphs and 400 log entries)
  - keys through one virtual keyboard that stays, each key's time taken as it is handed over; each drawn frame recorded with the field's drawn text and the app's value
  - cases: quiet, long, busy (5 files a second and bursts of 100 every 4 s), busy-long, fast (25 keys a second), a held key
  - first run started on the remote build machine
- 2026-12-21T04:33Z First measurements, Linux (remote machine, the Tasks app over a copy of the real tasks/ folder, real keys through the compositor):
  - every case: the key is drawn by the interface thread before the app answers, about 3 ms after it is sent (median); the key reaches the app's thread as fast
  - busy board (5 files a second, a burst of 100 every 4 s, 235 files read again during the run): the same; the app's worker kept up; not reproduced on Linux
  - what grows is the interface thread's own work per key with what the details pane holds: short question 1.0 ms median (2.4 worst); 40 paragraphs and 400 log entries 6.9 ms (17 worst), busy 11.8 (20 worst)
  - in the code: every ancestor of a text input is built again on every view (subtrees with inputs are never reused), and layout covers the whole pane
  - next: macOS (module built in the macOS test VM; the screen asked of the coordinator), and the per-key frame broken down
- 2026-12-21T04:52Z macOS measured (the macOS test VM, 1x, 60 Hz, a real window, keys posted through the system; key sent to frame encoded, median / p95 / worst ms):
  - short question: 4.9 / 7.1 / 46.5; the frame's work per key 2.4 ms
  - long question and 400 log entries: 14.6 / 21.6 / 30.3; work per key 10.9 ms median, 17 worst
  - the same on the busy board: 12.2 / 21.5 / 34.3; the key reaches the app's thread in 2 ms (the worker is not the cause)
  - the renderer's own split of a key's frame, long case: view 4.1, commit 10.0, layout 0.2, text 0.1, paint 3.9, apply 1.5 ms
  - the window held 13,524 renderer nodes; a key reused 13,454: the cost per key follows the whole window's size, not what changed
- 2026-12-21T04:52Z Cause named:
  - the details pane draws every paragraph or log line that mixes styles as one text node per word (markdown.tsx, words(); every log line has a muted time), so a long task is thousands of nodes
  - each key rebuilds the path from the root to the field (the field's element holds the editor's text and caret, so it must), and the renderer then walks every reused node in its commit (10 ms) and every memo nested in each reused sibling (2 to 4 ms of our view)
  - layout is not the cost (0.2 ms)
  - at 60 Hz the long case takes a whole frame per key; at 120 Hz and 2x it misses the refresh on most keys
  - next: the app draws a paragraph as one text with inline runs (built since T169); the per-key cost that follows the window's size is the renderer's, proposed as a follow-up
- 2026-12-21T04:52Z checked: Measured: key to frame in the answer's text area, quiet board and busy board, on Linux and in the macOS test VM
- 2026-12-21T04:52Z checked: The cause named, with the measurement that shows it
- 2026-12-21T04:58Z For T297 (the renderer's side), what the code shows:
  - a memo hit walks every memo nested inside it (memo.rs keep_nested_rows: a string-keyed lookup per nested entry, recursively), and we make a memo of every element, so a hit on a long Markdown body costs 2 to 4 ms of our view per key
  - the commit then walks every reused node: 10 ms for 13,524 nodes (13,454 reused) in the macOS test VM, about 0.7 microseconds a node
  - layout and text are reused already (0.2 and 0.1 ms); paint 3.9 ms, apply 1.5 ms
  - view.rs's rule is right: the field's element holds the editor's text, caret and selection, so the path from the root to the field must be built again on each key
- 2026-12-21T04:58Z Fix (a), check first: tasks.body-line-one-text in apps/tasks/test/behaviour.py (a log line's time must not be a text of its own).
  - before the fix, on the remote machine: FAIL (times alone: '3:30 ', '5:57 '); the other 95 checks pass
  - the fix: markdown.tsx draws a paragraph or item as one text with its styled runs inside (inline runs), commit df1e9a48 on kit/t293-typing
- 2026-12-21T05:08Z The check, before and after the fix (Tasks behaviour suite on the remote machine, branch head c07678a4):
  - with the old markdown.tsx: tasks.body-line-one-text FAILS (words drawn alone: 'Dec ', '16 ', '3:30 ', 'PM '), 95 others pass
  - with the fix: 96 of 96 pass; a log line is one text ('Dec 16 3:30 PM started')
  - typecheck and the app's unit tests pass
  - the app's pictures at scale 2, before against after: 8 of 14 entries are identical; 6 differ by 100 to 1,500 pixels where a styled run sits (bold, italic, the muted time), the same text in the same place, glyphs placed to a fraction of a pixel differently
- 2026-12-21T05:08Z Long case after the fix, Linux (remote machine, 1x, key sent to frame, median / p95 / worst ms):
  - long: 9.7 / 15.0 / 15.8 (was 10.1 / 13.6 / 13.9); work per key 5.1 ms (was 8.4), of which our view 1.1 (was 2.7)
  - busy-long (235 files read again meanwhile): 10.2 / 12.5 / 12.7 (was 10.2 / 12.9 / 21.0); work per key 5.2 (was 8.3)
  - quiet: 5.3 / 5.9 / 6.0, work 1.6
  - the key-to-frame time on Linux is bounded by the compositor's frame clock at that point, not the work
- 2026-12-21T05:13Z Long case after the fix, macOS test VM (1x, 60 Hz, real window, 40 keys a case; screen slot 05:12 to 05:13 UTC; median / p95 / worst ms):
  - long: 7.7 / 8.3 / 31.1 (was 14.6 / 21.6 / 30.3); work per key 4.7 ms (was 10.9), our view 0.8 (was 2.2)
  - busy-long (232 files read again meanwhile): 7.5 / 8.4 / 30.4 (was 12.2 / 21.5 / 34.3); work 4.5 (was 9.4)
  - quiet: 4.7 / 5.6 / 45.5; fast (12 keys a second): 4.8 / 18.4 / 26.2
  - the worst of each case is its first key; a key now fits half a 60 Hz frame with a long task shown
  - the renderer's own split of a frame did not post in this run, so there is no node count after the fix on macOS
- 2026-12-21T05:15Z Workflow run of kit/t293-typing started by hand at 05:16 UTC with the macOS job (the head commit changes no path, so the push started none).
- 2026-12-21T05:22Z Measured after the fix, the long case (key sent to frame, median / p95 / worst, ms):
  - macOS test VM, 1x, 60 Hz: 14.6 / 21.6 / 30.3 before, 7.7 / 8.3 / 31.1 after; the interface thread's work per key 10.9 before, 4.7 after. The worst is each case's first key.
  - Linux, 1x: work per key 8.4 before, 5.1 after.
  - The branch's run is in progress; landed when read green.
- 2026-12-21T05:25Z The workflow run's test jobs waited for runners from 05:20 to past 05:25 UTC (build and macOS compile green at 05:20); not my work, noted per the rules.
- 2026-12-21T05:46Z Workflow run 50733847427 of kit/t293-typing at 35b0c9de passed: build, macOS compile, unit and pictures, conformance, both behaviour shards (arm64). Ready to land; done on my side.
- 2026-12-21T05:46Z checked: Fixed, with a check that fails before and passes after
- 2026-12-21T05:47Z Landed on main (signed, 11eb7db3) from 35b0c9de; run 50733847427 read by the coordinator: 8 of 8 green. The owner's Tasks app is restarted on it when no answer is being typed.
- 2026-12-21T05:51Z The owner's Tasks app is restarted on main at 11eb7db3 (no answer was typed or picked in it; read from its tree first). It is up: first frame 1.3 s after launch.
- 2026-12-21T05:59Z One more commit, 7e9b336d: the inline code run used text-code-xs, which carries a line height, and a run takes its paragraph's; the app warned once per paragraph with inline code. The run now sets its size alone.
  - remote machine: the behaviour suite 96 of 96, no such warning left; the app's pictures byte-identical before and after
- 2026-12-22T00:16Z done

## Result

Closed after the board review of 2026-12-22.
The fix is on main (11eb7db3): a key in the answer field on a long task takes about half the time it did (14.6 ms to 7.7 ms on macOS).
The owner's Tasks app has run it since 2026-12-21 12:42Z and they have answered many tasks in it since, with no further remark on typing.
The framework's side, a key's cost growing with the window's node count, is T297 (queued).
If typing still lags anywhere, a word from the owner reopens it.
