---
id: T542
title: CI: the backend crate's own unit tests are run by no job
status: done
owner: t656-app-package
area: kit
created: 2026-12-22
updated: 2026-12-23T19:34Z
---

## Goal

Found by the lock screen's agent and checked by the coordinator on 2026-12-22: the workflow's unit job runs the tests of four crates (kit-core, kit-style-resolve, kit-macros, kit-autocorrect) and never those of kit-backend-rune, where seven source files hold tests (the scenes' among them). They run only when an agent runs them by hand on the remote machine.

A test no run executes protects nothing: it can break unseen, and a landing that says 'unit tests pass' does not include it.

Wanted: the backend crate's own tests run in the workflow on both architectures. The cost is the question: building the crate's tests links against the renderer, so measure what it adds to the unit job with the renderer's build reused, before choosing where it runs. The renderer's own test suite stays out, as the rule says.

Also list the other crates of kit's workspace whose tests no job runs, with a line for each: run them, or say why not.

## Done when

- [x] The list of the workspace's crates with tests, and which job runs each
- [x] kit-backend-rune's tests in the workflow on both architectures, with the measured time added
- [x] Any test that fails when first run is named and fixed or made a task, never skipped silently

## Log

- 2026-12-23T17:42Z started
- 2026-12-23T17:43Z Started, on kit/t542-unit-tests. Read, not run: the backend crate has 42 tests in twelve files today, not seven.
  - Of the workspace's other crates, core, autocorrect, style-resolve and kit-macros have tests, and the unit job runs them. node-host, web, web-cef, vinput and web-probe have none.
  - A hosted job (gh-51397761641) runs the backend's tests for the first time in a workflow and measures their cost after the module's build, with the renderer reused.
- 2026-12-23T17:55Z First run of the backend crate's 42 tests in a workflow's container (gh-51397761641, Linux arm64): all pass, in under a second.
  - The cost is linking them with the renderer: 74 to 85 s as a step after the module's build, about 57 s in one call with the scrolling tool. Nothing of the renderer is compiled again.
  - Next: the same link with this crate not optimized, on both architectures.
- 2026-12-23T18:05Z On both architectures all 42 tests pass, and the link takes 17 s (arm64) and 19 s (x86_64) with this crate not optimized, against 77 and 86 s (gh-51400203052, gh-51400214190).
  - They are a stage of the build job, backend-tests, on kit/t542-unit-tests. The list of crates and jobs is in kit/docs/ci.md.
  - A last job proves the stage's own command, and that a broken test fails it (gh-51402272755).
- 2026-12-23T18:11Z checked: The list of the workspace's crates with tests, and which job runs each
- 2026-12-23T18:11Z checked: Any test that fails when first run is named and fixed or made a task, never skipped silently
- 2026-12-23T18:11Z The stage is proven by its own command (gh-51402272755, Linux arm64): 42 of 42 in 18 s, the files the build job hands over are the same bytes after it, and a test made to fail fails it.
  - Ready to land from kit/t542-unit-tests. The second item stays open until the workflow itself has run the stage on both architectures.
- 2026-12-23T18:32Z In the joint tree C (3703f545c). Kit run 51407557066 is the first of the workflow with the stage; its lines are read when it ends.
- 2026-12-23T19:02Z Tree C's run (51407557066, arm64) ran the stage in the workflow for the first time: backend-tests passed, 44 of 44 tests, 12 s in all.
  - Its conformance passed too: 260 passes, no failure, one known. x86_64 is still building.
- 2026-12-23T19:33Z checked: kit-backend-rune's tests in the workflow on both architectures, with the measured time added
- 2026-12-23T19:33Z The workflow has run the stage on both architectures (run 51407557066, tree C): 44 of 44 tests, 12 s on arm64 and 26 s on x86_64.
  - Nothing is left here for me: it is done once tree C is on main.
- 2026-12-23T19:34Z done

## Result

On main in 34845fe51: the backend's own 44 tests run in every build, 12 s on arm64 and 26 s on x86_64 (kit run 51407557066).
