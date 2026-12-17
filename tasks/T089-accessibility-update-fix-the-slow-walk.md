---
id: T089
title: Accessibility update: fix the slow walk in the library's shared core, carried in our renderer fork
status: in-progress
owner: accessibility agent
area: kit
created: 2026-12-17
updated: 2026-12-17T22:33Z
parent: T088
---

## Goal

The owner chose option 1 of T088 (2026-12-17). With an assistive client reading a window, 70% of the accessibility update on a first visit is the library's shared core walking to the root for each node's inherited hidden flag, repeated at each level (T075's profile). Fix that walk in a patched copy of the library's consumer crate carried in our renderer fork: same thread, same tree for an assistive client.

## Done when

- [ ] The patch, with a test that the old and the new filter give the same result over deep trees with hidden ancestors, applied to the fork by the coordinator, with its patch note.
- [ ] The tree an assistive client reads is unchanged (the a11y checks pass; a dump before and after is identical).
- [ ] First visits with accessibility on, before and after, on hosted runners, with the numbers.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-17T22:04Z started
- 2026-12-17T22:07Z Verified the profile's finding in accesskit_consumer 0.39.3 (crate fetched from crates.io, checksum equal to the lock's): common_filter calls is_hidden (walk to the root), then recurses into its parent, which walks again; filtered_parent(common_filter_without_parent_checks) inside each level walks again too. Commit 1 on a local branch from fe37b7e24: the crate vendored unmodified (MIT OR Apache-2.0; the published crate carries no licence files, only the manifest's licence field and the source headers), patched in by name from the root manifest like wgpu and winit, so all four adapters use it; the fork's lock loses only that crate's registry source and checksum.
- 2026-12-17T22:09Z Fix committed locally (f9a1341bd on aaf56a95c, from fe37b7e24): common_filter walks to the root once and reads each ancestor's inherited hidden state from the depth of the farthest flagged node, in its recursion and in its filtered-parent search; per call linear in depth instead of quadratic. Chosen over (a), own flag only: (a) is not identical (a GenericContainer or TextRun under a hidden ancestor turns from ExcludeSubtree into ExcludeNode, and a focused ancestor stops the recursion while is_hidden does not stop at it); the test fails on (a). A cache per node would still leave the filter's own O(depth) recursion, so it could at most halve what remains, at the cost of state kept in the tree. Test same_as_reference: published filter as reference, 37,000+ trees' nodes compared (chains, wide, random deep; hidden none/root/middle/leaf/anywhere; focus and active descendant; clipping with bounds and transforms; grafts and a grafted subtree); the crate's 218 tests pass (rouge-de-ts, through the lock); an off-by-one in the new code fails the test. Next: kit against the patched fork.
- 2026-12-17T22:10Z Correction to the entry above: the test compares about 160,000 nodes (60 seeds x 5 shapes x 5 hidden placements = 1,500 trees, plus their grafted subtrees), not 37,000; it asserts more than 100,000.
- 2026-12-17T22:11Z Building kit locally against fe37b7e24 unchanged (the 'before'), through the shared lock in rouge-de-ts; then the same with a local path override to the patched fork (the 'after'). Tree dump over the session's bus: a small AT-SPI client (Python, gi Atspi, which the build machine has) that opens canvas entries through the control socket and writes each object's role, name, states, attributes, interfaces, extents, text, value and actions, depth-first.
- 2026-12-17T22:25Z Tree an assistive client reads, before (fe37b7e24 as pinned) and after (the patched fork, local path override, not committed), dumped over the test session's AT-SPI bus on the canvas entries Bar, BarInsets, Compare and BounceLists (226, 175, 280 and 183 objects: role, name, description, states, attributes, interfaces, extents, text, value, actions): byte-identical on all four, twice (the second run confirmed from /proc that the canvas had loaded the patched module). Local note: the session's sockets must live on a short path (SESS_STATE in /tmp inside the machine); under a worktree's long path sway segfaults at start.
- 2026-12-17T22:33Z coordinator: a second lever measured under T075 (kit/docs/accessibility-cost.md on kit/t075-load): about half the nodes of the heavy screens are empty groups (322 of 660 on the toolbar screen) and the median node has 11 to 12 empty ancestors; leaving them out of the reported tree would shrink the summed depth about sixfold. It needs a key that does not imply a role, a small renderer change. Not part of this task: weighed after the walk's fix is measured.
