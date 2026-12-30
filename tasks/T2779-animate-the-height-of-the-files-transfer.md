---
id: T2779
title: Animate the height of the Files transfer window as rows come and go
status: in-progress
owner: apps-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T13:54Z
blocked: Kit to review and land kit/t2779-window-resize-anim at fad0ac7724. Kit 52756788690 passed. Keep the window capture option when merging.
parent: T797
---

## Goal

The owner asked for the transfer window to grow and shrink alongside the standard list animations in T797.

In Files, change a transfer window from one row at 108 points tall to two at 182 and back. Rows have standard motion. A drawn WindowFrame takes the new height at once and Window.size has no animation on the desktop. Let an app request the standard resize animation for these two cases.

## Done when

- [x] In the preview the frame, shadow and clipping follow a change in height. Changing direction during the motion leaves the window at the requested size.
- [x] Check an open window on the desktop with a second transfer added and removed, including reduced motion. Keep focus and the top edge in place.

## Log

- 2026-12-30T10:57Z For the canvas we are checking whether Kit’s motion on the parent already resizes the entire drawn frame. The desktop’s Window.size still changes at once. Please focus on the desktop part while we check the preview.
- 2026-12-30T10:58Z Queued behind Build 81 and the first pieces of 82. The desktop's half: the compositor already grows and shrinks windows with its own motion for snapping and maximizing, so the same motion is what an app's request gets.
- 2026-12-30T12:24Z started: The lead coordinator delegated this temporarily to Apps. Trace the standard resize motion and the transfer window’s 108 to 182 point change on kit/t2779-window-resize-anim. Kit reviews and lands.
- 2026-12-30T12:27Z The approved Files preview animates a drawn frame on its parent. Its recorded sequence goes from two to three rows and back to one. Checking the 108 to 182 point change in isolation and reversing it partway through in both directions. The installed Files window in 6573c9eb49 still uses Window.size.
- 2026-12-30T12:27Z Window.size requests a single immediate resize. On Linux the desktop takes each size the client commits. I will drive those commits with the standard Kit resize spring.
  - The host regression failed on the old code, which dropped the new option. Files can opt in with shouldAnimateResize.
- 2026-12-30T12:29Z Signed push 189c65eba0 with the React option and native regression. The 25 local host checks passed. Hosted arm64 run 52750054706 checks the old native code under our compositor.
- 2026-12-30T12:30Z Signed push a9b8a29401 adds the optional core field. Hosted arm64 job 52750233342 generates and checks the core interface.
- 2026-12-30T12:30Z Checked the approved Files canvas at e757f39fdd offscreen. I recorded 183 frames in light and 186 in dark with one and two rows. The top stayed fixed and the lower edge moved 74 points. The shadow followed it and the arriving row was clipped inside the frame.
  - Reversing after 120 ms stopped growth near 162 points and returned to 108. Shrinking stopped near 127 and returned to 182. Both appearances settled correctly. The desktop is a separate check.
- 2026-12-30T12:30Z checked: In the preview the frame, shadow and clipping follow a change in height. Changing direction during the motion leaves the window at the requested size.
- 2026-12-30T12:33Z Run 52750054706 failed only for add, remove and reverse on the old code. There were no intermediate heights. Run 52750233342 passed eight interface checks and generated only the new field.
  - Signed push c52994dfec adds the native spring. Job 52750716262 builds it for app-size and the five compositor frame checks.
- 2026-12-30T12:35Z Kit type checking and all 16 component structure, motion and spelling checks passed. The new native test follows the existing app-size check in shard 9 and now samples position and focus throughout the motion.
- 2026-12-30T12:38Z The desktop check using Files now bundles without warnings against the combined Kit interface. It runs the actual transfer queue and window with two controlled producers and lets the finished row retire on the normal three-second deadline. The test will use the branch’s own built modules when available.
- 2026-12-30T12:40Z A drag before the minimum was reached could stop the spring and leave a deferred minimum. The backend now applies the minimum when the person takes over or the app withdraws its size. I added a desktop check for a grab during growth and a target change while held.
- 2026-12-30T12:42Z Rehearsed the merge with desktop 81 at 61bede27ca without touching either branch. The four conflicts are props.rs, core.json, elements.ts and window.tsx. Preserve both the capture flag and the resize flag. The combined interface has 343 fields and 14 kinds. Git would leave the field count at 342 even after resolving the conflict on kinds.
  - Files types and both transfer window tests passed against the combined React sources, including the new opener field.
- 2026-12-30T12:43Z Hosted run 52750716262 passed all 58 app-size checks in 37 s and all five relevant compositor steps under Pixman and GLES. Signed push 173a7d9831 starts Kit on both architectures. It adds the drag check, skips unchanged pixels during motion, and reports frame counts, elapsed time and distinct heights.
- 2026-12-30T12:43Z Kit run 52752379020 is in progress at 173a7d9831. The change remains entirely in Kit, so desktop.yml does not apply. The native regression uses the existing app-size part on shard 9.
- 2026-12-30T12:44Z At 173a7d9831 the protocol documentation also needs the two sets of window properties combined. Repeated the integration check against 61bede27ca. The combined window and reconciler match the ones in the Files test. All 58 desktop checks at c52994dfec passed. The latest change also skips repeating a size within the same physical pixel.
- 2026-12-30T12:48Z Five minutes into 52752379020 both compositor artifacts are available. The Kit modules are still building. I prepared a check of individual buffer timestamps and distinct heights on our compositor and Sway, plus an inactive-window focus check.
- 2026-12-30T12:50Z Matching modules are available now on 52752379020 for both arm64 and x86_64. Both native builds, compositor builds, debug and unit-first passed. Files can start its consumer runs.
- 2026-12-30T12:50Z Hosted arm64 52753577736 confirmed a module match with Kit 52752379020. It exercises the new drag case and measures the same two sizes on both compositors.
- 2026-12-30T12:50Z Both native builds passed on 173a7d9831. Checking the Files transfer window and queue on our compositor with the modules from Kit run 52752379020. Hosted runs gh-52753580925 on arm64 and gh-52753590424 on x86_64 measure the height of each committed buffer, top edge, focus and row count with and without reduced motion. Wait ends by 13:04 UTC.
- 2026-12-30T12:53Z 52753577736 measured 19 to 20 distinct heights at 16.7 ms median here, 18 heights at 16.1–16.2 ms in Sway. The new drag test saw 600 × 360 until release and 428 × 108 at release after lowering the minimum. Investigating pointer clamping. A separate inactive-window probe could not put the second window in front.
- 2026-12-30T12:54Z All five Files motion checks passed on each processor, gh-52753580925 and gh-52753590424. I checked the recorded buffers. The same focused window stayed 428 points wide at the same top edge. Adding the second transfer grew it from 108 to 182 through 18 intermediate heights in 351–352 ms.
  - After the normal three seconds the row left. Shrinking took 336–341 ms through 17 intermediate heights. Reduced motion took one step each way. This used Files with controlled producers. A separate Kit test of releasing a manual resize after changing the minimum still needs investigation.
- 2026-12-30T12:54Z checked: Check an open window on the desktop with a second transfer added and removed, including reduced motion. Keep focus and the top edge in place.
- 2026-12-30T12:54Z Hosted 52754218144 tests a pointer well between the new minimum and the old one. The prior test released with test_button, which sends another motion first, correctly clamping to the newly lowered minimum. The replacement explicitly moves again and releases with still=True.
- 2026-12-30T12:55Z Hosted arm64 52754316014 checks that removing the new drag guards causes the revised test to fail. It changes only that trial checkout and uses a separate module.
- 2026-12-30T12:58Z 52754218144 passed all 59 app-size assertions in 43 s. The new 600 × 360 minimum held, then 513 × 216 was kept and reported once despite the app request. The extra timing probe found that a fully covered window gets one frame per second. Hosted 52754771814 checks a visible inactive window.
- 2026-12-30T13:00Z 52754316014 with the two drag guards deliberately removed failed only the drag check, violating 600 × 360 and changing 513 × 216 to 428 × 182. Hosted 52754771814 passed with both guards. The visible inactive window took 19 distinct heights each way with the other app still focused. Median intervals were 16.7 ms on our compositor and 16.1 ms on Sway.
- 2026-12-30T13:01Z Hosted x86_64 52755343814 repeats the revised rows test three times with the matching module to check the timing margin while the first official run finishes.
- 2026-12-30T13:04Z All 21 rows assertions in 52755343814 passed across three x86_64 repeats, including each grab, reversal, anchor and reduced motion case. macOS compile and both conformance suites in 52752379020 passed. The current workflow is still running, so the next push waits.
- 2026-12-30T13:09Z 52752379020 shows the original drag assertion failure on both CPUs and a separate shell-surface memory result of 5.1 MB against 5 MB on arm64. 52756669608 repeats that shell test three times without changing its budget.
- 2026-12-30T13:10Z After the final verdict on 52752379020, signed push fad0ac7724 changes only the verified drag test in app_size.py. Requested both architectures together with the same production sources.
- 2026-12-30T13:10Z I checked the published diff from 173a7d9831 to fad0ac7724. Only the drag test changed. It now checks a user size between the two limits, keeps it through a new app request and releases without injecting a second movement. The two Files trials still cover the same production code.
- 2026-12-30T13:11Z Kit run 52756788690 is in progress on fad0ac7724 on both architectures.
- 2026-12-30T13:11Z 52756669608 missed the helper window bundle and did not measure memory. Hosted 52756976900 builds both fixtures and runs the original memory assertions three times on the official module at the suite scale.
- 2026-12-30T13:14Z 52756976900 passed all six memory assertions. The PSS increases after 80 shell surfaces were 3.0, 1.2 and 3.0 MiB against 5 MiB. The original overage did not recur. No memory code, threshold or shell test was changed.
- 2026-12-30T13:17Z Seven minutes into 52756788690 the Kit arm64 build, the debug checks, both compositor builds and both web engine jobs passed. The remaining suites are running. No product code has changed since the verified Files trials.
- 2026-12-30T13:35Z The shared GitHub budget was spent. The existing bounded Kit wait is backing off until 13:38:34 UTC. Last successful job report at 13:27:20 showed both native builds and compositors, both conformance suites on each CPU, debug, unit-first and arm64 unit green. The final verdict remains unknown.
- 2026-12-30T13:39Z Final Kit run 52756788690 passed at fad0ac7724 after the API reset. All 42 active jobs passed, including both architecture suites, both compositor builds, macOS compilation and judged. Both drag and shell-memory shards passed on each processor. No desktop workflow paths changed.
- 2026-12-30T13:39Z Both official app-size logs contain all 59 passes in 41 s, including open, drag at 513 × 216 and reduced motion. Shell memory grew by 3.1 and 3.5 MiB. The judged log lists 12 unrelated unjudged results, identical to the last five main runs, for external disk, GTK drag-out and launch isolation. None concerns T2779.
- 2026-12-30T13:40Z Handed the clean branch at fad0ac7724 and final logs to Apps. Kit review and landing remain. The joint-81 merge must retain the capture and resize options together and regenerate the interface to 343 fields across 14 kinds. No Mac UI trial.
- 2026-12-30T13:40Z I read the final job results and checked both processors’ drag, memory and focus evidence. I repeated the merge trial with joint-81 at 61bede27ca. The combined React files match the Files trial, and the interface needs regeneration for 343 fields. Sent the branch, evidence and merge instructions to Kit.
- 2026-12-30T13:40Z blocked: Kit to review and land kit/t2779-window-resize-anim at fad0ac7724. Kit 52756788690 passed. Keep the window capture option when merging.
- 2026-12-30T13:54Z Read by the Kit coordinator and joined to Build 81 (kit/joint-81 at 2584f44128). It lands with that build's full runs.
