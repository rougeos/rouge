---
id: T542
title: CI: the backend crate's own unit tests are run by no job
status: queued
owner: unassigned
area: kit
created: 2026-12-22
updated: 2026-12-22T16:28Z
---

## Goal

Found by the lock screen's agent and checked by the coordinator on 2026-12-22: the workflow's unit job runs the tests of four crates (kit-core, kit-style-resolve, kit-macros, kit-autocorrect) and never those of kit-backend-rune, where seven source files hold tests (the scenes' among them). They run only when an agent runs them by hand on the remote machine.

A test no run executes protects nothing: it can break unseen, and a landing that says 'unit tests pass' does not include it.

Wanted: the backend crate's own tests run in the workflow on both architectures. The cost is the question: building the crate's tests links against the renderer, so measure what it adds to the unit job with the renderer's build reused, before choosing where it runs. The renderer's own test suite stays out, as the rule says.

Also list the other crates of kit's workspace whose tests no job runs, with a line for each: run them, or say why not.

## Done when

- [ ] The list of the workspace's crates with tests, and which job runs each
- [ ] kit-backend-rune's tests in the workflow on both architectures, with the measured time added
- [ ] Any test that fails when first run is named and fixed or made a task, never skipped silently
