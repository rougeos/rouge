---
id: T071
title: Lists check: the glide cases sometimes find the list not gliding
status: in-progress
owner: scrolling agent
area: kit
created: 2026-12-17
updated: 2026-12-17T07:15Z
---

## Goal

In the components behaviour suite, lists.py's glide cases (regroup, remount, rekey during a glide) fail as a group for one kind of list per run with "not gliding at the change" and scroll [0, 0]: the fling the check sends did not move the list, so the case has nothing to judge. Seen for the virtual list on one run (machine under load, tree without the glide fix) and for the template list on the next (quiet machine, tree with the glide fix, T066), 3 cases each; the other kinds pass in the same runs, and the same checks passed on the run before. Find why the fling does not take (the pointer not over the list, the events' timing against the new release estimate with its 2 ms minimum gap and 0.2 s reset, a first scroll swallowed), make the case set up what it depends on and retry or fail with the reason, and say whether the product has a fault here: a fling that sometimes does not glide on Linux would be one, and after T066 that question is real.

## Done when

- [ ] The cause, reproduced.
- [ ] lists.py passes 5 runs in a row on main, alone and with a compile running beside it.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-17T06:15Z started
- 2026-12-17T06:17Z Reproducing on main (415cb88) in the build machine: lists.py glide cases, three runs, with the window's scroll events and offsets recorded.
- 2026-12-17T07:06Z Not reproduced on main in the build machine: lists.py alone passed 3 runs (glide cases only), 2 full runs, and 3 full runs beside a compile looping from scratch. Found on the way: each event of the check's flick is 360 pt (6 events, 2160 pt in 50 ms), so the list reaches its end during the fingers in every case, with or without T066. Now running the suite as the coordinator does (behaviour.sh, one session for every part, lists.py last), with diagnostics.
- 2026-12-17T07:15Z coordinator: the first run of the checks on GitHub Actions on today's main (run 49995057481) shows it on a quiet machine: behaviour on x86_64, 404 PASS and 8 FAIL, all lists.tmpl.*.glide from add-mid on (scroll [0, 0], not gliding at the change); behaviour on arm64 in the same run, 412 PASS, with lists.tmpl.rekey.glide gliding to [360, 916]. So it is not load. The x86_64 behaviour log is the artifact kit-logs-behaviour-X64 of that run.
