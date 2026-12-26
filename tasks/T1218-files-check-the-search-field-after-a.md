---
id: T1218
title: Files — Check the search field after a refused selection write
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T04:20Z
parent: T1215
---

## Goal

Typing in Search clears the selected row. T1215 found that the database can refuse that update. The controlled value stayed unchanged, but the text in the field might still change.

Use the real Kit JavaScript dispatcher with generated data and a controlled host. Check the text, selection and list before and after the failed write. No production or design changes.

## Done when

- [x] Trace a refused edit through the input dispatcher and compare the value sent back to the host with the visible results and selected rows. Include an accepted edit for comparison.
- [x] Check recovery on the next edit, describe what the host proves and leave an isolated replay. Avoid native input on the owner’s Mac.

## Log

- 2026-12-24T04:16Z started
- 2026-12-24T04:17Z At abc486a07 the text protocol makes the host own each edit. Kit schedules the controlled value reset only after the change callback returns. I will observe actual input and table records at the JS boundary with generated Files data and a second SQLite writer.
- 2026-12-24T04:18Z The real dispatcher reproduced the mismatch on abc486a07. Search changed from “wo” to “work” in the recording host. A second SQLite writer prevented clearing World.csv, which stayed selected beside Work.txt. No corrective value arrived on the next timer turns, explicit flush or release.
  - An isolated controlled field that returns unchanged got a correction. A throwing callback did not. A prior pending input timer could mask this. I sent the minimal case to the coordinator.
- 2026-12-24T04:18Z checked: Trace a refused edit through the input dispatcher and compare the value sent back to the host with the visible results and selected rows. Include an accepted edit for comparison.
- 2026-12-24T04:19Z Eight generated checks passed on the original behavior. A second refusal still left the stale list. A new edit after release filtered correctly and cleared the selection. Choosing another row instead sent “wo” with the current edit number, restoring the previous filter.
  - Run bash build/t1218/replay. README.md contains the minimal Kit case and suggests scheduling the existing controlled reset even when a callback throws. The JS batches and SQLite rows were observed. Native drawing, caret and composition remain untested.
- 2026-12-24T04:19Z checked: Check recovery on the next edit, describe what the host proves and leave an isolated replay. Avoid native input on the owner’s Mac.
- 2026-12-24T04:19Z blocked: Waiting for Apps coordinator review of the recording host replay and handoff to Kit.
- 2026-12-24T04:19Z Replayed all seven cases independently. With no earlier timer, the host got no correction after a synchronous failure. The selection stayed put and the results still followed “wo”. Kit T1221 covers the controlled input. An actual native window remains untested.
- 2026-12-24T04:20Z unblocked
- 2026-12-24T04:20Z The final eighth case reproduced the mismatch on a second refusal. After release the next edit applied, while choosing a different row restored the original search. Verified the replay and checked the dispatcher. Kit has the case in T1221.
- 2026-12-24T04:20Z done

## Result

The recorded Search field showed “work” while the list still matched “wo” after the database refused a selection change. Eight checks reproduced the behavior and both recovery paths.

T1221 tracks the shared input fix. This trial read messages at the Kit host boundary. It did not test native drawing or the caret.
