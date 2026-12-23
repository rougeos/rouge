---
id: T633
title: Desktop pin 96c35739 in the image: Files in the bar, launch trace lines in G8
status: done
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T08:38Z
---

## Goal

The desktop's pin in the image moves from aaa818af to 96c35739, the commit the desktop coordinator named on 2026-12-23.

It brings: Files named in the bar, with app ids read from each app's declaration (ed451b36); a popup that slides below the bar, with overlay surfaces compiled in and off unless asked for (5e019449); and two trace lines an app of ours prints when KIT_TRACE_LAUNCH is set, first-commit and first-frame (96c35739).

With it: image test G8 prints those two lines for Files' cold start, and the lint step that self-tests the desktop entries check (base/default-apps, e80f843e) rides the same run.

## Done when

- [x] The seven desktop elements are pinned to 96c35739 and build on both architectures
- [x] G1 to G10 pass on the pin, and G8 prints first-commit and first-frame for Files' cold start; the lines are sent to the desktop coordinator
- [x] The desktop entries check's self-test runs in the lint job and passes
- [x] Landed on main on a full run read by the coordinator; the apps and desktop coordinators told
- [x] Files' cold first frame read on the lab PC from the published image, sent to the desktop coordinator

## Log

- 2026-12-23T06:08Z started
- 2026-12-23T06:11Z The seven elements moved to 96c35739 (eight lines, as c80e0723f). What the range changes for the elements:
  - No change to kit/Cargo.lock or desktop/compositor/Cargo.lock; kit/system/Cargo.lock gains only the path package kit-system-fake-player (not built by kit/system.bst, which builds -p kit-system).
  - kit/system vendored here with cargo vendor --locked at both pins, digest computed with the plugin's own tree_digest: 5f501f5b at both, 81 crates, the element's ref unchanged. kit/system/README.md still lists 58 built crates.
  - The menu bar now declares @rouge-kit/system, one of kit's own packages, which node-modules.mjs links from the tree: no outside npm package.
  - backend-rune's new overlay-surfaces feature is not enabled by the image's build (--no-default-features --features hunspell), so it is not compiled into the image's module.
- 2026-12-23T06:13Z Pushed base/desktop-pin3 (3 commits over 13b2c022a, full run, no job words): 029a07178 the pin, 8418a946a G8's cold start with its trace lines and the docs, d01ebe296 the branch in base.yml's trigger line.
  - G8's cold start: at the end of the second session (after G10), KIT_TRACE_LAUNCH=1 set in the user's manager for that start only, Files' unit stopped, then the session's Activate makes the bus start it. One window in a new process is judged; first-commit and first-frame are printed from the unit's journal, recorded, not judged ('not seen' after 30 s).
  - G8 had no earlier cold start of Files or trace line: at sign-in Files starts windowless, and its earlier windows open in that running process, so their ms would count from sign-in.
  - Run 51263598847 started; waiting on it (about 60 min).
- 2026-12-23T06:22Z Resumed after a usage stop, on the coordinator's word. My waiter on run 51263598847 is still alive (one call every two minutes); waiting on the run.
- 2026-12-23T06:25Z Resumed after a second interruption, on the coordinator's word. Checking the waiter on run 51263598847, then reading the run.
- 2026-12-23T07:19Z Run 51263598847 (d01ebe296, full, 64.8 min) passed on every job that ran, and its graphics log was read: 10 results, 0 failed, errored or inconclusive; G1 to G3 and G5 to G10 pass, G4 is a recorded one.
  - G8's cold start: first-commit 103.2 ms, first-frame 134.7 ms (x86_64 VM, software rendering). One window, a new process, 2 s in all.
  - Each line came twice for the one window (103.2 and 103.3; 134.7 and 135.0). From the source: WINDOW_OPEN is set before the open request is queued, so a batch already waiting is traced, then the open resets the flag and traces again. For the desktop coordinator.
  - The figure starts in launch.mjs, after the kit-react script and Node's own start; only the process is cold, not the page cache.
  - The seven elements built on both architectures at 96c35739, their three Cargo sources vendored again to the refs. The desktop entries check's self-test passed in the x86_64 lint job.
  - A last commit, [skip ci], corrects one comment in integrity.py and the docs; the test's code is the same as the run's.
  - Ready for the coordinator's review. Not done here: the reading on the lab PC, and telling the other coordinators.
- 2026-12-23T07:21Z Coordinator: landed on main as d2087c0bd on run 51263598847, read job by job. Left: Files' cold first frame on the lab PC once main has published
- 2026-12-23T07:21Z checked: The seven desktop elements are pinned to 96c35739 and build on both architectures
- 2026-12-23T07:21Z checked: The desktop entries check's self-test runs in the lint job and passes
- 2026-12-23T07:21Z checked: Landed on main on a full run read by the coordinator; the apps and desktop coordinators told
- 2026-12-23T08:38Z checked: The seven desktop elements are pinned to 96c35739 and build on both architectures
- 2026-12-23T08:38Z checked: G1 to G10 pass on the pin, and G8 prints first-commit and first-frame for Files' cold start; the lines are sent to the desktop coordinator
- 2026-12-23T08:38Z checked: The desktop entries check's self-test runs in the lint job and passes
- 2026-12-23T08:38Z checked: Landed on main on a full run read by the coordinator; the apps and desktop coordinators told
- 2026-12-23T08:38Z checked: Files' cold first frame read on the lab PC from the published image, sent to the desktop coordinator
- 2026-12-23T08:38Z OS coordinator: main's run 51275006504 on d2087c0bd is green, every job read; G1 to G10 pass (G4 recorded). In the VM: first-commit 244 ms, first-frame 283 ms from the launcher.
  - On the lab PC, from the call to the first frame on screen: 227 and 259 ms with nothing cached, 148 and 147 ms with Files' own files cached.
  - Found on the way and given to the desktop as T693: three starts in a minute lock Files out for up to two minutes
- 2026-12-23T08:38Z done
