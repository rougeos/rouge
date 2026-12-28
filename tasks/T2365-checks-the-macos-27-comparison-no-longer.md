---
id: T2365
title: Checks: the macOS 27 comparison no longer holds up the next run on main
status: done
owner: t2365-mac27
area: kit
created: 2026-12-28
updated: 2026-12-28T14:28Z
---

## Goal

When a build of the framework runs on main, its last job compares the same checks on macOS 27. It decides nothing, but main's next run waits until it has ended: 7 to 12 minutes each time, measured by the apps' coordinator on 2026-12-28 (runs 52272744577 and 52263335227).

It becomes a workflow of its own that starts after the run, takes that run's built module, and has a queue of its own, so that main's next run starts as soon as the jobs that decide have ended.

Asked for by the lead coordinator, 2026-12-28.

## Done when

- [ ] On main the macOS 27 checks run after the kit run has ended, in a workflow of their own, with the module and the check programs that run built
- [ ] A new run on main starts while the macOS 27 checks of the one before are still going
- [ ] Its result is found by the commit it checked, in the tools that read runs (ci status, wait) and in the docs
- [ ] A branch that asks for macOS still gets it

## Log

- 2026-12-28T10:47Z assigned: t2365-mac27
- 2026-12-28T10:47Z started
- 2026-12-28T11:12Z Built on kit/t2365-mac27 (7925e24af): the macOS checks are the action kit-mac-checks, run by kit.yml on 15 and (branches) on 27, and by the new kit-macos-27.yml after a run of main. Node tool tests pass here. Trial run with ci macos started.
- 2026-12-28T12:21Z Trials done, head 7925e24af, ready for the coordinator. Run 52282942206: same check lines as main on 15 and 27. Run 52289291705 (fault in first-content): later checks still ran. Runs 52289280219 and 52293747710: kit-macos-27 judged a run's module, and said 'not checked' with no artifact. The workflow_run trigger itself can only be seen after landing.
- 2026-12-28T12:46Z Handed over: kit/t2365-mac27 at 7925e24af, pushed. Left: land it, then look at main's first kit-macos-27 run. Notes in build/kc/handoff/t2365-mac27.md.
- 2026-12-28T12:47Z On main: 5014789ea. Still to be seen at main's next kit run: a kit-macos-27 run starts by itself, ci status main names it, and the run after does not wait for it.
- 2026-12-28T14:28Z done

## Result

On main (5014789ea) and seen working: after each kit run of main, a workflow of its own checks macOS 27 and names the run it judged. It followed the 57th, the 58th and the 59th build's runs; the last two passed.
Main's next kit run had begun its jobs while those checks were still going.
