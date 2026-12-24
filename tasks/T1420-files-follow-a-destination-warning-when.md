---
id: T1420
title: Files — Follow a destination warning when the last browser closes
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T11:43Z
parent: T797
---

## Goal

The real queue already records a destination that needs checking. Follow that result through the T1416 comparison, its controller and the proposed window integration. Identify where a person would lose the result or get a second window for the same job.

## Done when

- [x] Trace one mixed group of copies and moves, an item shown separately and the last active transfer finishing. Include a warning that arrives after the browser closes, Rejoin and explicit dismissal.
- [x] Separate what runs today from the design and from the missing connection. Report a minimal example and the smallest change if needed. Do not change the design or run visual checks.

## Log

- 2026-12-24T11:39Z started
- 2026-12-24T11:41Z The real queue distinguishes unfinished work from a completed result that still needs attention. The comparison only supplies the work reason, so a collapsed group can hide its warnings when work ends after the last browser closes. Tracing the real hooks separately with controlled completions.
- 2026-12-24T11:42Z The mounted queue and both real readers retained the three destination warnings after the work summary cleared. Four operations ran once each. The grouped and separate rates were 123.5 and 41 MB/s, with 164.5 MB/s overall. Rejoin restored the result reason and a stale dismissal from before completion left the warning intact.
- 2026-12-24T11:42Z checked: Trace one mixed group of copies and moves, an item shown separately and the last active transfer finishing. Include a warning that arrives after the browser closes, Rejoin and explicit dismissal.
- 2026-12-24T11:43Z Comparison review and two identical nonvisual replays are in build/t1420. In Check Destinations, collapse the group, close the browser and finish the active transfers. The mock no longer requests a window even though warnings remain.
  - With the real hook, Close would only collapse a group forced open by a result. Keep one session reader and the same visible separate IDs for grouping. Explicitly dismiss only the presented results, separately from Minimize and Rejoin. The production browser still has no transfer presenter.
- 2026-12-24T11:43Z checked: Separate what runs today from the design and from the missing connection. Report a minimal example and the smallest change if needed. Do not change the design or run visual checks.
- 2026-12-24T11:43Z blocked: Awaiting Apps review of the controller replay and window integration findings.
- 2026-12-24T11:43Z Compared the queue and both readers with 59361cc84. My replay matched both earlier logs exactly. A 41 MB/s separate copy kept running while the grouped window required only a result. A stale dismissal cleared nothing.
- 2026-12-24T11:43Z done

## Result

The existing queue keeps the expected result. The comparison can hide it after the browser closes, and a live Close action wired as in the comparison would fail to dismiss it.

T1421 covers the design. T856 still needs the session reader above the browser and an installed window check.
