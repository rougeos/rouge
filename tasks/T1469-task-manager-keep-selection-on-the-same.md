---
id: T1469
title: Task Manager — Keep selection on the same app through removal and exit
status: done
owner: Activity reader agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:26Z
parent: T506
---

## Goal

The T1459 reading lost the displayed name when an app was removed but kept the process. Check the current data reader with search text and a selected row through a rename, resort, exit and return of an app with a similar name.

## Done when

- [x] Use generated local activity readings and existing nonvisual readers only. Trace the identifier that a selection or command would use, including a late reply and a filtered list. Never control a real process.
- [x] Identify any reproducible data error separately from missing window integration. Leave the pending design and Quit policy alone.

## Log

- 2026-12-24T13:22Z started
- 2026-12-24T13:24Z The main Task Manager code exposes activity rows keyed by app ID. Its controller joins names to the running rows and has no search, selection or command state.
  - I will replay the T1459 label loss and exit with generated streams and trace what a caller can still identify.
- 2026-12-24T13:25Z Two generated traces matched across 12 observations each. The selected ID still identified Atlas after Beta moved above it and both labels matched. Losing the name hid Atlas from the title query while its ID and 64 MiB remained.
  - A delayed sample could outlast the start. The next aggregate dropped Atlas, and a late name did not restore it. Replacing a start between readings at equal memory and unknown CPU produced no new aggregate.
- 2026-12-24T13:25Z checked: Use generated local activity readings and existing nonvisual readers only. Trace the identifier that a selection or command would use, including a late reply and a filtered list. Never control a real process.
- 2026-12-24T13:25Z No wrong-app join reproduced. Main has no window selection or action. The sample tracks a visible ID and confirms a sample object, which can change without a restart or persist across one.
  - A live action needing a specific start would need original start evidence and verification at handoff. T1148 remains open. Reproduce with bash build/t1469/replay and compare the JSON lines to build/t1469/results.jsonl.
- 2026-12-24T13:25Z checked: Identify any reproducible data error separately from missing window integration. Leave the pending design and Quit policy alone.
- 2026-12-24T13:26Z Repeated the generated trial. All twelve observations matched, including the same aggregate object after replacing the launch and no row on a late name after exit.
- 2026-12-24T13:26Z done

## Result

A name disappearing can remove the row from a search. Reordering did not transfer the selection. The activity reader cannot identify a specific launch by its displayed row. T1148 still defines the scope of Quit.
