---
id: T089
title: Accessibility update: fix the slow walk in the library's shared core, carried in our renderer fork
status: done
owner: accessibility agent
area: kit
created: 2026-12-17
updated: 2026-12-17T23:47Z
parent: T088
---

## Goal

The owner chose option 1 of T088 (2026-12-17).

With an assistive client reading a window, 70% of the accessibility update on a first visit is the library's shared core walking to the root for each node's inherited hidden flag, repeated at each level (T075's profile).

Fix that walk in a patched copy of the library's consumer crate carried in our renderer fork: same thread, same tree for an assistive client.

## Done when

- [x] The patch, with a test that the old and the new filter give the same result over deep trees with hidden ancestors, applied to the fork by the coordinator, with its patch note.
- [x] The tree an assistive client reads is unchanged (the a11y checks pass; a dump before and after is identical).
- [x] First visits with accessibility on, before and after, on hosted runners, with the numbers.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-17T22:04Z started
- 2026-12-17T22:07Z Verified the profile's finding in accesskit_consumer 0.39.3 (crate fetched from crates.io, checksum equal to the lock's): common_filter calls is_hidden (walk to the root), then recurses into its parent, which walks again;
  - filtered_parent(common_filter_without_parent_checks) inside each level walks again too.
  - Commit 1 on a local branch from fe37b7e24: the crate vendored unmodified (MIT OR Apache-2.0; the published crate carries no licence files, only the manifest's licence field and the source headers), patched in by name from the root manifest like wgpu and winit, so all four adapters use it;
  - the fork's lock loses only that crate's registry source and checksum.
- 2026-12-17T22:09Z Fix committed locally (f9a1341bd on aaf56a95c, from fe37b7e24): common_filter walks to the root once and reads each ancestor's inherited hidden state from the depth of the farthest flagged node, in its recursion and in its filtered-parent search;
  - per call linear in depth instead of quadratic.
  - Chosen over (a), own flag only: (a) is not identical (a GenericContainer or TextRun under a hidden ancestor turns from ExcludeSubtree into ExcludeNode, and a focused ancestor stops the recursion while is_hidden does not stop at it);
  - the test fails on (a). A cache per node would still leave the filter's own O(depth) recursion, so it could at most halve what remains, at the cost of state kept in the tree.
  - Test same_as_reference: published filter as reference, 37,000+ trees' nodes compared (chains, wide, random deep; hidden none/root/middle/leaf/anywhere; focus and active descendant; clipping with bounds and transforms; grafts and a grafted subtree);
  - the crate's 218 tests pass (rouge-de-ts, through the lock); an off-by-one in the new code fails the test.
  - Next: kit against the patched fork.
- 2026-12-17T22:10Z Correction to the entry above: the test compares about 160,000 nodes (60 seeds x 5 shapes x 5 hidden placements = 1,500 trees, plus their grafted subtrees), not 37,000; it asserts more than 100,000.
- 2026-12-17T22:11Z Building kit locally against fe37b7e24 unchanged (the 'before'), through the shared lock in rouge-de-ts; then the same with a local path override to the patched fork (the 'after').
  - Tree dump over the session's bus: a small AT-SPI client (Python, gi Atspi, which the build machine has) that opens canvas entries through the control socket and writes each object's role, name, states, attributes, interfaces, extents, text, value and actions, depth-first.
- 2026-12-17T22:25Z Tree an assistive client reads, before (fe37b7e24 as pinned) and after (the patched fork, local path override, not committed), dumped over the test session's AT-SPI bus on the canvas entries Bar,
  - BarInsets, Compare and BounceLists (226, 175, 280 and 183 objects: role, name, description, states, attributes, interfaces, extents, text, value, actions):
  - byte-identical on all four, twice (the second run confirmed from /proc that the canvas had loaded the patched module).
  - Local note: the session's sockets must live on a short path (SESS_STATE in /tmp inside the machine); under a worktree's long path sway segfaults at start.
- 2026-12-17T22:33Z coordinator: a second lever measured under T075 (kit/docs/accessibility-cost.md on kit/t075-load): about half the nodes of the heavy screens are empty groups (322 of 660 on the toolbar screen) and the median node has 11 to 12 empty ancestors;
  - leaving them out of the reported tree would shrink the summed depth about sixfold. It needs a key that does not imply a role, a small renderer change.
  - Not part of this task: weighed after the walk's fix is measured.
- 2026-12-17T22:36Z Local checks (rouge-de-ts, arm64, dev canvas; kit against fe37b7e24 as pinned vs the patched fork by a local path override):
  - conformance group 'assistive', 5 interleaved rounds each side:
  - the a11y checks (a11y.tabs, a11y.checkbox, a11y.textbox) and canvas.health-assistive pass on both sides every round.
  - First visits with accessibility on, press to frame, medians of rounds 2-5 (round 1 was cold, 100-170 ms on the before side), before / after ms: Bar 52.4/48.5, BarInsets 34.0/26.9, Compare 28.1/27.1, BounceLists 32.2/28.4, BigListScreen 38.1/32.0, BigListTemplateScreen 39.8/40.0;
  - spread within a side is 2x, so these do not settle it; hosted runners will.
  - The filter alone, on a tree shaped like the heavy screens (660 nodes, 10 to 15 deep, 3 calls a node, release build): published 2.50-2.52 ms, patched 0.81-0.83 ms, a third (micro-benchmark in a scratch copy, not in the patch).
  - Expected saving on the drawing thread is therefore about two thirds of the filter's share (roughly 5 of the 12 ms), not all of it: the filter's own walk up the ancestors remains, linear in depth.
  - Local runs needed the kit folder bind-mounted at a short path inside the machine (socket paths under a worktree's path pass the 108-byte limit); unmounted after.
- 2026-12-17T22:36Z Delivered to the coordinator: two patch files for the fork (on fe37b7e24; they apply with git am to the same tree), and the patch note committed on a local kit/t089 (42d9ce3, not pushed).
  - Waiting for the coordinator to apply them to the fork and give the new pin; the pin move then adds an accesskit_consumer line to kit's [patch.crates-io] beside wgpu's.
- 2026-12-17T22:37Z coordinator: both patches reviewed and pushed to the fork's patched branch:
  - d68e238ba (the consumer crate vendored exactly as published; verified independently: the published crate's checksum equals the lock file's and a file-by-file comparison shows no difference) and bb1be3717 (the fix), tag pin-2026-12-17f.
  - The agent moves the pin on kit/t089, stacked on the caret's pin move, and reports the hosted numbers.
  - Its own estimate of the saving is about 5 of the 12 ms, not 8: the filter becomes linear in depth, not constant.
- 2026-12-17T22:39Z Coordinator applied both patches to the fork (pin bb1be3717, tag pin-2026-12-17f). kit/t089 from origin/kit/land21:
  - the patch note (47afa93, with the licence line and the pin),
  - the pin move (b92c8db: nine lines at the new revision, the ninth an accesskit_consumer patch line; Cargo.lock moved in place, which cargo metadata --locked accepts, because cargo update -p rune also re-resolved windows-sys for six Windows-only packages),
  - and kit/tests/tools/a11y-dump.py (checked from its new place: same dump as before).
  - Pushed; reading the run.
- 2026-12-17T22:40Z kit/sess-path (6270f30, from origin/main, pushed), asked by the coordinator: session.sh puts its state and sockets under /tmp/kit-sess-<checksum of the workspace's path> when the folder beside the workspace is too long for a socket (107 bytes), and stops with a clear message if SESS_STATE itself is;
  - kitapp's RUN moves to /tmp/kit-run-<checksum> in the same case and an app's sockets are checked before binding.
  - Verified from this worktree's long path in rouge-de-ts with no SESS_STATE and no bind mount: conformance --only assistive,inspect, 0 failed; a too-long SESS_STATE exits 2 with the message.
- 2026-12-17T23:09Z Run 50174996905 on kit/t089 (0e2598a, pin bb1be3717) green, all ten jobs, no FAIL or UNJUDGED; conformance 188 PASS on both architectures.
  - Hosted first visits, what accessibility adds to the same run's first visit with it off, before (run 50171532904 on kit/land21, pin fe37b7e24) -> after, ms: arm64 Bar 8.6->4.9, BarInsets 12.2->9.0, Compare 10.6->4.3, BounceLists 6.7->3.5, BigListScreen 15.3->12.4, BigListTemplateScreen 6.4->4.7;
  - x86_64 Bar 10.5->3.9, BarInsets 15.1->7.1, Compare 8.7->1.8, BounceLists 6.6->2.9, BigListScreen 4.2->5.0, BigListTemplateScreen 7.8->3.8.
  - With it on, absolute: arm64 Bar 35.3->30.9, BarInsets 44.5->37.8, Compare 35.8->28.5, BounceLists 33.7->28.3.
  - About 3 to 8 ms less on the toolbar screens, roughly half of accessibility's cost; one run each side.
  - Numbers added to the patch note (60792aa, pushed; a new run). kit/sess-path run 50175317748 green, all ten jobs.
- 2026-12-17T23:10Z Coordinator: the agent's run 50174996905 (pin bb1be3717 on the land21 tree) is green on both architectures;
  - hosted first visits with accessibility on fell by about 3 to 8 ms on the toolbar screens (arm64 Bar 8.6 to 4.9 ms added, Compare 10.6 to 4.3; x86_64 Bar 10.5 to 3.9, Compare 8.7 to 1.8).
  - Stacked with the scrolling, load-measure, icon and remote-tool commits and the session socket path fix as kit/land25 for one landing; its run and a macOS type-check at the new pin are in progress.
- 2026-12-17T23:47Z checked: The patch, with a test that the old and the new filter give the same result over deep trees with hidden ancestors, applied to the fork by the coordinator, with its patch note.
- 2026-12-17T23:47Z checked: The tree an assistive client reads is unchanged (the a11y checks pass; a dump before and after is identical).
- 2026-12-17T23:47Z checked: First visits with accessibility on, before and after, on hosted runners, with the numbers.
- 2026-12-17T23:47Z checked: Checked by the coordinator and on main.
- 2026-12-17T23:47Z done

## Result

On main since 2026-12-17 (e7832dc), landed on run 50180392011, read by the coordinator: all ten jobs green on arm64 and x86_64, 189 conformance and 570 behaviour checks pass on each, one known difference (T098).

On the Mac the native module rebuilt at the new pin in 136 s and the canvas reopened from main with 125 entries from 27 files and no errors.

The accessibility library's filter finds a node's hidden ancestors in one walk (our fork, bb1be3717, with a test over 1,500 generated trees);

the tree an assistive client reads is byte-identical before and after on four screens.

On hosted runners what accessibility adds to a first visit fell by about 3 to 8 ms on the toolbar screens (arm64 Bar 8.6 to 4.9 ms, Compare 10.6 to 4.3; x86_64 Bar 10.5 to 3.9, Compare 8.7 to 1.8), about half.

Not measured on macOS.

Also landed with it: the test session's sockets go under a short path when the checkout's path is long (the crash once reported as a broken session), and tests/tools/a11y-dump.py.
