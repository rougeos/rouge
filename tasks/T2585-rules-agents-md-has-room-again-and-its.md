---
id: T2585
title: Rules: AGENTS.md has room again, and its size is checked
status: done
owner: rules-room
area: os
created: 2026-12-29
updated: 2026-12-29T10:56Z
---

## Goal

AGENTS.md is 270 bytes below the 32,000 that one outside harness reads. The next rule would cut off its end for that reader, and nothing checks it.

No rule changes. Long texts go to the files under agents/, as AGENTS.md itself says, and the rule stays in a few lines.

## Done when

- [x] It is below 28,000 bytes, and old and new are compared rule by rule: none lost, none changed
- [x] The check of the sources fails above 32,000, seen red
- [x] The lead coordinator has read it before it lands

## Log

- 2026-12-29T10:39Z started
- 2026-12-29T10:48Z AGENTS.md is 27,840 bytes (was 31,730); 186 rules compared, each still stated in it. New check of its size seen red; all source checks that run here pass. Local commit, waiting for the reading.
- 2026-12-29T10:48Z checked: It is below 28,000 bytes, and old and new are compared rule by rule: none lost, none changed
- 2026-12-29T10:48Z checked: The check of the sources fails above 32,000, seen red
- 2026-12-29T10:56Z checked: The lead coordinator has read it before it lands
- 2026-12-29T10:56Z Read by the lead coordinator and approved. On main as bd435a2a92: AGENTS.md is 27,840 bytes. A contradiction went with it: the coordinators' page no longer recommends gh run watch.
- 2026-12-29T10:56Z done
