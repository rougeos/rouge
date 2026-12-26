---
id: T1778
title: Onboarding — Confirm a changed keyboard after setup has already saved one
status: done
owner: Setup resumption agent
area: apps
created: 2026-12-26
updated: 2026-12-26T20:37Z
parent: T497
---

## Goal

A second keyboard choice leaves the same question marked answered. It can apply to typing while a failed write leaves the old layout on disk. Compare the existing setup flow with the values OS proposes to publish in T1775.

Use the T1769 restart example. Distinguish a switch back to a plain keyboard from a missing answer. Keep any unfinished change for review. No screen changes or writes to system settings.

## Done when

- [x] Check two changes, a failed save, a delayed answer to an older edit and a restart. Preserve a multi-layout variant and distinguish an empty variant from an unknown one.
- [x] Give a repeatable comparison with generated choices. Separate what exists now from the proposed OS reply, report any missing facts and keep the T497 preview unchanged.

## Log

- 2026-12-26T20:30Z started
- 2026-12-26T20:30Z The third setup sample keeps one layout string in memory. The current computer answer file lists question names only. The service can return the new keyboard while the previous keyboard remains on disk.
  - I will replay this ambiguity with a variant, a return to plain typing and a changed layout list. The trial keeps each in-progress edit separate from what is active and what was kept.
- 2026-12-26T20:33Z The T1775 draft reports the layout and variant together. Plain has an explicit empty variant. Missing fields cannot confirm an edit. The current marker-only list cannot distinguish two answers to the same question.
  - Setup cannot force the service to publish a fresh reading. I am comparing two histories where a switch back to the first choice still sees the original file after the intervening reply was lost.
- 2026-12-26T20:33Z Two generated saves went from plain French to the oss variant and back. A late reading from before the return was ignored. Six unknown or incomplete answers left the edit intact. Five fresh processes preserved the layout list or reopened the edit for review without replaying it.
  - After a lost reply, three rereads of the original value looked identical for a failed save and a delayed publication. I will compare the new OS proposal for reporting when the machine was read.
- 2026-12-26T20:33Z checked: Check two changes, a failed save, a delayed answer to an older edit and a restart. Preserve a multi-layout variant and distinguish an empty variant from an unknown one.
- 2026-12-26T20:34Z OS T1775 now publishes when the saved values were read. In T1780 Kit will compare that time to the request on the same boot. The app sees the result and keeps unfinished edits. An earlier update with no reply could still take effect after a later one. Hold the later change while the first is unresolved.
  - Asked Kit to distinguish a stale or unreadable list from a fresh reading that still shows the old choice.
- 2026-12-26T20:35Z The proposed reading time distinguishes a later look from the earlier file. With an acknowledged request at 150 microseconds, an equal, older or absent time was insufficient. At 160 the wrong variant still held. At 161 the matching variant confirmed the save.
  - A timed-out change can still complete. Even a later reading that matches the next edit cannot settle the earlier request. The trial holds the edit and sends nothing else. It compares no clocks across boots.
  - When the saved and reported layouts already match the requested one, there is no write. When only the saved one matches, a settled session reapplies it once. A service echo alone does not establish a fresh save.
- 2026-12-26T20:35Z I repeated the generated comparison and six more round trips among a plain Swiss keyboard, its French variant and a two-layout list. An older reply could neither complete the newer edit nor trigger another save.
  - Kit confirmed T1780 will report an old, missing or unreadable list as unknown. Only a fresh reading with a different value can report that the choice was not kept. The timestamp stays in the helper and applies within one boot.
- 2026-12-26T20:35Z Two repeats produced identical observations after the lock wait. Seven fresh processes per run covered the edit, missing facts, the account gate and incomparable boot clocks. The private replay and its source notes are in build/t1778. T497 is unchanged.
  - Installed follow-up still needs the same clock as the publisher, fresh readings, and a way to learn that an unanswered request settled or its service ended. Actual typing remains with T1774.
- 2026-12-26T20:35Z checked: Give a repeatable comparison with generated choices. Separate what exists now from the proposed OS reply, report any missing facts and keep the T497 preview unchanged.
- 2026-12-26T20:36Z The updated OS draft now specifies loss of the previous service owner as evidence that a timed-out operation cannot still finish. Its no-write rule for an already kept value is sufficient for disk confirmation only. The separate reapplication case matters for typing. No live service or timer was exercised.
- 2026-12-26T20:37Z Asked OS and Kit to skip the write only when the active and saved layouts both match and no earlier change is pending. In the trial, returning to the saved layout when a different one was active needed one application.
- 2026-12-26T20:37Z done

## Result

A second keyboard edit could appear saved even when the previous value remained on disk. In the simulation, a fresh reading distinguished a return to the plain layout from an older reply. A lost reply left the next edit pending without a retry.

OS T1775 and Kit T1780 cover the proposed interface. The setup preview is unchanged. Checking the installed workflow remains part of T497.
