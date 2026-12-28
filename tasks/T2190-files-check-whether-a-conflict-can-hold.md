---
id: T2190
title: Files — Check whether a conflict can hold Quit with no visible action
status: done
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T20:27Z
parent: T856
---

## Goal

When a name conflict arrives during a database lock, the queue can count it as unfinished while the saved reading can show only an uncertain claim. Find out whether someone choosing Finish can still resolve the conflict once the lock clears.

Use the current queue, recording producers and generated data. Compare normal completion, a failed transfer and a name conflict. If a conflict is hidden, try a narrow recovery of the observed result without starting the operation again. Keep the T797 design and shutdown policy open.

## Done when

- [x] Trace the same transfer from both readers and the Quit callback through the lock and its release. Show which actions the person can actually reach and what persists on reopen.
- [x] If the conflict becomes unreachable, demonstrate a bounded way to recover its choice or explain what blocks it. Count producer calls and separate a deliberate choice from automatic replay.

## Log

- 2026-12-27T20:23Z started
- 2026-12-27T20:23Z The saved reader hides actions when a live result disagrees with a claim. The queue still counts a name conflict as unfinished. I am checking whether releasing a real lock changes either reading.
- 2026-12-27T20:25Z Two live readers continued to show only an uncertain claim after the lock cleared. Finish stayed pending for a name conflict. Copied and failed results let Quit complete.
  - Cancel Finish let a new Quit question accept Stop. Both reopens still showed the claim because Stop tried to update an answered row. No operation ran twice.
- 2026-12-27T20:25Z checked: Trace the same transfer from both readers and the Quit callback through the lock and its release. Show which actions the person can actually reach and what persists on reopen.
- 2026-12-27T20:25Z One later save recovered the same conflict for both readers. An old name suggestion did nothing. Choosing Keep Both on the current suggestion started exactly one new attempt.
  - A second lock refusal left the choice hidden. Once unlocked, Stop saved cancellation against the original claim in the trial.
- 2026-12-27T20:26Z checked: If the conflict becomes unreachable, demonstrate a bounded way to recover its choice or explain what blocks it. Count producer calls and separate a deliberate choice from automatic replay.
- 2026-12-27T20:26Z The final trial passed 12 cases and 24 reopens. Only three deliberate Keep Both choices caused a second attempt. Reopening never ran a transfer.
  - This checks the two live readers and a recording Quit host. A real transfer window and shutdown behavior still need separate review under T856.
- 2026-12-27T20:27Z I reran the comparison at eed2e9c3f. Both readers lost the conflict even after unlock. Cancel Finish, Quit and Stop allowed exit, but the cancellation matched no stored row. The queue had advanced its saved state before the failed write.
  - One later save restored the choices. Across 24 reopens, no file operation restarted. This was a controller comparison with a recording host.
- 2026-12-27T20:27Z done

## Result

A missed conflict can keep Finish waiting for an action neither reader can show. One bounded attempt to save the same conflict after unlock restored it to both readers. Only explicit Keep Both started a new attempt.
The persistent refusal and the installed window remain open. The comparison changed no product code.
