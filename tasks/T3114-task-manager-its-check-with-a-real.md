---
id: T3114
title: Task Manager: its check with a real window runs nowhere
status: in-progress
owner: t3114-task-manager
area: apps
created: 2027-01-01
updated: 2027-01-01T20:57Z
---

## Goal

Task Manager has a check that opens its window and goes through it (check.py in its test folder). No workflow and no suite runs it, so a fault in it goes unseen.

Run once by hand for desktop 94 (hosted run 53198011179, arm64): 42 passed, 1 failed. The window was expected to say that app activity is unavailable, and still said that it was reading when the wait ended.

How a part is added: kit/docs/ci.md. Kit helps where the framework is in the way.

## Done when

- [ ] The red line about unavailable app activity is explained, and repaired where it is wrong
- [ ] The check is a part of the behaviour checks that a change to Task Manager runs

## Log

- 2027-01-01T20:57Z started
