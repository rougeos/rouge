---
id: T611
title: Image test: what the compositor offers a sandboxed app is a list in the repository, and a new global fails the test
status: done
owner: t611-offered
area: os
created: 2026-12-23
updated: 2026-12-25T12:25Z
---

## Goal

A sandboxed app is offered whatever the compositor offers every client: the compositor cannot yet tell a sandboxed client apart (the desktop's task T609 builds that).

Read from the compositor's source on 2026-12-23 by the desktop coordinator: nothing that reads the screen or injects input is offered to anyone today, and the layer shell and the painter protocol are kept to the shell's own processes.

So that this stays true without anyone reading the source at each pin, the image's graphics test lists what a sandboxed client finds in the compositor's registry and compares it with a list kept in the repository. A new global makes the test fail until someone has ruled on it and added it to the list.

It goes with the next compositor pin, which is also T609's before: the material is in the list, offered.

## Done when

- [x] The graphics test starts a sandboxed client, reads the compositor's registry from inside the sandbox and compares the names with a list in the repository; a name not in the list fails the test
- [x] The layer shell and the painter protocol are not in what the sandboxed client finds
- [x] The list says, for each global, who ruled that a sandboxed app may have it; the material is marked as waiting on the owner (T609)
- [x] os/docs/apps.md says what a sandboxed app is offered by the compositor and where the list is

## Log

- 2026-12-23T03:43Z Coordinator: the list has two columns from the start, per global: the rule for a client with no security context (a program of the image, or anything unsandboxed of the person's) and the rule for a sandboxed one; a third value, 'ours only', when T527's start-time half exists
- 2026-12-23T05:20Z Coordinator: for this list when it is written, from the desktop coordinator: the compositor does not implement text-input-v3 yet (the app model's row is corrected on main); its design comes with the emoji picker (kit T616) and will be something new a client receives from the compositor, brought to me and to both outside readers before any build. Until then GTK 4 and Qt 6 apps in our session have no input method
- 2026-12-23T06:55Z Coordinator: the owner has ruled on the window material, as relayed by the desktop coordinator (T609: 'Yes, every app may use it'). The list marks it as allowed by the owner, no longer as waiting. It arrives with the next desktop pin after 96c35739, so this test goes with that pin
- 2026-12-23T07:49Z Coordinator: a second global is coming: xdg_activation_v1 (T511's step 2), proposed for every app; kit was asked to put it to the owner first (D184)
- 2026-12-25T09:29Z assigned: t611-offered
- 2026-12-25T09:30Z started
- 2026-12-25T09:31Z Design read and sent to the OS coordinator; waiting for its answer before building.
  - The image's compositor is pinned at f30cfed2, whose table of globals equals origin/main's.
  - A recent green run's G19 evidence: a program finds 26 names, a Flatpak app 22, in a VM with no zwp_linux_dmabuf_v1.
- 2026-12-25T09:39Z Committed on base/offered-list (from b270bda2b), not pushed: waits for the OS coordinator to read it.
  - The list is os/tests/offered-globals: 30 globals, 26 a program may find with a real graphics card adding zwp_linux_dmabuf_v1, 22 of them an app's too.
  - Checked on the Mac: os/tools/offered-globals-check and its self-test, also from a shallow clone that lacked the pinned commit; an unfetchable commit and a removed name each fail it. The ceiling lint's self-test.
  - Not run: integrity G21 (os/tests/offered-guest.py). No image was built.
- 2026-12-25T09:41Z Pushed base/offered-list at 8e0217ff0 after the OS coordinator read 5c7d7cb16: run 51764499308, [lint] [integrity:play]. Waiting for it, 40 minutes at most.
- 2026-12-25T10:18Z Run 51764499308 passed the 40-minute end of the wait: the image job took 32 minutes, the play group started at 10:11 UTC and is still running, lint (sources) is green. Waiting once more, 15 minutes at most.
- 2026-12-25T10:28Z Run 51764499308: every check of G21 green but the two of the portal's sub-sandbox, which left no file and no window; the cause is not in the evidence. G21 took 17 s, about 15 of them that wait; the play tests 512 s, the group's job 15.2 minutes.
  - Repaired once and pushed: one folder for the sub-sandbox, and on a failure the verbose portal's journal in the evidence.
- 2026-12-25T11:01Z The second run (51770613730) was red on the same two checks, and its log said why: the fault is the test's.
  - The test asks Flatpak's portal for the stricter sandbox through systemd, which replaced parts of the script before it ran. So the portal was asked to start an empty command.
  - Everything the list is for passed: a program and a sandboxed app are offered exactly what the list says, and an app does not get round it.
  - Repaired in one line. The full run of the combined branch (T1549) shows it.
- 2026-12-25T11:01Z Run 51770613730 is red in the same two checks of G21, and its journal gives the cause: a fault in the test. systemd-run replaces ${...} in the script given to it as an argument, so the words asked of the portal were empty. The sub-sandbox started through the security context and ran the app's own command.
  - Seen with systemd-run on the build machine: run from a file the words come out as written, given as an argument they do not.
  - The repair is committed and not pushed: a second red goes to the OS coordinator first.
- 2026-12-25T11:55Z base/joint-2's full run 51774476657 (4f8a7c1db): G21 passes, in 2.0 s. A program, a Flatpak app and the portal's sub-sandbox each find the list's names; the two sandboxed ones are known by the app's id, each with its own instance. The play tests took 469 s, the group's job 746 s (12.6 minutes). The run is red in another group, integrity machine.
- 2026-12-25T11:55Z checked: The graphics test starts a sandboxed client, reads the compositor's registry from inside the sandbox and compares the names with a list in the repository; a name not in the list fails the test
- 2026-12-25T11:55Z checked: The layer shell and the painter protocol are not in what the sandboxed client finds
- 2026-12-25T11:55Z checked: The list says, for each global, who ruled that a sandboxed app may have it; the material is marked as waiting on the owner (T609)
- 2026-12-25T11:55Z checked: os/docs/apps.md says what a sandboxed app is offered by the compositor and where the list is
- 2026-12-25T12:25Z done

## Result

On main since 2026-12-25. What the compositor offers is a list in the repository. The first minute of every run checks it against the desktop's table, and test G21 checks it in the running image: a program, a sandboxed app and the portal's stricter sandbox each find what the list says.
