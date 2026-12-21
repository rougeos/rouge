---
id: T287
title: App logic in controller hooks that can be mocked; guidelines a reviewer can check against
status: in-progress
owner: guidelines agent
area: kit
created: 2026-12-21
updated: 2026-12-21T03:55Z
---

## Goal

Owner, 2026-12-21, answering T161: 'In general, let's also keep the idea of having the business logic in hooks that can be mocked, like in [the reference app].

This makes it possible to easily show even complex apps on canvas with fake data by just mocking the controller hooks but keeping 100% of the UI logic.

[...] Let's also make sure to write good guidelines for everything in docs so that agents can in the future review new additions against these.'

The pattern written as a guideline with a worked example in our own code, a way for the canvas to swap a controller hook for a fake one, and the component and app guidelines gathered so that a reviewer can check an addition against them.

## Done when

- [ ] A guideline in kit/docs for where an app's logic lives (controller hooks apart from the components that show their result), with the rule, a template, and what a reviewer checks;
  - the names settled in T161 (defaultValue, isInitiallyOpen) and the code view's exception recorded as decided
- [ ] The canvas can show a whole app screen with a controller hook replaced by a fake one; the Tasks app (or one screen of it) converted as the worked example, its real behavior unchanged; a check holds it
- [ ] One review checklist that gathers the rules for components and apps, each rule pointing to its section; read by the coordinator and on main

## Log

- 2026-12-21T03:17Z started
- 2026-12-21T03:21Z Read component-style.md, the canvas README, the Tasks app and the reference app's rules and a few screens (controller hooks beside their components, fakes swapped per canvas frame).
  - Outline sent to the coordinator: controller() with a context of fakes, the whole Tasks app converted into five controllers, a tree-equality check.
- 2026-12-21T03:29Z Built: controller()/fake()/realOf()/<Fakes> in @rouge-kit/react (src/fakes.tsx) with a unit check (5 pass on the remote machine);
  - the Tasks app's reads and writes moved into five controllers (useTaskFolder, useTaskList, useTaskDetails, useTaskAnswer, useNewTask);
  - typecheck clean. The tree check (apps/tasks/test/controllers.test.mjs: real controllers over the fixture against fakes replaying their values over an empty database) passes in 5 states, and fails in the 4 states that show a task when Details reads its row around its controller.
- 2026-12-21T03:36Z Remote machine, at b577d402: typecheck clean; npm test all pass; the Tasks behaviour suite 95 PASS, 0 FAIL (the real app, real input, tools/task writing);
  - all 14 Tasks canvas entries render in a headless snapshot (5 new, with fakes); the doc's template compiles and passes the structure check.
  - Pushed for the workflow run.
- 2026-12-21T03:55Z Workflow run 50722279992 on 6322ddc9 passed (arm64: build, unit-pictures, conformance, both behaviour shards).
  - Read the new entries' pictures from it (light and dark): the long question wraps, the sending form is disabled, both failures show their reason.
  - Then a last commit (comments on the fakes; New Task's made-up reason no longer names another area) for a final run.
