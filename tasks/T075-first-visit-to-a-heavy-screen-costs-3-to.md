---
id: T075
title: First visit to a heavy screen costs 3 to 5 frames
status: done
owner: reliability agent
area: kit
created: 2026-12-17
updated: 2026-12-22T00:15Z
---

## Goal

Found in T073: the first visit to a screen with many elements takes 40 to 80 ms from the press to the frame on a quiet machine, against 10 to 20 ms for a light one, and the owner has remarked on slowness moving between pages.

Medians over 12 runs on the build machine:
- the bounce lists entry 77 ms (React's render 52 ms, 469 operations),
- the 10,000-row list screen 59 ms (render 36 ms, 977 operations),
- the template big list 51 ms (11 operations and 428 KB of records; 12 ms committing, 8 ms applying),
- the scroll bar entries 41 to 47 ms (render 12 ms, about 1,200 operations, then 20 to 28 ms in the renderer laying out and painting the new tree).

Find where the time goes in each of the three shapes (React render of many small components; a large record payload; the renderer's first layout and paint of about 600 elements) and bring a first visit to within two frames, or say what bounds it.

D70 holds: one pass, no deferred content.

## Done when

- [x] A profile of each of the three shapes, with the share of each stage.
- [ ] First visits within two frames on a quiet machine, or the bound explained, with a check that holds it.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-17T07:37Z assigned: reliability agent
- 2026-12-17T07:37Z started
- 2026-12-17T07:55Z Profiling set up in the build machine (rouge-de-ts): the canvas in dev mode with a V8 CPU profile of the app's thread (scratch hook, not committed), 6 first visits each to the heavy entries;
  - and the canvas as a production bundle for comparison.
  - RUNE_FRAME_LOG writes nothing on the Linux session (the live frame log needs stamps the software path does not set), so the renderer's side is to be profiled with perf on a module built with symbols.
- 2026-12-17T08:09Z Profile done (rouge-de-ts, arm64, Linux software painter, load under 1.5, 5-6 first visits per entry; dev canvas with a V8 profile of the app's thread, production bundle with a V8 profile and with perf on a module built with symbols).
  - Dev vs production press-to-frame medians: bounce lists 41.5/40.0 ms, 10,000 rows 45.8/33.5, template 34.8/40.9, scroll bar insets 41.9/20.8, scroll bar 34.2/21.3, compare 28.4/21.1.
  - Shares: many small components = React's development build and our dev JSX runtime (most of the render in dev, gone in production),
  - compiling the row templates in template.ts (about 30% of the bounce lists' render in both builds), and in the 10,000-row screens the fixture query of all 10,000 rows from SQLite (about half the app thread's time, 11-12 ms).
  - Large payload = decoding 438 KB of JSON into generic values on the app thread (apply 5-6 ms) plus the same SQLite query.
  - About 600 elements = 17-21 ms on the drawing thread, of which layout 0.1-0.4 ms, text 0.6-1.8, paint under 1;
  - the rest is the allocator (about a third), reading and freeing the generic JSON property maps (about a fifth) and building the renderer's elements (about a fifth).
  - Shares sent to the coordinator; no change made yet.
- 2026-12-17T08:09Z checked: A profile of each of the three shapes, with the share of each stage.
- 2026-12-17T08:10Z Coordinator's decisions: first the call stacks of the drawing thread's allocator share (ours against the renderer's), then (a) in two measured steps, then (b), then numbers and a proposal for dev mode (c);
  - the 10,000-row screens are left out of the two-frame target (their bound is the screen reading all 10,000 rows from SQLite, 11-12 ms).
- 2026-12-17T08:19Z Call stacks of the drawing thread (perf with dwarf, production bundle, 4 first visits each of Bar, BarInsets, Compare, BounceLists; window from the press reaching JavaScript to the frame).
  - Correction to the first profile: its windows began before the press and took in the test harness's own inspect 'tree' request (the whole tree serialized to JSON on the drawing thread), which is where the serde_json and BTreeMap share came from;
  - it is not in the press-to-frame time.
  - Per first visit the drawing thread spends 9-14 ms:
  - accessibility 38-48% (all of it the renderer's AT-SPI adapter update, accesskit_unix update_if_active from rune::a11y::Adapter::sync_core; the test session turns accessibility on),
  - the renderer building its tree 38-49%, ours (kit_core tree apply, Props::decode, Style clone and decode, view::build_inner) 10-15%, 1.1-1.8 ms.
  - Ours is under a third, so (a) is stopped and the coordinator told.
  - Turning the bus's IsEnabled off after the session starts did not deactivate the adapter. perf_event_paranoid was lowered to 1 in rouge-de-ts for these runs and set back to 2.
- 2026-12-17T08:19Z Correction for the record: the first profile's drawing-thread table (allocator about a third, generic JSON property maps about a fifth, a Value serialized back to text) is not true of a first visit: its windows started before the press and took in the test harness's own inspect 'tree' request.
  - The corrected split is in the log entry after it. (a), typed props decoded on the app's thread, is dropped as a first-visit fix: it could save at most 1-1.5 ms per first visit (coordinator's decision).
- 2026-12-17T08:27Z Commits on kit/t075 (not pushed yet): 76046dd Props::decode reads the map in place instead of copying it;
  - 2c4481d health answers 'assistive' (an assistive client reads the window's accessibility tree), from the renderer's own active state read in the backend's view;
  - the canvas-control checks pass on the build machine with health.assistive true in the test session.
  - Row templates (b): the walker reuses a part it has already made (the children a styled component passes through are the same elements for every value of its variant, so they were made again for every value at every level: 20 times for the list row's cursor),
  - and compares variants field by field instead of through JSON.stringify;
  - a new test holds the templates to what main's walker makes for rows shaped as the component library's, and fails on main's walker (it calls the line 20 times, not 10).
  - Measuring it now, production bundles before and after.
- 2026-12-17T08:32Z (b) measured, production bundles on the build machine, 5 first visits each side alternating, load 2-5 (other machines' work; OrbStack machines share one kernel, so the load average counts every agent's machine): bounce lists render 26.1 -> 12.3 ms, press to frame 45.0 -> 31.9 ms;
  - the other five entries unchanged within noise (bar 27.6 -> 24.5, bar insets 31.2 -> 30.5, compare 32.7 -> 27.2, 10,000 rows 36.1 -> 44.5, template 34.9 -> 43.2; the last two are the SQLite-bound screens and moved with the load).
  - Committed ae377df; pushed kit/t075 (76046dd, 2c4481d, ae377df) for the workflow. Not done: caching a template across mounts.
  - A row function is usually written inline and closes over the list's own values (its testID, row height, handlers), so neither its identity nor its source text is a sound key;
  - the within-walk reuse removes the repeated work instead.
- 2026-12-17T08:33Z Not to retry blind: caching a row template across mounts.
  - A row function is usually written inline and closes over the list's own values (its testID, row height, handlers), so neither its identity nor its source text is a sound key for a cache;
  - reusing parts inside one walk (ae377df) removes the repeated work instead (coordinator agreed).
- 2026-12-17T10:13Z Run 50011080994 on kit/t075: unit, pictures and conformance green on both architectures;
  - behaviour red only in lists.tmpl.*.glide, the session keyboard fault fixed on main in 3349056, which the branch predated.
  - The three commits are now on today's origin/main as kit/t075b (55679f2, 1de97b6, e3bcf38), pushed; reading that run.
  - The local A/B is unreliable while the Mac is on battery (it sleeps between short wakes); it moves to a hosted runner.
- 2026-12-17T12:07Z Run 50029001108 on kit/t075b green, all ten jobs, no UNJUDGED.
  - Accessibility A/B on hosted runners (run 50037807567, throwaway branch kit/t075-ab, never merged; production bundle, 5 interleaved rounds, runners idle):
  - with accessibility enabled, first visits to the bar screens cost 10-15 ms more press to frame (arm64 Bar 33.0 on vs 19.9 off; x86_64 42.6 vs 27.1), the list screens 4-6 ms more;
  - the bus present but not enabled is the same as no bus; the inspect tree has the same node count in all three.
  - With it off, every entry except the two 10,000-row screens is within about 1.3 frames on both architectures.
  - Load measure: /proc/loadavg in the shared OrbStack kernel read 4.19 while /proc/stat showed 0.03-0.08 busy CPUs (checked against a one-core burner: 0.94), so busy CPUs from /proc/stat are used from now on;
  - proposed the same for the UNJUDGED rule in run.py.
- 2026-12-17T12:08Z Coordinator decisions: test sessions default to accessibility off (session.sh start takes it as an argument), one conformance group with it on that reprints canvas.switch and the six first visits as .assistive lines, not judged;
  - the UNJUDGED rule moves to busy CPUs from /proc/stat less the app's own, calibrated on runners and the build machine; both as separate commits on a branch from main after land19.
  - Renderer accessibility proposal after (c), no code until read. (c) is running on a hosted runner (kit/t075-ab: production, dev, dev without source positions; accessibility off).
- 2026-12-17T21:28Z Taken over by a second agent after the first was interrupted;
  - remaining: session accessibility argument (kit/t075-session), UNJUDGED rule on busy CPUs (kit/t075-load), dev mode numbers and proposal, renderer accessibility proposal.
- 2026-12-17T21:28Z coordinator: the first three commits are on main (landing head 44ec988; run 50049242223 green).
  - Read on the owner's canvas after the restart: health says assistive: false, so no assistive client reads its window and the accessibility update is not part of what the owner feels on the Mac today.
  - A new agent continues the four remaining steps (session default, the load measure, dev mode's cost, the renderer proposal).
- 2026-12-17T21:30Z kit/t075-session pushed (c743953): session.sh start takes 'assistive', default off;
  - conformance group 'assistive' (a11y checks, canvas.health-assistive, switch and six first visits as REPORT .assistive lines); health.assistive follows the session.
  - Session start/assistive on/off checked by hand in the build machine (IsEnabled false by default, true after 'assistive on' or 'start 1 pixman assistive'). Waiting for the run.
- 2026-12-17T21:34Z Step 2 under way: kitapp.Others (cores others used over a window: /proc/stat busy incl. steal, less the app's process group and the harness, plus the app's own wait for a core from schedstat, for comparison);
  - calibration tests/bench/switch_load.py (busy loops at the app's priority, levels interleaved).
  - Throwaway branch kit/t075-cal runs it on hosted runners (levels 0,1,2,3,4,6 x2); build machine run under way.
  - First look on the build machine (now 10 CPUs): others already used 8.8-9.0 cores with no loops of ours, mostly lower-priority work, and switches still passed (median 1.09 frames), so busy cores overstate contention there when others run at lower priority than the test.
- 2026-12-17T21:36Z (c) dev mode: run 50049235965 (kit/t075-ab, prod/dev/dev without source positions, accessibility off, 5 rounds) read.
  - To split React's development build from the rest, throwaway branch kit/t075-dev (never merged) adds dev mode on React's production build (React and the reconciler loaded with NODE_ENV=production in the dev worker, our packages left in development), with and without source positions;
  - running on hosted runners.
- 2026-12-17T21:38Z (d) renderer accessibility, from the call stacks of 8 first visits with accessibility on (perf with dwarf, build machine, production canvas; Bar, BarInsets, Compare, BounceLists x2): 96.5 ms in the renderer's accessibility sync, 12 ms a visit.
  - Of it 67 ms (70%) is AccessKit's consumer walking up to the root for each node's inherited hidden flag (NodeRef::is_hidden via filters::common_filter, called again for each ancestor and by filtered_parent: O(depth squared) a node, several calls a node),
  - 13 ms other filter work, 9.5 ms the renderer building the update, 2.5 ms process_changes, 2 ms the AT-SPI adapter's add_node, 1.5 ms the diff, 0.5 ms drops.
  - The D-Bus messages are sent from the adapter's own thread and do not show. accesskit_consumer 0.39.3 (the pinned one) has the same common_filter_base and is_hidden as 0.39.2.
- 2026-12-17T21:55Z Step 1 done: kit/t075-session c7439539a5, run 50162369134 green, all ten jobs, no FAIL,
  - KNOWN or UNJUDGED (accessibility off by default everywhere: components behaviour 438 PASS, Tasks 90, worker 11, snapshots 73+12+8 entries 0 failed, restart 8, switches 8, conformance 188 PASS on both architectures). health.assistive is false with the session off (canvas-control)
  - and true in the assistive group (canvas.health-assistive.assistive). canvas.switch with it off:
  - median 0.755 frames arm64, 0.825 x86_64.
  - First visits, off then .assistive, ms: arm64 BounceLists 26.4/30.6, Bar 26.9/32.7, BarInsets 31.1/42.9, Compare 25.0/32.7, BigList 52.3/58.3, BigListTemplate 47.7/52.5;
  - x86_64 BounceLists 27.7/34.5, Bar 43.4/37.4, BarInsets 33.8/47.9, Compare 28.5/37.9, BigList 61.8/68.8, BigListTemplate 57.0/72.4 (one run each, dev mode).
- 2026-12-17T21:56Z coordinator: step 1 landed on main (test sessions run with no assistive client; one conformance group turns it on and still runs the a11y checks).
  - Read by the coordinator in run 50162369134, all ten jobs green: canvas-control.health.assistive false with the session off, canvas.health-assistive true in the assistive group on both architectures;
  - first visits with it on, arm64: Bar 32.7 ms, BarInsets 42.9, Compare 32.7, BounceLists 30.6. Tests only, so no rebuild of the canvas.
- 2026-12-17T21:58Z Step 2: calibration read (run 50163022578 on hosted runners; build machine 8 runs).
  - Busy CPUs track the loops exactly on the runners (1.02, 2.03, 3.01 cores for 1, 2, 3 loops) but not on the build machine: others read 7.4-8.9 cores whatever the loops, and 6 of 8 runs failed, one with 2.6 cores reading free;
  - the canvas's own wait for a core (schedstat) does follow it (31-93 ms a switch there, against 1.6-2.0 on an idle runner). Rule: not judged under 2 free cores or over 15 ms of waiting a switch.
  - Rebased on main after step 1 landed.
  - Coordinator asked for the sidebar fix (run.py used re without importing it; the NameError was swallowed by except Exception) as its own commit with timings: draft pushed to throwaway kit/t075-sbx to time the conformance job.
  - The sidebar check was not blind: each pass of the loop stored the tree before the NameError, so after the 600 passes (60 s and more) it went on with the last tree and judged it;
  - what was lost was the wait for the entry list, replaced by a fixed minute.
- 2026-12-17T21:59Z (c) dev mode, run 50163353157 (throwaway kit/t075-dev, never merged; hosted runners, accessibility off, 4 interleaved rounds, medians; the dev worker confirmed loading react.production.js and react-reconciler.production.js in the two devreact variants).
  - Press to frame ms, arm64, prod / dev / dev without our source positions / dev on React's production build / both: Bar 21.2/31.8/29.4/21.8/21.9, BarInsets 22.1/32.7/30.9/24.2/21.1, Compare 20.5/29.2/27.3/21.9/20.6, BounceLists 25.1/33.0/30.9/25.1/23.3;
  - x86_64 Bar 20.9/28.0/26.2/20.0/19.2, BarInsets 17.3/27.0/24.9/18.8/21.9, Compare 18.5/24.9/23.1/19.8/18.9, BounceLists 22.1/28.7/27.4/22.0/20.9.
  - React's render ms, arm64, same order: Bar 4.3/12.1/11.3/4.2/3.7, BarInsets 4.4/12.6/11.6/3.7/3.3, Compare 3.3/10.6/9.7/4.1/3.7, BounceLists 11.1/17.5/15.9/10.7/9.6.
  - Split: React's development build is the dev-only cost (8-10 ms press to frame, 7-8 ms of render on the bar screens);
  - ours (place() and the source props) is 1-2 ms with React's development build and nothing measurable with its production build;
  - Vite, the refresh wrappers and our style compiler's dev paths: nothing measurable (dev on React production equals the production bundle). Proposal in the message to the coordinator.
- 2026-12-17T21:59Z coordinator: step 3 read (run 50163353157). Dev mode's cost on a first visit is React's development build (8 to 10 ms of about 30 on the toolbar screens); ours is 1 to 2 ms.
  - Nothing changed by this step. The switch that would remove it is its own task, built off by default for the owner to try.
- 2026-12-17T21:59Z (d) proposal sent to the coordinator.
  - A first visit sends one update with the whole new subtree (650-700 element nodes on the bar screens, plus text-line nodes), about 650-2000 D-Bus signals counting the old screen's removals, roughly 0.2-0.3 MB marshalled (estimate from the cache item's fields, not measured);
  - the signals go out on the adapter's own thread.
  - 12 ms a visit on the drawing thread: 70% AccessKit's consumer recomputing each node's inherited hidden flag by walking to the root, inside its common_filter recursion (O(depth squared) per call, several calls per added node);
  - 1.2 ms the renderer building the update; diff, adapter and drops under 1 ms.
  - Options weighed: fix that walk in a patched accesskit_consumer in the fork (same thread, same tree, about 8 of 12 ms);
  - hand the update to a worker (Adapter is Send in practice, the consumer tree is behind its own lock; one frame of lag, never a wrong tree if updates stay in order);
  - after the present on the same thread (no saving, moves the wait onto the next input); coalescing (a first visit is already one update);
  - lazy children (AccessKit has no such API). Upstream: accesskit_consumer 0.39.3's changelog has nothing on this;
  - the renderer's unreleased changelog speeds up its own tree generation (WalkCache, lazy hashing), and paces syncs on Android and the web, nothing on the Linux adapter's update.
- 2026-12-17T22:00Z coordinator: step 4's proposal read.
  - 70% of the accessibility update on a first visit (67 of 96.5 ms over 8 visits) is AccessKit's consumer walking to the root for each node's inherited hidden flag, repeated per level (filters and node, version 0.39.3);
  - the renderer's own tree building is 10%. Put to the owner as T088 before any code; recommended: fix the walk in a patched copy carried in our fork.
- 2026-12-17T22:01Z Tree depth on the heavy screens (build machine, dev canvas, the inspect interface's tree, which is the renderer's accessibility tree; whole window): Bar 660 nodes, 322 of them groups with no label, value or states;
  - median depth 14, deepest 15, of which a median 12 ancestors are such empty groups;
  - the sum of depths 8342 falls to 1258 without them (BarInsets 705/343, 13/14, 11; Compare 596/289, 13/14, 11; BounceLists 367/170, 13/16, 11; BigListScreen 331/95, 16/17, 12).
  - Cause: our backend keys every element (view.rs, e.key(n.key)), and the renderer keeps any keyed plain box in the accessibility tree as a group so drivers can find it by key (a11y/roles.rs, group()).
- 2026-12-17T22:21Z Step 2 pushed to kit/t075-load (rebased on today's main), run 50170900716: ccb20ab busy-core rule with the wait-for-a-core guard;
  - 446292e the sidebar fix (re imported, handler narrowed to OSError/ValueError; the check was not blind: it judged the last tree after the 60 s; conformance job 565 -> 471 s arm64, 596 -> 524 s x86_64, runs 50162369134 -> 50167572757, where canvas.switch was judged on the runners: 3.99 free cores, 1.6 and 2.2 ms wait per switch);
  - 0031b9a kit/docs/accessibility-cost.md, linked from ci.md, notes option 1 chosen.
- 2026-12-17T22:42Z Run 50170900716 (kit/t075-load) passed, all ten jobs; conformance 188 PASS on both, canvas.switch judged and passed (3.99 free cores, 2.4 ms wait per switch);
  - conformance stage 491 s arm64, 486 s x86_64. Reported to the coordinator.
- 2026-12-22T00:15Z done

## Result

Closed after the board review of 2026-12-22: each item checked against main.
Row templates walk each part once, test sessions run with accessibility off, and the load rule counts busy cores. All of this is on main.
The rest of a first visit's cost is explained. Accessibility's walk was fixed in the fork (T089), and React's development build is a switch, off by default (T087).
canvas.switch holds the median switch to 2 frames and any one switch to 6.
