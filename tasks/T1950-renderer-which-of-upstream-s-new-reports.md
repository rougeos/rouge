---
id: T1950
title: Renderer: which of upstream's new reports are in the code we run
status: done
owner: t1950-upstream
area: kit
created: 2026-12-27
updated: 2026-12-27T07:09Z
parent: T385
---

## Goal

Upstream's main line has not moved since 2026-12-23, 23:24 UTC. In its place its issue list grew: about 300 new reports and 112 proposed repairs in three days, none of them merged. Most come from one machine-made audit.

Some of these reports are about code that we run too. This task finds which, and prepares the few small repairs worth having before the planned move in January (D215: security repairs are picked in between).

The owner, 2026-12-27 UTC:

"How has rune moved these past few days? Evaluate whether it's time for a new rebase."

## Done when

- [x] Every report and proposed repair since 2026-12-23 is sorted: code we run at our pin, or not, and why
- [x] Those in code we run are ranked by what a person or an app could meet, each checked in the source of our pin
- [x] The few worth having now are patches that apply to our pin and to the ones that wait, each with a check that fails without it
- [x] The reading is on main as kit/docs/renderer-upstream/2026-12-27.md, with the advice for January

## Log

- 2026-12-27T04:26Z assigned: t1950-upstream
- 2026-12-27T04:26Z started
- 2026-12-27T04:31Z Fetched 413 new upstream issues and pull requests (read only); sorting by script, then reading at our pin.
- 2026-12-27T04:35Z Sorted 413 reports and proposed repairs: other platforms and crates we do not compile set aside by script, the rest triaged against the source of our pin. Ranked list sent to kit-coordinator; waiting for which to patch.
- 2026-12-27T04:36Z Draft of kit/docs/renderer-upstream/2026-12-27.md committed and pushed on kit/t1950-upstream-reports. No patch prepared yet: waiting for the choice.
- 2026-12-27T05:17Z Renderer: two ordinary repairs written and seen to work (a surface frame pushed late: 30, 27, 13 of 3000 lost without, 0 with, run gh-52059141691; a new font asks for one frame: its test fails without), in kit/patches/rune/proposed on the work branch. #12020 is not in our pin. The other chosen items are with the coordinator.
- 2026-12-27T05:28Z All the chosen renderer repairs are written and checked on the pin's next base; each check was seen to fail without its repair. Handed to the coordinator for the next pin.
- 2026-12-27T07:09Z checked: Every report and proposed repair since 2026-12-23 is sorted: code we run at our pin, or not, and why
- 2026-12-27T07:09Z checked: Those in code we run are ranked by what a person or an app could meet, each checked in the source of our pin
- 2026-12-27T07:09Z checked: The few worth having now are patches that apply to our pin and to the ones that wait, each with a check that fails without it
- 2026-12-27T07:09Z checked: The reading is on main as kit/docs/renderer-upstream/2026-12-27.md, with the advice for January
- 2026-12-27T07:09Z done

## Result

Read, and what was worth having now is in: the renderer's version of 2026-12-27 (pin-2026-12-27w) carries the chosen repairs, each with a check that fails without it, and is on main with the desktop's thirty-eighth build (6c6f47353).

The reading is kit/docs/renderer-upstream/2026-12-27.md. Its advice: do not move now, keep the window of 4 to 18 January (T385).
