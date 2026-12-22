---
id: T525
title: Keep the Apps coordinator listening throughout design review
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-22
updated: 2026-12-22T14:54Z
parent: T487
---

## Goal

The T487 idle test only proved a synthetic wake. T484 feedback reached the backup before the coordinator acted.

Keep the official listeners under the coordinator and keep a wait active on real events. Check the entire path from an actual event to handling, including restarting the listeners.

## Done when

- [ ] Show that real events wake the coordinator before another owner message and that the next watch is active.

## Log

- 2026-12-22T14:54Z Combined --area apps and --task T484 in the coordinator listener. Both it and agentcom restart before reporting each batch. An active wait receives events directly.
  - The design agent now stays in a separate active wait on the current thread. The coordinator retains responsibility for reading and acting on each change.
