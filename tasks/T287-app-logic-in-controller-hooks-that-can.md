---
id: T287
title: App logic in controller hooks that can be mocked; guidelines a reviewer can check against
status: done
owner: guidelines agent
area: kit
created: 2026-12-21
updated: 2026-12-21T04:25Z
---

## Goal

Owner, 2026-12-21, answering T161: 'In general, let's also keep the idea of having the business logic in hooks that can be mocked, like in [the reference app].

This makes it possible to easily show even complex apps on canvas with fake data by just mocking the controller hooks but keeping 100% of the UI logic.

[...] Let's also make sure to write good guidelines for everything in docs so that agents can in the future review new additions against these.'

The pattern written as a guideline with a worked example in our own code, a way for the canvas to swap a controller hook for a fake one, and the component and app guidelines gathered so that a reviewer can check an addition against them.

## Done when

- [x] A guideline in kit/docs for where an app's logic lives (controller hooks apart from the components that show their result), with the rule, a template, and what a reviewer checks;
  - the names settled in T161 (defaultValue, isInitiallyOpen) and the code view's exception recorded as decided
- [x] The canvas can show a whole app screen with a controller hook replaced by a fake one; the Tasks app (or one screen of it) converted as the worked example, its real behavior unchanged; a check holds it
- [x] One review checklist that gathers the rules for components and apps, each rule pointing to its section; read by the coordinator and on main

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
- 2026-12-21T04:15Z Workflow run 50724492897 on 44f262fe (branch head) passed: arm64 build, unit-pictures, conformance, both behaviour shards. Finished; report sent to the coordinator. Not marked done.
- 2026-12-21T04:17Z Landed on main (signed) from 44f262fe; run 50724492897 read by the coordinator: green on arm64.
  - The coordinator read fakes.tsx whole: one context read per controller call, a remount only when the set of faked controllers changes.
  - Main's own run is to be read; the decision record and the AGENTS.md lines follow.
- 2026-12-21T04:18Z Second request from the coordinator:
  - merged main,
  - wrote decision record D209 (logic in controller hooks; the direction is the owner's, the mechanism the implementing agent's design accepted by the coordinator),
  - added its rows in the decisions index and the open-questions list,
  - a decided note in spec 13 section 4,
  - three lines in AGENTS.md's Components,
  - and fixed the style and canvas READMEs,
  - which still offered className for styling.
  - Docs only, [skip ci]; head f1ccf37d.
- 2026-12-21T04:19Z D209, the AGENTS.md lines and the two README fixes landed on main (signed).
  - The coordinator read the AGENTS.md lines and the record's statement: the direction is the owner's, the mechanism is labeled as not put to the owner.
- 2026-12-21T04:25Z checked: A guideline in kit/docs for where an app's logic lives (controller hooks apart from the components that show their result), with the rule, a template, and what a reviewer checks;
- 2026-12-21T04:25Z checked: The canvas can show a whole app screen with a controller hook replaced by a fake one; the Tasks app (or one screen of it) converted as the worked example, its real behavior unchanged; a check holds it
- 2026-12-21T04:25Z checked: One review checklist that gathers the rules for components and apps, each rule pointing to its section; read by the coordinator and on main
- 2026-12-21T04:25Z done

## Result

An app's logic lives in controller hooks that the canvas can replace with fakes (D209).

- The rule and a template: kit/docs/app-structure.md; three lines in AGENTS.md, Components.
- The mechanism: controller(), fake() and Fakes in the React package; one context read per controller call in a shipped app.
- The Tasks app is converted (five controllers) and has five canvas entries for states a fixture cannot reach.
- One review checklist of 63 rules: kit/docs/review-checklist.md.

Checked by the coordinator: the branch's run green on arm64; the entry 'An answer that failed' rendered from main shows the real window over fake data with the writer's refusal under the form.

Left: the older apps that read live queries from components (the demo, the files and messages prototypes) are named in the doc and not converted; the owner's running Tasks app is the older build until it is restarted.
