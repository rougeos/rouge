---
id: T533
title: App ids move from io.rouge to com.rougeos
status: in-progress
owner: namespace agent
area: kit
created: 2026-12-22
updated: 2026-12-22T22:20Z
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
