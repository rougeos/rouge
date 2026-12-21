---
id: T293
title: Tasks app: typing in the answer field lags
status: in-progress
owner: typing agent
area: kit
created: 2026-12-21
updated: 2026-12-21T04:33Z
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

- [ ] Measured: key to frame in the answer's text area, quiet board and busy board, on Linux and in the macOS test VM
- [ ] The cause named, with the measurement that shows it
- [ ] Fixed, with a check that fails before and passes after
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
