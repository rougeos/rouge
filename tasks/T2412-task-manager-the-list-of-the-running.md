---
id: T2412
title: Task Manager: the list of the running copies of each app, to read
status: in-progress
owner: t1897-show
area: kit
created: 2026-12-28
updated: 2026-12-29T20:10Z
blocked: Waits for Task Manager to read the list in the image (area apps).
parent: T1151
---

## Goal

Task Manager shows one total for each app. It wants to show the copies behind it.

This is the part of T1151 that only reads. Quit and Force Quit stay in T1151, with T662.

A copy keeps the name from the moment the desktop saw it start, also when another version is installed under the same id (T2233). A copy whose start nobody saw has the id alone.

## Done when

- [ ] The system's Task Manager reads the running copies of each app: the service manager's launch id, the app, the name from the start, the start time, and whether it is the installed version still
- [x] A copy that ends or starts is told at once; an id is never used for another copy
- [ ] No sandboxed app reads the list; nothing in it can end anything
  - A program outside a sandbox could ask the service manager itself, so "the system's own" is not a gate (Kit coordinator, 2026-12-28).

## Log

- 2026-12-28T15:04Z Interface sent to the apps and Kit coordinators; building after both answer, on main once the 63rd is there.
- 2026-12-28T15:05Z started
- 2026-12-28T15:12Z Built on kit/t2412-copies ba12cdcc0 (ground origin/kit/joint-63): apps.copies, the desktop's record of each start it sees, the two-unit link by process only. Node tests of packages/system 459 pass, 47 skipped; faults seen red on the Mac. The helper's Rust is in hosted run gh-52323154790.
- 2026-12-28T15:17Z reworded item 3 of 'Done when'; it was: No app but the system's own reads the list; nothing in it can end anything
- 2026-12-28T15:17Z Hosted run gh-52323154790 at ba12cdcc0, arm64: kit/system cargo tests pass (24 and 126); tests/units.py 57 pass, 0 fail; with a read unit's service not asked for MainPID 1 fails, with no start time 2 fail. clippy and rustfmt are not in that toolchain, and the tree is not rustfmt-clean before this change, so neither was checked.
  - Not verified: the two-unit link and 'runs the installed version' against a real systemd and Flatpak; the desktop's record in a running session.
- 2026-12-28T15:26Z Seen on a hosted arm64 runner with a real user service manager and Flatpak (throwaway branch trial/t2412-seen, never merged; runs 52324472943, 52325240561): the service's MainPID is flatpak run, which moves into its scope and execs bwrap, so the link holds. Two launches as the launcher starts them and one from a terminal are three rows; a launch is one row from the first, joined about 1 s after its scope appears, never marked unsure; memory and cpu follow 1-2 s later; 'installed version' turns false after an update of the real installation.
  - Changed by it (f4613ff59): a launch once seen whole keeps its id as it ends.
  - For T1151: stopping the desktop's unit alone leaves the sandbox running; ending a copy ends every id in starts.
  - Not seen: a sandbox made by Flatpak's portal (the app's flatpak-spawn started none on the runner).
- 2026-12-28T15:32Z From t2301-status-icons: our Flatpak (1.18.6 with the base's patch) numbers a scope by the instance, Ubuntu's 1.14.6 (my trial) by the process. The link reads processes, not the number, so it does not depend on it; it has still not been seen on our own Flatpak (T853 on the image).
- 2026-12-28T16:12Z Checked on the 63rd's content: head bd4e88686, base 8f2aa4d65. gh-52331300552, arm64: clippy (warnings as errors) on kit/system clean; cargo tests pass (24 and 128); units.py 57 pass, 0 fail; types ok; dock, notices and apps-again 100 pass, 0 fail, 0 unjudged.
  - The Node tests of packages/system ran there before the native module was built: 28 fail for that, the same names at the base, none of them new; on the Mac the merged tree is 462 pass, 0 fail, 47 skipped.
  - Format is not gated by any run, and the two Rust files were not rustfmt-clean before.
- 2026-12-28T16:12Z checked: A copy that ends or starts is told at once; an id is never used for another copy
- 2026-12-28T16:12Z checked: No sandboxed app reads the list; nothing in it can end anything
- 2026-12-28T16:12Z unchecked: No sandboxed app reads the list; nothing in it can end anything
- 2026-12-28T16:12Z Item 2 is ticked (tests and the real service manager). Item 1 waits for Task Manager to read it (apps). Item 3 is left open: a sandboxed app has neither the manager nor the control groups by construction, and nobody has run the reader inside a sandbox.
- 2026-12-28T17:17Z On main with the 64th build (642944739). The list of the running copies can be read. Left: Task Manager reads it in the image.
- 2026-12-28T18:57Z blocked: Waits for Task Manager to read the list in the image (area apps).
- 2026-12-29T20:10Z From Apps: on image 28 one of two copies was ended and the other lived on (T853). The label of an older version and the sandbox's mark are still to be seen there.
