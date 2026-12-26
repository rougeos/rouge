---
id: T1221
title: Text input — Restore the controlled value after a rejected edit throws
status: done
owner: t1217-selection-refused
area: kit
created: 2026-12-24
updated: 2026-12-24T07:44Z
parent: T1218
---

## Goal

Render a controlled input whose value stays “wo”. After earlier input timers drain, send an input event for “work” at sequence 1. When onChangeText returns, Kit sends “wo” back to the host. When it throws synchronously, Kit logs the exception but never sends a correction, even after another flush.

In Files T1218, a second SQLite writer prevented Search from clearing the selection. The recorded field showed “work” while the list still matched “wo” and World.csv stayed selected. The mismatch survived releasing the writer. An earlier input timer can mask it.

## Done when

- [x] Check the value sent to the host after synchronous failures in either change callback. Keep the exception report, newest sequence and accepted edits intact. Include a case without a previous timer.
- [x] Coordinate with Apps to repeat the Files case. Check the shared control and preserve the behavior of uncontrolled inputs.

## Log

- 2026-12-24T04:20Z assigned: t1217-selection-refused
- 2026-12-24T04:27Z started
- 2026-12-24T04:29Z Branch kit/t1221-refused-edit, commit fd015aaef (from 02425fd8d, without T1217), pushed.
  - Cause as the task says: a throwing handler skipped pendingInputs.add. Fix: the add and its timer are in a finally, so the error is still logged by dispatch and the correction goes out.
  - Caret after the correction: at the end of the text. It is the same value op as when a controlled field's app keeps the old value, and the renderer's replace_text puts the caret at the end. No new rule.
  - packages/react/test/refused-edit.test.mjs: 6 tests; 4 failed before the fix. Faults seen caught: old order (4), value of the refused edit's time sent (2), error swallowed (2), uncontrolled corrected too (1).
  - Plain tests of react 177/177, tsc -p kit clean. No native build or host run: the Rust side is unchanged (its handling of the value op is covered by crates/core/tests/tree.rs, not run here).
  - TextInput and SearchField pass the host's value through, so they get the correction. With isClearable and no value, the component holds the text itself and keeps the edit. CellField is uncontrolled.
- 2026-12-24T04:29Z Apps repeated T1218 with Files 1c040cbc1. Four failures before the change, eight of eight passed on fd015aaef. The recording host received “wo” with the latest sequence at each refusal and Files kept its selection and matching rows. Native drawing and the caret were outside this trial.
- 2026-12-24T04:29Z Read by the coordinator at fd015aaef and accepted; Apps' replay passes 8 of 8. Lands with the next tree.
- 2026-12-24T04:30Z The two fixes together also passed all 23 Files replays. T1217 covers controlled selection after a refused row change. T1221 covers the field after a refused edit.
- 2026-12-24T07:44Z checked: Check the value sent to the host after synchronous failures in either change callback. Keep the exception report, newest sequence and accepted edits intact. Include a case without a previous timer.
- 2026-12-24T07:44Z checked: Coordinate with Apps to repeat the Files case. Check the shared control and preserve the behavior of uncontrolled inputs.
- 2026-12-24T07:44Z done

## Result

On main in 50678e331; the apps side's replay 8 of 8; kit run 51534947132 and desktop run 51534951840, read job by job.
