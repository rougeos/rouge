---
id: T113
title: In-use messages name the responsible app, across the whole system (D88)
status: in-progress
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-18T11:16Z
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
