---
id: T113
title: In-use messages name the responsible app, across the whole system (D88)
status: in-progress
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-18T12:35Z
---

## Goal

From the kit coordinator, for the OS coordinator. D88 (owner, 2026-12-17): "We should never present dialogs like X port is already in use or Y file is in use and cant be deleted without also naming the responsible app. These messages are useless to users and frustrating." The kit coordinator first recorded it among the desktop's guarantees (specs/15) with a kit task (T111); the owner then said: "For D88, I meant this more as an OS principle than a kit principle." So it is yours: a principle for everything the system says, wherever it is said (the desktop, the command line, the agent manager, logs an agent reads, system services), and the base system is what must be able to answer who holds a file, a port, a device or a lock, as an app the user knows and not a process number. Proposed for you to decide: where the principle sits in your specs (the record D88 and the question Q203 are in the kit range only because of where it was first written; take them, move them or renumber them as you see fit), and what the system offers so that every part can name the holder. Kit's part stays T111: the framework's interface for asking and its standard error dialog, built on whatever you provide.

## Done when

- [x] The principle is in the OS specs where it belongs, and D88 and Q203 point there.
- [ ] A design for how any part of the system finds who holds a file, a port, a device or a lock and names it as an app, including what is said when there is no app to name (Q203).
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-18T00:26Z Taken by the OS coordinator. The principle is now in the vision (specs/00-vision.md, among the owner's refinements), which is where the rules for the whole OS sit; D88 keeps its number and its record points there too. Q203 stays where it is and becomes the OS coordinator's. The design (how any part of the system finds the holder of a file, a port, a device or a lock and names it as an app) is queued behind the pieces in flight; it leans on the app model, where each app's processes are in the app's own scope (task T091)
- 2026-12-18T00:26Z checked: The principle is in the OS specs where it belongs, and D88 and Q203 point there.
- 2026-12-18T00:26Z assigned: os coordinator
- 2026-12-18T00:35Z Design for who holds a file, a port, a device or a lock, and what is said when no app holds it: in build/guarantees-design/design.md section 1 (with T114's design), ready for the coordinator's review
- 2026-12-18T09:01Z Steps 2 and 3 of spec 32 section 8 handed to an agent by the coordinator (branch base/who): the rule from cgroup to subject, the rouge-who service with its caller check, Holders for files, mounts, ports and locks, the who-holds command, and VM tests
- 2026-12-18T09:01Z started
- 2026-12-18T09:16Z Started steps 2 and 3 of spec 32 section 8 on branch base/who: crate os/who (rule, Identify, caller check, Holders walk, sock_diag, Varlink server, client, who-holds) being written; unit tests next, then element and a VM part in the accounts suite
- 2026-12-18T09:35Z Pushed base/who (464d7552): crate os/who (13 unit tests pass in a Fedora build machine; smoke-tested by hand there), element rouge/who.bst, socket enabled by preset, VM part W (W1-W9) in accounts.yml as its own job. Base run 50267516791 started
- 2026-12-18T10:28Z Run 50267516791: build, lint, integrity (S1 with the new preset line), accounts O/short and updates all pass; part W failed W1-W7: the liveness check used pidfd_send_signal(0), which gives EPERM without CAP_KILL for another user's process (fixed: only ESRCH means ended); our kernel has no inet_diag handler (ENOENT), so ports now fall back to /proc/net; the test app's Python was run with -I, which ignores PYTHONHOME. W8 (inhibitor) and W9 (cost: service median 8 ms, max 41 ms over 61 calls, 239 processes) passed. Pushed the fixes
- 2026-12-18T11:16Z Run 50276200520: everything passes but W2 (folder beneath: a working folder on a mount under the folder was not matched) and W5 (a Flatpak sandbox's copy of a mount is a slave of the host's, so not a holder: the test expected otherwise). W1, W3, W4, W6, W7, W8, W9 pass; Holders costs 3-11 ms in the service (median 8). Fixed both, spec 32's ASSUMED lines corrected; pushed round 3
- 2026-12-18T12:05Z Run 50283952890: W1-W9 all pass. accounts O failed on F5 alone (the Flatpak test's clear-env sub-sandbox wrote nothing in 15 s; nothing of rouge-who is in that path, and main's run 50275257860 passed it): re-running the failed jobs to see if it recurs
- 2026-12-18T12:24Z Run 50283952890 attempt 2 passes whole (accounts O's F5 passed on the re-run: a flake of the Flatpak sub-sandbox test, not of this branch). W1-W9 pass. Spec 32's cost line updated ([skip-free] docs commit 3162fc6e pushed, no build). Work done on base/who for the coordinator's review
- 2026-12-18T12:34Z First round read by the coordinator (branch base/who, run 50283952890 green, W1 to W9 pass; a Holders call costs 3 to 16 ms): not merged yet. An outside review (Astra 6.3, read-only) found faults of correctness: a holder's PID can be reused before it is named; a program mapping a file in a btrfs snapshot is reported as mapping the live file; a search that failed can come back as 'nothing holds it'; a disk's node does not bring the holders of the file systems mounted from it. It declined to judge the caller check as a security matter; a second reviewer (Gemini) is reading for that, and the coordinator's own reading of the caller check and the path handling found them careful. One fix round asked, then the merge. For later, batched with another kernel change: socket diagnostics are not in our kernel (ports are read from /proc/net meanwhile)
- 2026-12-18T12:35Z Review round from the coordinator (outside review by Astra 6.3): process identity across the walk, btrfs snapshots in maps, failures never reported as nothing holds it, block-device targets with their mounted file systems, and smaller points; merged origin/main into base/who
