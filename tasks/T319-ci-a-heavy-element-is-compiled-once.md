---
id: T319
title: CI: a heavy element is compiled once across runs of main
status: done
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-25T21:28Z
---

## Goal

A heavy element is compiled once.

From the weekly review (T259), measured on 2026-12-19: the aarch64 kernel was compiled in four runs of main in a row (87 to 122 minutes each), Node twice and the desktop's module twice, because each run started before the one ahead had saved its cache entry. 27 of 59 runs of main that week took over 70 minutes (median 57).

Two forms: a run of main that finds a heavy entry missing waits, with a limit, for a run already building it; or, at no cost in code, a merge that brings a cold heavy element is pushed alone and nothing else is merged until its entry is saved. The second is the coordinator's rule from today.

## Done when

- [x] A run of main does not compile the kernel, Node or the desktop's module while another run of main is already compiling the same entry; shown on a real case, with the wait bounded

## Log

- 2026-12-21T10:15Z Coordinator: the owner, 2026-12-21, in the session: 'What can we do to limit the churn of useless builds on main?' and 'We get free builds, but we should still take steps to ensure we don't do builds for 0 reason. Maybe the full image builds get triggered manually or something?'
  - measured since 2026-12-19 (two working days): 31 runs of the build workflow on main and 69 on work branches; of main's, 22 started while an earlier run of main was still going, 17 were followed by a newer one within 45 minutes, and 6 changed only tests, tools or the workflow
  - proposed to the owner: on main one run at a time and at most one waiting, a newer push replacing the waiting one (what the framework's workflow does), which also ends the repeated cold compiles this task is about; documentation under os/ starting no run; on work branches, a push naming the jobs it wants and a full run once before the merge
  - waiting for the owner's word between that and starting main's runs by hand
- 2026-12-21T10:35Z Coordinator: landed with T277's merge: main's runs go one at a time with at most one waiting, and a change of Markdown alone under os/ starts no run. The third rule (a branch push names its jobs) is T327, in work
- 2026-12-25T21:28Z Checked on ten full runs of main in a row (2026-12-23 23:25 to 2026-12-24 10:13): each started seconds after the last job of the one before had ended, so none compiles what another is compiling. A newer push takes the place of the one that waits.
- 2026-12-25T21:28Z checked: A run of main does not compile the kernel, Node or the desktop's module while another run of main is already compiling the same entry; shown on a real case, with the wait bounded
- 2026-12-25T21:28Z done

## Result

Main's runs go one at a time, with at most one waiting. Ten runs in a row never overlapped, so the kernel, Node and the desktop's module are no longer compiled twice side by side.
