---
id: T2514
title: Two lines of the framework's whole run that hosted machines are said hardly ever to judge
status: in-progress
owner: t2330-app-icon
area: kit
created: 2026-12-29
updated: 2026-12-29T02:20Z
parent: T1394
---

## Goal

Find out, for blur-keep.cheaper and for dialogs.framework and dialogs.framework_before, whether a hosted machine can judge them at all.

One that it cannot judge becomes a FIGURE line and not a check, with the reason beside it.

## Done when

- [ ] For each line: what hosted runs say of it, on both processors, measured
- [ ] Each is judged on hosted machines, or is a FIGURE line with its reason

## Log

- 2026-12-29T02:19Z started
- 2026-12-29T02:20Z dialogs.framework and framework_before are judged on hosted machines: in the whole run 52421226673 (arm64) the part portal-dialogs ran both steps, every line PASS. The two UNJUDGED lines come from the desktop's workflow, which by design has no program for the framework's half.
  - blur-keep.cheaper in the same run: UNJUDGED, 'no frames recorded' (not a busy machine: other cores 0.0). Being measured on both processors (gh-52432254000, gh-52432267293).
