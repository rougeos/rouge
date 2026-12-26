---
id: T1816
title: Onboarding — Keep language, keyboard and time zone changes separate during setup
status: queued
owner: Setup choices agent
area: apps
created: 2026-12-26
updated: 2026-12-26T22:32Z
parent: T497
---

## Goal

OS T1775 now reports what the computer kept. Kit T1780 serves three questions through one helper. Extend the keyboard trial in T1805 to a person who goes to the next question before an earlier save has settled.

Use the public Kit hooks on the reviewed work branch, generated choices and a recording helper in a private trial. Keep the setup preview and actual system untouched.

## Done when

- [ ] Start with an unanswered language, an imported keyboard variant and UTC. Keep suggested values separate from confirmed answers. Check the exact language and time zone sent and whether one edit changes the answer to another question.
- [ ] Delay one reply across a change of page and an edit to another question. Check a replaced choice, lost reply and a restart. A later answer must not clear the wrong edit or cause an automatic write.
- [ ] Give a repeatable check, types and a trace of the requests. Distinguish what the Kit client did from what still needs a real helper, an installed service and setup permissions.
