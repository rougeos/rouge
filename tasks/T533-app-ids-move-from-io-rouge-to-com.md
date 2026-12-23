---
id: T533
title: App ids move from io.rouge to com.rougeos
status: done
owner: namespace agent
area: kit
created: 2026-12-22
updated: 2026-12-22T23:36Z
---

## Goal

The owner, 2026-12-22, answering T528: "For now: com.rougeos" (D227).

The prototypes and the framework's packages, docs and tests name the placeholder namespace io.rouge: about 80 lines under kit/ on the day of the decision.

One mechanical change moves them to com.rougeos, after the launch work (T486) is on main so that it conflicts with no branch in flight. The base system's own uses (its tests, two specs) are its coordinator's.

The launch work's own strings (the error names an app answers with on the bus) move on its branch before it lands.

## Done when

- [ ] No io.rouge left under kit/ and desktop/ on main; the full workflow green on the change
- [ ] kit/docs/changes.md tells an app's author the namespace and that an id under the old one must move

## Log

- 2026-12-22T22:20Z assigned: namespace agent
- 2026-12-22T22:20Z Handed out, now that the bar's branch has landed: 94 lines in 35 files under kit/ and desktop/ on main today. On its own branch, kit/t533-namespace; one remote job, then the coordinator gives its run. The launch work's two branches and the system values' touch a few of the same files and merge main after it.
- 2026-12-22T22:20Z started
- 2026-12-22T22:21Z Moved io.rouge to com.rougeos under kit/ (94 lines, 35 files; desktop/ had none), plus the D-Bus path /io/rouge/test/Launches and two malformed test ids.
  - One test expectation changed with the length: an id of 230 letters under the namespace is 242 characters, not 239.
  - changes.md has an Act entry; it names io.rouge twice, the old namespace, on purpose.
  - Pushed kit/t533-namespace, signed, [skip ci].
- 2026-12-22T22:22Z Merged main (task logs only); grep still clean. Remote job 20261222-222235-31ca started: typecheck, cli unit tests, kit-core unit tests, behaviour parts shell, shell-feed, menubar, shell-appearance, min-size, focus-at-start, lifetime, launches, template, start-failures, and conformance clean-install.
- 2026-12-22T22:40Z Remote job: cli unit tests failed on one line my search missed: a regular expression in create.test.mjs writes the id with escaped dots. Fixed and pushed; no other escaped form under kit/ or desktop/. The cli tests run again once the first job ends.
- 2026-12-22T22:43Z First remote job 20261222-222235-31ca: typecheck, kit-core (161 passed), behaviour parts (all PASS, 0 FAIL) and conformance clean-install passed; cli unit tests 26 of 27, the one fixed since.
  - Second job 20261222-224315-03ae runs the cli unit tests again.
  - Merged main again (T570 landed; its changes.md entry and mine both kept); no new io.rouge came with it.
- 2026-12-22T22:48Z Second remote job 20261222-224315-03ae: cli unit tests 27 of 27 passed. Branch head 21a788d3f (main merged). Ready for the coordinator's workflow run.
- 2026-12-22T22:49Z The agent's report: 94 lines in 35 files moved, none left but the changes.md entry that names the old namespace on purpose; one remote job green (kit-core 161, the behaviour parts that hold an id, the clean install) and the cli's tests 27 of 27 after one regular expression its first search had missed.
  - The coordinator started its hosted run with the x86_64 and macOS jobs, and reads it before landing.
- 2026-12-22T23:36Z done

## Result

Landed on main as bfa777b9.
Our apps' ids are under com.rougeos: the namespace kit-react checks and creates under, the framework's own apps and shell pieces, the test apps and their bus paths, and the docs.
Read by the coordinator: run 51190569145 on the branch at 21a788d3f, green on both architectures and macOS, no failure (arm64: conformance 252, unit-pictures 869, behaviour 416, 492, 596 and 457; x86_64 the same but for the 26 lines not judged by design).
Landed on top of the unit fix (T579), which came after that run: the landing checked that no old id is left under kit, desktop, apps or tools outside the change note (none), and the unit fix added no line that carries an id. The next run on main covers the sum.
The base system's and the apps' coordinators have the exact list of what changed.
