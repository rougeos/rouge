---
id: T633
title: Desktop pin 96c35739 in the image: Files in the bar, launch trace lines in G8
status: in-progress
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T06:25Z
---

## Goal

The desktop's pin in the image moves from aaa818af to 96c35739, the commit the desktop coordinator named on 2026-12-23.

It brings: Files named in the bar, with app ids read from each app's declaration (ed451b36); a popup that slides below the bar, with overlay surfaces compiled in and off unless asked for (5e019449); and two trace lines an app of ours prints when KIT_TRACE_LAUNCH is set, first-commit and first-frame (96c35739).

With it: image test G8 prints those two lines for Files' cold start, and the lint step that self-tests the desktop entries check (base/default-apps, e80f843e) rides the same run.

## Done when

- [ ] The seven desktop elements are pinned to 96c35739 and build on both architectures
- [ ] G1 to G10 pass on the pin, and G8 prints first-commit and first-frame for Files' cold start; the lines are sent to the desktop coordinator
- [ ] The desktop entries check's self-test runs in the lint job and passes
- [ ] Landed on main on a full run read by the coordinator; the apps and desktop coordinators told
- [ ] Files' cold first frame read on the lab PC from the published image, sent to the desktop coordinator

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
