---
id: T440
title: Prototypes: a click declined right after another (x86_64, once on main)
status: done
owner: click agent
area: kit
created: 2026-12-22
updated: 2026-12-22T08:55Z
---

## Goal

A check of the canvas's prototypes failed once on main, on x86_64 only: in the "screen corners" prototype, a click on a control was declined right after a click on another one ("target declined action click at revision 6"), and the script stopped there, so the rest of that part was not run.

Seen on main's kit run 50980107498 (8af969d2), job behaviour-1 (x86_64). The same tree passed that shard on x86_64 forty minutes earlier (run 50976026007) and on arm64 in the same run. The check sends the two clicks with no wait between them.

Two things to find out: why a click is declined at that moment (the control being rebuilt by the first click, and whether a person's click could be lost the same way), and whether the check or the control is what is wrong.

## Done when

- [x] The cause is named: what declined the click, and whether a person's second click right after a first can be lost the same way.
- [x] Fixed where it belongs, with a check that was seen to fail first (the two clicks back to back, many times).
- [x] A part whose script stops on an error says which of its checks were not run.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-22T06:28Z started
- 2026-12-22T06:32Z Read the failed job's log once.
  - The script stopped at the first step of the corners loop: a press on the radius 10 segment, then at once a press on the top bar's Items clear the curve segment, by the inspect interface.
  - The components stage went on with its other parts and ended failed (exit 1) with 397 PASS and 0 FAIL: nothing in the table says that the prototypes script stopped.
- 2026-12-22T06:32Z Found what declines the click.
  - The top bar control is disabled while the corner is Square (isDisabled={corner === square} in the prototype), and the first press is what enables it.
  - The inspect act only queues the press in the renderer and answers at once. The renderer runs the press in its next frame and hands it to the app; the app's answer (the commit that checks radius 10 and enables the bar) comes later.
  - Between those two moments the renderer has nothing pending, so the revision check passes, and the bar's segments are still disabled in its tree: the renderer's accessibility action refuses a press on a press-disabled node (Unsupported), which reaches us as target declined action click.
  - Our backend retries only a stale revision, so the refusal ends the script.
- 2026-12-22T06:36Z Reproduction on the remote build machine (arm64, idle), 30 tries a gap: real pointer clicks on radius 10 then a top bar segment, 60, 110, 160, 260 and 460 ms apart: no second click lost. The app enabled the bar 48 to 68 ms after the first click, as read by polling the tree. The inspect presses back to back: 0 refusals in 60. Now: the clicks in one write, and the same with every core busy.
- 2026-12-22T06:39Z assigned: click agent
- 2026-12-22T06:50Z A person's click can be lost the same way, and the check shows it: real pointer clicks under sway on the remote build machine (arm64), 20 tries each.
  - Radius 10, then a top bar segment in the same burst of pointer events: the second click lost 20 times of 20, idle and with every core busy.
  - The same burst with the bar already enabled (radius 16 first): 0 lost of 20, idle and busy. So the loss is the bar's disabled state, judged before the app's answer to the first click.
  - 10 ms apart: 0 lost idle, 10 of 20 lost with every core busy. 20 to 200 ms apart: 0 lost, idle or busy.
  - The renderer drops a pointer press on a disabled element at the press (pointer down), against the tree it has; the app's answer that enables the bar comes a few milliseconds later, longer on a loaded machine.
  - So the window is the app's answer time to the first click: under 10 ms here when idle, far below a person's two clicks; a person meets it when the app is slow to answer (a heavy render, a slow machine), where a native app would take the second click after the first's handler. The inspect path's refusal on x86_64 is the same window, met by the test's two presses a few milliseconds apart.
- 2026-12-22T06:54Z Keyboard, same window: Space on the radius 10 segment then Tab in one burst, Tab skipped the just-enabled bar to the Case group 16 times of 20; 20 ms apart and more, 0. Reported both answers to the coordinator; waiting for its word before changing anything beyond the reproduction.
- 2026-12-22T06:55Z The agent's findings, before any change. A person's second click can be lost the same way, but only within the app's answer time to the first: under 10 ms on an idle machine, wider when the app is slow, and typing ahead meets it first (Space then Tab in one burst skipped the group 16 times of 20).
  - What declined the check's click: the control was still disabled when the second click was judged; the app's change that enables it had not arrived. Slower x86_64 runners fall into that gap now and then.
  - The coordinator's ruling: the test's own click waits for the app's answers (fixed here), and the real fault, input handled out of order with the app's answers, is its own task (T444), starting with a design.
- 2026-12-22T07:00Z Coordinator's word: fix the test path (act waits for the app's answer, a refusal retried for a short bound), keep the reproduction as a check with the real-input cases KNOWN under T444, and the stopped-script FAIL line. Committed the check first, without the fix, to see it fail: part back-to-back (a small test app: a corner that enables a bar, the app answering at once or after 150 ms).
- 2026-12-22T07:03Z Seen to fail first, on the remote build machine (arm64), part back-to-back at 21b290de without the fix:
  - FAIL back-to-back.act-fast: 2 of 30 second acts refused (target declined action click).
  - FAIL back-to-back.act-slow (the app answering after 150 ms): 7 of 15 refused, and 8 more not chosen as the state ran out of step after a refusal.
  - pointer-burst and pointer-slow-app: 15 of 15 second clicks lost, KNOWN under T444; the control (bar already enabled) 0 lost, PASS.
  - The keyboard burst against the small app answering at once lost nothing (FIXED, wrongly): moved to the slow answer, where a person's type-ahead meets it.
- 2026-12-22T07:11Z The fix, on the remote build machine (arm64) at c76c0c99:
  - part back-to-back three times: act-fast 0 of 30 refused, act-slow 0 of 15, each time; the control PASS; the real-input cases KNOWN under T444 (14 or 15 of 15 lost).
  - part prototypes: 0 failures, the corners loop included.
  - The stopped-script line on stand-in scripts: one that raises prints FAIL stopped.<script> with the last check, its line and the error; one that hangs past its timeout prints it with stopped by its timeout; a script with one FAIL and exit 1, and a passing one, print nothing more.
  - Started the branch's workflow run with the x86_64 jobs.
- 2026-12-22T07:31Z Branch run 50997646319 (arm64): one FAIL, images.resize-timers-bounded (11 timers against a bound of 10, resizing 1.73 s). Caused by the fix: each act waited for the watchdog's next ping, at most every 50 ms, which spread the check's 30 presses in a row over 1.7 s, and the check's bound assumes presses close together. The act now sends a ping of its own while it waits, so the wait is the app's answer time. x86_64 did not run (arm64 failed first).
- 2026-12-22T07:35Z On the remote build machine at 854e7515, parts images and back-to-back three times: images.resize-timers-bounded PASS each time (6 timers, bound 6, resizing 0.84 to 0.88 s; on main's run 50980107498 it was 5 and 5 in 0.65 s, at its bound there too); act-fast 0 of 30 and act-slow 0 of 15 refused each time. Started the branch run again with the x86_64 jobs.
- 2026-12-22T07:39Z Merged main (the root npm workspace, T244 stage 2; conflicts in the behaviour runner, the shards and changes.md, resolved from main's side with this branch's additions) and pushed 7844c7b0 with x86_64 asked for; that push replaced the run of 854e7515.
- 2026-12-22T08:16Z Branch run 51002286077 on 7844c7b0 (main merged): every job green on arm64, x86_64 and macOS. Read my lines in the shards' logs:
  - behaviour-3, both architectures: back-to-back.act-fast 0 of 30 refused, act-slow 0 of 15, pointer-control PASS; pointer-burst, pointer-slow-app and keys-slow-app KNOWN (T444), 15 of 15 lost each; images.resize-timers-bounded PASS (5, bound 5, 0.68 s and 0.67 s, as on main).
  - behaviour-1, both architectures: the corners loop PASS, corners.r10-clear (where main failed) included.
  - Done on my side; the coordinator lands.
- 2026-12-22T08:16Z checked: The cause is named: what declined the click, and whether a person's second click right after a first can be lost the same way.
- 2026-12-22T08:16Z checked: Fixed where it belongs, with a check that was seen to fail first (the two clicks back to back, many times).
- 2026-12-22T08:16Z checked: A part whose script stops on an error says which of its checks were not run.
- 2026-12-22T08:19Z Merged main again (T432's closing part and T433), keeping both sides in busy.rs, behaviour.sh, the shards file and changes.md.
  - back-to-back's time (36 s in behaviour-3 arm64 of run 51002286077) is now in the shard notes of kit/docs/ci.md.
  - Pushed as 52642ca8 with [x86_64]; run 51009078631 is going.
- 2026-12-22T08:54Z Run 51009078631 on 52642ca8 (main merged, with T432 and T433) passed on arm64, x86_64 and macOS.
  - behaviour-3, both architectures: back-to-back act-fast 0 of 30 refused, act-slow 0 of 15, the control passes; pointer-burst, pointer-slow-app and keys-slow-app KNOWN (T444); images.resize-timers-bounded 5 of 5.
  - behaviour-1, both: the corners loop passes, corners.r10-clear included.
  - behaviour-2: main's closing part passes (14 PASS on arm64, 12 on x86_64); the 9 UNJUDGED on x86_64 are the parts that need our compositor, by design.
  - No FAIL line in any behaviour job.
  - Nothing of this task is left on the remote build machine: its runs used the tool's own slots.
- 2026-12-22T08:55Z On main as 74b72dee (2026-12-22), landed by the coordinator from kit/t440-declined-click 52642ca8 on run 51009078631, green on arm64, x86_64 and macOS, read: on both architectures back-to-back's act-fast, act-slow and its control pass; the three cases of real input before the app's answer are KNOWN under T444; no FAIL line and no declined action in the three logs read; the corners loop's two checks that failed on main pass.
  - This was the fault behind main's failed framework run on a23c79a5 this morning.
  - Not seen in a real run: the new line that names a part whose script died, since none died.
- 2026-12-22T08:55Z done

## Result

An action a check asks of an app now waits for the app's answer to the one before it, so a click right after another is no longer declined (it failed main about one run in six). A part of the checks whose script dies now says so. The same fault for a person's own fast input is T444.
