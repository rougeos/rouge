---
id: T2025
title: Files and Task Manager — Distinguish partial app lists from complete ones
status: in-progress
owner: Apps integration agents
area: apps
created: 2026-12-27
updated: 2026-12-27T10:20Z
parent: T118
---

## Goal

Kit distinguishes a partial app list from a complete one (T1832). The Files fixture never gives Kit a complete list and the Task Manager fixture sends just a map of names.

Use the current reader with generated data. Check a partial list, the first whole list, a missing name and a late result. Distinguish a retired action from confirmed removal. Keep the pending designs and installed system unchanged.

## Done when

- [ ] Check Files against partial and complete lists. Verify the launch and removal actions do not report a successful removal on missing information.
- [ ] Check Task Manager against partial and complete names through the current Kit reader. Keep activity until the running source reports exit.
- [ ] Review both existing controllers and the updated fixtures independently. Reproduce the checks and route any changes for the combined run.

## Log

- 2026-12-27T10:20Z started: Review the current readers and use generated app names with the existing controller tests. Keep the two design branches untouched.
